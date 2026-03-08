use std::io::Read;

use crate::config::Config;
use crate::discord::client::{DiscordClient, HttpClient};
use crate::discord::embed::hook_to_embed;
use crate::discord::types::{HookPayload, WebhookPayload};

/// Claude Code hook handler. Reads stdin JSON, builds embed, POSTs to webhook.
///
/// **Always exits 0.** The `-> !` return type enforces this at compile time —
/// Claude Code must never be blocked by a failing hook.
pub async fn run() -> ! {
    if let Err(e) = run_inner().await {
        eprintln!("discord-nnvmr hook error: {e:#}");
    }
    std::process::exit(0);
}

async fn run_inner() -> anyhow::Result<()> {
    let mut buf = String::new();
    std::io::stdin().read_to_string(&mut buf)?;

    if buf.trim().is_empty() {
        return Ok(());
    }

    let payload: HookPayload = serde_json::from_str(&buf)?;
    let embed = hook_to_embed(&payload);

    let config = Config::load()?;
    let wh = config.webhook()?;
    let client = HttpClient::new(None);

    let webhook_payload = WebhookPayload {
        content: None,
        username: wh.username.clone(),
        embeds: vec![embed],
    };

    client.post_webhook(&wh.url, &webhook_payload).await?;
    Ok(())
}
