use apexssl_server::config::Config;
use apexssl_server::server::Server;
use clap::{Parser, Subcommand};
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(
    name = "apexssl",
    version = env!("APEXSSL_VERSION"),
    about = "Self-hosted redirect manager for apex domains"
)]
struct Cli {
    /// Log filter in `tracing` syntax.
    #[arg(
        long,
        global = true,
        env = "APEXSSL_LOG",
        default_value = "info,sqlx=warn"
    )]
    log: EnvFilter,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Serves redirects, the admin UI and its API.
    Serve(Config),
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    tracing_subscriber::fmt()
        .with_env_filter(cli.log)
        .with_writer(std::io::stderr)
        .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stderr()))
        .init();

    match cli.command {
        Command::Serve(config) => {
            // Registered before the listeners bind, so a signal during startup still stops cleanly.
            let shutdown = shutdown_signal()?;
            Server::bind(config).await?.run(shutdown).await
        }
    }
}

/// Completes on Ctrl-C or SIGTERM.
#[cfg(unix)]
fn shutdown_signal() -> std::io::Result<impl Future<Output = ()>> {
    use tokio::signal::unix::{SignalKind, signal};

    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut terminate = signal(SignalKind::terminate())?;
    Ok(async move {
        tokio::select! { _ = interrupt.recv() => {}, _ = terminate.recv() => {} }
    })
}

/// Completes on Ctrl-C.
#[cfg(not(unix))]
fn shutdown_signal() -> std::io::Result<impl Future<Output = ()>> {
    Ok(async {
        let _ = tokio::signal::ctrl_c().await;
    })
}
