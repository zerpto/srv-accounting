use zerpto_proto::accounting::v1::ControlAccountRole;

use crate::data::{
    ACCOUNTS_PAYABLE_CODE, ACCOUNTS_RECEIVABLE_CODE, UNEARNED_REVENUE_CODE, VENDOR_ADVANCES_CODE,
};

/// The code of the standard chart account that fills `role`.
///
/// The one place a control account role is tied to a chart code; `None` for
/// `CONTROL_ACCOUNT_ROLE_UNSPECIFIED`, which no account fills.
#[must_use]
pub const fn control_account_code(role: ControlAccountRole) -> Option<&'static str> {
    match role {
        ControlAccountRole::Unspecified => None,
        ControlAccountRole::AccountsReceivable => Some(ACCOUNTS_RECEIVABLE_CODE),
        ControlAccountRole::AccountsPayable => Some(ACCOUNTS_PAYABLE_CODE),
        ControlAccountRole::VendorAdvances => Some(VENDOR_ADVANCES_CODE),
        ControlAccountRole::UnearnedRevenue => Some(UNEARNED_REVENUE_CODE),
    }
}
