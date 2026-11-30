//! Date and time bounds shared by `logs`, `stats` and the records service.
//!
//! A bare `YYYY-MM-DD` means UTC midnight. An upper bound means the next
//! midnight, so `--to 2026-11-08` includes that whole day. RFC 3339 is passed
//! through as the instant it names.
//!
//! The callers keep their own error type (`Failure` for the CLI,
//! `ObservabilityError` for HTTP); this module owns only the parse.

use std::fmt;

use time::format_description::well_known::Rfc3339;
use time::{Date, Duration, Month, OffsetDateTime};

/// Why a bound could not be parsed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundError {
    /// Neither RFC 3339 nor `YYYY-MM-DD`.
    Invalid,
    /// A date-only upper bound would fall past the representable range.
    OutOfBounds,
}

impl fmt::Display for BoundError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid => formatter.write_str("expected YYYY-MM-DD or an RFC 3339 timestamp"),
            Self::OutOfBounds => formatter.write_str("date is out of bounds"),
        }
    }
}

/// `YYYY-MM-DD`, exactly ten characters.
pub fn parse_date(raw: &str) -> Option<Date> {
    if raw.len() != 10 {
        return None;
    }
    let mut parts = raw.split('-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month: u8 = parts.next()?.parse().ok()?;
    let day: u8 = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Date::from_calendar_date(year, Month::try_from(month).ok()?, day).ok()
}

/// An RFC 3339 instant or a date-only bound. `end_of_day` moves the upper
/// boundary to the next UTC midnight.
pub fn parse_bound(value: &str, end_of_day: bool) -> Result<OffsetDateTime, BoundError> {
    if let Ok(parsed) = OffsetDateTime::parse(value, &Rfc3339) {
        return Ok(parsed);
    }
    let date = parse_date(value).ok_or(BoundError::Invalid)?;
    let midnight = date.midnight().assume_utc();
    if end_of_day {
        midnight
            .checked_add(Duration::days(1))
            .ok_or(BoundError::OutOfBounds)
    } else {
        Ok(midnight)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_only_is_utc_midnight() {
        let bound = parse_bound("2026-11-08", false).unwrap();
        assert_eq!(
            bound.date(),
            Date::from_calendar_date(2026, Month::November, 8).unwrap()
        );
        assert_eq!(bound.time(), time::Time::MIDNIGHT);
    }

    #[test]
    fn upper_bound_includes_the_whole_day() {
        let lower = parse_bound("2026-11-08", false).unwrap();
        let upper = parse_bound("2026-11-08", true).unwrap();
        assert_eq!(upper - lower, Duration::days(1));
    }

    #[test]
    fn rfc3339_keeps_its_instant() {
        let bound = parse_bound("2026-11-08T12:34:56+08:00", false).unwrap();
        assert_eq!(bound.unix_timestamp(), 1_794_112_496);
    }

    #[test]
    fn malformed_and_out_of_range_values_are_typed() {
        assert_eq!(parse_bound("2026-13-08", false), Err(BoundError::Invalid));
        assert_eq!(parse_bound("next tuesday", false), Err(BoundError::Invalid));
        assert_eq!(
            parse_bound("9999-12-31", true),
            Err(BoundError::OutOfBounds)
        );
    }
}
