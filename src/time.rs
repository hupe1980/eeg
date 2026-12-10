//! Civil dates and quarter hours, with the Berlin calendar computed by the EU summer-time rule.

use core::fmt;

use crate::Error;

const FIRST_YEAR: i32 = 1900;
const LAST_YEAR: i32 = 2200;

/// A civil date (proleptic Gregorian), years 1900 – 2200.
///
/// Commissioning, bid and award dates are civil dates; the Berlin date of a quarter hour is
/// [`QuarterHour::berlin_date`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[doc(alias = "Datum")]
pub struct Date {
    year: i16,
    month: u8,
    day: u8,
}

impl Date {
    /// A validated date. Fails with [`Error::InvalidDate`] for a day that does not exist or a
    /// year outside 1900 – 2200.
    pub fn ymd(year: i32, month: u8, day: u8) -> Result<Date, Error> {
        if (FIRST_YEAR..=LAST_YEAR).contains(&year)
            && (1..=12).contains(&month)
            && day >= 1
            && day <= days_in_month(year, month)
        {
            Ok(Date { year: year as i16, month, day })
        } else {
            Err(Error::InvalidDate { year, month, day })
        }
    }

    /// For the crate's own tables: the caller guarantees a valid date.
    pub(crate) const fn new(year: i16, month: u8, day: u8) -> Date {
        Date { year, month, day }
    }

    /// The year.
    pub const fn year(self) -> i32 {
        self.year as i32
    }

    /// The month, 1 – 12.
    pub const fn month(self) -> u8 {
        self.month
    }

    /// The day of the month.
    pub const fn day(self) -> u8 {
        self.day
    }

    /// The following day. Saturates at 2200-12-31.
    #[must_use]
    pub fn next(self) -> Date {
        self.add_days(1)
    }

    /// Days since 1970-01-01.
    pub(crate) const fn days(self) -> i64 {
        days_from_civil(self.year as i64, self.month as i64, self.day as i64)
    }

    /// The date `days` after 1970-01-01, clamped to the supported range.
    pub(crate) fn from_days(days: i64) -> Date {
        let days = days.clamp(Date::MIN.days(), Date::MAX.days());
        let (y, m, d) = civil_from_days(days);
        Date { year: y as i16, month: m as u8, day: d as u8 }
    }

    /// This date plus `days`, clamped to the supported range.
    pub(crate) fn add_days(self, days: i64) -> Date {
        Date::from_days(self.days().saturating_add(days))
    }

    /// The day of the same number `months` later, or that month's last day where it has none
    /// (§ 188 Abs. 2 and 3 BGB).
    pub(crate) fn add_months(self, months: i32) -> Result<Date, Error> {
        let index = self.year() * 12 + i32::from(self.month) - 1 + months;
        let (year, month) = (index.div_euclid(12), index.rem_euclid(12) as u8 + 1);
        Date::ymd(year, month, self.day.min(days_in_month(year, month)))
    }

    /// The last day of this date's month.
    pub(crate) fn end_of_month(self) -> Date {
        Date { day: days_in_month(self.year(), self.month), ..self }
    }

    pub(crate) const MIN: Date = Date::new(FIRST_YEAR as i16, 1, 1);
    pub(crate) const MAX: Date = Date::new(LAST_YEAR as i16, 12, 31);
}

impl fmt::Display for Date {
    /// ISO 8601: `2026-08-15`. Citations print German dates themselves.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// `YYYY-MM-DD`, as [`Display`](fmt::Display) writes it. Other text fails with
/// [`Error::InvalidDateText`], a day that does not exist with [`Error::InvalidDate`].
///
/// ```
/// use eeg::{Date, Error};
/// assert_eq!("2026-08-15".parse(), Date::ymd(2026, 8, 15));
/// assert_eq!("15.08.2026".parse::<Date>(), Err(Error::InvalidDateText));
/// ```
impl core::str::FromStr for Date {
    type Err = Error;

    fn from_str(s: &str) -> Result<Date, Error> {
        let &[y1, y2, y3, y4, b'-', m1, m2, b'-', d1, d2] = s.as_bytes() else {
            return Err(Error::InvalidDateText);
        };
        let number = |digits: &[u8]| {
            digits.iter().try_fold(0i32, |n, b| match b {
                b'0'..=b'9' => Ok(n * 10 + i32::from(b - b'0')),
                _ => Err(Error::InvalidDateText),
            })
        };
        let (year, month, day) = (number(&[y1, y2, y3, y4])?, number(&[m1, m2])?, number(&[d1, d2])?);
        Date::ymd(year, month as u8, day as u8)
    }
}

/// A quarter hour, identified by its start as a UTC instant on a :00/:15/:30/:45 boundary.
///
/// German market time is Berlin time; the calendar hours and days the law counts in are
/// Berlin hours and days. [`QuarterHour::berlin_date`] converts by the EU summer-time rule
/// (last Sunday of March and of October, 01:00 UTC), valid from 1996.
///
/// ```
/// use eeg::{Date, QuarterHour};
/// let midnight = QuarterHour::start_of(Date::ymd(2026, 7, 1)?);
/// assert_eq!(midnight.unix_seconds(), 1_782_856_800); // 2026-06-30T22:00Z
/// assert_eq!(midnight.berlin_date(), Date::ymd(2026, 7, 1)?);
/// # Ok::<(), eeg::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[doc(alias = "Viertelstunde")]
pub struct QuarterHour(i64);

pub(crate) const QH: i64 = 900;
pub(crate) const HOUR: i64 = 3600;
const DAY: i64 = 86_400;

impl QuarterHour {
    const MIN_SECONDS: i64 = Date::MIN.days() * DAY - HOUR;
    const MAX_SECONDS: i64 = (Date::MAX.days() + 1) * DAY - HOUR - QH;
    /// The instant after the last quarter hour: the end of a range that includes it.
    const END_SECONDS: i64 = Self::MAX_SECONDS + QH;

    /// The quarter hour starting at `seconds` since the Unix epoch (UTC). Fails with
    /// [`Error::InvalidTime`] unless it is a quarter-hour boundary in 1900 – 2200.
    pub fn from_unix_seconds(seconds: i64) -> Result<QuarterHour, Error> {
        if seconds.rem_euclid(QH) == 0 && (Self::MIN_SECONDS..=Self::MAX_SECONDS).contains(&seconds) {
            Ok(QuarterHour(seconds))
        } else {
            Err(Error::InvalidTime { seconds })
        }
    }

    /// The quarter hour containing `seconds` since the Unix epoch (UTC).
    pub fn containing(seconds: i64) -> Result<QuarterHour, Error> {
        seconds
            .checked_sub(seconds.rem_euclid(QH))
            .and_then(|s| QuarterHour::from_unix_seconds(s).ok())
            .ok_or(Error::InvalidTime { seconds })
    }

    /// The first quarter hour of a Berlin calendar day: 00:00 Berlin.
    pub fn start_of(day: Date) -> QuarterHour {
        let midnight_utc = day.days() * DAY;
        let summer = midnight_utc - 2 * HOUR;
        if berlin_offset(summer) == 2 * HOUR { QuarterHour(summer) } else { QuarterHour(midnight_utc - HOUR) }
    }

    /// The end of a Berlin calendar day: the start of the next, or the end of 2200.
    pub(crate) fn end_of(day: Date) -> QuarterHour {
        if day == Date::MAX { QuarterHour(Self::END_SECONDS) } else { QuarterHour::start_of(day.next()) }
    }

    /// Seconds since the Unix epoch (UTC).
    pub const fn unix_seconds(self) -> i64 {
        self.0
    }

    /// The Berlin calendar date this quarter hour lies in.
    pub fn berlin_date(self) -> Date {
        Date::from_days((self.0 + berlin_offset(self.0)).div_euclid(DAY))
    }

    /// The next quarter hour. After the last quarter hour of 2200 it is the end of 2200, an
    /// instant that ends ranges but is not itself a quarter hour of the series.
    #[must_use]
    pub fn next(self) -> QuarterHour {
        self + 1
    }

    /// Index of this quarter hour since the epoch.
    pub(crate) const fn index(self) -> i64 {
        self.0 / QH
    }

    pub(crate) const fn from_index(index: i64) -> QuarterHour {
        QuarterHour(index * QH)
    }
}

/// `qh + n`: `n` quarter hours later (earlier for negative `n`), saturating at the start of 1900
/// and the end of 2200.
impl core::ops::Add<i64> for QuarterHour {
    type Output = QuarterHour;
    fn add(self, n: i64) -> QuarterHour {
        let s = self.0.saturating_add(n.saturating_mul(QH));
        QuarterHour(s.clamp(Self::MIN_SECONDS, Self::END_SECONDS))
    }
}

/// `qh - n`: `n` quarter hours earlier, saturating at the supported range.
impl core::ops::Sub<i64> for QuarterHour {
    type Output = QuarterHour;
    fn sub(self, n: i64) -> QuarterHour {
        let s = self.0.saturating_sub(n.saturating_mul(QH));
        QuarterHour(s.clamp(Self::MIN_SECONDS, Self::END_SECONDS))
    }
}

impl fmt::Display for QuarterHour {
    /// Berlin local time with its offset: `2026-03-01 10:15 +01:00`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let offset = berlin_offset(self.0);
        let local = self.0 + offset;
        let (y, m, d) = civil_from_days(local.div_euclid(DAY));
        let secs = local.rem_euclid(DAY);
        write!(f, "{y:04}-{m:02}-{d:02} {:02}:{:02} +{:02}:00", secs / HOUR, secs % HOUR / 60, offset / HOUR)
    }
}

/// Berlin's offset from UTC in seconds at a UTC instant.
pub(crate) fn berlin_offset(utc: i64) -> i64 {
    let (year, _, _) = civil_from_days(utc.div_euclid(DAY));
    let start = last_sunday(year, 3) * DAY + HOUR;
    let end = last_sunday(year, 10) * DAY + HOUR;
    if (start..end).contains(&utc) { 2 * HOUR } else { HOUR }
}

/// Days since the epoch of the last Sunday of a month.
fn last_sunday(year: i64, month: i64) -> i64 {
    let last = days_from_civil(year, month, 31);
    // 1970-01-01 was a Thursday: (days + 4) mod 7 is 0 on Sundays.
    last - (last + 4).rem_euclid(7)
}

const fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub(crate) const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

// Howard Hinnant's days_from_civil / civil_from_days.
const fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

const fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { yoe + era * 400 + 1 } else { yoe + era * 400 }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    extern crate std;
    use std::string::ToString;

    #[test]
    fn dates_validate() {
        assert!(Date::ymd(2024, 2, 29).is_ok());
        assert!(Date::ymd(2025, 2, 29).is_err());
        assert!(Date::ymd(2026, 13, 1).is_err());
        assert!(Date::ymd(1899, 12, 31).is_err());
        assert_eq!(Date::ymd(2026, 8, 15).unwrap().to_string(), "2026-08-15");
    }

    #[test]
    fn day_arithmetic_round_trips() {
        for days in (Date::MIN.days()..=Date::MAX.days()).step_by(37) {
            assert_eq!(Date::from_days(days).days(), days);
        }
        assert_eq!(Date::ymd(1970, 1, 1).unwrap().days(), 0);
    }

    #[test]
    fn berlin_summer_time() {
        // 2026: summer time from 29.03. 01:00 UTC to 25.10. 01:00 UTC.
        let start = QuarterHour::start_of(Date::ymd(2026, 3, 29).unwrap());
        assert_eq!(start.to_string(), "2026-03-29 00:00 +01:00");
        assert_eq!((start + 8).to_string(), "2026-03-29 03:00 +02:00"); // 02:00 skipped
        let day_after = QuarterHour::start_of(Date::ymd(2026, 3, 30).unwrap());
        assert_eq!(day_after.index() - start.index(), 92);
        let autumn = QuarterHour::start_of(Date::ymd(2026, 10, 25).unwrap());
        let next = QuarterHour::start_of(Date::ymd(2026, 10, 26).unwrap());
        assert_eq!(next.index() - autumn.index(), 100);
        assert_eq!((autumn + 99).berlin_date(), Date::ymd(2026, 10, 25).unwrap());
    }

    #[test]
    fn quarter_hours_validate() {
        assert!(QuarterHour::from_unix_seconds(1_782_856_800).is_ok());
        assert!(QuarterHour::from_unix_seconds(1_782_856_801).is_err());
        assert_eq!(QuarterHour::containing(1_782_856_801).unwrap().unix_seconds(), 1_782_856_800);
        assert!(QuarterHour::from_unix_seconds(i64::MAX - 7).is_err());
        assert_eq!((QuarterHour::start_of(Date::MAX).next() + i64::MAX).berlin_date(), Date::MAX);
    }
}
