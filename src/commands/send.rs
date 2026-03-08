use anyhow::Result;

use crate::config::Config;
use crate::discord::client::{DiscordClient, HttpClient};
use crate::discord::types::BotMessagePayload;

pub async fn run(channel: Option<u64>, message: &str) -> Result<()> {
    let config = Config::load()?;
    let bot = config.bot()?;

    let channel_id = channel
        .or(bot.default_channel)
        .ok_or_else(|| anyhow::anyhow!("No channel specified and no default_channel configured"))?;

    let client = HttpClient::new(Some(bot.token.clone()));

    let payload = BotMessagePayload {
        content: Some(message.to_string()),
        embeds: vec![],
    };

    client.send_message(channel_id, &payload).await?;
    println!("Message sent to channel {channel_id}.");
    Ok(())
}
