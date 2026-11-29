//! The three listeners of the service: admin, redirect and internal.

use std::future::IntoFuture;
use std::net::SocketAddr;

use anyhow::Context;
use apexssl_protocol::{Health, HealthStatus, routes};
use axum::extract::DefaultBodyLimit;
use axum::http::{StatusCode, Uri};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use tokio::net::TcpListener;
use tokio::sync::watch;

use crate::config::Config;
use crate::state::{self, AppState};
use crate::{access, audit, identity, projects, tokens};

/// A server with a migrated database and bound listeners, ready to [`run`](Self::run).
pub struct Server {
    state: AppState,
    admin: TcpListener,
    redirect: TcpListener,
    internal: TcpListener,
}

impl Server {
    pub async fn bind(config: Config) -> anyhow::Result<Self> {
        let state = AppState::open(config.clone(), state::system_clock()).await?;
        let admin = listen("admin", config.admin_addr).await?;
        let redirect = listen("redirect", config.redirect_addr).await?;
        let internal = listen("internal", config.internal_addr).await?;
        Ok(Self {
            state,
            admin,
            redirect,
            internal,
        })
    }

    /// The bound admin address, which has the real port when the config asked for port 0.
    pub fn admin_addr(&self) -> std::io::Result<SocketAddr> {
        self.admin.local_addr()
    }

    /// Serves until `shutdown` completes, lets open requests finish and closes the database.
    pub async fn run(
        self,
        shutdown: impl Future<Output = ()> + Send + 'static,
    ) -> anyhow::Result<()> {
        let (stop, stopped) = watch::channel(false);
        tokio::spawn(async move {
            shutdown.await;
            let _ = stop.send(true);
        });
        let serve = |listener, router| {
            let mut stopped = stopped.clone();
            axum::serve(listener, router)
                .with_graceful_shutdown(async move {
                    let _ = stopped.wait_for(|stop| *stop).await;
                })
                .into_future()
        };

        tracing::info!(
            admin = %self.admin.local_addr()?,
            redirect = %self.redirect.local_addr()?,
            internal = %self.internal.local_addr()?,
            version = env!("APEXSSL_VERSION"),
            "apexssl listening"
        );
        tokio::try_join!(
            serve(self.admin, admin_router(self.state.clone())),
            serve(self.redirect, unavailable_router()),
            serve(self.internal, unavailable_router()),
        )?;
        self.state.db.close().await;
        tracing::info!("stopped");
        Ok(())
    }
}

async fn listen(name: &str, addr: SocketAddr) -> anyhow::Result<TcpListener> {
    TcpListener::bind(addr)
        .await
        .with_context(|| format!("bind the {name} listener to {addr}"))
}

/// The admin listener: health, and the JSON API under `/api/v1`.
pub fn admin_router(state: AppState) -> Router {
    let api = Router::new()
        .merge(identity::routes())
        .merge(projects::routes())
        .merge(tokens::routes())
        .merge(audit::routes())
        .layer(middleware::from_fn_with_state(
            state.clone(),
            access::guard_writes,
        ))
        .layer(DefaultBodyLimit::max(API_BODY_LIMIT));
    Router::new()
        .route(routes::HEALTH.path, get(health))
        .merge(api)
        .fallback(not_found)
        .with_state(state)
}

/// 404, with the API's error body below `/api/`.
async fn not_found(uri: Uri) -> Response {
    if uri.path().starts_with("/api/") {
        access::ApiError::not_found().into_response()
    } else {
        StatusCode::NOT_FOUND.into_response()
    }
}

/// 1 MiB, the request body limit of the API contract.
const API_BODY_LIMIT: usize = 1 << 20;

/// Stub for the redirect and internal listeners: they hold their addresses and answer 503
/// to every request.
fn unavailable_router() -> Router {
    Router::new().fallback(async || StatusCode::SERVICE_UNAVAILABLE)
}

async fn health() -> Json<Health> {
    Json(Health {
        status: HealthStatus::Ok,
        version: env!("APEXSSL_VERSION").to_owned(),
    })
}
