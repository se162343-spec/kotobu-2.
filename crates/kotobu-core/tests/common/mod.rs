#![allow(dead_code)]
use chrono::{Local, NaiveDate, TimeZone};
use kotobu_core::{Card, Srs};

/// A fixed clock: 2026-03-02 09:00 local time, plus `days`, at `hour`.
pub fn at_h(days: i64, hour: u32) -> i64 {
    let d = NaiveDate::from_ymd_opt(2026, 3, 2).unwrap() + chrono::Duration::days(days);
    Local.from_local_datetime(&d.and_hms_opt(hour, 0, 0).unwrap()).earliest().unwrap().timestamp_millis()
}
pub fn at(days: i64) -> i64 {
    at_h(days, 9)
}
pub fn t0() -> i64 {
    at(0)
}
pub fn card(id: &str) -> Card {
    Card::new(id)
}
pub fn card_with(id: &str, srs: Srs) -> Card {
    Card::with(id, srs)
}
