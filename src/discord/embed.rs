use crate::discord::types::{Embed, EmbedField, EmbedFooter, HookPayload};

/// Map notification type to a Discord embed color.
pub fn notification_color(notification_type: Option<&str>) -> u32 {
    match notification_type {
        Some("permission_prompt") => 0xFFD700, // Yellow
        Some("idle_prompt") => 0xFF8C00,       // Orange
        Some("auth_success") => 0x2ECC71,      // Green
        _ => 0x3498DB,                         // Blue (default)
    }
}

/// Convert a notification type string to a human-readable title.
fn notification_title(notification_type: Option<&str>) -> &str {
    match notification_type {
        Some("permission_prompt") => "Permission Required",
        Some("idle_prompt") => "Waiting for Input",
        Some("auth_success") => "Auth Success",
        _ => "Notification",
    }
}

/// Build a Discord embed from a Claude Code hook payload.
pub fn hook_to_embed(payload: &HookPayload) -> Embed {
    let notif_type = payload.notification_type.as_deref();
    let color = notification_color(notif_type);
    let title = notification_title(notif_type);

    // Extract project name from cwd (last path component)
    let project = payload
        .cwd
        .rsplit('/')
        .next()
        .unwrap_or(&payload.cwd);

    Embed {
        title: Some(title.to_string()),
        description: Some(payload.message.clone()),
        color: Some(color),
        fields: vec![
            EmbedField {
                name: "Project".to_string(),
                value: format!("`{project}`"),
                inline: Some(true),
            },
            EmbedField {
                name: "Session".to_string(),
                value: format!("`{}`", &payload.session_id[..8.min(payload.session_id.len())]),
                inline: Some(true),
            },
        ],
        footer: Some(EmbedFooter {
            text: format!("discord-nnvmr • {}", payload.hook_event_name),
        }),
        timestamp: Some(chrono::Utc::now().to_rfc3339()),
    }
}
