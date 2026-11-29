//! Importers for the CLI. [`nginx`] reads nginx redirect configs, [`write`] saves the result
//! through the same store functions as the domain and rule routes. The CSV form of a rule set
//! lives with those routes in [`crate::redirects::csv`].

pub mod nginx;

use std::io::Write;

use anyhow::{Context, bail};
use apexssl_engine::DomainRecord;
use apexssl_protocol::{RuleInput, RuleSetDefault};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::audit::Actor;
use crate::domains::api as domains;
use crate::redirects::rules::{self, MAX_RULES, wire_kind};
use crate::redirects::store;

/// What [`write`] did, or with a dry run would do.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub new: usize,
    pub changed: usize,
    pub unchanged: usize,
    /// Refused by the importer or by the store.
    pub refused: usize,
}

/// The id of the project with this id or name.
pub async fn find_project(db: &SqlitePool, id_or_name: &str) -> anyhow::Result<Uuid> {
    let ids: Vec<Uuid> = match Uuid::try_parse(id_or_name) {
        Ok(id) => {
            sqlx::query_scalar("SELECT id FROM projects WHERE id = ?")
                .bind(id)
                .fetch_all(db)
                .await?
        }
        Err(_) => {
            sqlx::query_scalar("SELECT id FROM projects WHERE name = ?")
                .bind(id_or_name)
                .fetch_all(db)
                .await?
        }
    };
    match ids[..] {
        [id] => Ok(id),
        [] => bail!("no project {id_or_name}"),
        _ => bail!("several projects are named {id_or_name}, pass the id"),
    }
}

/// Saves each imported domain into `project_id` in its own transaction, as `actor`: a new
/// domain is added in `pending_dns`, an existing one of the project gets its default and rule
/// set replaced. A domain that would not change writes nothing. Prints one line per domain,
/// the refusals and the notes to `out`.
pub async fn write(
    db: &SqlitePool,
    project_id: Uuid,
    import: &nginx::Import,
    dry_run: bool,
    actor: &Actor,
    now: i64,
    out: &mut dyn Write,
) -> anyhow::Result<Summary> {
    let mut summary = Summary::default();
    for domain in &import.domains {
        let record = &domain.record;
        let label = if record.include_www {
            format!("{} (and www)", record.name)
        } else {
            record.name.clone()
        };
        match save(db, project_id, record, dry_run, actor, now).await? {
            Saved::Refused(reason) => {
                summary.refused += 1;
                writeln!(out, "{label}: refused\n  {}: {reason}", domain.at)?;
            }
            Saved::New(rules) => {
                summary.new += 1;
                writeln!(out, "{label}: new, {rules} rules")?;
            }
            Saved::Replaced(result)
                if result.added + result.changed + result.removed == 0
                    && !result.default_changed =>
            {
                summary.unchanged += 1;
                writeln!(out, "{label}: unchanged")?;
            }
            Saved::Replaced(result) => {
                summary.changed += 1;
                let default = if result.default_changed {
                    ", default changed"
                } else {
                    ""
                };
                writeln!(
                    out,
                    "{label}: {} rules added, {} changed, {} removed, {} unchanged{default}",
                    result.added, result.changed, result.removed, result.unchanged
                )?;
            }
        }
    }
    for refused in &import.refused {
        summary.refused += 1;
        writeln!(out, "{}: refused", refused.name)?;
        for problem in &refused.problems {
            writeln!(out, "  {problem}")?;
        }
    }
    for note in &import.notes {
        writeln!(out, "note: {note}")?;
    }
    Ok(summary)
}

enum Saved {
    Refused(String),
    /// With its rule count.
    New(usize),
    Replaced(apexssl_protocol::ReplaceResult),
}

async fn save(
    db: &SqlitePool,
    project_id: Uuid,
    imported: &DomainRecord,
    dry_run: bool,
    actor: &Actor,
    now: i64,
) -> anyhow::Result<Saved> {
    if imported.rules.len() > MAX_RULES {
        return Ok(Saved::Refused(format!(
            "{} rules, a domain holds at most {MAX_RULES}",
            imported.rules.len()
        )));
    }
    let mut tx = store::begin_write(db).await?;
    let holder: Option<(Uuid, Uuid)> =
        sqlx::query_as("SELECT id, project_id FROM domains WHERE name = ?")
            .bind(&imported.name)
            .fetch_optional(&mut *tx)
            .await?;
    let (before, new) = match holder {
        Some((_, holder)) if holder != project_id => {
            return Ok(Saved::Refused(
                "another project holds this domain, import into that project or move it".into(),
            ));
        }
        Some((id, _)) => {
            let stored = store::load(&mut tx, id).await?.context("the domain row")?;
            if stored.record.include_www != imported.include_www {
                let www = if imported.include_www { "on" } else { "off" };
                return Ok(Saved::Refused(format!(
                    "the import has www {www}, the stored domain not: change it in the domain's settings first"
                )));
            }
            (stored.record, false)
        }
        None => {
            if domains::www_conflict(&mut tx, &imported.name, imported.include_www, None).await? {
                return Ok(Saved::Refused(domains::conflict_error().to_string()));
            }
            let record = DomainRecord {
                id: Uuid::now_v7(),
                rules: Vec::new(),
                ..imported.clone()
            };
            (record, true)
        }
    };

    let default = RuleSetDefault {
        target: imported.default_target.clone(),
        status: imported.default_status,
        keep_path: imported.default_keep_path,
        keep_query: imported.default_keep_query,
    };
    let inputs: Vec<RuleInput> = imported
        .rules
        .iter()
        .map(|rule| RuleInput {
            kind: wire_kind(rule.kind),
            source: rule.source.clone(),
            target: rule.target.clone(),
            status: Some(rule.status),
            keep_query: Some(rule.keep_query),
            enabled: Some(rule.enabled),
        })
        .collect();
    let plan = rules::plan_replace(&before, Some(&default), &inputs, dry_run);
    if let Some(error) = plan.errors.first() {
        return Ok(Saved::Refused(format!("{}: {}", error.field, error.code)));
    }
    if !dry_run {
        if new {
            domains::insert(&mut tx, project_id, &before, None, actor, now).await?;
        }
        if !plan.changes_nothing(&before) {
            rules::apply_replace(&mut tx, project_id, &before, &plan, actor, now).await?;
        }
        tx.commit().await?;
    }
    Ok(if new {
        Saved::New(plan.after.rules.len())
    } else {
        Saved::Replaced(plan.result)
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::db;

    #[tokio::test]
    async fn writes_the_fixture_once_as_the_cli_and_then_changes_nothing() {
        let temp = tempfile::tempdir().unwrap();
        let pool = db::open(temp.path()).await.unwrap();
        let project = Uuid::now_v7();
        sqlx::query("INSERT INTO projects (id, name, created_at) VALUES (?, 'ops02', 0)")
            .bind(project)
            .execute(&pool)
            .await
            .unwrap();
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/ops02/redirects");
        let mut import = nginx::read(&fixture).unwrap();
        let actor = Actor::cli("apexssl import nginx");
        let mut out = Vec::new();
        let mut run = async |import: &nginx::Import, dry_run| {
            write(&pool, project, import, dry_run, &actor, 1, &mut out)
                .await
                .unwrap()
        };

        let first = run(&import, false).await;
        assert_eq!((first.new, first.refused), (9, 0));
        let again = run(&import, false).await;
        assert_eq!((again.unchanged, again.new, again.changed), (9, 0, 0));
        let entries: Vec<(String, String, i64)> = sqlx::query_as(
            "SELECT actor_kind, action, count(*) FROM audit_log GROUP BY actor_kind, action",
        )
        .fetch_all(&pool)
        .await
        .unwrap();
        let entries: Vec<_> = entries
            .iter()
            .map(|(k, a, n)| (k.as_str(), a.as_str(), *n))
            .collect();
        assert_eq!(
            entries,
            [("cli", "domain.add", 9), ("cli", "rule.replace", 2)]
        );

        let schlafteq = import
            .domains
            .iter_mut()
            .find(|d| d.record.name == "schlafteq.ch")
            .unwrap();
        schlafteq.record.rules[0].target = "https://schlafteq.com/de-ch/neu".into();
        let preview = run(&import, true).await;
        assert_eq!((preview.changed, preview.unchanged), (1, 8));
    }
}
