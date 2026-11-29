mod common;

use std::time::{Duration, Instant};

use common::TestApp;
use serde_json::json;

#[tokio::test]
async fn answers_with_one_redirect_and_closes_unknown_hosts() {
    let app = TestApp::start().await;
    let domain = app.add_domain("example.com").await;
    let reply = app
        .api(
            "POST",
            &format!("/api/v1/domains/{domain}/rules"),
            Some(json!({ "kind": "prefix", "source": "/blog/*", "target": "https://t.example/news/*", "keep_query": true })),
        )
        .await;
    assert_eq!(reply.status, 201, "{}", reply.text());

    // The raw path goes into the remainder as received, the query as received.
    let reply = app
        .redirect("GET", "WWW.Example.com:80", "/blog/a%20b/c?x=%2F&y")
        .await
        .unwrap();
    assert_eq!(reply.status, 301);
    assert_eq!(
        reply.header("location"),
        Some("https://t.example/news/a%20b/c?x=%2F&y")
    );
    assert_eq!(reply.header("content-length"), Some("0"));
    assert!(reply.body.is_empty());

    let head = app
        .redirect("HEAD", "example.com", "/elsewhere")
        .await
        .unwrap();
    assert_eq!(head.status, 301);
    assert_eq!(head.header("location"), Some("https://target.example/"));
    assert!(head.body.is_empty());

    assert!(app.redirect("GET", "unknown.example", "/").await.is_none());
    app.stop().await;
}

#[tokio::test]
async fn a_rule_edit_is_live_in_under_a_second() {
    let app = TestApp::start().await;
    let domain = app.add_domain("example.com").await;
    let reply = app
        .api(
            "POST",
            &format!("/api/v1/domains/{domain}/rules"),
            Some(json!({ "kind": "exact", "source": "/old", "target": "https://t.example/first" })),
        )
        .await;
    let rule = reply.json()["id"].as_str().unwrap().to_owned();

    let started = Instant::now();
    let reply = app
        .api(
            "PATCH",
            &format!("/api/v1/domains/{domain}/rules/{rule}"),
            Some(json!({ "target": "https://t.example/second", "status": 302 })),
        )
        .await;
    assert_eq!(reply.status, 200, "{}", reply.text());
    let redirect = app.redirect("GET", "example.com", "/old/").await.unwrap();
    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(redirect.status, 302);
    assert_eq!(
        redirect.header("location"),
        Some("https://t.example/second")
    );

    let reply = app
        .api(
            "DELETE",
            &format!("/api/v1/domains/{domain}/rules/{rule}"),
            None,
        )
        .await;
    assert_eq!(reply.status, 204);
    let redirect = app.redirect("GET", "example.com", "/old").await.unwrap();
    assert_eq!(redirect.header("location"), Some("https://target.example/"));
    app.stop().await;
}

#[tokio::test]
async fn serves_the_domains_in_the_database_after_a_restart() {
    let app = TestApp::start().await;
    app.add_domain("example.com").await;
    let app = app.restart().await;
    let reply = app.redirect("GET", "example.com", "/").await.unwrap();
    assert_eq!(reply.header("location"), Some("https://target.example/"));
    app.stop().await;
}
