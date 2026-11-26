use chrono::{Datelike, NaiveDate};

/// The first and last day of the calendar month `date` falls in.
pub fn month_bounds(date: NaiveDate) -> (NaiveDate, NaiveDate) {
    let first = date.with_day(1).unwrap_or(date);
    let next_month = if first.month() == 12 {
        NaiveDate::from_ymd_opt(first.year() + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(first.year(), first.month() + 1, 1)
    };
    let last = next_month.and_then(|d| d.pred_opt()).unwrap_or(first);
    (first, last)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn a_month_runs_from_its_first_to_its_last_day() {
        assert_eq!(
            month_bounds(date(2026, 10, 17)),
            (date(2026, 10, 1), date(2026, 10, 31))
        );
        assert_eq!(
            month_bounds(date(2026, 12, 31)),
            (date(2026, 12, 1), date(2026, 12, 31))
        );
        assert_eq!(
            month_bounds(date(2028, 2, 5)),
            (date(2028, 2, 1), date(2028, 2, 29))
        );
    }
}
