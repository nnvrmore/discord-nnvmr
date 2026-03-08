use anyhow::Result;

use crate::config::Config;
use crate::discord::client::{DiscordClient, HttpClient};
use crate::discord::types::{Embed, WebhookPayload};

pub async fn run(message: &str, embed: bool, title: Option<&str>) -> Result<()> {
    let config = Config::load()?;
    let wh = config.webhook()?;
    let client = HttpClient::new(None);

    let payload = if embed {
        WebhookPayload {
            content: None,
            username: wh.username.clone(),
            embeds: vec![Embed {
                title: title.map(String::from),
                description: Some(message.to_string()),
                color: Some(0x3498DB),
                ..Default::default()
            }],
        }
    } else {
        WebhookPayload {
            content: Some(message.to_string()),
            username: wh.username.clone(),
            embeds: vec![],
        }
    };

    client.post_webhook(&wh.url, &payload).await?;
    println!("Message sent.");
    Ok(())
}
