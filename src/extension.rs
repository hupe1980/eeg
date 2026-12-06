//! § 51a: the support period is extended by the time the value was zero.

use core::fmt;

#[cfg(doc)]
use crate::Classification;
use crate::data::*;
use crate::negative_prices::Regime;
use crate::plant::Technology;
use crate::provision::Basis;
use crate::{Cited, Date, Error, Plant};

/// How far § 51a extends a plant's support period.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[doc(alias = "Verlängerung")]
pub enum Extension {
    /// No extension: the plant's version has no § 51a for it.
    None,
    /// Whole calendar days, added after the regular end.
    Days(u32),
    /// Solar under the current § 51a Abs. 2: Volllastviertelstunden, consumed month by month at
    /// the statutory monthly quota after the regular end.
    #[doc(alias = "Volllastviertelstunden")]
    FullLoadQuarterHours(u32),
}

impl Extension {
    /// The last day of support, given the last day of the regular period (§ 25: 20 years from
    /// commissioning; for statutory values to 31 December of the twentieth year).
    ///
    /// For [`Extension::FullLoadQuarterHours`] the remainder of a month the regular period ends
    /// in counts pro rata by its remaining days (§ 51a Abs. 2 S. 4), and support ends at the end
    /// of the month in which the last Volllastviertelstunde falls (S. 6).
    pub fn end_after(self, regular_end: Date) -> Date {
        match self {
            Extension::None | Extension::Days(0) | Extension::FullLoadQuarterHours(0) => regular_end,
            Extension::Days(days) => regular_end.add_days(i64::from(days)),
            Extension::FullLoadQuarterHours(k) => {
                // Compare k against the quota in integers: the partial month's quota is
                // remaining/days × q, so everything is scaled by `days`.
                let quota = |d: Date| u64::from(FULL_LOAD_QUARTER_HOURS[usize::from(d.month() - 1)]);
                let month_end = regular_end.end_of_month();
                let days = u64::from(month_end.day());
                let remaining = u64::from(month_end.day() - regular_end.day());
                let mut left = u64::from(k) * days; // in quota·day units
                let partial = remaining * quota(regular_end);
                if left <= partial && remaining > 0 {
                    return month_end;
                }
                left = left.saturating_sub(partial);
                let mut month = month_end.add_days(1);
                loop {
                    let need = quota(month) * days;
                    if left <= need || month.end_of_month() == Date::MAX {
                        return month.end_of_month();
                    }
                    left -= need;
                    month = month.end_of_month().add_days(1);
                }
            }
        }
    }
}

impl fmt::Display for Extension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Extension::None => f.write_str("no extension"),
            Extension::Days(d) => write!(f, "{d} days"),
            Extension::FullLoadQuarterHours(q) => write!(f, "{q} Volllastviertelstunden"),
        }
    }
}

impl Plant {
    /// The § 51a extension of the support period, from the plant's zeroed quarter hours per
    /// Berlin calendar year — [`Classification::within_year`]`(year).zeroed_quarter_hours()`.
    ///
    /// Years outside the support period, the commissioning year to the twentieth after it, are
    /// ignored. For the hour-based versions (four hours, F. 24.02.2025) only tendered plants are
    /// extended, by the zeroed hours (quarter hours / 4) rounded up to days; under the current
    /// version every plant, by the quarter hours rounded up to days — and solar by half of them
    /// rounded up, as Volllastviertelstunden. The six-hour rule and § 51b have no extension.
    ///
    /// The count must be the plant's own: for the current version until 30.09.2025 every zeroed
    /// hour counts as four quarter hours. The TSOs' published 2025 count starts on 01.10.2025.
    #[doc(alias = "§ 51a")]
    pub fn extension(&self, zeroed_per_year: &[(i32, u32)]) -> Result<Cited<Extension>, Error> {
        let rule = self.negative_price_rule()?;
        let first = self.commissioned.year();
        let quarter_hours: u64 = zeroed_per_year
            .iter()
            .filter(|(y, _)| (first..=first + 20).contains(y))
            .map(|(_, n)| u64::from(*n))
            .sum();
        let days = |units: u64, per_day: u64| u32::try_from(units.div_ceil(per_day)).unwrap_or(u32::MAX);
        let tendered = self.tender.is_some();
        let (ext, basis) = match rule.regime() {
            Regime::FourHours if tendered => {
                (Extension::Days(days(quarter_hours.div_ceil(4), 24)), Basis::from_slice(&[P21_51A_1]))
            }
            Regime::YearlyHours if tendered => (
                Extension::Days(days(quarter_hours.div_ceil(4), 24)),
                Basis::from_slice(&[P23_51A_1_F25, P23_100_46]),
            ),
            Regime::FourHours => (Extension::None, Basis::from_slice(&[P21_51A_1])),
            Regime::YearlyHours => (Extension::None, Basis::from_slice(&[P23_51A_1_F25])),
            Regime::EveryQuarterHour if matches!(self.technology, Technology::Solar(_)) => (
                Extension::FullLoadQuarterHours(u32::try_from(quarter_hours.div_ceil(2)).unwrap_or(u32::MAX)),
                Basis::from_slice(&[P23_51A_1, P23_51A_2]),
            ),
            Regime::EveryQuarterHour => {
                (Extension::Days(days(quarter_hours, 96)), Basis::from_slice(&[P23_51A_1]))
            }
            Regime::TwoCents => (Extension::None, Basis::from_slice(&[P23_51B])),
            Regime::SixHours => (Extension::None, Basis::from_slice(&[P21_100_2_NR13])),
            Regime::NotApplicable => (Extension::None, Basis::from_slice(&[P14_24_3_NR1])),
        };
        Ok(Cited::new(ext, basis))
    }
}
