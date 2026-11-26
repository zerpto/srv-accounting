use serde::Deserialize;

/// The `data` of IAM's `zerpto.iam.extension.enabled` event. A tolerant
/// reader: only what this service uses is named, unknown fields are ignored
/// and the rest may be missing.
#[derive(Debug, Deserialize)]
pub struct ExtensionEnabled {
    /// The full key of the extension, `@{owner}/{key}`.
    pub extension_key: String,
    /// `enabled`, `dependency` or `tenant_created`. Informational: the chart
    /// is seeded whichever way accounting was switched on.
    #[serde(default)]
    pub cause: Option<String>,
}
