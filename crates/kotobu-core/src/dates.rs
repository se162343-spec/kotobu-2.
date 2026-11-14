//! Due dates are whole calendar days in local time: "in 1 day" means from
//! midnight tomorrow, no matter what time you studied today.

use chrono::{DateTime, Duration, Local, NaiveDate, TimeZone};

pub const DAY: i64 = 86_400_000;

fn local(ts: i64) -> DateTime<Local> {
    Local.timestamp_millis_opt(ts).single().expect("valid timestamp")
}

/// The local date `ts` falls on.
pub fn date_of(ts: i64) -> NaiveDate {
    local(ts).date_naive()
}

/// Local midnight of `date`. On the rare day where midnight does not exist
/// (a DST jump at 00:00), the first moment of that day.
pub fn midnight(date: NaiveDate) -> i64 {
    let naive = date.and_hms_opt(0, 0, 0).unwrap();
    match Local.from_local_datetime(&naive).earliest() {
        Some(t) => t.timestamp_millis(),
        None => Local.from_local_datetime(&(naive + Duration::hours(1))).earliest().unwrap().timestamp_millis(),
    }
}

/// Local midnight of the day `ts` falls on, shifted by `add_days` (DST-safe).
pub fn start_of_day(ts: i64, add_days: i64) -> i64 {
    midnight(date_of(ts) + Duration::days(add_days))
}

/// "2026-10-24" for the local day `ts` falls on.
pub fn date_key(ts: i64) -> String {
    date_of(ts).format("%Y-%m-%d").to_string()
}

pub fn is_same_day(a: Option<i64>, b: i64) -> bool {
    a.is_some_and(|a| date_of(a) == date_of(b))
}

/// Whole calendar days from `a` to `b`.
pub fn calendar_days_between(a: i64, b: i64) -> i64 {
    (date_of(b) - date_of(a)).num_days()
}
