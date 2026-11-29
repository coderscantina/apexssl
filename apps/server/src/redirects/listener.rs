//! The redirect listener Caddy proxies every redirect domain to. It answers from the live
//! snapshot and never touches SQLite.

use std::fmt;
use std::time::Duration;

use apexssl_engine::{Outcome, Request};
use bytes::Bytes;
use http_body_util::Empty;
use hyper::body::Incoming;
use hyper::header::{CONTENT_LENGTH, HOST, HeaderValue, LOCATION};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Response, StatusCode};
use hyper_util::rt::TokioIo;
use hyper_util::server::graceful::GracefulShutdown;
use tokio::net::TcpListener;
use tokio::sync::watch;

use crate::state::AppState;
use crate::stats;

/// How long open connections get to finish their request at shutdown.
const DRAIN: Duration = Duration::from_secs(5);

/// Serves until `stopped` turns true.
pub async fn serve(listener: TcpListener, state: AppState, mut stopped: watch::Receiver<bool>) {
    let graceful = GracefulShutdown::new();
    loop {
        let stream = tokio::select! {
            accepted = listener.accept() => match accepted {
                Ok((stream, _)) => stream,
                Err(error) => {
                    tracing::warn!(%error, "accept on the redirect listener");
                    continue;
                }
            },
            _ = stopped.wait_for(|stop| *stop) => break,
        };
        let state = state.clone();
        let service = service_fn(move |request| std::future::ready(answer(&state, &request)));
        let connection = http1::Builder::new().serve_connection(TokioIo::new(stream), service);
        let connection = graceful.watch(connection);
        tokio::spawn(async move {
            // An unknown host ends the connection with an error on purpose.
            let _ = connection.await;
        });
    }
    let _ = tokio::time::timeout(DRAIN, graceful.shutdown()).await;
}

/// The redirect for a request, or an error for an unknown host, which makes hyper close the
/// connection without writing a response.
fn answer(
    state: &AppState,
    request: &hyper::Request<Incoming>,
) -> Result<Response<Empty<Bytes>>, UnknownHost> {
    let host = request
        .headers()
        .get(HOST)
        .and_then(|host| host.to_str().ok())
        .ok_or(UnknownHost)?;
    let uri = request.uri();
    let view = state.live.view();
    let Outcome::Redirect(redirect) = view.resolve(&Request {
        host,
        path: uri.path(),
        query: uri.query(),
    }) else {
        return Err(UnknownHost);
    };
    stats::record(&redirect);

    let mut response = Response::new(Empty::new());
    match HeaderValue::from_str(&redirect.location) {
        Ok(location) => {
            *response.status_mut() =
                StatusCode::from_u16(redirect.status).expect("statuses are 301 to 308");
            response.headers_mut().insert(LOCATION, location);
        }
        // Targets are checked for printable characters at save time, so this does not happen.
        Err(_) => *response.status_mut() = StatusCode::INTERNAL_SERVER_ERROR,
    }
    response
        .headers_mut()
        .insert(CONTENT_LENGTH, HeaderValue::from_static("0"));
    Ok(response)
}

#[derive(Debug)]
struct UnknownHost;

impl fmt::Display for UnknownHost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown host")
    }
}

impl std::error::Error for UnknownHost {}
