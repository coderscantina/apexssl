//! The four listeners of the service: admin, redirect, internal and Caddy's log.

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
use crate::state::{AppState, Services};
use crate::{access, audit, domains, identity, projects, redirects, stats, tokens, web};

/// 1 MiB, the request body limit of the API contract. The rule replace route sets its own.
const API_BODY_LIMIT: usize = 1 << 20;

/// A server with a migrated database and bound listeners, ready to [`run`](Self::run).
pub struct Server {
    state: AppState,
    admin: TcpListener,
    redirect: TcpListener,
    internal: TcpListener,
    caddy_log: TcpListener,
}

impl Server {
    pub async fn bind(config: Config) -> anyhow::Result<Self> {
        let services = Services::system(&config)?;
        Self::bind_with(config, services).await
    }

    /// [`bind`](Self::bind) with other services, for tests.
    pub async fn bind_with(config: Config, services: Services) -> anyhow::Result<Self> {
        let admin = listen("admin", config.admin_addr).await?;
        let redirect = listen("redirect", config.redirect_addr).await?;
        let internal = listen("internal", config.internal_addr).await?;
        let caddy_log = listen("caddy log", config.caddy_log_addr).await?;
        Ok(Self {
            state: AppState::open(config, services).await?,
            admin,
            redirect,
            internal,
            caddy_log,
        })
    }

    /// The bound admin address, which has the real port when the config asked for port 0.
    pub fn admin_addr(&self) -> std::io::Result<SocketAddr> {
        self.admin.local_addr()
    }

    pub fn redirect_addr(&self) -> std::io::Result<SocketAddr> {
        self.redirect.local_addr()
    }

    pub fn internal_addr(&self) -> std::io::Result<SocketAddr> {
        self.internal.local_addr()
    }

    pub fn caddy_log_addr(&self) -> std::io::Result<SocketAddr> {
        self.caddy_log.local_addr()
    }

    /// The shared state, for tests that drive the lifecycle directly.
    pub fn state(&self) -> AppState {
        self.state.clone()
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
            caddy_log = %self.caddy_log.local_addr()?,
            version = env!("APEXSSL_VERSION"),
            "apexssl listening"
        );
        let worker = tokio::spawn(domains::lifecycle::run(self.state.clone(), stopped.clone()));
        let flusher = tokio::spawn(stats::run(self.state.clone(), stopped.clone()));
        let caddy_log = tokio::spawn(domains::caddy_log::serve(
            self.caddy_log,
            self.state.clone(),
            stopped.clone(),
        ));
        let redirect =
            redirects::listener::serve(self.redirect, self.state.clone(), stopped.clone());
        let (served, ()) = tokio::join!(
            async {
                tokio::try_join!(
                    serve(self.admin, admin_router(self.state.clone())),
                    serve(self.internal, domains::ask::router(self.state.clone())),
                )
            },
            redirect,
        );
        served?;
        worker.await?;
        flusher.await?;
        caddy_log.await?;
        // The redirect listener has drained, so this flush holds every counted hit.
        stats::flush(&self.state).await;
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

/// The admin listener: health, the JSON API under `/api/v1`, and the admin UI when
/// `APEXSSL_WEB_DIR` is set.
pub fn admin_router(state: AppState) -> Router {
    let api = Router::new()
        .merge(identity::routes())
        .merge(projects::routes())
        .merge(tokens::routes())
        .merge(audit::routes())
        .merge(domains::routes())
        .merge(redirects::routes())
        .merge(stats::routes())
        .layer(middleware::from_fn_with_state(
            state.clone(),
            access::guard_writes,
        ))
        .layer(DefaultBodyLimit::max(API_BODY_LIMIT));
    let router = Router::new()
        .route(routes::HEALTH.path, get(health))
        .merge(api);
    let router = match &state.config.web_dir {
        Some(dir) => router.fallback_service(web::router(dir)),
        None => router.fallback(not_found),
    };
    router.with_state(state)
}

/// 404, with the API's error body below `/api/`.
async fn not_found(uri: Uri) -> Response {
    if uri.path().starts_with("/api/") {
        access::ApiError::not_found().into_response()
    } else {
        StatusCode::NOT_FOUND.into_response()
    }
}

async fn health() -> Json<Health> {
    Json(Health {
        status: HealthStatus::Ok,
        version: env!("APEXSSL_VERSION").to_owned(),
    })
}
