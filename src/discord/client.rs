use anyhow::{Context, Result, bail};

use crate::discord::types::{BotMessagePayload, Message, WebhookPayload};

const DISCORD_API_BASE: &str = "https://discord.com/api/v10";

/// Trait for all Discord HTTP operations.
/// Enables mock testing and serves as the seam for Phase 2 egress layer.
pub trait DiscordClient {
    fn post_webhook(
        &self,
        webhook_url: &str,
        payload: &WebhookPayload,
    ) -> impl Future<Output = Result<()>> + Send;

    fn send_message(
        &self,
        channel_id: u64,
        payload: &BotMessagePayload,
    ) -> impl Future<Output = Result<()>> + Send;

    fn fetch_messages(
        &self,
        channel_id: u64,
        limit: u32,
    ) -> impl Future<Output = Result<Vec<Message>>> + Send;
}

/// Production HTTP client backed by reqwest.
pub struct HttpClient {
    client: reqwest::Client,
    bot_token: Option<String>,
}

impl HttpClient {
    pub fn new(bot_token: Option<String>) -> Self {
        Self {
            client: reqwest::Client::new(),
            bot_token,
        }
    }

    fn bot_token(&self) -> Result<&str> {
        self.bot_token
            .as_deref()
            .context("Bot token not configured. Add [bot] section to config.")
    }
}

impl DiscordClient for HttpClient {
    async fn post_webhook(&self, webhook_url: &str, payload: &WebhookPayload) -> Result<()> {
        let resp = self
            .client
            .post(webhook_url)
            .json(payload)
            .send()
            .await
            .context("Failed to POST webhook")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            bail!("Webhook POST failed ({}): {}", status, body);
        }
        Ok(())
    }

    async fn send_message(&self, channel_id: u64, payload: &BotMessagePayload) -> Result<()> {
        let url = format!("{DISCORD_API_BASE}/channels/{channel_id}/messages");
        let token = self.bot_token()?;

        let resp = self
            .client
            .post(&url)
            .header("Authorization", format!("Bot {token}"))
            .json(payload)
            .send()
            .await
            .context("Failed to POST message")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            bail!("Bot send failed ({}): {}", status, body);
        }
        Ok(())
    }

    async fn fetch_messages(&self, channel_id: u64, limit: u32) -> Result<Vec<Message>> {
        let url = format!("{DISCORD_API_BASE}/channels/{channel_id}/messages");
        let token = self.bot_token()?;

        let resp = self
            .client
            .get(&url)
            .header("Authorization", format!("Bot {token}"))
            .query(&[("limit", limit.to_string())])
            .send()
            .await
            .context("Failed to GET messages")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            bail!("Bot read failed ({}): {}", status, body);
        }

        let messages: Vec<Message> = resp.json().await.context("Failed to parse messages")?;
        Ok(messages)
    }
}
