use std::path::PathBuf;

use anyhow::{Context, bail};
use apexssl_server::audit::Actor;
use apexssl_server::config::Config;
use apexssl_server::server::Server;
use apexssl_server::state::{AppState, Services, system_clock};
use apexssl_server::{db, identity, import, redirects};
use clap::{Args, Parser, Subcommand};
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
    /// Imports domains and rules from another redirect setup.
    #[command(subcommand)]
    Import(ImportFrom),
    /// Writes a consistent copy of the database to a new file. Safe while `serve` runs.
    Backup {
        /// The file to write. The command refuses to overwrite it.
        file: PathBuf,
        #[command(flatten)]
        data: DataDir,
    },
    /// Writes a domain's default and rules as CSV, the format `PUT .../rules` takes.
    Export {
        /// The domain's name.
        domain: String,
        /// Write to this file instead of stdout.
        #[arg(long)]
        out: Option<PathBuf>,
        #[command(flatten)]
        data: DataDir,
    },
}

#[derive(Subcommand)]
enum ImportFrom {
    /// Reads the `*.conf` server blocks of an nginx redirect directory and the files they
    /// include. Each domain is saved on its own: a new one is added in `pending_dns`, an
    /// existing one of the project gets its default and rules replaced. Running it again
    /// changes nothing. Exits with 1 when a domain was refused. A running `apexssl serve`
    /// answers with the result after its next start.
    Nginx {
        /// The directory, such as `/etc/nginx/conf.d/redirects`, or one file.
        dir: PathBuf,
        /// The project the domains go into, by id or name.
        #[arg(long)]
        project: String,
        /// Print what would change without writing.
        #[arg(long)]
        dry_run: bool,
        /// The admin origin `serve` uses. Its host is refused as a domain.
        #[arg(long, env = "APEXSSL_PUBLIC_URL")]
        public_url: String,
        #[command(flatten)]
        data: DataDir,
    },
}

/// Where the database is, for commands that need nothing else of `serve`'s settings.
#[derive(Args)]
struct DataDir {
    /// Directory holding the SQLite database.
    #[arg(long, env = "APEXSSL_DATA_DIR", default_value = "data")]
    data_dir: PathBuf,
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
        Command::Import(ImportFrom::Nginx {
            dir,
            project,
            dry_run,
            public_url,
            data,
        }) => {
            let mut parsed =
                import::nginx::read(&dir).with_context(|| format!("read {}", dir.display()))?;
            parsed.refuse_admin_host(&public_url);
            let pool = db::open(&data.data_dir).await?;
            let project_id = import::find_project(&pool, &project).await?;
            let actor = Actor::cli("apexssl import nginx");
            let mut out = std::io::stdout().lock();
            let summary = import::write(
                &pool,
                project_id,
                &parsed,
                dry_run,
                &actor,
                system_clock()(),
                &mut out,
            )
            .await?;
            let written = if dry_run {
                "dry run, nothing written"
            } else {
                "written"
            };
            eprintln!(
                "{} new, {} changed, {} unchanged, {} refused: {written}",
                summary.new, summary.changed, summary.unchanged, summary.refused
            );
            if summary.refused > 0 {
                std::process::exit(1);
            }
            Ok(())
        }
        Command::Backup { file, data } => {
            let pool = db::open(&data.data_dir).await?;
            db::backup(&pool, &file).await?;
            eprintln!("wrote {}", file.display());
            Ok(())
        }
        Command::Export { domain, out, data } => {
            let pool = db::open(&data.data_dir).await?;
            let Some(csv) = redirects::csv::export_named(&pool, &domain).await? else {
                bail!("no domain {domain}");
            };
            match out {
                Some(path) => std::fs::write(&path, csv)
                    .with_context(|| format!("write {}", path.display()))?,
                None => {
                    use std::io::Write;
                    match std::io::stdout().lock().write_all(csv.as_bytes()) {
                        Err(error) if error.kind() != std::io::ErrorKind::BrokenPipe => {
                            return Err(error.into());
                        }
                        _ => {}
                    }
                }
            }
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
