# discord-nnvmr

Stateless Discord CLI in Rust. Fire-and-forget notifications — both standalone and as a Claude Code hook handler.

## Build & Run

```bash
cargo build
cargo run -- webhook send "hello"
cargo run -- hook              # reads stdin JSON
cargo run -- bot send <channel> "msg"
cargo run -- bot read <channel> --limit 10
```

## Install

```bash
cargo install --path .
```

## Config

Config lives at `~/.config/discord-nnvmr/config.toml`. Must be `chmod 600`.

```toml
[webhook]
url = "https://discord.com/api/webhooks/..."
username = "Claude Code"

[bot]
token = "Bot MTIx..."
default_channel = 123456789
```

## Conventions

- **No unwrap in production paths** — use `anyhow::Result` and `?` operator
- **Hook handler must never fail** — always exit 0, use `-> !` return type
- **Stateless** — no daemon, no background process, every invocation is fire-and-forget
- **`DiscordClient` trait** — all Discord HTTP calls go through the trait for testability
- **TOML config** — sections are optional; commands error clearly if their section is missing

## Architecture

See `docs/architecture.md` for the Phase 2 durable queue vision.
See `docs/hook-format.md` for Claude Code hook JSON format reference.
