# Claude Code Hook Format — Notification Event

## Overview

Claude Code hooks are shell commands that execute in response to lifecycle events. The `Notification` event fires when Claude Code wants to alert the user (permission prompts, idle timeouts, auth events).

Hook commands receive a JSON payload via **stdin**.

## Notification Event JSON Schema

```json
{
  "session_id": "string",
  "cwd": "string",
  "hook_event_name": "Notification",
  "message": "string",
  "notification_type": "string"
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `session_id` | `string` | Unique session identifier |
| `cwd` | `string` | Working directory of the Claude Code session |
| `hook_event_name` | `string` | Always `"Notification"` for this event |
| `message` | `string` | Human-readable notification message |
| `notification_type` | `string` | Category of the notification (see below) |

### Notification Types

| Type | Meaning |
|------|---------|
| `permission_prompt` | Claude needs user permission to proceed |
| `idle_prompt` | Claude is waiting for user input |
| `auth_success` | Authentication completed successfully |

Additional types may be added in future Claude Code versions. Handlers should gracefully handle unknown types.

## Hook Configuration

In `~/.claude/settings.json`:

```json
{
  "hooks": {
    "Notification": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "/Users/rocket/.cargo/bin/discord-nnvmr hook",
            "timeout": 10
          }
        ]
      }
    ]
  }
}
```

### Rules

- Hook commands **must exit 0** — a non-zero exit code blocks Claude Code
- Hook commands **must complete within the timeout** (seconds)
- Stdin is the only input — no command-line arguments are passed for the event payload
- Multiple hooks can be configured; they run sequentially

## Examples

### Permission Prompt

```json
{
  "session_id": "abc-123",
  "cwd": "/Users/rocket/workspace/my-project",
  "hook_event_name": "Notification",
  "message": "Claude wants to run: rm -rf /tmp/build",
  "notification_type": "permission_prompt"
}
```

### Idle Prompt

```json
{
  "session_id": "abc-123",
  "cwd": "/Users/rocket/workspace/my-project",
  "hook_event_name": "Notification",
  "message": "Claude is waiting for your input",
  "notification_type": "idle_prompt"
}
```

### Auth Success

```json
{
  "session_id": "abc-123",
  "cwd": "/Users/rocket/workspace/my-project",
  "hook_event_name": "Notification",
  "message": "Authentication successful",
  "notification_type": "auth_success"
}
```
