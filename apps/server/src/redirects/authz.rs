//! Access to domains: the project that holds a domain decides who may act on it.

use apexssl_protocol::AccessRole;
use uuid::Uuid;

use crate::access::{ApiError, Principal};
use crate::redirects::store;
use crate::state::AppState;

/// Checks that `principal` holds `need` in the project of `domain_id`, and returns that
/// project. 404 when the domain does not exist or its project is not visible, then 403. The
/// `Principal` extractor answered 401 before this runs.
pub async fn require_domain(
    state: &AppState,
    principal: &Principal,
    domain_id: Uuid,
    need: AccessRole,
) -> Result<Uuid, ApiError> {
    let project_id = store::project_of(&state.db, domain_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    principal.require(&state.db, project_id, need).await?;
    Ok(project_id)
}

/// The projects whose domains `principal` sees: None for an admin, who sees every project.
pub async fn visible_projects(
    state: &AppState,
    principal: &Principal,
) -> Result<Option<Vec<Uuid>>, ApiError> {
    match principal {
        Principal::Token(token) => Ok(Some(vec![token.project_id])),
        Principal::User(user) if user.is_admin => Ok(None),
        Principal::User(user) => {
            let projects =
                sqlx::query_scalar("SELECT project_id FROM memberships WHERE user_id = ?")
                    .bind(user.id)
                    .fetch_all(&state.db)
                    .await?;
            Ok(Some(projects))
        }
    }
}
