use tonic::Status;
use uuid::Uuid;

/// A plain UUID from a gRPC request field. Anything else, a prefixed API id
/// included, is `INVALID_ARGUMENT` naming the field.
///
/// # Errors
///
/// `INVALID_ARGUMENT` when `value` is not a plain UUID.
pub fn parse_uuid(field: &str, value: &str) -> Result<Uuid, Status> {
    Uuid::try_parse(value.trim())
        .map_err(|_| Status::invalid_argument(format!("{field} must be a plain UUID")))
}
