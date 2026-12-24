//! When support ends: the regular end (§ 25) and its extension by the time the value was zero
//! (§ 51a).

use core::fmt;

#[cfg(doc)]
use crate::Classification;
use crate::data::*;
use crate::negative_prices::Regime;
use crate::plant::{Technology, Tender};
use crate::provision::{Basis, Law};
use crate::{Cited, Date, Error, Fact, Plant, Subject, Version};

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
    /// The last day of support, given the last day of the regular period:
    /// [`Plant::support_end`].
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
    /// The last day of the regular support period; [`Extension::end_after`] adds § 51a.
    ///
    /// - A statutory value is paid until 31 December of the twentieth year after commissioning
    ///   (§ 25 Abs. 1 S. 2; § 22 EEG 2014).
    /// - A tendered solar or onshore wind plant is paid for 20 years from commissioning. The EEG
    ///   does not say whether the first day counts; the crate reads commissioning as an event
    ///   within a day, so the period ends with the day of the same date 20 years later (§§ 187
    ///   Abs. 1, 188 Abs. 2 BGB).
    /// - For tendered onshore wind the 20 years start at the latest 36 months after the award was
    ///   announced, even if the plant is commissioned later (§ 36i EEG 2027); 30 months for an
    ///   award whose 30 months had run out before 2027 (§ 100 Abs. 8 EEG 2027).
    ///
    /// - Before 2014-08-01 the 20 years run past the commissioning year under the plant's own law
    ///   (§ 9 Abs. 1 EEG 2000, § 12 Abs. 3 EEG 2004, § 21 Abs. 2 EEG 2009 and EEG 2012); a plant
    ///   commissioned before 2000-04-01 counts as commissioned in 2000 and ends on 2020-12-31.
    ///
    /// Other tendered plants (biomass has 10, 12 or 20 years; offshore wind follows the WindSeeG)
    /// and hydropower before 2014-08-01 get [`Error::NoData`]. Under EEG 2027 the answer is held
    /// by § 104 Abs. 1.
    ///
    /// ```
    /// use eeg::{Date, Kilowatt, Plant, Solar};
    /// use rust_decimal_macros::dec;
    /// let plant = Plant::solar(Solar::Other, Kilowatt::new(dec!(750))?, Date::ymd(2025, 6, 1)?);
    /// let regular = plant.support_end()?;
    /// assert_eq!(regular.to_string(), "2045-12-31 — § 25 Abs. 1 EEG 2023");
    ///
    /// // 2 000 zeroed quarter hours in 2026 are 1 000 Volllastviertelstunden.
    /// let extension = plant.extension(&[(2026, 2000)])?.into_value();
    /// assert_eq!(extension.end_after(regular.into_value()), Date::ymd(2046, 4, 30)?);
    /// # Ok::<(), eeg::Error>(())
    /// ```
    #[doc(alias = "Förderende")]
    #[doc(alias = "§ 25")]
    pub fn support_end(&self) -> Result<Cited<Date>, Error> {
        let no_data = Error::NoData { subject: Subject::SupportPeriod, date: self.commissioned };
        let Some(law) = self.version().law() else {
            // Before 2014 every law ran 20 years past the commissioning year; hydropower had its
            // own terms and is not built.
            if self.technology == Technology::Hydro {
                return Err(no_data);
            }
            let (year, cite) = early_support(self.commissioned);
            return Ok(Cited::new(Date::ymd(year, 12, 31)?, Basis::from_slice(&[cite])));
        };
        let basis = Basis::from_slice(&[support_period(law)]);
        let held = |c: Cited<Date>| c.held_by(self.hold());
        let years = |from: Date| from.add_months(12 * SUPPORT_YEARS);
        match (self.tender, self.technology) {
            (None, _) => {
                Ok(held(Cited::new(Date::ymd(self.commissioned.year() + SUPPORT_YEARS, 12, 31)?, basis)))
            }
            (Some(_), _) if law == Law::Eeg2014 => Err(no_data),
            (Some(_), Technology::Solar(_)) => Ok(held(Cited::new(years(self.commissioned)?, basis))),
            (Some(Tender { award, .. }), Technology::WindOnshore) => {
                let award = award.ok_or(Error::MissingFact { fact: Fact::Award, basis: wind_start(law) })?;
                // The start, and what sets it if the months of the plant's own law had run out.
                let thirty = award.date.add_months(WIND_START_MONTHS)?;
                let (latest, basis) = if law == Law::Eeg2027 {
                    let latest = award.date.add_months(WIND_START_MONTHS_2027)?;
                    (latest, if latest < self.commissioned { basis.with(wind_start(law)) } else { basis })
                } else if thirty >= self.commissioned {
                    (thirty, basis)
                } else if thirty < EEG2027_FROM {
                    (thirty, basis.with(wind_start(law)))
                } else {
                    let latest = award.date.add_months(WIND_START_MONTHS_2027)?;
                    (latest, basis.with(wind_start(Law::Eeg2027)).with(P27_100_8))
                };
                Ok(held(Cited::new(years(latest.min(self.commissioned))?, basis)))
            }
            _ => Err(no_data),
        }
    }

    /// The § 51a extension of the support period, from the plant's zeroed quarter hours per
    /// Berlin calendar year — [`Classification::within_year`]`(year).zeroed_quarter_hours()`.
    ///
    /// The commissioning year and the 19 calendar years after it count; others are ignored.
    ///
    /// For the hour-based versions (four hours, F. 24.02.2025) only tendered plants are extended,
    /// by the zeroed hours (quarter hours / 4) rounded up to days; under the current version every plant, by the quarter hours rounded up to days — and solar by half of them
    /// rounded up, as Volllastviertelstunden. The six-hour rule and § 51b have no extension.
    ///
    /// Once opted into EEG 2027 ([`Plant::with_opt_in`]), the answer is § 51a EEG 2027 for the years
    /// from the opt-in, held. For a year it starts within, count from its first day. Zeroed time
    /// before it extends a tendered plant as without the opt-in: ask the plant without it for
    /// those years, and chain [`Extension::end_after`].
    ///
    /// The count must be the plant's own: for the current version until 30.09.2025 every zeroed
    /// hour counts as four quarter hours. The TSOs' published 2025 count starts on 01.10.2025.
    #[doc(alias = "§ 51a")]
    pub fn extension(&self, zeroed_per_year: &[(i32, u32)]) -> Result<Cited<Extension>, Error> {
        let rule = self.negative_price_rule()?;
        let last = self.commissioned.year() + EXTENSION_YEARS;
        let opt_in = self.opted_in()?;
        let first = opt_in.map_or(self.commissioned.year(), Date::year);
        let regime = if opt_in.is_some() { Regime::Eeg2027 } else { rule.regime() };
        let quarter_hours: u64 = zeroed_per_year
            .iter()
            .filter(|(y, _)| (first..=last).contains(y))
            .map(|(_, n)| u64::from(*n))
            .sum();
        let days = |units: u64, per_day: u64| u32::try_from(units.div_ceil(per_day)).unwrap_or(u32::MAX);
        let tendered = self.tender.is_some();
        let (ext, basis) = match regime {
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
            Regime::Eeg2027 if matches!(self.technology, Technology::Solar(_)) => (
                Extension::FullLoadQuarterHours(u32::try_from(quarter_hours.div_ceil(2)).unwrap_or(u32::MAX)),
                Basis::from_slice(&[P27_51A_1, P27_51A_2]),
            ),
            Regime::Eeg2027 => (Extension::Days(days(quarter_hours, 96)), Basis::from_slice(&[P27_51A_1])),
            Regime::TwoCents if self.version() == Version::Eeg2027 => {
                (Extension::None, Basis::from_slice(&[P27_51B]))
            }
            Regime::TwoCents => (Extension::None, Basis::from_slice(&[P23_51B])),
            Regime::SixHours => (Extension::None, Basis::from_slice(&[P21_100_2_NR13])),
            Regime::NotApplicable => (Extension::None, Basis::from_slice(&[P14_24_3_NR1])),
        };
        let (basis, hold) = match opt_in {
            Some(day) => (Basis::from_slice(&[P27_102]).extend(basis), self.hold_on(day)),
            None => (basis, self.hold()),
        };
        Ok(Cited::new(ext, basis).held_by(hold))
    }
}
