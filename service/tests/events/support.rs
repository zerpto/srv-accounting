use serde_json::{json, Value};
use uuid::Uuid;
use zerpto_core::events::envelope::EventEnvelope;

/// What accounting is called in IAM's events.
pub const ACCOUNTING: &str = "@zerpto/accounting";

/// An `extension.enabled` event as IAM publishes it, plus a field this
/// service does not know about.
pub fn enabled(tenant: Uuid, extension_key: &str) -> EventEnvelope {
    EventEnvelope::new(
        "extension.enabled",
        Some(tenant.to_string()),
        json!({
            "extension_key": extension_key,
            "extension_id": Uuid::now_v7().to_string(),
            "enabled_at": "2026-12-02T10:00:00Z",
            "cause": "enabled",
            "a_future_field": { "anything": 1 },
        }),
    )
}

/// An event with a hand-made body.
pub fn with_data(tenant: Option<String>, data: Value) -> EventEnvelope {
    EventEnvelope::new("extension.enabled", tenant, data)
}
