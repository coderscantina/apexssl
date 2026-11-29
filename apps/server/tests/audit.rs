//! Every write route of `routes::ALL` writes an audit entry, and the log reads back.

mod common;

use apexssl_protocol::DnsRecordType;
use apexssl_protocol::routes::{self, Method};
use common::{App, Auth, Authenticator, accept_new, first_admin, link_token};
use serde_json::{Value, json};
use uuid::Uuid;

/// Write routes the API contract exempts from the audit log. The URL tester and the two
/// "Check now" calls change no settings, and the contract's action table has no action for them.
const EXEMPT: &[&str] = &[
    "domainsTest",
    "domainsCheck",
    "sessionStart",
    "sessionFinish",
    "sessionEnd",
    "passkeysStart",
    "invitesLookup",
    "invitesStart",
    "recoveryLookup",
    "recoveryStart",
];

/// A fresh instance: an admin signed in with a real passkey, an owner and a viewer of a project.
struct World {
    app: App,
    authenticator: Authenticator,
    admin: Auth,
    owner: Auth,
    viewer: Uuid,
    project: Uuid,
}

impl World {
    async fn new() -> Self {
        let app = App::new().await;
        let mut authenticator = Authenticator::new();
        let admin = first_admin(&app, &mut authenticator).await;
        let owner = app.user("owner@example.com", false).await;
        let viewer = app.user("viewer@example.com", false).await;
        let project = app.project("Client").await;
        app.member(project, owner.id, "owner").await;
        app.member(project, viewer.id, "viewer").await;
        Self {
            app,
            authenticator,
            admin,
            owner: owner.auth,
            viewer: viewer.id,
            project,
        }
    }

    async fn call(&self, method: &str, path: &str, auth: &Auth, body: Option<Value>) -> Value {
        let answer = self.app.call(method, path, auth, body).await;
        assert!(
            answer.status < 300,
            "{method} {path}: {} {}",
            answer.status,
            answer.body
        );
        answer.body
    }

    async fn project_invite(&self) -> Value {
        self.call(
            "POST",
            &format!("/api/v1/projects/{}/invites", self.project),
            &self.owner,
            Some(json!({ "role": "viewer" })),
        )
        .await
    }

    async fn add_passkey(&mut self) -> Value {
        let ceremony = self
            .call("POST", "/api/v1/passkeys/start", &self.admin, None)
            .await;
        let credential = Authenticator::new().register(&ceremony["options"]);
        self.call(
            "POST",
            "/api/v1/passkeys/finish",
            &self.admin.clone(),
            Some(json!({ "challenge_id": ceremony["challenge_id"], "credential": credential, "name": "Spare" })),
        )
        .await
    }

    /// A domain of the project, added by its owner. Answers its id.
    async fn domain(&self, name: &str) -> String {
        let path = format!("/api/v1/projects/{}/domains", self.project);
        let body = json!({ "name": name, "default_target": "https://target.example/" });
        let added = self.call("POST", &path, &self.owner, Some(body)).await;
        added["domain"]["id"].as_str().unwrap().to_owned()
    }

    /// A rule of the domain `domain_id`. Answers its id.
    async fn rule(&self, domain_id: &str, kind: &str, source: &str) -> String {
        let path = format!("/api/v1/domains/{domain_id}/rules");
        let body =
            json!({ "kind": kind, "source": source, "target": "https://target.example/new" });
        let rule = self.call("POST", &path, &self.owner, Some(body)).await;
        rule["id"].as_str().unwrap().to_owned()
    }

    /// The project's claim on a domain that another project holds. Answers the transfer.
    async fn transfer(&self) -> Value {
        let body =
            json!({ "name": "claimed.example", "default_target": "https://target.example/" });
        let holder = self
            .call(
                "POST",
                "/api/v1/projects",
                &self.admin,
                Some(json!({ "name": "Holder" })),
            )
            .await;
        let path = format!(
            "/api/v1/projects/{}/domains",
            holder["id"].as_str().unwrap()
        );
        self.call("POST", &path, &self.admin, Some(body.clone()))
            .await;
        let path = format!("/api/v1/projects/{}/domains", self.project);
        let claim = self.call("POST", &path, &self.owner, Some(body)).await;
        claim["transfer"].clone()
    }

    /// Runs the write route `operation_id` and answers the action it must record.
    async fn write(&mut self, operation_id: &str) -> &'static str {
        let project = self.project;
        let admin = self.admin.clone();
        let owner = self.owner.clone();
        match operation_id {
            "sessionsRevoke" => {
                let sessions = self.call("GET", "/api/v1/sessions", &admin, None).await;
                let id = sessions["items"][0]["id"].as_str().unwrap();
                self.call("DELETE", &format!("/api/v1/sessions/{id}"), &admin, None)
                    .await;
                "session.revoke"
            }
            "accountUpdate" => {
                self.call(
                    "PATCH",
                    "/api/v1/account",
                    &admin,
                    Some(json!({ "theme": "dark" })),
                )
                .await;
                "account.update"
            }
            "passkeysFinish" => {
                self.add_passkey().await;
                "passkey.add"
            }
            "passkeysRename" => {
                let passkeys = self.call("GET", "/api/v1/passkeys", &admin, None).await;
                let id = passkeys["items"][0]["id"].as_str().unwrap();
                let body = Some(json!({ "name": "Renamed" }));
                self.call("PATCH", &format!("/api/v1/passkeys/{id}"), &admin, body)
                    .await;
                "passkey.rename"
            }
            "passkeysRemove" => {
                let spare = self.add_passkey().await;
                let id = spare["id"].as_str().unwrap();
                self.call("DELETE", &format!("/api/v1/passkeys/{id}"), &admin, None)
                    .await;
                "passkey.remove"
            }
            "projectInvitesCreate" => {
                self.project_invite().await;
                "invite.create"
            }
            "projectInvitesRevoke" => {
                let created = self.project_invite().await;
                let id = created["invite"]["id"].as_str().unwrap();
                let path = format!("/api/v1/projects/{project}/invites/{id}");
                self.call("DELETE", &path, &owner, None).await;
                "invite.revoke"
            }
            "adminInvitesCreate" => {
                self.call("POST", "/api/v1/admin/invites", &admin, Some(json!({})))
                    .await;
                "invite.create"
            }
            "adminInvitesRevoke" => {
                let created = self
                    .call("POST", "/api/v1/admin/invites", &admin, Some(json!({})))
                    .await;
                let id = created["invite"]["id"].as_str().unwrap();
                self.call(
                    "DELETE",
                    &format!("/api/v1/admin/invites/{id}"),
                    &admin,
                    None,
                )
                .await;
                "invite.revoke"
            }
            "invitesFinish" => {
                let created = self.project_invite().await;
                let token = link_token(created["url"].as_str().unwrap());
                accept_new(
                    &self.app,
                    &mut Authenticator::new(),
                    &token,
                    "new@example.com",
                )
                .await;
                "member.join"
            }
            "invitesAccept" => {
                let created = self.project_invite().await;
                let token = link_token(created["url"].as_str().unwrap());
                let user = self.app.user("joining@example.com", false).await;
                self.call(
                    "POST",
                    "/api/v1/invites/accept",
                    &user.auth,
                    Some(json!({ "token": token })),
                )
                .await;
                "member.join"
            }
            "adminRecoveryLink" => {
                let path = format!("/api/v1/admin/users/{}/recovery-link", self.viewer);
                self.call("POST", &path, &admin, None).await;
                "user.recovery_link"
            }
            "recoveryFinish" => {
                let link = apexssl_server::identity::create_recovery_link(
                    &self.app.state,
                    "admin@example.com",
                )
                .await
                .unwrap();
                let token = json!({ "token": link_token(&link.url) });
                let ceremony = self
                    .call("POST", "/api/v1/recovery/start", &Auth::None, Some(token))
                    .await;
                let credential = self.authenticator.register(&ceremony["options"]);
                let body = json!({ "challenge_id": ceremony["challenge_id"], "credential": credential, "passkey_name": "Recovered" });
                self.call("POST", "/api/v1/recovery/finish", &Auth::None, Some(body))
                    .await;
                "passkey.add"
            }
            "projectsCreate" => {
                self.call(
                    "POST",
                    "/api/v1/projects",
                    &admin,
                    Some(json!({ "name": "New" })),
                )
                .await;
                "project.create"
            }
            "projectsUpdate" => {
                let body = Some(json!({ "name": "Renamed" }));
                self.call(
                    "PATCH",
                    &format!("/api/v1/projects/{project}"),
                    &owner,
                    body,
                )
                .await;
                "project.update"
            }
            "projectsDelete" => {
                self.call(
                    "DELETE",
                    &format!("/api/v1/projects/{project}"),
                    &owner,
                    None,
                )
                .await;
                "project.delete"
            }
            "membersUpdate" => {
                let path = format!("/api/v1/projects/{project}/members/{}", self.viewer);
                self.call("PATCH", &path, &owner, Some(json!({ "role": "editor" })))
                    .await;
                "member.update"
            }
            "membersRemove" => {
                let path = format!("/api/v1/projects/{project}/members/{}", self.viewer);
                self.call("DELETE", &path, &owner, None).await;
                "member.remove"
            }
            "tokensCreate" => {
                let body = Some(json!({ "name": "ci", "role": "viewer" }));
                self.call(
                    "POST",
                    &format!("/api/v1/projects/{project}/tokens"),
                    &owner,
                    body,
                )
                .await;
                "token.create"
            }
            "tokensRevoke" => {
                let body = Some(json!({ "name": "ci", "role": "viewer" }));
                let path = format!("/api/v1/projects/{project}/tokens");
                let created = self.call("POST", &path, &owner, body).await;
                let id = created["token"]["id"].as_str().unwrap();
                self.call("DELETE", &format!("{path}/{id}"), &owner, None)
                    .await;
                "token.revoke"
            }
            "adminUsersUpdate" => {
                let path = format!("/api/v1/admin/users/{}", self.viewer);
                self.call("PATCH", &path, &admin, Some(json!({ "is_admin": true })))
                    .await;
                "user.update"
            }
            "adminUsersRemove" => {
                self.call(
                    "DELETE",
                    &format!("/api/v1/admin/users/{}", self.viewer),
                    &admin,
                    None,
                )
                .await;
                "user.remove"
            }
            "projectDomainsCreate" => {
                self.domain("new.example").await;
                "domain.add"
            }
            "domainsUpdate" => {
                let id = self.domain("new.example").await;
                let body = Some(json!({ "default_target": "https://target.example/changed" }));
                self.call("PATCH", &format!("/api/v1/domains/{id}"), &owner, body)
                    .await;
                "domain.update"
            }
            "domainsRemove" => {
                let id = self.domain("new.example").await;
                self.call("DELETE", &format!("/api/v1/domains/{id}"), &owner, None)
                    .await;
                "domain.remove"
            }
            "domainsMove" => {
                let id = self.domain("new.example").await;
                let other = self
                    .call(
                        "POST",
                        "/api/v1/projects",
                        &admin,
                        Some(json!({ "name": "Other" })),
                    )
                    .await;
                let body = Some(json!({ "project_id": other["id"] }));
                self.call("POST", &format!("/api/v1/domains/{id}/move"), &admin, body)
                    .await;
                "domain.move_in"
            }
            "transfersCheck" => {
                let transfer = self.transfer().await;
                let record = &transfer["record"];
                self.app.dns.set(
                    record["name"].as_str().unwrap(),
                    DnsRecordType::Txt,
                    &[record["expected"][0].as_str().unwrap()],
                );
                let id = transfer["id"].as_str().unwrap();
                let path = format!("/api/v1/projects/{project}/transfers/{id}/check");
                let checked = self.call("POST", &path, &owner, None).await;
                assert!(checked["domain"].is_object(), "{checked}");
                "domain.move_in"
            }
            "transfersCancel" => {
                let transfer = self.transfer().await;
                let id = transfer["id"].as_str().unwrap();
                let path = format!("/api/v1/projects/{project}/transfers/{id}");
                self.call("DELETE", &path, &owner, None).await;
                "transfer.cancel"
            }
            "rulesCreate" => {
                let id = self.domain("new.example").await;
                self.rule(&id, "exact", "/old").await;
                "rule.create"
            }
            "rulesUpdate" => {
                let id = self.domain("new.example").await;
                let rule = self.rule(&id, "exact", "/old").await;
                let path = format!("/api/v1/domains/{id}/rules/{rule}");
                let body = Some(json!({ "target": "https://target.example/changed" }));
                self.call("PATCH", &path, &owner, body).await;
                "rule.update"
            }
            "rulesDelete" => {
                let id = self.domain("new.example").await;
                let rule = self.rule(&id, "exact", "/old").await;
                let path = format!("/api/v1/domains/{id}/rules/{rule}");
                self.call("DELETE", &path, &owner, None).await;
                "rule.delete"
            }
            "rulesOrder" => {
                let id = self.domain("new.example").await;
                let first = self.rule(&id, "regex", "^/a").await;
                let second = self.rule(&id, "regex", "^/b").await;
                let path = format!("/api/v1/domains/{id}/rules/order");
                let body = Some(json!({ "rule_ids": [second, first] }));
                self.call("PUT", &path, &owner, body).await;
                "rule.reorder"
            }
            "rulesReplace" => {
                let id = self.domain("new.example").await;
                let rules = [
                    json!({ "kind": "exact", "source": "/only", "target": "https://target.example/only" }),
                ];
                let body = Some(json!({ "rules": rules }));
                self.call("PUT", &format!("/api/v1/domains/{id}/rules"), &owner, body)
                    .await;
                "rule.replace"
            }
            "adminSettingsUpdate" => {
                let body = Some(json!({ "public_ipv4": "203.0.113.10" }));
                self.call("PATCH", "/api/v1/admin/settings", &admin, body)
                    .await;
                "settings.update"
            }
            other => panic!("write route {other} has no case here: add one that calls it"),
        }
    }
}

#[tokio::test]
async fn every_write_route_writes_an_audit_entry() {
    let writes = routes::ALL
        .iter()
        .filter(|route| route.method != Method::Get && !EXEMPT.contains(&route.operation_id));
    for route in writes {
        let mut world = World::new().await;
        let before = world.app.audit_actions().await.len();
        let action = world.write(route.operation_id).await;
        let actions = world.app.audit_actions().await;
        assert!(
            actions[before..].contains(&action.to_owned()),
            "{}: expected {action} among {:?}",
            route.operation_id,
            &actions[before..]
        );
    }
}

#[tokio::test]
async fn the_logs_read_back_newest_first_in_pages() {
    let world = World::new().await;
    for name in ["One", "Two", "Three"] {
        let path = format!("/api/v1/projects/{}", world.project);
        world
            .call("PATCH", &path, &world.owner, Some(json!({ "name": name })))
            .await;
    }
    let path = format!("/api/v1/projects/{}/audit?limit=2", world.project);
    let first = world.call("GET", &path, &world.owner, None).await;
    assert_eq!(first["items"][0]["after"], json!({ "name": "Three" }));
    assert_eq!(first["items"][0]["actor"]["kind"], "user");
    assert_eq!(first["items"][1]["after"], json!({ "name": "Two" }));
    let cursor = first["next_cursor"].as_str().unwrap();
    let second = world
        .call(
            "GET",
            &format!("{path}&cursor={cursor}"),
            &world.owner,
            None,
        )
        .await;
    assert_eq!(second["items"][0]["after"], json!({ "name": "One" }));
    assert_eq!(second["next_cursor"], Value::Null);

    // The first admin's invite came from the host and belongs to no project.
    let instance = world
        .call("GET", "/api/v1/admin/audit", &world.admin, None)
        .await;
    let oldest = instance["items"].as_array().unwrap().last().unwrap();
    assert_eq!(oldest["action"], "invite.create");
    assert_eq!(
        oldest["actor"],
        json!({ "kind": "cli", "id": null, "name": "apexssl invite" })
    );

    let bad = world
        .app
        .call("GET", &format!("{path}&cursor=nope"), &world.owner, None)
        .await;
    assert_eq!((bad.status, bad.code()), (400, "bad_request"));
}
