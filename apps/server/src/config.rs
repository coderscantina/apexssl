//! Runtime settings, from command-line flags or `APEXSSL_*` environment variables.

use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;

use clap::Args;

/// Settings of `apexssl serve`.
#[derive(Debug, Clone, Args)]
pub struct Config {
    /// Directory holding the SQLite database. Created if missing.
    #[arg(long, env = "APEXSSL_DATA_DIR", default_value = "data")]
    pub data_dir: PathBuf,

    /// Public URL of the admin UI, e.g. `https://redirects.example.com`: an https origin
    /// without a path. Passkeys are bound to its host, so changing it invalidates them all.
    #[arg(long, env = "APEXSSL_PUBLIC_URL")]
    pub public_url: String,

    /// Accept an `http://localhost` public URL. For development and tests only.
    #[arg(long, env = "APEXSSL_ALLOW_HTTP_LOCALHOST")]
    pub allow_http_localhost: bool,

    /// Days an invite link works.
    #[arg(long, env = "APEXSSL_INVITE_TTL_DAYS", default_value_t = 7,
          value_parser = clap::value_parser!(u32).range(1..=90))]
    pub invite_ttl_days: u32,

    /// Hours a recovery link works.
    #[arg(long, env = "APEXSSL_RECOVERY_TTL_HOURS", default_value_t = 24,
          value_parser = clap::value_parser!(u32).range(1..=168))]
    pub recovery_ttl_hours: u32,

    /// Address of the admin UI and API listener.
    #[arg(long, env = "APEXSSL_ADMIN_ADDR", default_value = "127.0.0.1:8080")]
    pub admin_addr: SocketAddr,

    /// Address of the redirect listener Caddy proxies domains to.
    #[arg(long, env = "APEXSSL_REDIRECT_ADDR", default_value = "127.0.0.1:8081")]
    pub redirect_addr: SocketAddr,

    /// Address of the internal listener for Caddy's ask requests. Keep it on localhost.
    #[arg(long, env = "APEXSSL_INTERNAL_ADDR", default_value = "127.0.0.1:8082")]
    pub internal_addr: SocketAddr,

    /// Address of the listener Caddy sends its `tls.obtain` and `tls.renew` log entries to.
    /// Keep it on localhost.
    #[arg(long, env = "APEXSSL_CADDY_LOG_ADDR", default_value = "127.0.0.1:8083")]
    pub caddy_log_addr: SocketAddr,

    /// Where Caddy terminates TLS, for the certificate check's handshake.
    #[arg(long, env = "APEXSSL_CADDY_TLS_ADDR", default_value = "127.0.0.1:443")]
    pub caddy_tls_addr: SocketAddr,

    /// Public resolvers the DNS check asks, comma separated. All of them must agree.
    #[arg(
        long,
        env = "APEXSSL_DNS_RESOLVERS",
        default_value = "1.1.1.1,8.8.8.8",
        value_delimiter = ','
    )]
    pub dns_resolvers: Vec<IpAddr>,

    /// Directory of the built admin UI.
    #[arg(long, env = "APEXSSL_WEB_DIR")]
    pub web_dir: Option<PathBuf>,
}
