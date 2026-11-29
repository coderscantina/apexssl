//! State rules of projects, members and users, and the write guard.

mod common;

use apexssl_server::config::Config;
use apexssl_server::identity::Settings;
use axum::body::Body;
use axum::http::Request;
use common::{App, Auth};
use serde_json::json;

#[tokio::test]
async fn the_last_owner_cannot_be_removed_or_demoted() {
    let app = App::new().await;
    let owner = app.user("owner@example.com", false).await;
    let project = app.project("Client").await;
    app.member(project, owner.id, "owner").await;
    let path = format!("/api/v1/projects/{project}/members/{}", owner.id);

    let demote = app
        .call(
            "PATCH",
            &path,
            &owner.auth,
            Some(json!({ "role": "editor" })),
        )
        .await;
    assert_eq!((demote.status, demote.code()), (409, "last_owner"));
    let remove = app.call("DELETE", &path, &owner.auth, None).await;
    assert_eq!((remove.status, remove.code()), (409, "last_owner"));

    let admin = app.user("admin@example.com", true).await;
    let remove_user = app
        .call(
            "DELETE",
            &format!("/api/v1/admin/users/{}", owner.id),
            &admin.auth,
            None,
        )
        .await;
    assert_eq!(
        (remove_user.status, remove_user.code()),
        (409, "last_owner")
    );

    // With a second owner, the first can step down.
    let second = app.user("second@example.com", false).await;
    app.member(project, second.id, "owner").await;
    app.call(
        "PATCH",
        &path,
        &second.auth,
        Some(json!({ "role": "editor" })),
    )
    .await
    .expect(200);
}

#[tokio::test]
async fn the_last_admin_stays() {
    let app = App::new().await;
    let admin = app.user("admin@example.com", true).await;
    let path = format!("/api/v1/admin/users/{}", admin.id);
    let demote = app
        .call(
            "PATCH",
            &path,
            &admin.auth,
            Some(json!({ "is_admin": false })),
        )
        .await;
    assert_eq!((demote.status, demote.code()), (409, "last_admin"));
    let remove = app.call("DELETE", &path, &admin.auth, None).await;
    assert_eq!((remove.status, remove.code()), (409, "last_admin"));
}

#[tokio::test]
async fn a_token_sees_its_project_only_and_its_secret_once() {
    let app = App::new().await;
    let owner = app.user("owner@example.com", false).await;
    let project = app.project("Client").await;
    app.member(project, owner.id, "owner").await;
    app.project("Other").await;
    let created = app
        .call(
            "POST",
            &format!("/api/v1/projects/{project}/tokens"),
            &owner.auth,
            Some(json!({ "name": "ci", "role": "editor" })),
        )
        .await
        .expect(201);
    let secret = created["secret"].as_str().unwrap();
    assert!(secret.starts_with("apx_") && secret.len() == 47);
    assert_eq!(created["token"]["prefix"], secret[..12]);

    let token = Auth::Bearer(secret.to_owned());
    let projects = app
        .call("GET", "/api/v1/projects", &token, None)
        .await
        .expect(200);
    assert_eq!(projects["items"].as_array().unwrap().len(), 1);
    assert_eq!(projects["items"][0]["role"], "editor");
    let me = app
        .call("GET", "/api/v1/session", &token, None)
        .await
        .expect(200);
    assert_eq!(me["kind"], "token");
    assert!(me["token"]["last_used_at"].is_number());

    let listed = app
        .call(
            "GET",
            &format!("/api/v1/projects/{project}/tokens"),
            &owner.auth,
            None,
        )
        .await
        .expect(200);
    assert!(!listed.to_string().contains(&secret[12..]));

    let id = created["token"]["id"].as_str().unwrap();
    app.call(
        "DELETE",
        &format!("/api/v1/projects/{project}/tokens/{id}"),
        &owner.auth,
        None,
    )
    .await
    .expect(204);
    let revoked = app.call("GET", "/api/v1/projects", &token, None).await;
    assert_eq!(revoked.code(), "unauthenticated");
}

#[tokio::test]
async fn browser_writes_need_the_origin_and_marker_header() {
    let app = App::new().await;
    let admin = app.user("admin@example.com", true).await;
    let Auth::Session(cookie) = &admin.auth else {
        unreachable!()
    };
    let write = |origin: Option<&str>, marker: bool| {
        let mut request = Request::post("/api/v1/projects")
            .header("cookie", format!("apexssl_session={cookie}"))
            .header("content-type", "application/json");
        if let Some(origin) = origin {
            request = request.header("origin", origin);
        }
        if marker {
            request = request.header("x-apexssl-request", "1");
        }
        request.body(Body::from(r#"{"name":"P"}"#)).unwrap()
    };
    for (origin, marker) in [
        (None, true),
        (Some(common::PUBLIC_URL), false),
        (Some("https://evil.example"), true),
    ] {
        let refused = app.send(write(origin, marker)).await;
        assert_eq!((refused.status, refused.code()), (403, "bad_origin"));
    }
    app.send(write(Some(common::PUBLIC_URL), true))
        .await
        .expect(201);

    // Before anything else: an unauthenticated write without them is bad_origin, not 401.
    let anonymous = Request::post("/api/v1/session/start")
        .body(Body::empty())
        .unwrap();
    assert_eq!(app.send(anonymous).await.code(), "bad_origin");
}

#[tokio::test]
async fn bodies_with_unknown_fields_or_bad_names_are_refused() {
    let app = App::new().await;
    let admin = app.user("admin@example.com", true).await;
    let unknown = app
        .call(
            "POST",
            "/api/v1/projects",
            &admin.auth,
            Some(json!({ "name": "P", "owner": "x" })),
        )
        .await;
    assert_eq!((unknown.status, unknown.code()), (422, "validation"));
    let empty = app
        .call(
            "POST",
            "/api/v1/projects",
            &admin.auth,
            Some(json!({ "name": "  " })),
        )
        .await;
    assert_eq!((empty.status, empty.code()), (422, "validation"));
    assert_eq!(empty.body["error"]["field"], "name");
}

#[test]
fn the_public_url_must_be_an_https_origin() {
    let config = |url: &str, allow_http_localhost: bool| Config {
        data_dir: "unused".into(),
        public_url: url.into(),
        allow_http_localhost,
        admin_addr: "127.0.0.1:0".parse().unwrap(),
        redirect_addr: "127.0.0.1:0".parse().unwrap(),
        internal_addr: "127.0.0.1:0".parse().unwrap(),
        web_dir: None,
        invite_ttl_days: 7,
        recovery_ttl_hours: 24,
    };
    for refused in [
        "http://redirects.example.com",
        "https://redirects.example.com/admin",
        "https://203.0.113.5",
        "http://localhost:8080",
    ] {
        assert!(Settings::new(&config(refused, false)).is_err(), "{refused}");
    }
    assert!(Settings::new(&config("https://redirects.example.com/", false)).is_ok());
    assert!(Settings::new(&config("http://localhost:8080", true)).is_ok());
}
