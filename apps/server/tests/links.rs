//! Invite and recovery links: single use, expiry, revocation.

mod common;

use common::{App, Auth, Authenticator, DAY_MS, accept_new, first_admin, link_token};
use serde_json::json;

async fn project_invite(app: &App, owner: &Auth, project_id: uuid::Uuid) -> String {
    let created = app
        .call(
            "POST",
            &format!("/api/v1/projects/{project_id}/invites"),
            owner,
            Some(json!({ "role": "editor", "email": "Someone@Example.com" })),
        )
        .await
        .expect(201);
    assert_eq!(created["invite"]["email"], "someone@example.com");
    let url = created["url"].as_str().unwrap();
    assert!(url.starts_with(&format!("{}/invite#", common::PUBLIC_URL)));
    link_token(url)
}

#[tokio::test]
async fn an_invite_makes_a_member_once() {
    let app = App::new().await;
    let owner = app.user("owner@example.com", false).await;
    let project = app.project("Client").await;
    app.member(project, owner.id, "owner").await;
    let token = project_invite(&app, &owner.auth, project).await;

    let preview = app
        .call(
            "POST",
            "/api/v1/invites/lookup",
            &Auth::None,
            Some(json!({ "token": token })),
        )
        .await
        .expect(200);
    assert_eq!(preview["project_name"], "Client");
    assert_eq!(preview["invited_by"], "owner");
    assert_eq!(preview["role"], "editor");

    let session = accept_new(&app, &mut Authenticator::new(), &token, "new@example.com").await;
    let projects = app
        .call("GET", "/api/v1/projects", &session, None)
        .await
        .expect(200);
    assert_eq!(projects["items"][0]["role"], "editor");
    let passkeys = app
        .call("GET", "/api/v1/passkeys", &session, None)
        .await
        .expect(200);
    assert_eq!(passkeys["items"][0]["last_used_at"], app.state.now());

    for path in ["/api/v1/invites/lookup", "/api/v1/invites/accept"] {
        let used = app
            .call("POST", path, &owner.auth, Some(json!({ "token": token })))
            .await;
        assert_eq!((used.status, used.code()), (410, "link_used"), "{path}");
    }
    let start = app
        .call(
            "POST",
            "/api/v1/invites/start",
            &Auth::None,
            Some(json!({ "token": token, "email": "other@example.com", "name": "Other" })),
        )
        .await;
    assert_eq!((start.status, start.code()), (410, "link_used"));
}

#[tokio::test]
async fn an_invite_expires_after_seven_days() {
    let app = App::new().await;
    let owner = app.user("owner@example.com", false).await;
    let project = app.project("Client").await;
    app.member(project, owner.id, "owner").await;
    let token = project_invite(&app, &owner.auth, project).await;

    // Started two minutes before the end, finished after it: finish checks the link again.
    app.advance(7 * DAY_MS - 120_000);
    app.call(
        "POST",
        "/api/v1/invites/lookup",
        &Auth::None,
        Some(json!({ "token": token })),
    )
    .await
    .expect(200);
    let ceremony = app
        .call(
            "POST",
            "/api/v1/invites/start",
            &Auth::None,
            Some(json!({ "token": token, "email": "late@example.com", "name": "Late" })),
        )
        .await
        .expect(200);
    let credential = Authenticator::new().register(&ceremony["options"]);
    app.advance(120_000);
    let lookup = app
        .call(
            "POST",
            "/api/v1/invites/lookup",
            &Auth::None,
            Some(json!({ "token": token })),
        )
        .await;
    assert_eq!((lookup.status, lookup.code()), (410, "link_expired"));
    let finish = app
        .call(
            "POST",
            "/api/v1/invites/finish",
            &Auth::None,
            Some(json!({ "challenge_id": ceremony["challenge_id"], "credential": credential, "passkey_name": "Key" })),
        )
        .await;
    assert_eq!((finish.status, finish.code()), (410, "link_expired"));
    let user = app.user("member@example.com", false).await;
    let accept = app
        .call(
            "POST",
            "/api/v1/invites/accept",
            &user.auth,
            Some(json!({ "token": token })),
        )
        .await;
    assert_eq!((accept.status, accept.code()), (410, "link_expired"));
}

#[tokio::test]
async fn a_revoked_invite_says_so_and_an_unknown_one_is_not_found() {
    let app = App::new().await;
    let owner = app.user("owner@example.com", false).await;
    let project = app.project("Client").await;
    app.member(project, owner.id, "owner").await;
    let token = project_invite(&app, &owner.auth, project).await;
    let invites = app
        .call(
            "GET",
            &format!("/api/v1/projects/{project}/invites"),
            &owner.auth,
            None,
        )
        .await
        .expect(200);
    let invite_id = invites["items"][0]["id"].as_str().unwrap();
    app.call(
        "DELETE",
        &format!("/api/v1/projects/{project}/invites/{invite_id}"),
        &owner.auth,
        None,
    )
    .await
    .expect(204);
    let revoked = app
        .call(
            "POST",
            "/api/v1/invites/lookup",
            &Auth::None,
            Some(json!({ "token": token })),
        )
        .await;
    assert_eq!((revoked.status, revoked.code()), (410, "link_revoked"));
    let unknown = app
        .call(
            "POST",
            "/api/v1/invites/lookup",
            &Auth::None,
            Some(json!({ "token": "A".repeat(43) })),
        )
        .await;
    assert_eq!((unknown.status, unknown.code()), (404, "not_found"));
}

#[tokio::test]
async fn a_signed_in_user_accepts_once_and_an_existing_email_must_sign_in() {
    let app = App::new().await;
    let owner = app.user("owner@example.com", false).await;
    let member = app.user("member@example.com", false).await;
    let project = app.project("Client").await;
    app.member(project, owner.id, "owner").await;
    let token = project_invite(&app, &owner.auth, project).await;

    let taken = app
        .call(
            "POST",
            "/api/v1/invites/start",
            &Auth::None,
            Some(json!({ "token": token, "email": "Member@example.com", "name": "M" })),
        )
        .await;
    assert_eq!((taken.status, taken.code()), (409, "email_taken"));

    let accepted = app
        .call(
            "POST",
            "/api/v1/invites/accept",
            &member.auth,
            Some(json!({ "token": token })),
        )
        .await
        .expect(200);
    assert_eq!(accepted["project_id"], project.to_string());

    let second = project_invite(&app, &owner.auth, project).await;
    let again = app
        .call(
            "POST",
            "/api/v1/invites/accept",
            &member.auth,
            Some(json!({ "token": second })),
        )
        .await;
    assert_eq!((again.status, again.code()), (409, "already_member"));
}

#[tokio::test]
async fn a_recovery_link_adds_a_passkey_once_and_expires_after_a_day() {
    let app = App::new().await;
    let mut lost = Authenticator::new();
    let admin = first_admin(&app, &mut lost).await;
    let link = apexssl_server::identity::create_recovery_link(&app.state, "Admin@Example.com")
        .await
        .unwrap();
    assert!(
        link.url
            .starts_with(&format!("{}/recover#", common::PUBLIC_URL))
    );
    let token = link_token(&link.url);
    let preview = app
        .call(
            "POST",
            "/api/v1/recovery/lookup",
            &Auth::None,
            Some(json!({ "token": token })),
        )
        .await
        .expect(200);
    assert_eq!(preview["email"], "admin@example.com");

    let mut found = Authenticator::new();
    let ceremony = app
        .call(
            "POST",
            "/api/v1/recovery/start",
            &Auth::None,
            Some(json!({ "token": token })),
        )
        .await
        .expect(200);
    let credential = found.register(&ceremony["options"]);
    let recovered = app
        .call(
            "POST",
            "/api/v1/recovery/finish",
            &Auth::None,
            Some(json!({ "challenge_id": ceremony["challenge_id"], "credential": credential, "passkey_name": "New key" })),
        )
        .await;
    assert_eq!(recovered.status, 201, "{}", recovered.body);
    let passkeys = app
        .call("GET", "/api/v1/passkeys", &recovered.session(), None)
        .await
        .expect(200);
    let passkeys = passkeys["items"].as_array().unwrap();
    assert_eq!(passkeys.len(), 2);
    let added = passkeys.iter().find(|p| p["name"] == "New key").unwrap();
    assert_eq!(
        added["last_used_at"],
        app.state.now(),
        "it opened a session"
    );
    // Recovery ends no session.
    app.call("GET", "/api/v1/session", &admin, None)
        .await
        .expect(200);

    let used = app
        .call(
            "POST",
            "/api/v1/recovery/start",
            &Auth::None,
            Some(json!({ "token": token })),
        )
        .await;
    assert_eq!((used.status, used.code()), (410, "link_used"));

    let next = apexssl_server::identity::create_recovery_link(&app.state, "admin@example.com")
        .await
        .unwrap();
    app.advance(DAY_MS);
    let expired = app
        .call(
            "POST",
            "/api/v1/recovery/lookup",
            &Auth::None,
            Some(json!({ "token": link_token(&next.url) })),
        )
        .await;
    assert_eq!((expired.status, expired.code()), (410, "link_expired"));
}

#[tokio::test]
async fn a_new_recovery_link_replaces_the_unused_one() {
    let app = App::new().await;
    let admin = app.user("admin@example.com", true).await;
    let user = app.user("user@example.com", false).await;
    let path = format!("/api/v1/admin/users/{}/recovery-link", user.id);
    let first = app.call("POST", &path, &admin.auth, None).await.expect(201);
    app.call("POST", &path, &admin.auth, None).await.expect(201);
    let replaced = app
        .call(
            "POST",
            "/api/v1/recovery/lookup",
            &Auth::None,
            Some(json!({ "token": link_token(first["url"].as_str().unwrap()) })),
        )
        .await;
    assert_eq!((replaced.status, replaced.code()), (404, "not_found"));
}
