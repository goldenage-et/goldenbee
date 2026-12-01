use anyhow::bail;
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "goldenbee-worker",
    version,
    about = "Goldenbee Worker process and local CLI"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Join a Gateway with a one-time invite link.
    Join {
        /// Invite URL from the Gateway web UI.
        link: String,
    },
    /// Run the Worker in the foreground.
    Up,
    /// Show local Worker status.
    Status,
    /// Check local configuration and provider health.
    Doctor,
    /// Manage the Worker provider catalog.
    Provider {
        #[command(subcommand)]
        command: ProviderCommand,
    },
}

#[derive(Debug, Subcommand)]
enum ProviderCommand {
    /// Reload the provider file atomically.
    Reload,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Join { link: _ } => {
            bail!("worker join is not implemented yet")
        }
        Command::Up => bail!("worker runtime is not implemented yet"),
        Command::Status => bail!("worker status is not implemented yet"),
        Command::Doctor => bail!("worker doctor is not implemented yet"),
        Command::Provider {
            command: ProviderCommand::Reload,
        } => bail!("provider reload is not implemented yet"),
    }
}
