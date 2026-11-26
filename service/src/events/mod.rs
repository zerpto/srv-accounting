//! What this service consumes from other services' events. Publishing,
//! the outbox and the relay are in `zerpto_core::events`.

mod extension_enabled;
mod extension_enabled_handler;
pub mod subscriptions;

pub use extension_enabled::ExtensionEnabled;
pub use extension_enabled_handler::ExtensionEnabledHandler;
