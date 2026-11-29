use apexssl_server::config::Config;
use apexssl_server::db;
use apexssl_server::server::Server;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::oneshot;

#[tokio::test]
async fn starts_on_an_empty_data_dir_and_reports_health() {
    let temp = tempfile::tempdir().unwrap();
    let data_dir = temp.path().join("data");
    let any_port = "127.0.0.1:0".parse().unwrap();
    let server = Server::bind(Config {
        data_dir: data_dir.clone(),
        public_url: "https://admin.apexssl.test".into(),
        allow_http_localhost: false,
        admin_addr: any_port,
        redirect_addr: any_port,
        internal_addr: any_port,
        caddy_log_addr: any_port,
        caddy_tls_addr: any_port,
        dns_resolvers: vec!["1.1.1.1".parse().unwrap()],
        invite_ttl_days: 7,
        recovery_ttl_hours: 24,
        web_dir: None,
    })
    .await
    .unwrap();
    let addr = server.admin_addr().unwrap();
    let (stop, stopped) = oneshot::channel::<()>();
    let running = tokio::spawn(server.run(async {
        let _ = stopped.await;
    }));

    let mut stream = TcpStream::connect(addr).await.unwrap();
    stream
        .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .await
        .unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).await.unwrap();

    let (head, body) = response.split_once("\r\n\r\n").unwrap();
    assert!(head.starts_with("HTTP/1.1 200"), "{head}");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(body).unwrap(),
        serde_json::json!({ "status": "ok", "version": env!("APEXSSL_VERSION") })
    );

    stop.send(()).unwrap();
    running.await.unwrap().unwrap();

    let pool = db::open(&data_dir).await.unwrap();
    let instances: i64 = sqlx::query_scalar("SELECT count(*) FROM instance")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(instances, 1);
}
