//! Passkey ceremonies end to end, with a software authenticator.

mod common;

use common::{App, Auth, Authenticator, first_admin, link_token};
use serde_json::json;

#[tokio::test]
async fn the_first_admin_registers_and_signs_in_with_a_passkey() {
    let app = App::new().await;
    let mut authenticator = Authenticator::new();
    let session = first_admin(&app, &mut authenticator).await;

    let me = app
        .call("GET", "/api/v1/session", &session, None)
        .await
        .expect(200);
    assert_eq!(me["kind"], "user");
    assert_eq!(me["user"]["email"], "admin@example.com");
    assert_eq!(me["user"]["is_admin"], true);

    app.call("DELETE", "/api/v1/session", &session, None)
        .await
        .expect(204);
    let gone = app.call("GET", "/api/v1/session", &session, None).await;
    assert_eq!(gone.code(), "unauthenticated");

    let ceremony = app
        .call("POST", "/api/v1/session/start", &Auth::None, None)
        .await
        .expect(200);
    assert_eq!(
        ceremony["options"]["publicKey"]["userVerification"],
        "required"
    );
    let credential = authenticator.sign_in(&ceremony["options"]);
    let signed_in = app
        .call(
            "POST",
            "/api/v1/session/finish",
            &Auth::None,
            Some(json!({ "challenge_id": ceremony["challenge_id"], "credential": credential })),
        )
        .await;
    assert_eq!(signed_in.status, 200, "{}", signed_in.body);
    let cookie = signed_in.set_cookie.clone().unwrap();
    assert!(
        cookie.contains("HttpOnly") && cookie.contains("SameSite=Lax") && cookie.contains("Secure")
    );
    let me = app
        .call("GET", "/api/v1/session", &signed_in.session(), None)
        .await
        .expect(200);
    assert_eq!(me["user"]["email"], "admin@example.com");
}

#[tokio::test]
async fn registration_asks_for_a_discoverable_credential_with_user_verification() {
    let app = App::new().await;
    let invite = apexssl_server::identity::create_admin_invite(&app.state)
        .await
        .unwrap();
    let ceremony = app
        .call(
            "POST",
            "/api/v1/invites/start",
            &Auth::None,
            Some(
                json!({ "token": link_token(&invite.url), "email": "a@example.com", "name": "A" }),
            ),
        )
        .await
        .expect(200);
    let selection = &ceremony["options"]["publicKey"]["authenticatorSelection"];
    assert_eq!(selection["residentKey"], "required");
    assert_eq!(selection["requireResidentKey"], true);
    assert_eq!(selection["userVerification"], "required");
    assert_eq!(
        ceremony["options"]["publicKey"]["rp"]["id"],
        "admin.apexssl.test"
    );
}

#[tokio::test]
async fn a_challenge_finishes_once() {
    let app = App::new().await;
    let mut authenticator = Authenticator::new();
    first_admin(&app, &mut authenticator).await;
    let ceremony = app
        .call("POST", "/api/v1/session/start", &Auth::None, None)
        .await
        .expect(200);
    let credential = authenticator.sign_in(&ceremony["options"]);
    let body = json!({ "challenge_id": ceremony["challenge_id"], "credential": credential });
    app.call(
        "POST",
        "/api/v1/session/finish",
        &Auth::None,
        Some(body.clone()),
    )
    .await
    .expect(200);
    let again = app
        .call("POST", "/api/v1/session/finish", &Auth::None, Some(body))
        .await;
    assert_eq!((again.status, again.code()), (400, "passkey_failed"));
}

#[tokio::test]
async fn a_challenge_expires_after_five_minutes() {
    let app = App::new().await;
    let mut authenticator = Authenticator::new();
    first_admin(&app, &mut authenticator).await;
    let ceremony = app
        .call("POST", "/api/v1/session/start", &Auth::None, None)
        .await
        .expect(200);
    let credential = authenticator.sign_in(&ceremony["options"]);
    app.advance(5 * 60 * 1000);
    let late = app
        .call(
            "POST",
            "/api/v1/session/finish",
            &Auth::None,
            Some(json!({ "challenge_id": ceremony["challenge_id"], "credential": credential })),
        )
        .await;
    assert_eq!((late.status, late.code()), (400, "passkey_failed"));
}

#[tokio::test]
async fn passkeys_are_added_renamed_and_removed_but_the_last_one_stays() {
    let app = App::new().await;
    let mut laptop = Authenticator::new();
    let first = first_admin(&app, &mut laptop).await;

    let mut phone = Authenticator::new();
    let ceremony = app
        .call("POST", "/api/v1/passkeys/start", &first, None)
        .await
        .expect(200);
    let credential = phone.register(&ceremony["options"]);
    let added = app
        .call(
            "POST",
            "/api/v1/passkeys/finish",
            &first,
            Some(json!({ "challenge_id": ceremony["challenge_id"], "credential": credential, "name": "Phone" })),
        )
        .await
        .expect(201);
    let renamed = app
        .call(
            "PATCH",
            &format!("/api/v1/passkeys/{}", added["id"].as_str().unwrap()),
            &first,
            Some(json!({ "name": "Work phone" })),
        )
        .await
        .expect(200);
    assert_eq!(renamed["name"], "Work phone");

    // Sign in with the phone, then remove the laptop passkey: its session ends.
    let ceremony = app
        .call("POST", "/api/v1/session/start", &Auth::None, None)
        .await
        .expect(200);
    let credential = phone.sign_in(&ceremony["options"]);
    let phone_session = app
        .call(
            "POST",
            "/api/v1/session/finish",
            &Auth::None,
            Some(json!({ "challenge_id": ceremony["challenge_id"], "credential": credential })),
        )
        .await
        .session();
    let passkeys = app
        .call("GET", "/api/v1/passkeys", &phone_session, None)
        .await
        .expect(200);
    let laptop_id = passkeys["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|passkey| passkey["name"] == "Laptop")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    app.call(
        "DELETE",
        &format!("/api/v1/passkeys/{laptop_id}"),
        &phone_session,
        None,
    )
    .await
    .expect(204);
    let ended = app.call("GET", "/api/v1/session", &first, None).await;
    assert_eq!(ended.code(), "unauthenticated");

    let last = app
        .call(
            "DELETE",
            &format!("/api/v1/passkeys/{}", added["id"].as_str().unwrap()),
            &phone_session,
            None,
        )
        .await;
    assert_eq!((last.status, last.code()), (409, "last_passkey"));
}

#[tokio::test]
async fn sessions_are_listed_and_revoked() {
    let app = App::new().await;
    let user = app.user("user@example.com", false).await;
    let sessions = app
        .call("GET", "/api/v1/sessions", &user.auth, None)
        .await
        .expect(200);
    let session = &sessions["items"][0];
    assert_eq!(session["current"], true);
    assert_eq!(session["passkey_name"], "seeded");
    app.call(
        "DELETE",
        &format!("/api/v1/sessions/{}", session["id"].as_str().unwrap()),
        &user.auth,
        None,
    )
    .await
    .expect(204);
    let ended = app.call("GET", "/api/v1/sessions", &user.auth, None).await;
    assert_eq!(ended.code(), "unauthenticated");
}

#[tokio::test]
async fn a_session_ends_after_thirty_days() {
    let app = App::new().await;
    let user = app.user("user@example.com", false).await;
    app.call("GET", "/api/v1/session", &user.auth, None)
        .await
        .expect(200);
    app.advance(30 * common::DAY_MS);
    let expired = app.call("GET", "/api/v1/session", &user.auth, None).await;
    assert_eq!(expired.code(), "unauthenticated");
}
