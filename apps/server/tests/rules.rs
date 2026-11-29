mod common;

use std::collections::HashMap;

use apexssl_server::stats;
use common::TestApp;
use serde_json::{Value, json};
use uuid::Uuid;

async fn create(app: &TestApp, domain: Uuid, rule: Value) -> common::Reply {
    app.api(
        "POST",
        &format!("/api/v1/domains/{domain}/rules"),
        Some(rule),
    )
    .await
}

fn error(reply: &common::Reply) -> (u16, Value, Value) {
    let body = reply.json();
    (
        reply.status,
        body["error"]["code"].clone(),
        body["error"]["field"].clone(),
    )
}

#[tokio::test]
async fn refuses_rules_the_engine_refuses() {
    let app = TestApp::start().await;
    let domain = app.add_domain("example.com").await;
    let reply = create(
        &app,
        domain,
        json!({ "kind": "exact", "source": "/A/", "target": "https://t.example/" }),
    )
    .await;
    assert_eq!(reply.status, 201, "{}", reply.text());
    let rule = reply.json();
    assert_eq!(
        (
            rule["status"].clone(),
            rule["enabled"].clone(),
            rule["hits"].clone()
        ),
        (json!(301), json!(true), json!(0))
    );

    let cases = [
        (
            json!({ "kind": "exact", "source": "/a", "target": "https://t.example/x" }),
            (409, "rule_exists", "source"),
        ),
        (
            json!({ "kind": "prefix", "source": "/b", "target": "https://t.example/" }),
            (422, "validation", "source"),
        ),
        (
            json!({ "kind": "exact", "source": "/c", "target": "ftp://t.example/" }),
            (422, "validation", "target"),
        ),
        (
            json!({ "kind": "exact", "source": "/d", "target": "https://www.example.com/d/" }),
            (422, "validation", "target"),
        ),
        (
            json!({ "kind": "regex", "source": "(", "target": "https://t.example/" }),
            (422, "validation", "source"),
        ),
        (
            json!({ "kind": "exact", "source": "/e", "target": "https://t.example/", "status": 303 }),
            (422, "validation", "status"),
        ),
    ];
    for (body, (status, code, field)) in cases {
        let reply = create(&app, domain, body.clone()).await;
        assert_eq!(error(&reply), (status, json!(code), json!(field)), "{body}");
    }
    let missing = Uuid::now_v7();
    let reply = app
        .api(
            "PATCH",
            &format!("/api/v1/domains/{domain}/rules/{missing}"),
            Some(json!({ "enabled": false })),
        )
        .await;
    assert_eq!(reply.status, 404);
    let reply = app
        .call(
            "POST",
            &format!("/api/v1/domains/{domain}/rules"),
            Some(("text/plain", b"{}".to_vec())),
        )
        .await;
    assert_eq!(error(&reply).1, "bad_request");
    app.stop().await;
}

#[tokio::test]
async fn regex_rules_answer_in_their_order() {
    let app = TestApp::start().await;
    let domain = app.add_domain("example.com").await;
    let mut ids = Vec::new();
    for (source, target) in [
        ("/x/.*", "https://t.example/first"),
        ("/x/y", "https://t.example/second"),
        ("/z", "https://t.example/third"),
    ] {
        let reply = create(
            &app,
            domain,
            json!({ "kind": "regex", "source": source, "target": target }),
        )
        .await;
        let rule = reply.json();
        ids.push(rule["id"].as_str().unwrap().to_owned());
        assert_eq!(rule["position"], ids.len());
    }
    let location = async |path| {
        app.redirect("GET", "example.com", path)
            .await
            .unwrap()
            .header("location")
            .map(str::to_owned)
    };
    assert_eq!(
        location("/x/y").await.as_deref(),
        Some("https://t.example/first")
    );

    let order = format!("/api/v1/domains/{domain}/rules/order");
    let reply = app
        .api("PUT", &order, Some(json!({ "rule_ids": [ids[1], ids[0]] })))
        .await;
    assert_eq!(error(&reply), (422, json!("validation"), json!("rule_ids")));
    let reply = app
        .api(
            "PUT",
            &order,
            Some(json!({ "rule_ids": [ids[1], ids[2], ids[0]] })),
        )
        .await;
    assert_eq!(reply.status, 204);
    assert_eq!(
        location("/x/y").await.as_deref(),
        Some("https://t.example/second")
    );

    let reply = app
        .api(
            "DELETE",
            &format!("/api/v1/domains/{domain}/rules/{}", ids[2]),
            None,
        )
        .await;
    assert_eq!(reply.status, 204);
    let list = app
        .api(
            "GET",
            &format!("/api/v1/domains/{domain}/rules?kind=regex"),
            None,
        )
        .await
        .json();
    let order: Vec<_> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["id"].clone(), r["position"].clone()))
        .collect();
    assert_eq!(
        order,
        [(json!(ids[1]), json!(1)), (json!(ids[0]), json!(2))]
    );
    app.stop().await;
}

#[tokio::test]
async fn lists_rules_by_kind_then_source_with_filters_and_pages() {
    let app = TestApp::start().await;
    let domain = app.add_domain("example.com").await;
    for (kind, source) in [
        ("regex", "/r"),
        ("prefix", "/p/*"),
        ("exact", "/b"),
        ("exact", "/a"),
    ] {
        create(&app, domain, json!({ "kind": kind, "source": source, "target": "https://t.example/", "enabled": source != "/b" })).await;
    }
    let list = |query: &str| {
        let app = &app;
        let path = format!("/api/v1/domains/{domain}/rules?{query}");
        async move {
            let page = app.api("GET", &path, None).await.json();
            let sources: Vec<String> = page["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| r["source"].as_str().unwrap().to_owned())
                .collect();
            (sources, page["next_cursor"].clone())
        }
    };
    assert_eq!(list("").await.0, ["/a", "/b", "/p/*", "/r"]);
    let (first, cursor) = list("limit=3").await;
    assert_eq!(first, ["/a", "/b", "/p/*"]);
    let cursor = cursor.as_str().unwrap().to_owned();
    assert_eq!(
        list(&format!("limit=3&cursor={cursor}")).await,
        (vec!["/r".into()], Value::Null)
    );
    assert_eq!(list("enabled=false").await.0, ["/b"]);
    assert_eq!(list("kind=prefix").await.0, ["/p/*"]);
    assert_eq!(list("q=/a").await.0, ["/a"]);
    let reply = app
        .api(
            "GET",
            &format!("/api/v1/domains/{domain}/rules?sort=size"),
            None,
        )
        .await;
    assert_eq!(reply.status, 400);
    app.stop().await;
}

#[tokio::test]
async fn pages_by_hits_hold_their_boundary_while_hits_change() {
    let app = TestApp::start().await;
    let domain = app.add_domain("example.com").await;
    let today = stats::day_of(app.clock.now());
    let mut ids = HashMap::new();
    for (source, hits) in [("/a", 50), ("/b", 40), ("/c", 30), ("/d", 20), ("/e", 10)] {
        let rule = create(
            &app,
            domain,
            json!({ "kind": "exact", "source": source, "target": "https://t.example/" }),
        )
        .await
        .json();
        let id = Uuid::parse_str(rule["id"].as_str().unwrap()).unwrap();
        set_hits(&app, id, today, hits).await;
        ids.insert(source, id);
    }
    let page = |cursor: Option<&str>| {
        let app = &app;
        let path = match cursor {
            None => format!("/api/v1/domains/{domain}/rules?sort=hits&limit=2"),
            Some(cursor) => {
                format!("/api/v1/domains/{domain}/rules?sort=hits&limit=2&cursor={cursor}")
            }
        };
        async move {
            let reply = app.api("GET", &path, None).await;
            assert_eq!(reply.status, 200, "{}", reply.text());
            let page = reply.json();
            let sources: Vec<String> = page["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| r["source"].as_str().unwrap().to_owned())
                .collect();
            (sources, page["next_cursor"].as_str().map(str::to_owned))
        }
    };

    let (first, cursor) = page(None).await;
    assert_eq!(first, ["/a", "/b"]);
    // Between pages a read rule gains hits and an unread one jumps ahead of the boundary. With an
    // offset the next page would start one row early and show /b again.
    set_hits(&app, ids["/a"], today, 100).await;
    set_hits(&app, ids["/e"], today, 45).await;
    let (second, cursor) = page(cursor.as_deref()).await;
    assert_eq!(second, ["/c", "/d"]);
    assert_eq!(cursor, None);
    app.stop().await;
}

#[tokio::test]
async fn a_bad_cursor_or_one_of_another_sort_is_a_bad_request() {
    let app = TestApp::start().await;
    let domain = app.add_domain("example.com").await;
    for source in ["/a", "/b"] {
        create(
            &app,
            domain,
            json!({ "kind": "exact", "source": source, "target": "https://t.example/" }),
        )
        .await;
    }
    let path = format!("/api/v1/domains/{domain}/rules?limit=1");
    let first = app.api("GET", &path, None).await.json();
    let cursor = first["next_cursor"].as_str().unwrap();
    for query in [
        "&cursor=nope".to_owned(),
        "&cursor=WyJydWxlcy5vcmRlciIsMV0".to_owned(),
        format!("&sort=hits&cursor={cursor}"),
    ] {
        let reply = app.api("GET", &format!("{path}{query}"), None).await;
        assert_eq!(
            (reply.status, reply.json()["error"]["code"].clone()),
            (400, json!("bad_request")),
            "{query}"
        );
    }
    app.stop().await;
}

async fn set_hits(app: &TestApp, rule: Uuid, day: i64, hits: i64) {
    sqlx::query(
        "INSERT INTO rule_hits (rule_id, day, hits) VALUES (?1, ?2, ?3)
         ON CONFLICT (rule_id, day) DO UPDATE SET hits = ?3",
    )
    .bind(rule)
    .bind(day)
    .bind(hits)
    .execute(&app.state.db)
    .await
    .unwrap();
}

#[tokio::test]
async fn a_replace_that_changes_nothing_writes_no_audit_entry() {
    let app = TestApp::start().await;
    let domain = app.add_domain("example.com").await;
    let path = format!("/api/v1/domains/{domain}/rules");
    let set = json!({ "rules": [{ "kind": "regex", "source": "/p/(\\d+)", "target": "https://t.example/$1" }] });
    let replaces = async || -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM audit_log WHERE action = 'rule.replace'")
            .fetch_one(&app.state.db)
            .await
            .unwrap()
    };

    let first = app.api("PUT", &path, Some(set.clone())).await.json();
    assert_eq!(first["added"], 1);
    let again = app.api("PUT", &path, Some(set)).await.json();
    assert_eq!(
        (again["unchanged"].clone(), again["added"].clone()),
        (json!(1), json!(0))
    );
    assert_eq!(replaces().await, 1);
    app.stop().await;
}

const CSV: &str = "type,source,target,status,keep_path,keep_query,enabled
default,,https://t.example/home,302,false,true,
exact,/old,https://t.example/new,,,,
prefix,/blog/*,https://t.example/news,301,true,false,true
regex,^/p/(\\d+)$,https://t.example/item/$1,308,false,false,false
";

#[tokio::test]
async fn replaces_the_rule_set_from_csv_with_a_dry_run_first() {
    let app = TestApp::start().await;
    let domain = app.add_domain("example.com").await;
    let old = create(
        &app,
        domain,
        json!({ "kind": "exact", "source": "/old", "target": "https://t.example/was" }),
    )
    .await
    .json();
    create(
        &app,
        domain,
        json!({ "kind": "exact", "source": "/gone", "target": "https://t.example/" }),
    )
    .await;
    let path = format!("/api/v1/domains/{domain}/rules");
    let put = |query: &'static str, body: &str| {
        let (app, path) = (&app, &path);
        let body = body.as_bytes().to_vec();
        async move {
            app.call("PUT", &format!("{path}{query}"), Some(("text/csv", body)))
                .await
        }
    };

    let invalid = "type,source,target,status,keep_path,keep_query\nexact,/a,https://t.example/,301,true,false\nnope,/b,https://t.example/,,,\nexact,/c,https://www.example.com/c,,,\n";
    let preview = put("?dry_run=true", invalid).await.json();
    let fields: Vec<_> = preview["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["field"].clone())
        .collect();
    assert_eq!(
        fields,
        [
            json!("rules[0].keep_path"),
            json!("rules[1].type"),
            json!("rules[2].target")
        ]
    );
    let reply = put("", invalid).await;
    assert_eq!(
        error(&reply),
        (422, json!("validation"), json!("rules[0].keep_path"))
    );

    let preview = put("?dry_run=true", CSV).await.json();
    assert_eq!(
        (
            preview["added"].clone(),
            preview["changed"].clone(),
            preview["removed"].clone(),
            preview["unchanged"].clone(),
            preview["default_changed"].clone()
        ),
        (json!(2), json!(1), json!(1), json!(0), json!(true))
    );
    assert!(preview["errors"].as_array().unwrap().is_empty());
    assert_eq!(
        app.redirect("GET", "example.com", "/old")
            .await
            .unwrap()
            .header("location"),
        Some("https://t.example/was")
    );

    let result = put("", CSV).await.json();
    assert_eq!(result["dry_run"], false);
    assert_eq!(result["added"], 2);
    let reply = app
        .redirect("GET", "example.com", "/old?q=1")
        .await
        .unwrap();
    assert_eq!(reply.header("location"), Some("https://t.example/new"));
    let reply = app.redirect("GET", "example.com", "/blog/a").await.unwrap();
    assert_eq!(reply.header("location"), Some("https://t.example/news/a"));
    let reply = app
        .redirect("GET", "example.com", "/p/1?a=b")
        .await
        .unwrap();
    assert_eq!(
        (reply.status, reply.header("location")),
        (302, Some("https://t.example/home?a=b"))
    );
    let rules = app.api("GET", &path, None).await.json();
    assert_eq!(
        rules["items"][0]["id"], old["id"],
        "a matched rule keeps its id"
    );

    let export = app.api("GET", &format!("{path}.csv"), None).await;
    assert_eq!(
        export.header("content-type"),
        Some("text/csv; charset=utf-8")
    );
    let exported = export.text();
    assert_eq!(
        exported.replace("/news/*", "/news"),
        CSV.replace(",,,,\n", ",301,false,false,true\n")
    );
    let again = put("", &exported).await.json();
    assert_eq!(
        (
            again["unchanged"].clone(),
            again["added"].clone(),
            again["changed"].clone(),
            again["removed"].clone()
        ),
        (json!(3), json!(0), json!(0), json!(0))
    );

    let json_set = json!({ "rules": [{ "kind": "exact", "source": "/old", "target": "https://t.example/new" }] });
    let result = app.api("PUT", &path, Some(json_set)).await.json();
    assert_eq!(
        (
            result["removed"].clone(),
            result["unchanged"].clone(),
            result["default_changed"].clone()
        ),
        (json!(2), json!(1), json!(false))
    );
    app.stop().await;
}
