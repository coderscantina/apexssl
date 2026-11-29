mod common;

use std::time::{Duration, Instant};

use apexssl_protocol::{CertError, DnsRecordType};
use apexssl_server::domains::cert::Probe;
use common::{App, Auth, IPV4, TestApp, in_state};
use serde_json::json;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

const VALID: i64 = 1_800_000_000_000;

fn valid() -> Probe {
    Probe::Valid {
        not_after: VALID,
        issuer: "CN=Test CA".into(),
    }
}

#[tokio::test]
async fn a_domain_goes_from_pending_dns_to_active_and_the_ask_endpoint_follows() {
    let app = TestApp::start().await;
    let id = app.add_domain("example.com").await;
    assert_eq!(app.ask("unknown.example").await, 404);

    let domain = app
        .wait_for(id, |d| !d["dns"]["checked_at"].is_null())
        .await;
    assert_eq!(domain["state"], "pending_dns");
    let checked = domain["dns"]["checked_at"].as_i64().unwrap();
    assert_eq!(
        domain["dns"]["next_check_at"].as_i64(),
        Some(checked + 30_000)
    );
    assert_eq!(domain["dns"]["records"][0]["status"], "missing");
    assert_eq!(app.ask("example.com").await, 404);

    app.dns.point_here("example.com");
    app.certs.set("example.com", valid());
    app.certs.set("www.example.com", valid());
    app.clock.advance(30_000);
    let domain = app.wait_for(id, in_state("active")).await;
    assert_eq!(domain["dns_ok"], true);
    assert_eq!(domain["certificate"]["not_after"], VALID);
    assert_eq!(domain["certificate"]["issuer"], "CN=Test CA");
    assert_eq!(app.ask("example.com").await, 200);
    assert_eq!(app.ask("WWW.example.com").await, 200);
    assert_eq!(app.ask("other.example.com").await, 404);
    app.stop().await;
}

#[tokio::test]
async fn wrong_records_misconfigure_and_disagreeing_resolvers_change_nothing() {
    let app = TestApp::start().await;
    let id = app.add_domain("example.com").await;
    app.dns
        .set("example.com", DnsRecordType::A, &["198.51.100.1"]);
    app.clock.advance(30_000);
    let domain = app.wait_for(id, in_state("misconfigured")).await;
    assert_eq!(
        domain["dns"]["records"][0]["found"],
        json!(["198.51.100.1"])
    );
    assert_eq!(domain["dns"]["records"][0]["expected"], json!([IPV4]));

    app.dns.set_each(
        "example.com",
        DnsRecordType::A,
        vec![Some(vec![IPV4.into()]), None],
    );
    app.dns
        .set("www.example.com", DnsRecordType::Cname, &["example.com"]);
    app.clock.advance(30_000);
    let domain = app
        .wait_for(id, |d| d["dns"]["records"][0]["resolvers_agree"] == false)
        .await;
    assert_eq!(domain["state"], "misconfigured");
    assert_eq!(domain["dns_ok"], false);
    app.stop().await;
}

#[tokio::test]
async fn a_failed_handshake_turns_the_domain_cert_failed_and_a_stopped_caddy_changes_nothing() {
    let app = TestApp::start().await;
    let reply = app
        .api(
            "POST",
            &format!("/api/v1/projects/{}/domains", app.projects[0]),
            Some(json!({ "name": "example.com", "default_target": "https://t.example/", "include_www": false })),
        )
        .await;
    let id: uuid::Uuid = reply.json()["domain"]["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    app.dns.set("example.com", DnsRecordType::A, &[IPV4]);
    app.certs.set("example.com", Probe::Unreachable);
    app.clock.advance(30_000);
    app.wait_for(id, in_state("issuing")).await;
    assert_eq!(app.ask("www.example.com").await, 404);
    // Caddy is not running: the state stays and the check runs again in 30 s.
    let checks = || async {
        let row: (Option<i64>, Option<i64>) = sqlx::query_as(
            "SELECT cert_checked_at, cert_next_check_at FROM domain_checks WHERE domain_id = ?",
        )
        .bind(id)
        .fetch_one(&app.state.db)
        .await
        .unwrap();
        row
    };
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while checks().await.1 != Some(app.clock.now() + 30_000) {
        assert!(std::time::Instant::now() < deadline, "{:?}", checks().await);
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert_eq!(checks().await.0, None);
    assert_eq!(app.domain(id).await["state"], "issuing");

    app.certs
        .set("example.com", Probe::Failed(CertError::NameMismatch));
    app.clock.advance(30_000);
    let domain = app.wait_for(id, in_state("cert_failed")).await;
    assert_eq!(domain["certificate"]["error"], "name_mismatch");
    assert_eq!(app.ask("example.com").await, 200);

    let reply = app
        .api("POST", &format!("/api/v1/domains/{id}/check"), None)
        .await;
    assert_eq!(reply.status, 200, "{}", reply.text());
    let reply = app
        .api("POST", &format!("/api/v1/domains/{id}/check"), None)
        .await;
    assert_eq!(reply.status, 429);
    app.stop().await;
}

#[tokio::test]
async fn claiming_a_held_domain_starts_a_transfer_that_the_txt_record_finishes() {
    let app = TestApp::start().await;
    let id = app.add_domain("example.com").await;
    let [holder, claimant] = app.projects;

    let reply = app
        .api(
            "POST",
            &format!("/api/v1/projects/{claimant}/domains"),
            Some(json!({ "name": "Example.com", "default_target": "https://ignored.example/" })),
        )
        .await;
    assert_eq!(reply.status, 201, "{}", reply.text());
    let body = reply.json();
    assert!(body["domain"].is_null());
    let transfer = &body["transfer"];
    let transfer_id = transfer["id"].as_str().unwrap().to_owned();
    assert_eq!(transfer["direction"], "incoming");
    assert_eq!(transfer["record"]["name"], "_apexssl.example.com");
    let value = transfer["record"]["expected"][0]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(value.starts_with("apexssl-verify="));

    let again = app
        .api(
            "POST",
            &format!("/api/v1/projects/{claimant}/domains"),
            Some(json!({ "name": "example.com", "default_target": "https://ignored.example/" })),
        )
        .await;
    assert_eq!(again.json()["error"]["code"], "domain_exists");
    let outgoing = app
        .api("GET", &format!("/api/v1/projects/{holder}/transfers"), None)
        .await
        .json();
    assert_eq!(outgoing["items"][0]["direction"], "outgoing");
    assert!(outgoing["items"][0]["record"].is_null());
    assert_eq!(app.domain(id).await["transfer_pending"], true);

    app.dns.set(
        "_apexssl.example.com",
        DnsRecordType::Txt,
        &["v=spf1 -all", &value],
    );
    let reply = app
        .api(
            "POST",
            &format!("/api/v1/projects/{claimant}/transfers/{transfer_id}/check"),
            None,
        )
        .await;
    assert_eq!(reply.status, 200, "{}", reply.text());
    let body = reply.json();
    assert!(body["transfer"].is_null());
    assert_eq!(body["domain"]["project_id"], claimant.to_string());
    assert_eq!(body["domain"]["transfer_pending"], false);
    let reply = app
        .api(
            "GET",
            &format!("/api/v1/projects/{claimant}/transfers"),
            None,
        )
        .await;
    assert_eq!(reply.json()["items"], json!([]));
    app.stop().await;
}

#[tokio::test]
async fn refuses_names_that_overlap_or_are_no_redirect_domains() {
    let app = TestApp::start().await;
    app.add_domain("example.com").await;
    let project = app.projects[0];
    let add = |name: &'static str| {
        let app = &app;
        async move {
            app.api(
                "POST",
                &format!("/api/v1/projects/{project}/domains"),
                Some(json!({ "name": name, "default_target": "https://t.example/" })),
            )
            .await
        }
    };
    let reply = add("example.com").await;
    assert_eq!(
        (reply.status, reply.json()["error"]["code"].clone()),
        (409, json!("domain_exists"))
    );
    let reply = add("www.example.com").await;
    assert_eq!(
        (reply.status, reply.json()["error"]["code"].clone()),
        (409, json!("domain_conflict"))
    );
    for name in ["admin.apexssl.test", "not a host", "10.0.0.1"] {
        let reply = add(name).await;
        assert_eq!(reply.status, 422, "{name}");
        assert_eq!(reply.json()["error"]["field"], "name");
    }
    let reply = app
        .api(
            "POST",
            &format!("/api/v1/projects/{project}/domains"),
            Some(json!({ "name": "loop.example", "default_target": "https://www.loop.example/" })),
        )
        .await;
    assert_eq!(reply.status, 422);
    assert_eq!(reply.json()["error"]["field"], "default_target");
    let reply = app
        .api(
            "POST",
            &format!("/api/v1/projects/{project}/domains"),
            Some(json!({ "name": "other.example", "default_target": "https://t.example/", "extra": 1 })),
        )
        .await;
    assert_eq!(reply.status, 422);
    app.stop().await;
}

#[tokio::test]
async fn lists_domains_that_need_attention_first() {
    let app = TestApp::start().await;
    let quiet = app.add_domain("a-quiet.example").await;
    app.add_domain("b-waiting.example").await;
    app.add_domain("c-waiting.example").await;
    app.dns.point_here("a-quiet.example");
    app.certs.set("a-quiet.example", valid());
    app.certs.set("www.a-quiet.example", valid());
    app.clock.advance(30_000);
    app.wait_for(quiet, in_state("active")).await;

    let page = app.api("GET", "/api/v1/domains?limit=2", None).await.json();
    let names: Vec<_> = page["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["name"].clone())
        .collect();
    assert_eq!(
        names,
        [json!("b-waiting.example"), json!("c-waiting.example")]
    );
    assert_eq!(page["items"][0]["hits_30d"].as_array().unwrap().len(), 30);
    let cursor = page["next_cursor"].as_str().unwrap();
    let rest = app
        .api(
            "GET",
            &format!("/api/v1/domains?limit=2&cursor={cursor}"),
            None,
        )
        .await
        .json();
    assert_eq!(rest["items"][0]["name"], "a-quiet.example");
    assert!(rest["next_cursor"].is_null());

    let project = app.projects[0];
    let found = app
        .api(
            "GET",
            &format!("/api/v1/projects/{project}/domains?q=quiet&state=active"),
            None,
        )
        .await
        .json();
    assert_eq!(found["items"].as_array().unwrap().len(), 1);
    app.stop().await;
}

#[tokio::test]
async fn the_tester_answers_from_the_live_snapshot() {
    let app = TestApp::start().await;
    let id = app.add_domain("example.com").await;
    let reply = app
        .api(
            "POST",
            &format!("/api/v1/domains/{id}/rules"),
            Some(json!({ "kind": "regex", "source": "/p/(\\d+)", "target": "https://t.example/item/$1" })),
        )
        .await;
    let rule = reply.json()["id"].clone();
    let test = |url: &'static str| {
        let app = &app;
        async move {
            app.api(
                "POST",
                &format!("/api/v1/domains/{id}/test"),
                Some(json!({ "url": url })),
            )
            .await
        }
    };
    let result = test("https://www.example.com/p/42/?x").await.json();
    assert_eq!(
        result,
        json!({
            "normalized_path": "/p/42",
            "matched": "regex",
            "rule_id": rule,
            "status": 301,
            "location": "https://t.example/item/42",
        })
    );
    assert_eq!(test("/nothing").await.json()["matched"], "default");
    let reply = test("https://elsewhere.example/").await;
    assert_eq!(reply.status, 422);
    assert_eq!(reply.json()["error"]["field"], "url");
    app.stop().await;
}

#[tokio::test]
async fn changing_the_public_address_rechecks_every_domain() {
    let app = TestApp::start().await;
    let id = app.add_domain("example.com").await;
    app.dns
        .set("example.com", DnsRecordType::A, &["198.51.100.1"]);
    app.dns
        .set("www.example.com", DnsRecordType::Cname, &["example.com"]);
    app.clock.advance(30_000);
    app.wait_for(id, in_state("misconfigured")).await;

    let reply = app
        .api(
            "PATCH",
            "/api/v1/admin/settings",
            Some(json!({ "public_ipv4": "2001:db8::1" })),
        )
        .await;
    assert_eq!(reply.status, 422);
    assert_eq!(reply.json()["error"]["field"], "public_ipv4");

    let reply = app
        .api(
            "PATCH",
            "/api/v1/admin/settings",
            Some(json!({ "public_ipv4": "198.51.100.1" })),
        )
        .await;
    assert_eq!(reply.status, 200, "{}", reply.text());
    let settings = reply.json();
    assert_eq!(settings["public_ipv4"], "198.51.100.1");
    assert!(settings["public_ipv6"].is_null());
    assert_eq!(settings["dns_resolvers"], json!(["1.1.1.1", "8.8.8.8"]));
    // Without moving the clock: the change made the check due now.
    let domain = app.wait_for(id, |d| d["dns_ok"] == true).await;
    assert_ne!(domain["state"], "misconfigured");
    app.stop().await;
}

#[tokio::test]
async fn rechecks_run_side_by_side() {
    const DOMAINS: usize = 40;
    const DELAY: Duration = Duration::from_millis(250);
    let app = TestApp::start().await;
    let mut ids = Vec::new();
    for n in 0..DOMAINS {
        let name = format!("site{n}.example.com");
        ids.push(app.add_domain(&name).await);
    }
    for id in &ids {
        app.wait_for(*id, |d| !d["dns"]["checked_at"].is_null())
            .await;
    }
    for n in 0..DOMAINS {
        app.dns.point_here(&format!("site{n}.example.com"));
    }
    app.dns.set_delay(DELAY);

    // One at a time this takes 40 delays, 10 s. At 16 at a time it takes 3 rounds.
    let started = Instant::now();
    app.clock.advance(30_000);
    for id in &ids {
        app.wait_for(*id, |d| d["dns_ok"] == true).await;
    }
    assert!(started.elapsed() < DELAY * 20, "{:?}", started.elapsed());
    app.stop().await;
}

#[tokio::test]
async fn lists_only_the_domains_of_visible_projects() {
    let app = App::new().await;
    let admin = app.user("admin@example.com", true).await.auth;
    let owner = app.user("owner@example.com", false).await;
    let [mine, other] = [app.project("Mine").await, app.project("Other").await];
    app.member(mine, owner.id, "owner").await;
    for (project, name) in [(mine, "mine.example"), (other, "other.example")] {
        let path = format!("/api/v1/projects/{project}/domains");
        let body = json!({ "name": name, "default_target": "https://target.example/" });
        app.call("POST", &path, &admin, Some(body))
            .await
            .expect(201);
    }
    let (_, token) = app.token(other, "viewer").await;

    for (auth, expected) in [
        (&admin, vec!["mine.example", "other.example"]),
        (&owner.auth, vec!["mine.example"]),
        (&token, vec!["other.example"]),
    ] {
        let page = app
            .call("GET", "/api/v1/domains", auth, None)
            .await
            .expect(200);
        let names: Vec<&str> = page["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|domain| domain["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, expected);
    }

    // Authentication answers before the lookup, so a missing domain is 401 without a session.
    let missing = format!("/api/v1/domains/{}", uuid::Uuid::now_v7());
    let answer = app.call("GET", &missing, &Auth::None, None).await;
    assert_eq!((answer.status, answer.code()), (401, "unauthenticated"));
    let answer = app.call("GET", &missing, &owner.auth, None).await;
    assert_eq!((answer.status, answer.code()), (404, "not_found"));
}

#[tokio::test]
async fn projects_count_their_domains() {
    let app = TestApp::start().await;
    app.add_domain("one.example").await;
    app.add_domain("two.example").await;

    let project = app.projects[0];
    let read = app
        .api("GET", &format!("/api/v1/projects/{project}"), None)
        .await
        .json();
    assert_eq!(read["domain_count"], 2);
    app.stop().await;
}

#[tokio::test]
async fn caddys_log_stores_the_last_issuance_error_until_the_domain_turns_active() {
    let app = TestApp::start().await;
    let id = app.add_domain("example.com").await;
    app.dns.point_here("example.com");
    app.certs
        .set("example.com", Probe::Failed(CertError::HandshakeFailed));
    app.certs
        .set("www.example.com", Probe::Failed(CertError::HandshakeFailed));
    app.clock.advance(30_000);
    let domain = app.wait_for(id, in_state("cert_failed")).await;
    assert!(domain["certificate"]["issuance_error"].is_null());

    // Lines as Caddy sends them, over one connection it keeps open: a failure for the www
    // name, one for an unknown name and a line that is no JSON.
    let mut caddy = TcpStream::connect(app.caddy_log).await.unwrap();
    let lines = concat!(
        r#"{"level":"error","ts":1795945139.006588,"logger":"tls.obtain","msg":"could not get certificate from issuer","identifier":"www.example.com","issuer":"acme-v02.api.letsencrypt.org-directory","error":"HTTP 403 urn:ietf:params:acme:error:caa - CAA record for www.example.com prevents issuance"}"#,
        "\n",
        r#"{"level":"error","ts":1795945139.1,"logger":"tls.obtain","msg":"could not get certificate from issuer","identifier":"unknown.example","issuer":"acme-v02.api.letsencrypt.org-directory","error":"HTTP 429 urn:ietf:params:acme:error:rateLimited - too many"}"#,
        "\n",
        "not json\n",
    );
    caddy.write_all(lines.as_bytes()).await.unwrap();
    let domain = app
        .wait_for(id, |d| !d["certificate"]["issuance_error"].is_null())
        .await;
    let error = &domain["certificate"]["issuance_error"];
    assert_eq!(error["reason"], "caa");
    assert_eq!(
        error["message"],
        "HTTP 403 urn:ietf:params:acme:error:caa - CAA record for www.example.com prevents issuance"
    );
    assert_eq!(error["failed_at"], app.clock.now());

    // ApexSSL's own check still decides the state, and turning active clears the error.
    app.certs.set("example.com", valid());
    app.certs.set("www.example.com", valid());
    let reply = app
        .api("POST", &format!("/api/v1/domains/{id}/check"), None)
        .await;
    assert_eq!(reply.status, 200, "{}", reply.text());
    let domain = app.wait_for(id, in_state("active")).await;
    assert!(domain["certificate"]["issuance_error"].is_null());
    drop(caddy);
    app.stop().await;
}
