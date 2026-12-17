//! Static data this service ships with: the standard chart of accounts.

mod chart_entry;
mod standard_chart;

pub use chart_entry::ChartEntry;
pub use standard_chart::{
    ACCOUNTS_PAYABLE_CODE, ACCOUNTS_RECEIVABLE_CODE, CHART, UNEARNED_REVENUE_CODE,
    VENDOR_ADVANCES_CODE,
};
