use std::collections::HashSet;

use tonic::Status;
use zerpto_proto::accounting::v1::ControlAccountRole;

use super::control_account_code::control_account_code;

/// The roles of a `GetControlAccounts` request, each with the chart code that
/// fills it, in the order asked.
///
/// # Errors
///
/// `INVALID_ARGUMENT` when `roles` is empty, holds an unknown value or
/// `CONTROL_ACCOUNT_ROLE_UNSPECIFIED`, or names a role twice.
pub fn control_account_roles(
    roles: &[i32],
) -> Result<Vec<(ControlAccountRole, &'static str)>, Status> {
    if roles.is_empty() {
        return Err(Status::invalid_argument(
            "roles must name at least one role",
        ));
    }
    let mut seen = HashSet::with_capacity(roles.len());
    let mut parsed = Vec::with_capacity(roles.len());
    for &value in roles {
        let role = ControlAccountRole::try_from(value)
            .map_err(|_| Status::invalid_argument(format!("roles holds unknown role {value}")))?;
        let code = control_account_code(role).ok_or_else(|| {
            Status::invalid_argument("roles must not hold CONTROL_ACCOUNT_ROLE_UNSPECIFIED")
        })?;
        if !seen.insert(role) {
            return Err(Status::invalid_argument(format!(
                "roles names {} twice",
                role.as_str_name()
            )));
        }
        parsed.push((role, code));
    }
    Ok(parsed)
}
