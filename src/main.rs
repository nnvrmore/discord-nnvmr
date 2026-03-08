mod commands;
mod config;
mod discord;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "discord-nnvmr", about = "Stateless Discord CLI for notifications")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Send messages via Discord webhook
    Webhook {
        #[command(subcommand)]
        action: WebhookAction,
    },
    /// Claude Code hook handler (reads Notification JSON from stdin)
    Hook,
    /// Bot commands (send, read) via Discord REST API
    Bot {
        #[command(subcommand)]
        action: BotAction,
    },
}

#[derive(Subcommand)]
enum WebhookAction {
    /// Send a message via webhook
    Send {
        /// Message content
        message: String,
        /// Send as a rich embed instead of plain text
        #[arg(long)]
        embed: bool,
        /// Embed title (requires --embed)
        #[arg(long)]
        title: Option<String>,
    },
}

#[derive(Subcommand)]
enum BotAction {
    /// Send a message to a channel
    Send {
        /// Channel ID (uses default_channel from config if omitted)
        #[arg(long)]
        channel: Option<u64>,
        /// Message content
        message: String,
    },
    /// Read recent messages from a channel
    Read {
        /// Channel ID (uses default_channel from config if omitted)
        #[arg(long)]
        channel: Option<u64>,
        /// Number of messages to fetch
        #[arg(long, default_value = "10")]
        limit: u32,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Webhook { action } => match action {
            WebhookAction::Send {
                message,
                embed,
                title,
            } => {
                commands::webhook::run(&message, embed, title.as_deref()).await?;
            }
        },
        Command::Hook => {
            commands::hook::run().await;
        }
        Command::Bot { action } => match action {
            BotAction::Send { channel, message } => {
                commands::send::run(channel, &message).await?;
            }
            BotAction::Read { channel, limit } => {
                commands::read::run(channel, limit).await?;
            }
        },
    }

    Ok(())
}
