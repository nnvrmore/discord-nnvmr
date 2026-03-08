use anyhow::Result;

use crate::config::Config;
use crate::discord::client::{DiscordClient, HttpClient};

pub async fn run(channel: Option<u64>, limit: u32) -> Result<()> {
    let config = Config::load()?;
    let bot = config.bot()?;

    let channel_id = channel
        .or(bot.default_channel)
        .ok_or_else(|| anyhow::anyhow!("No channel specified and no default_channel configured"))?;

    let client = HttpClient::new(Some(bot.token.clone()));
    let messages = client.fetch_messages(channel_id, limit).await?;

    if messages.is_empty() {
        println!("No messages found.");
        return Ok(());
    }

    for msg in &messages {
        let bot_tag = if msg.author.bot { " [BOT]" } else { "" };
        println!(
            "[{}] {}{}: {}",
            &msg.timestamp[..19.min(msg.timestamp.len())],
            msg.author.username,
            bot_tag,
            msg.content
        );
    }

    Ok(())
}
