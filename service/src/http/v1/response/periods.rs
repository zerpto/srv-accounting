use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::ids::ApiIds;

use crate::{http::ids::PERIOD, models::periods};

/// A calendar-month accounting period (`Period` in the API contract).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Period {
    pub id: String,
    pub name: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub status: String,
    pub closed_at: Option<DateTime<Utc>>,
}

impl From<&periods::Model> for Period {
    fn from(period: &periods::Model) -> Self {
        Self {
            id: ApiIds::new(PERIOD).encode(&period.id),
            name: period.name.clone(),
            start_date: period.start_date,
            end_date: period.end_date,
            status: period.status.clone(),
            closed_at: period.closed_at.map(|at| at.with_timezone(&Utc)),
        }
    }
}
