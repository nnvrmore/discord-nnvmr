use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub webhook: Option<WebhookConfig>,
    pub bot: Option<BotConfig>,
}

#[derive(Debug, Deserialize)]
pub struct WebhookConfig {
    pub url: String,
    pub username: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct BotConfig {
    pub token: String,
    pub default_channel: Option<u64>,
}

impl Config {
    pub fn load() -> Result<Self> {
        let path = Self::config_path()?;
        if !path.exists() {
            bail!(
                "Config file not found at {}\n\
                 Create it with [webhook] and/or [bot] sections.\n\
                 See: discord-nnvmr --help",
                path.display()
            );
        }
        let contents = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read config at {}", path.display()))?;
        let config: Config =
            toml::from_str(&contents).with_context(|| "Failed to parse config TOML")?;
        Ok(config)
    }

    pub fn webhook(&self) -> Result<&WebhookConfig> {
        self.webhook
            .as_ref()
            .context("Missing [webhook] section in config. Required for this command.")
    }

    pub fn bot(&self) -> Result<&BotConfig> {
        self.bot
            .as_ref()
            .context("Missing [bot] section in config. Required for this command.")
    }

    fn config_path() -> Result<PathBuf> {
        let home = dirs::home_dir().context("Could not determine home directory")?;
        Ok(home.join(".config").join("discord-nnvmr").join("config.toml"))
    }
}
