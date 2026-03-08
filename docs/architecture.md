# Architecture Vision — Phase 2

## Current State (Phase 1)

Stateless CLI. Every invocation makes direct HTTP calls to Discord's API, then exits. No persistence, no queue, no daemon.

```
CLI invocation → HTTP POST → Discord → exit
```

## Phase 2: Durable Queue + Multi-Backend

The long-term vision is an **Ingress-Engine-Egress** pipeline with a durable action queue.

### Pipeline

```
┌─────────┐     ┌──────────┐     ┌─────────┐
│ Ingress │ ──→ │  Engine   │ ──→ │ Egress  │
│         │     │          │     │         │
│ - CLI   │     │ - Route  │     │ - Discord webhook │
│ - Hook  │     │ - Filter │     │ - Discord bot     │
│ - API   │     │ - Enrich │     │ - Slack           │
│ - Cron  │     │ - Queue  │     │ - Email           │
└─────────┘     └──────────┘     │ - Push notif      │
                                 └─────────┘
```

### Durable Action Queue

When Discord (or any backend) is down, notifications persist in a local queue and retry:

- SQLite-backed queue (or file-based WAL)
- At-least-once delivery semantics
- Exponential backoff on failures
- Dead letter queue after N retries

### Multi-Backend Egress

The `DiscordClient` trait from Phase 1 becomes one implementation of a generic `NotificationBackend` trait:

```rust
trait NotificationBackend {
    async fn send(&self, notification: &Notification) -> Result<()>;
    fn name(&self) -> &str;
}
```

Each backend (Discord, Slack, email) implements this trait. The engine routes notifications to one or more backends based on configuration rules.

### Gateway + Slash Commands

For interactive Discord features (slash commands, reactions, threads), Phase 2 adds a long-running bot process using serenity/poise:

- Slash commands for querying idea vault status
- Reaction-based acknowledgment of notifications
- Thread creation for extended discussions

### Key Boundary

The `DiscordClient` trait is the stable boundary between Phase 1 and Phase 2. Phase 1 commands call the trait directly. Phase 2 routes through the engine, but the egress layer still calls the same trait. No command code changes needed.
