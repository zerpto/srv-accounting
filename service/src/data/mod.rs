//! Static data this service ships with: the standard chart of accounts.

mod chart_entry;
mod standard_chart;

pub use chart_entry::ChartEntry;
pub use standard_chart::CHART;
