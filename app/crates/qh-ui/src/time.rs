//! Entries are stored as UTC timestamps; the inputs and the display are local.

use jiff::{civil::DateTime, tz::TimeZone, Timestamp};

/// "2026-12-08T14:30" - what a datetime-local input wants for right now.
pub fn now_local_input() -> String {
    Timestamp::now()
        .to_zoned_datetime(TimeZone::system())
        .datetime()
        .strftime("%Y-%m-%dT%H:%M")
        .to_string()
}

/// datetime-local value -> RFC 3339 UTC string. None if it cannot parse.
pub fn local_to_ts(value: &str) -> Option<String> {
    let dt: DateTime = value.parse().ok()?;
    let ts = dt.to_zoned_datetime(TimeZone::system()).ok()?.timestamp();
    Some(ts.to_string())
}

/// "2026-12-08" - what a date input wants for today.
pub fn today_date_input() -> String {
    Timestamp::now()
        .to_zoned_datetime(TimeZone::system())
        .date()
        .strftime("%Y-%m-%d")
        .to_string()
}

/// date input value -> RFC 3339 UTC string parked at local noon, so a
/// date-only entry sorts into the middle of the day it describes.
/// None if it cannot parse.
pub fn date_to_noon_ts(value: &str) -> Option<String> {
    let date: jiff::civil::Date = value.parse().ok()?;
    let ts = date
        .at(12, 0, 0, 0)
        .to_zoned_datetime(TimeZone::system())
        .ok()?
        .timestamp();
    Some(ts.to_string())
}

/// "Thursday, December 11" - the friendly day header for the Today card.
pub fn today_long() -> String {
    Timestamp::now()
        .to_zoned_datetime(TimeZone::system())
        .date()
        .strftime("%A, %B %-d")
        .to_string()
}

/// "Dec 8" - day only, for date-only entries like glucose daily averages.
pub fn fmt_day(ts: &Timestamp) -> String {
    ts.to_zoned_datetime(TimeZone::system())
        .date()
        .strftime("%b %-d")
        .to_string()
}

/// "Dec 8, 2:30 PM"
pub fn fmt_local(ts: &Timestamp) -> String {
    ts.to_zoned_datetime(TimeZone::system())
        .datetime()
        .strftime("%b %-d, %-I:%M %p")
        .to_string()
}

/// True when the entry falls on today, local time.
pub fn is_today(ts: &Timestamp) -> bool {
    let today = Timestamp::now().to_zoned_datetime(TimeZone::system()).date();
    ts.to_zoned_datetime(TimeZone::system()).date() == today
}

/// "8:26 AM" - clock time only, for rows already grouped under a date.
pub fn fmt_time(ts: &Timestamp) -> String {
    ts.to_zoned_datetime(TimeZone::system())
        .strftime("%-I:%M %p")
        .to_string()
}
