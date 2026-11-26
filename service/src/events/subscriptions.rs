use std::sync::Arc;

use zerpto_core::events::consumer::Subscription;

use super::ExtensionEnabledHandler;

/// The events this service consumes, one entry per subscription. A durable
/// name is `accounting-<purpose>`; the stream is the publisher's.
#[must_use]
pub fn subscriptions() -> Vec<Subscription> {
    vec![Subscription {
        // IAM's stream: `settings.service` upper-cased.
        stream: "IAM".to_string(),
        durable: "accounting-extension-enabled".to_string(),
        filter_subject: "zerpto.iam.extension.enabled".to_string(),
        handler: Arc::new(ExtensionEnabledHandler),
    }]
}
