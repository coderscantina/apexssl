//! Hit counters: counted on the redirect listener, flushed at shutdown, capped, pruned, and read
//! through the stats routes.

mod common;

use std::borrow::Cow;

use apexssl_engine::{Matched, Redirect};
use apexssl_server::stats;
use common::{DAY_MS, TestApp};
use serde_json::json;
use uuid::Uuid;

#[tokio::test]
async fn counters_survive_a_graceful_restart_and_read_per_day() {
    let app = TestApp::start().await;
    let domain = app.add_domain("example.com").await;
    let reply = app
        .api(
            "POST",
            &format!("/api/v1/domains/{domain}/rules"),
            Some(json!({ "kind": "exact", "source": "/old", "target": "https://t.example/new" })),
        )
        .await;
    let rule = reply.json()["id"].as_str().unwrap().to_owned();

    for path in ["/old", "/old/", "/", "/missing", "/missing?x=1"] {
        assert_eq!(
            app.redirect("GET", "example.com", path)
                .await
                .unwrap()
                .status,
            301
        );
    }
    app.clock.advance(DAY_MS);
    app.redirect("GET", "www.example.com", "/gone")
        .await
        .unwrap();
    // Well within one flush interval: only the shutdown flush writes these.
    let app = app.restart().await;

    let stats = app
        .api(
            "GET",
            &format!("/api/v1/domains/{domain}/stats?from=2026-11-28&to=2026-11-30"),
            None,
        )
        .await;
    assert_eq!(stats.status, 200, "{}", stats.text());
    let day = |day: &str, rule_hits: u64, default_hits: u64, unmatched_hits: u64| json!({ "day": day, "rule_hits": rule_hits, "default_hits": default_hits, "unmatched_hits": unmatched_hits });
    assert_eq!(
        stats.json(),
        json!({ "from": "2026-11-28", "to": "2026-11-30", "days": [
            day("2026-11-28", 0, 0, 0),
            day("2026-11-29", 2, 3, 2),
            day("2026-11-30", 0, 1, 1),
        ] })
    );

    // Left out, the range is the last 30 days up to today.
    let rule_stats = app
        .api(
            "GET",
            &format!("/api/v1/domains/{domain}/rules/{rule}/stats"),
            None,
        )
        .await
        .json();
    assert_eq!(
        (rule_stats["from"].as_str(), rule_stats["to"].as_str()),
        (Some("2026-11-01"), Some("2026-11-30"))
    );
    let days = rule_stats["days"].as_array().unwrap();
    assert_eq!(days.len(), 30);
    assert_eq!(days[28], json!({ "day": "2026-11-29", "hits": 2 }));
    assert_eq!(days[29], json!({ "day": "2026-11-30", "hits": 0 }));

    let unmatched = app
        .api(
            "GET",
            &format!("/api/v1/domains/{domain}/unmatched?limit=1"),
            None,
        )
        .await
        .json();
    assert_eq!(
        unmatched["items"],
        json!([{ "path": "/missing", "hits": 2, "last_day": "2026-11-29" }])
    );
    let cursor = unmatched["next_cursor"].as_str().unwrap();
    let next = app
        .api(
            "GET",
            &format!("/api/v1/domains/{domain}/unmatched?limit=1&cursor={cursor}"),
            None,
        )
        .await
        .json();
    assert_eq!(
        next,
        json!({ "items": [{ "path": "/gone", "hits": 1, "last_day": "2026-11-30" }], "next_cursor": null })
    );

    let other = app.add_domain("other.example").await;
    let foreign = app
        .api(
            "GET",
            &format!("/api/v1/domains/{other}/rules/{rule}/stats"),
            None,
        )
        .await;
    assert_eq!(foreign.status, 404);
    for query in [
        "from=2026-11-30&to=2026-11-29",
        "from=2025-01-01",
        "to=yesterday",
    ] {
        let bad = app
            .api(
                "GET",
                &format!("/api/v1/domains/{domain}/stats?{query}"),
                None,
            )
            .await;
        assert_eq!(bad.status, 400, "{query}");
    }
    app.stop().await;
}

fn unmatched(domain_id: Uuid, path: &str) -> Redirect<'_> {
    Redirect {
        status: 301,
        location: "https://target.example/".into(),
        domain_id,
        matched: Matched::Default,
        normalized_path: Cow::Borrowed(path),
    }
}

#[tokio::test]
async fn unmatched_paths_stop_at_a_thousand_per_domain_and_day() {
    let app = TestApp::start().await;
    let domain = app.add_domain("example.com").await;
    let (hits, db, now) = (&app.state.hits, &app.state.db, app.clock.now());

    // Two flushes, so the cap holds both in memory and against stored rows.
    for i in 0..600 {
        hits.record(now, &unmatched(domain, &format!("/a/{i}")));
    }
    hits.flush(db).await.unwrap();
    for i in 0..600 {
        hits.record(now, &unmatched(domain, &format!("/b/{i}")));
    }
    hits.record(now, &unmatched(domain, "/a/0"));
    hits.record(
        now,
        &unmatched(domain, &format!("/{}", "x".repeat(stats::MAX_PATH_BYTES))),
    );
    hits.flush(db).await.unwrap();

    let (paths, total): (i64, i64) = sqlx::query_as(
        "SELECT count(*), (SELECT unmatched_hits FROM domain_hits WHERE domain_id = ?1)
         FROM unmatched_paths WHERE domain_id = ?1",
    )
    .bind(domain)
    .fetch_one(db)
    .await
    .unwrap();
    assert_eq!((paths, total), (1000, 1202));
    let first: i64 = sqlx::query_scalar("SELECT hits FROM unmatched_paths WHERE path = '/a/0'")
        .fetch_one(db)
        .await
        .unwrap();
    assert_eq!(first, 2, "a stored path still counts past the cap");

    // The next day starts a new list.
    hits.record(now + DAY_MS, &unmatched(domain, "/next"));
    hits.flush(db).await.unwrap();
    let next: i64 = sqlx::query_scalar("SELECT count(*) FROM unmatched_paths WHERE path = '/next'")
        .fetch_one(db)
        .await
        .unwrap();
    assert_eq!(next, 1);
    app.stop().await;
}

#[tokio::test]
async fn pruning_drops_days_older_than_thirteen_months() {
    let app = TestApp::start().await;
    let domain = app.add_domain("example.com").await;
    let db = &app.state.db;
    let today = stats::day_of(app.clock.now());
    let first_kept = stats::retention_start(today);
    // More old rows than one batch deletes, and one kept row per table.
    sqlx::query(
        "WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 2499)
         INSERT INTO unmatched_paths (domain_id, day, path, hits)
         SELECT ?1, ?2 - 1 - i % 5, '/p/' || i, 1 FROM n",
    )
    .bind(domain)
    .bind(first_kept)
    .execute(db)
    .await
    .unwrap();
    for day in [first_kept - 1, first_kept] {
        sqlx::query(
            "INSERT INTO unmatched_paths (domain_id, day, path, hits) VALUES (?, ?, '/kept', 1)",
        )
        .bind(domain)
        .bind(day + 1)
        .execute(db)
        .await
        .unwrap();
        sqlx::query("INSERT INTO domain_hits (domain_id, day, default_hits) VALUES (?, ?, 1)")
            .bind(domain)
            .bind(day)
            .execute(db)
            .await
            .unwrap();
    }

    assert_eq!(stats::prune(db, today).await.unwrap(), 2501);
    let left: Vec<(String, i64)> = sqlx::query_as(
        "SELECT 'path', day FROM unmatched_paths UNION ALL SELECT 'domain', day FROM domain_hits",
    )
    .fetch_all(db)
    .await
    .unwrap();
    assert_eq!(
        left,
        [
            ("path".to_owned(), first_kept),
            ("path".to_owned(), first_kept + 1),
            ("domain".to_owned(), first_kept),
        ]
    );
    app.stop().await;
}

/// Ids a `SELECT id` leaves, to compare with the ones a test kept.
async fn ids(db: &sqlx::SqlitePool, sql: &'static str) -> Vec<Uuid> {
    sqlx::query_scalar(sql).fetch_all(db).await.unwrap()
}

#[tokio::test]
async fn prune_expired_deletes_expired_sessions() {
    let app = TestApp::start().await;
    let db = &app.state.db;
    let now = app.clock.now() + DAY_MS; // ahead of the clock, so the startup job leaves these rows
    let live = ids(db, "SELECT id FROM sessions ORDER BY id").await;
    let (user, passkey): (Uuid, Uuid) = sqlx::query_as("SELECT user_id, passkey_id FROM sessions")
        .fetch_one(db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO sessions (id, token_hash, user_id, passkey_id, created_at, last_seen_at, expires_at)
         VALUES (?, randomblob(32), ?, ?, 0, 0, ?)",
    )
    .bind(Uuid::now_v7())
    .bind(user)
    .bind(passkey)
    .bind(now)
    .execute(db)
    .await
    .unwrap();

    assert_eq!(stats::prune_expired(db, now).await.unwrap(), 1);
    assert_eq!(ids(db, "SELECT id FROM sessions ORDER BY id").await, live);
    app.stop().await;
}

#[tokio::test]
async fn prune_expired_deletes_expired_challenges() {
    let app = TestApp::start().await;
    let db = &app.state.db;
    let now = app.clock.now() + DAY_MS; // ahead of the clock, so the startup job leaves these rows
    for expires_at in [now - 1, now + 1] {
        sqlx::query(
            "INSERT INTO webauthn_challenges (id, purpose, state, created_at, expires_at)
             VALUES (?, 'sign_in', '{}', 0, ?)",
        )
        .bind(Uuid::now_v7())
        .bind(expires_at)
        .execute(db)
        .await
        .unwrap();
    }

    assert_eq!(stats::prune_expired(db, now).await.unwrap(), 1);
    let left: Vec<i64> = sqlx::query_scalar("SELECT expires_at FROM webauthn_challenges")
        .fetch_all(db)
        .await
        .unwrap();
    assert_eq!(left, [now + 1]);
    app.stop().await;
}

#[tokio::test]
async fn prune_expired_keeps_used_invites_until_they_expire() {
    let app = TestApp::start().await;
    let db = &app.state.db;
    let now = app.clock.now() + DAY_MS; // ahead of the clock, so the startup job leaves these rows
    let mut kept = Vec::new();
    // (expires_at, used_at, revoked_at): the first two are past their expiry.
    for (expires_at, used_at, revoked_at) in [
        (now, None, None),
        (now - 1, Some(1), None),
        (now + 1, Some(1), None),
        (now + 1, None, Some(1)),
    ] {
        let id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO invites (id, token_hash, role, created_at, expires_at, used_at, revoked_at)
             VALUES (?, randomblob(32), 'admin', 0, ?, ?, ?)",
        )
        .bind(id)
        .bind(expires_at)
        .bind(used_at)
        .bind(revoked_at)
        .execute(db)
        .await
        .unwrap();
        if expires_at > now {
            kept.push(id);
        }
    }

    assert_eq!(stats::prune_expired(db, now).await.unwrap(), 2);
    kept.sort();
    assert_eq!(ids(db, "SELECT id FROM invites ORDER BY id").await, kept);
    app.stop().await;
}

#[tokio::test]
async fn prune_expired_deletes_expired_recovery_links() {
    let app = TestApp::start().await;
    let db = &app.state.db;
    let now = app.clock.now() + DAY_MS; // ahead of the clock, so the startup job leaves these rows
    let user: Uuid = sqlx::query_scalar("SELECT id FROM users")
        .fetch_one(db)
        .await
        .unwrap();
    let mut kept = None;
    for (expires_at, used_at) in [(now - 1, None), (now - 1, Some(1)), (now + 1, None)] {
        let id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO recovery_links (id, token_hash, user_id, created_at, expires_at, used_at)
             VALUES (?, randomblob(32), ?, 0, ?, ?)",
        )
        .bind(id)
        .bind(user)
        .bind(expires_at)
        .bind(used_at)
        .execute(db)
        .await
        .unwrap();
        if expires_at > now {
            kept = Some(id);
        }
    }

    assert_eq!(stats::prune_expired(db, now).await.unwrap(), 2);
    assert_eq!(
        ids(db, "SELECT id FROM recovery_links ORDER BY id").await,
        [kept.unwrap()]
    );
    app.stop().await;
}
