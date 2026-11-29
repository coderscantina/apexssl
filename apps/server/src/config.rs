//! Runtime settings, from command-line flags or `APEXSSL_*` environment variables.

use std::net::SocketAddr;
use std::path::PathBuf;

use clap::Args;

/// Settings of `apexssl serve`.
#[derive(Debug, Clone, Args)]
pub struct Config {
    /// Directory holding the SQLite database. Created if missing.
    #[arg(long, env = "APEXSSL_DATA_DIR", default_value = "data")]
    pub data_dir: PathBuf,

    /// Public URL of the admin UI, e.g. `https://redirects.example.com`.
    #[arg(long, env = "APEXSSL_PUBLIC_URL")]
    pub public_url: Option<String>,

    /// Address of the admin UI and API listener.
    #[arg(long, env = "APEXSSL_ADMIN_ADDR", default_value = "127.0.0.1:8080")]
    pub admin_addr: SocketAddr,

    /// Address of the redirect listener Caddy proxies domains to.
    #[arg(long, env = "APEXSSL_REDIRECT_ADDR", default_value = "127.0.0.1:8081")]
    pub redirect_addr: SocketAddr,

    /// Address of the internal listener for Caddy's ask requests. Keep it on localhost.
    #[arg(long, env = "APEXSSL_INTERNAL_ADDR", default_value = "127.0.0.1:8082")]
    pub internal_addr: SocketAddr,

    /// Directory of the built admin UI.
    #[arg(long, env = "APEXSSL_WEB_DIR")]
    pub web_dir: Option<PathBuf>,
}
