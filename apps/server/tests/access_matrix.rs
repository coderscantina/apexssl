//! Every row of `fixtures/access/matrix.csv`, each against a freshly seeded database.
//!
//! Skipped: the rows of the three stats calls, whose routes milestone 02 has not built yet.

mod common;

use std::collections::HashMap;
use std::sync::Arc;

use common::{App, Auth};
use serde_json::{Value, json};
use tokio::sync::Semaphore;
use uuid::Uuid;

const MATRIX: &str = include_str!("../../../fixtures/access/matrix.csv");
const BODIES: &str = include_str!("../../../fixtures/access/bodies.json");

/// Calls whose routes are not built yet.
const NOT_BUILT: &[&str] = &["stats.domain", "stats.rule", "stats.unmatched"];

#[derive(Debug, Clone)]
struct Row {
    call: String,
    method: String,
    path: String,
    principal: String,
    status: u16,
    required_role: String,
}

#[tokio::test(flavor = "multi_thread")]
async fn every_row_of_the_access_matrix_answers_as_expected() {
    let bodies: HashMap<String, Value> = serde_json::from_str(BODIES).unwrap();
    let rows: Vec<Row> = MATRIX
        .lines()
        .skip(1)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let fields = csv_fields(line);
            Row {
                call: fields[1].clone(),
                method: fields[2].clone(),
                path: fields[3].clone(),
                principal: fields[4].clone(),
                status: fields[5].parse().unwrap(),
                required_role: fields[6].clone(),
            }
        })
        .filter(|row| !NOT_BUILT.contains(&row.call.as_str()))
        .collect();
    assert_eq!(rows.len(), 9 * 47, "47 of the 50 calls have routes");

    let limit = Arc::new(Semaphore::new(8));
    let mut runs = tokio::task::JoinSet::new();
    for row in rows {
        let body = bodies.get(&row.call).cloned();
        let limit = limit.clone();
        runs.spawn(async move {
            let _permit = limit.acquire().await.unwrap();
            run(row, body).await
        });
    }
    let mut failures = Vec::new();
    while let Some(result) = runs.join_next().await {
        if let Err(failure) = result.unwrap() {
            failures.push(failure);
        }
    }
    failures.sort();
    assert!(
        failures.is_empty(),
        "{} rows failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

async fn run(row: Row, body: Option<Value>) -> Result<(), String> {
    let app = App::new().await;
    let seed = Seed::new(&app).await;
    let path = seed.fill(&row.path);
    let body = body.map(|body| serde_json::from_str(&seed.fill(&body.to_string())).unwrap());
    let auth = seed.principals[row.principal.as_str()].clone();
    let answer = app.call(&row.method, &path, &auth, body).await;

    let expected_code = match row.status {
        401 => Some("unauthenticated"),
        403 => Some("forbidden"),
        404 => Some("not_found"),
        _ => None,
    };
    let role = answer.body["error"]["required_role"].as_str().unwrap_or("");
    let ok = answer.status == row.status
        && expected_code.is_none_or(|code| answer.code() == code)
        && role == row.required_role;
    if ok {
        Ok(())
    } else {
        Err(format!(
            "{} {} as {}: expected {} {}, got {} {}",
            row.method,
            row.path,
            row.principal,
            row.status,
            row.required_role,
            answer.status,
            answer.body
        ))
    }
}

/// The seed of `fixtures/access/README.md`.
struct Seed {
    ids: HashMap<&'static str, Uuid>,
    principals: HashMap<&'static str, Auth>,
}

impl Seed {
    async fn new(app: &App) -> Self {
        let project_a = app.project("Project A").await;
        let project_b = app.project("Project B").await;
        let mut principals = HashMap::new();
        for role in ["viewer", "editor", "owner"] {
            let user = app.user(&format!("{role}@example.com"), false).await;
            app.member(project_a, user.id, role).await;
            principals.insert(role, user.auth);
        }
        principals.insert("admin", app.user("admin@example.com", true).await.auth);
        let non_member = app.user("non-member@example.com", false).await;
        app.member(project_b, non_member.id, "owner").await;
        principals.insert("non-member", non_member.auth);
        principals.insert("unauthenticated", Auth::None);
        principals.insert("token-editor", app.token(project_a, "editor").await.1);
        principals.insert("token-viewer", app.token(project_a, "viewer").await.1);
        principals.insert(
            "token-of-other-project",
            app.token(project_b, "editor").await.1,
        );

        let spare = app.user("spare@example.com", false).await;
        app.member(project_a, spare.id, "viewer").await;
        let (spare_token, _) = app.token(project_a, "editor").await;
        let project_invite = invite(app, Some(project_a), "viewer").await;
        let admin_invite = invite(app, None, "admin").await;

        let admin = &principals["admin"];
        let domain = add_domain(app, admin, project_a, "seeded.example").await["domain"]["id"]
            .as_str()
            .unwrap()
            .parse()
            .unwrap();
        sqlx::query("UPDATE domains SET state = 'active' WHERE id = ?")
            .bind(domain)
            .execute(&app.state.db)
            .await
            .unwrap();
        app.state.live.refresh(&app.state.db, domain).await.unwrap();
        let mut rules = Vec::new();
        for (kind, source) in [("exact", "/old"), ("regex", "^/one"), ("regex", "^/two")] {
            let body =
                json!({ "kind": kind, "source": source, "target": "https://target.example/new" });
            let path = format!("/api/v1/domains/{domain}/rules");
            let rule = app.call("POST", &path, admin, Some(body)).await.expect(201);
            rules.push(rule["id"].as_str().unwrap().parse().unwrap());
        }
        add_domain(app, admin, project_b, "held.example").await;
        let transfer = add_domain(app, admin, project_a, "held.example").await["transfer"]["id"]
            .as_str()
            .unwrap()
            .parse()
            .unwrap();

        let ids = HashMap::from([
            ("project_id", project_a),
            ("other_project_id", project_b),
            ("domain_id", domain),
            ("rule_id", rules[0]),
            ("regex_rule_1_id", rules[1]),
            ("regex_rule_2_id", rules[2]),
            ("transfer_id", transfer),
            ("user_id", spare.id),
            ("token_id", spare_token),
            ("project_invite_id", project_invite),
            ("admin_invite_id", admin_invite),
        ]);
        Self { ids, principals }
    }

    /// Replaces the `{...}` parameters. `{invite_id}` depends on the path, as the README says.
    fn fill(&self, text: &str) -> String {
        let invite = if text.starts_with("/api/v1/admin/") {
            "admin_invite_id"
        } else {
            "project_invite_id"
        };
        let mut text = text.replace("{invite_id}", &self.ids[invite].to_string());
        for (name, id) in &self.ids {
            text = text.replace(&format!("{{{name}}}"), &id.to_string());
        }
        assert!(
            !text.contains('{') || text.starts_with('{'),
            "unfilled parameter in {text}"
        );
        text
    }
}

/// Adds `name` to `project_id`, or claims it when another project holds it.
async fn add_domain(app: &App, auth: &Auth, project_id: Uuid, name: &str) -> Value {
    let path = format!("/api/v1/projects/{project_id}/domains");
    let body = json!({ "name": name, "default_target": "https://target.example/" });
    app.call("POST", &path, auth, Some(body)).await.expect(201)
}

async fn invite(app: &App, project_id: Option<Uuid>, role: &str) -> Uuid {
    let id = Uuid::now_v7();
    let now = app.state.now();
    sqlx::query(
        "INSERT INTO invites (id, token_hash, project_id, role, created_at, expires_at)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(id.as_bytes().repeat(2))
    .bind(project_id)
    .bind(role)
    .bind(now)
    .bind(now + common::DAY_MS)
    .execute(&app.state.db)
    .await
    .unwrap();
    id
}

/// The fields of one line of RFC 4180 CSV without line breaks inside quotes.
fn csv_fields(line: &str) -> Vec<String> {
    let mut fields = vec![String::new()];
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, quoted) {
            ('"', true) if chars.peek() == Some(&'"') => {
                chars.next();
                fields.last_mut().unwrap().push('"');
            }
            ('"', _) => quoted = !quoted,
            (',', false) => fields.push(String::new()),
            (c, _) => fields.last_mut().unwrap().push(c),
        }
    }
    fields
}
