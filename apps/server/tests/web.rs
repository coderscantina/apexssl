//! The admin UI from `APEXSSL_WEB_DIR`: files, `index.html` for client routes, cache headers.

mod common;

use std::sync::Arc;

use apexssl_server::server::admin_router;
use apexssl_server::state::{AppState, Services, system_clock};
use axum::body::Body;
use axum::http::{Request, header};
use tower::ServiceExt;

#[tokio::test]
async fn serves_the_built_ui_and_its_client_routes() {
    let temp = tempfile::tempdir().unwrap();
    let web = temp.path().join("web");
    std::fs::create_dir_all(web.join("assets")).unwrap();
    std::fs::write(web.join("index.html"), "<!doctype html>app").unwrap();
    std::fs::write(web.join("assets/index-abc123.js"), "console.log(1)").unwrap();
    std::fs::write(web.join("favicon.svg"), "<svg/>").unwrap();
    let mut config = common::config(&temp.path().join("data"));
    config.web_dir = Some(web);
    let services = Services {
        clock: system_clock(),
        dns: Arc::new(common::FakeDns::default()),
        certs: Arc::new(common::FakeCerts::default()),
    };
    let router = admin_router(AppState::open(config, services).await.unwrap());

    let get = |method: &str, path: &str| {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::ORIGIN, common::PUBLIC_URL)
            .header("x-apexssl-request", "1")
            .body(Body::empty())
            .unwrap();
        let router = router.clone();
        async move {
            let response = router.oneshot(request).await.unwrap();
            let status = response.status().as_u16();
            let cache = response
                .headers()
                .get(header::CACHE_CONTROL)
                .map(|value| value.to_str().unwrap().to_owned());
            let body = axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap();
            (status, cache, String::from_utf8(body.to_vec()).unwrap())
        }
    };
    let no_cache = Some("no-cache".to_owned());

    for path in ["/", "/projects/abc/domains", "/invite"] {
        assert_eq!(
            get("GET", path).await,
            (200, no_cache.clone(), "<!doctype html>app".into()),
            "{path}"
        );
    }
    assert_eq!(
        get("GET", "/assets/index-abc123.js").await,
        (
            200,
            Some("public, max-age=31536000, immutable".into()),
            "console.log(1)".into()
        )
    );
    assert_eq!(get("GET", "/favicon.svg").await.1, no_cache);
    for path in ["/assets/index-gone.js", "/missing.png"] {
        assert_eq!(get("GET", path).await.0, 404, "{path}");
    }
    assert_eq!(get("POST", "/settings").await.0, 404);
    for method in ["GET", "POST"] {
        let (status, _, body) = get(method, "/api/v1/nothing").await;
        assert_eq!(status, 404);
        assert!(body.contains("\"not_found\""), "{method}: {body}");
    }
    let (status, _, body) = get("GET", "/health").await;
    assert_eq!(status, 200);
    assert!(body.contains("\"ok\""), "{body}");
}
