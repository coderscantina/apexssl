use apexssl_server::config::Config;
use apexssl_server::identity;
use apexssl_server::server::Server;
use apexssl_server::state::{AppState, Services};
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
    /// Prints an invite link. On a fresh install this is how the first admin signs up.
    Invite {
        /// Invite an instance admin, the only kind of invite made on the host.
        #[arg(long, required = true)]
        admin: bool,
        #[command(flatten)]
        config: Config,
    },
    /// Prints a recovery link for a user who lost every passkey. It replaces their unused one.
    Recover {
        /// The user's email.
        email: String,
        #[command(flatten)]
        config: Config,
    },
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
        Command::Invite { admin: _, config } => {
            let services = Services::system(&config)?;
            let state = AppState::open(config, services).await?;
            let created = identity::create_admin_invite(&state).await?;
            eprintln!(
                "Open this link to register the admin's passkey. It works once, within {} days:",
                state.config.invite_ttl_days
            );
            println!("{}", created.url);
            Ok(())
        }
        Command::Recover { email, config } => {
            let services = Services::system(&config)?;
            let state = AppState::open(config, services).await?;
            let link = identity::create_recovery_link(&state, &email).await?;
            eprintln!(
                "Open this link to add a passkey for {email}. It works once, within {} hours:",
                state.config.recovery_ttl_hours
            );
            println!("{}", link.url);
            Ok(())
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
