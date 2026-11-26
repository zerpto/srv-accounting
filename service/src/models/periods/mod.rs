//! Accounting periods: one per calendar month, opened when the first entry of
//! the month needs it, and closed for good once the month's books are final.

mod error;
mod model;
mod month_bounds;
mod status;

pub use error::PeriodError;
pub use status::PeriodStatus;

pub use super::_entities::periods::{ActiveModel, Column, Entity, Model};
