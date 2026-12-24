//! The `time` and `jiff` conversions: every day of the range out and back, and both sides of each
//! refusal on the way in.

#![cfg(any(feature = "time", feature = "jiff"))]

use eeg::{Date, Error, QuarterHour};

const DAYS: usize = 109_938; // 1900-01-01 – 2200-12-31

fn every_day() -> impl Iterator<Item = Date> {
    let last = Date::ymd(2200, 12, 31).unwrap();
    core::iter::successors(Date::ymd(1900, 1, 1).ok(), move |d| (*d != last).then(|| d.next()))
}

/// 2027-01-01 00:00 Berlin.
const BOUNDARY: i64 = 1_798_758_000;
/// Midnight UTC on 1899-06-01 and 2201-06-01: on the quarter-hour grid, outside the range.
const OUTSIDE: [i64; 2] = [-2_227_478_400, 7_302_700_800];

#[cfg(feature = "time")]
mod time {
    use super::*;
    use ::time::{Duration, Month, OffsetDateTime};

    #[test]
    fn every_date_is_the_same_day_and_returns() {
        let mut days = 0;
        for d in every_day() {
            let t = ::time::Date::from(d);
            assert_eq!((t.year(), t.month() as u8, t.day()), (d.year(), d.month(), d.day()));
            assert_eq!(Date::try_from(t), Ok(d));
            days += 1;
        }
        assert_eq!(days, DAYS);
    }

    #[test]
    fn range_ends_and_leap_days() {
        for (y, m, d) in [(1900, 1, 1), (2000, 2, 29), (2024, 2, 29), (2047, 12, 31), (2200, 12, 31)] {
            let expected = ::time::Date::from_calendar_date(y, Month::try_from(m).unwrap(), d).unwrap();
            assert_eq!(::time::Date::from(Date::ymd(y, m, d).unwrap()), expected);
        }
    }

    #[test]
    fn a_date_outside_the_range_is_refused() {
        for (y, m, d) in [(1899, 12, 31), (2201, 1, 1)] {
            let t = ::time::Date::from_calendar_date(y, Month::try_from(m).unwrap(), d).unwrap();
            assert_eq!(Date::try_from(t), Err(Error::InvalidDate { year: y, month: m, day: d }));
        }
    }

    #[test]
    fn a_quarter_hour_is_its_instant_and_nothing_between() {
        let t = OffsetDateTime::from_unix_timestamp(BOUNDARY).unwrap();
        let q = QuarterHour::try_from(t).unwrap();
        assert_eq!(q, QuarterHour::start_of(Date::ymd(2027, 1, 1).unwrap()));
        assert_eq!(OffsetDateTime::from(q), t);
        assert_eq!(OffsetDateTime::from(q.next()), t + Duration::minutes(15));
        for off in [Duration::nanoseconds(1), Duration::seconds(1), Duration::seconds(899)] {
            assert_eq!(
                QuarterHour::try_from(t + off),
                Err(Error::InvalidTime { seconds: (t + off).unix_timestamp() })
            );
        }
    }

    #[test]
    fn an_instant_outside_the_range_is_refused() {
        for seconds in OUTSIDE {
            let t = OffsetDateTime::from_unix_timestamp(seconds).unwrap();
            assert_eq!(QuarterHour::try_from(t), Err(Error::InvalidTime { seconds }));
        }
    }
}

#[cfg(feature = "jiff")]
mod jiff {
    use super::*;
    use ::jiff::{SignedDuration, Timestamp, civil};

    #[test]
    fn every_date_is_the_same_day_and_returns() {
        let mut days = 0;
        for d in every_day() {
            let j = civil::Date::from(d);
            assert_eq!((i32::from(j.year()), j.month() as u8, j.day() as u8), (d.year(), d.month(), d.day()));
            assert_eq!(Date::try_from(j), Ok(d));
            days += 1;
        }
        assert_eq!(days, DAYS);
    }

    #[test]
    fn range_ends_and_leap_days() {
        for (y, m, d) in [(1900, 1, 1), (2000, 2, 29), (2024, 2, 29), (2047, 12, 31), (2200, 12, 31)] {
            assert_eq!(
                civil::Date::from(Date::ymd(y.into(), m as u8, d as u8).unwrap()),
                civil::date(y, m, d)
            );
        }
    }

    #[test]
    fn a_date_outside_the_range_is_refused() {
        for (y, m, d) in [(1899, 12, 31), (2201, 1, 1)] {
            let refused = Error::InvalidDate { year: y.into(), month: m as u8, day: d as u8 };
            assert_eq!(Date::try_from(civil::date(y, m, d)), Err(refused));
        }
    }

    #[test]
    fn a_quarter_hour_is_its_instant_and_nothing_between() {
        let t = Timestamp::from_second(BOUNDARY).unwrap();
        let q = QuarterHour::try_from(t).unwrap();
        assert_eq!(q, QuarterHour::start_of(Date::ymd(2027, 1, 1).unwrap()));
        assert_eq!(Timestamp::from(q), t);
        assert_eq!(Timestamp::from(q.next()), t + SignedDuration::from_mins(15));
        for off in
            [SignedDuration::from_nanos(1), SignedDuration::from_secs(1), SignedDuration::from_secs(899)]
        {
            assert_eq!(
                QuarterHour::try_from(t + off),
                Err(Error::InvalidTime { seconds: (t + off).as_second() })
            );
        }
    }

    #[test]
    fn an_instant_outside_the_range_is_refused() {
        for seconds in OUTSIDE {
            let t = Timestamp::from_second(seconds).unwrap();
            assert_eq!(QuarterHour::try_from(t), Err(Error::InvalidTime { seconds }));
        }
    }
}
