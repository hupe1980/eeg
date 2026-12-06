//! The anzulegender Wert, the deductions from it, and the market premium on it.

use core::fmt;

use rust_decimal::Decimal;

use crate::data::*;
use crate::plant::{Solar, Technology};
use crate::provision::{Basis, Law};
use crate::{Cited, Date, Error, Fact, Plant, Price, Subject};

/// Which market value a plant's premium is computed on (Anlage 1 Nr. 2 EEG 2023).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[doc(alias = "Marktwert")]
pub struct MarketValueBasis {
    /// Monthly or annual.
    pub period: Period,
    /// Which series.
    pub series: Series,
}

/// The period of a market value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum Period {
    /// The Monatsmarktwert (MW): plants commissioned, or awarded, before 2023.
    #[doc(alias = "Monatsmarktwert")]
    Monthly,
    /// The Jahresmarktwert (JW). Monthly instalments during the year are provisional (§ 26
    /// Abs. 1) and trued up once the TSOs publish the annual value.
    #[doc(alias = "Jahresmarktwert")]
    Annual,
}

/// The series of a market value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum Series {
    /// "Solar": generation-weighted.
    Solar,
    /// "Wind an Land".
    WindOnshore,
    /// "Wind auf See".
    WindOffshore,
    /// The plain mean of the spot price, for every other technology.
    Spot,
}

impl fmt::Display for MarketValueBasis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let period = match self.period {
            Period::Monthly => "Monatsmarktwert",
            Period::Annual => "Jahresmarktwert",
        };
        let series = match self.series {
            Series::Solar => "Solar",
            Series::WindOnshore => "Wind an Land",
            Series::WindOffshore => "Wind auf See",
            Series::Spot => "Spot",
        };
        write!(f, "{period} {series}")
    }
}

impl Plant {
    fn law(&self) -> Result<Option<Law>, Error> {
        Ok(self.version()?.law())
    }

    /// The anzulegender Wert: the value every payment derives from.
    ///
    /// - A tendered plant's value is its awarded value; a stated value
    ///   ([`Plant::with_value`]) replaces the table.
    /// - Solar up to 1 MW commissioned 2023-01-01 – 2026-12-31: the § 48 value of each size
    ///   band, less 1 % on each 1 February and 1 August from 2024-02-01 to commissioning
    ///   (§ 49 Abs. 1), chained unrounded from the original statutory values and rounded once
    ///   to two places, half away from zero — as the Bundesnetzagentur publishes them. A plant
    ///   across bands is paid the capacity-weighted mean of the rounded band values (§ 23c),
    ///   not rounded to cents. The Bundesnetzagentur's own worked example weights unrounded band values
    ///   instead (6.4303 rather than 6.432 ct/kWh for 100 kW); the crate follows the statute's
    ///   wording.
    /// - A plant grouped with earlier ones under § 24 Abs. 1
    ///   ([`Plant::with_threshold_capacity`]) takes the slice of the bands above them, at the
    ///   values of its own commissioning date: 5 kW added to 8 kW is paid 2 kW in the first band
    ///   and 3 kW in the second. This is the Clearingstelle EEG|KWKG's reading (FAQ 24); the
    ///   earlier plants keep their values. Grouped above 1 MW, the value comes from a tender.
    /// - Every other case: [`Error::MissingFact`] naming [`Fact::ApplicableValue`], or
    ///   [`Error::NoData`] for solar commissioned before 2023.
    ///
    /// ```
    /// use eeg::{Date, Kilowatt, Plant, Solar};
    /// use rust_decimal_macros::dec;
    /// let rooftop = |kw| Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(kw).unwrap(), Date::ymd(2026, 8, 15).unwrap());
    /// assert_eq!(rooftop(dec!(9.8)).applicable_value()?.into_value().as_ct_per_kwh(), dec!(8.10));
    /// assert_eq!(rooftop(dec!(100)).applicable_value()?.into_value().as_ct_per_kwh(), dec!(6.432));
    /// # Ok::<(), eeg::Error>(())
    /// ```
    #[doc(alias = "anzulegender Wert")]
    pub fn applicable_value(&self) -> Result<Cited<Price>, Error> {
        if self.opt_in.is_some() {
            return Err(Error::AwaitsStateAid { basis: P23_100_47 });
        }
        let law = self.law()?;
        if let Some(t) = self.tender {
            let basis = law.map(|l| Basis::from_slice(&[tendered_value(l)])).unwrap_or(Basis::EMPTY);
            return Ok(Cited::new(t.value, basis));
        }
        if let Some(v) = self.value {
            let basis = law.map(|l| Basis::from_slice(&[stated_value(l)])).unwrap_or(Basis::EMPTY);
            return Ok(Cited::new(v, basis));
        }
        match self.technology {
            Technology::Solar(kind) if self.threshold_kw() <= Decimal::ONE_THOUSAND => {
                if self.commissioned < EEG2023_FROM {
                    return Err(Error::NoData { subject: Subject::SolarValue, date: self.commissioned });
                }
                // § 24 Abs. 1: grouped with earlier plants, this one takes the slice of the bands
                // above them.
                let upper = self.threshold_kw().max(self.capacity.get());
                let lower = upper - self.capacity.get();
                Ok(solar_value(kind, lower, upper, self.commissioned))
            }
            Technology::Solar(_) => Err(Error::MissingFact { fact: Fact::ApplicableValue, basis: P23_22_3 }),
            _ => Err(Error::MissingFact {
                fact: Fact::ApplicableValue,
                basis: stated_value(law.unwrap_or(Law::Eeg2023)),
            }),
        }
    }

    /// The feed-in tariff (Einspeisevergütung): the value less 0.4 ct/kWh for solar and wind,
    /// 0.2 ct/kWh for the others (§ 53 Abs. 1).
    ///
    /// Only for plants whose value is statutory and whose capacity counting for the threshold
    /// is at most 100 kW (§ 21 Abs. 1 Nr. 1); others get [`Error::NotEntitled`] — they may
    /// receive the Ausfallvergütung, [`Plant::fallback_tariff`]. Plants under EEG 2014 and
    /// earlier get [`Error::NoData`]: EEG 2014 deducted before the degression.
    #[doc(alias = "Einspeisevergütung")]
    pub fn feed_in_tariff(&self) -> Result<Cited<Price>, Error> {
        let value = self.applicable_value()?;
        let law = self.tariff_law()?;
        if self.tender.is_some() || self.threshold_kw() > FEED_IN_MAX_KW {
            return Err(Error::NotEntitled { basis: feed_in_entitlement(law) });
        }
        let deduction = match self.technology {
            Technology::Solar(_) | Technology::WindOnshore | Technology::WindOffshore => DEDUCTION_SOLAR_WIND,
            _ => DEDUCTION_OTHER,
        };
        let tariff = value.value().checked_sub(Price::ct_per_kwh(deduction))?;
        Ok(Cited::new(tariff, value.basis().with(feed_in_entitlement(law)).with(feed_in_deduction(law))))
    }

    /// The Ausfallvergütung: the value less 20 %, rounded to two places (§ 53 Abs. 3). Any plant
    /// may fall back to it for a limited time (§ 21 Abs. 1 Nr. 2); the limit is the caller's.
    #[doc(alias = "Ausfallvergütung")]
    pub fn fallback_tariff(&self) -> Result<Cited<Price>, Error> {
        let value = self.applicable_value()?;
        let law = self.tariff_law()?;
        let v = value.value().as_ct_per_kwh().checked_mul(FALLBACK_FACTOR).ok_or(Error::Overflow)?;
        Ok(Cited::new(Price::ct_per_kwh(v).round2(), value.basis().with(fallback_deduction(law))))
    }

    fn tariff_law(&self) -> Result<Law, Error> {
        match self.law()? {
            Some(l @ (Law::Eeg2017 | Law::Eeg2021 | Law::Eeg2023)) => Ok(l),
            _ => Err(Error::NoData { subject: Subject::Tariff, date: self.commissioned }),
        }
    }

    /// Which market value the premium is computed on: the monthly value for plants
    /// commissioned before 2023 or awarded before 2023, the annual value for the others; the
    /// technology's series for solar and wind, the plain spot mean for the rest (Anlage 1 Nr. 2,
    /// applied to every plant from 2025 by § 100 Abs. 43).
    pub fn market_value_basis(&self) -> Result<Cited<MarketValueBasis>, Error> {
        self.version()?;
        let monthly =
            self.commissioned < EEG2023_FROM || self.tender.is_some_and(|t| t.award_date < EEG2023_FROM);
        let series = match self.technology {
            Technology::Solar(_) => Series::Solar,
            Technology::WindOnshore => Series::WindOnshore,
            Technology::WindOffshore => Series::WindOffshore,
            _ => Series::Spot,
        };
        let period = if monthly { Period::Monthly } else { Period::Annual };
        let basis = if self.commissioned < EEG2023_FROM {
            Basis::from_slice(&[P23_ANLAGE1_2, P23_100_43])
        } else {
            Basis::from_slice(&[P23_ANLAGE1_2])
        };
        Ok(Cited::new(MarketValueBasis { period, series }, basis))
    }

    /// The Marktprämie for a market value: the anzulegender Wert less the market value, never
    /// below zero. Pass the value of the series and period
    /// [`market_value_basis`](Plant::market_value_basis) names.
    ///
    /// ```
    /// use eeg::{Date, Kilowatt, Plant, Price, Solar};
    /// use rust_decimal_macros::dec;
    /// let plant = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(9.8))?, Date::ymd(2026, 8, 15)?);
    /// let premium = plant.market_premium(Price::ct_per_kwh(dec!(4.508)))?;
    /// assert_eq!(premium.into_value(), Price::ct_per_kwh(dec!(3.592)));
    /// # Ok::<(), eeg::Error>(())
    /// ```
    #[doc(alias = "Marktprämie")]
    pub fn market_premium(&self, market_value: Price) -> Result<Cited<Price>, Error> {
        let value = self.applicable_value()?;
        let mv = self.market_value_basis()?;
        let premium = value.value().checked_sub(market_value)?.max(Price::ZERO);
        Ok(Cited::new(premium, value.basis().with(P23_23A).extend(*mv.basis())))
    }
}

/// Number of § 49 Absenkungen for a commissioning date: each 1 February and 1 August from
/// 2024-02-01 up to and including the date.
fn degression_steps(commissioned: Date) -> u32 {
    if commissioned < DEGRESSION_FROM {
        return 0;
    }
    let years = (commissioned.year() - DEGRESSION_FROM.year()) as u32;
    2 * years + u32::from(commissioned.month() >= 2) + u32::from(commissioned.month() >= 8)
}

/// The value of the capacity slice `lower..upper` of the bands (`lower` is zero unless the plant
/// is grouped with earlier ones under § 24 Abs. 1).
fn solar_value(kind: Solar, lower: Decimal, upper: Decimal, commissioned: Date) -> Cited<Price> {
    let (bands, full): (&[Band], bool) = match kind {
        Solar::Building { full_feed_in } => (&SOLAR_BUILDING, full_feed_in),
        Solar::Other => (&SOLAR_OTHER, false),
    };
    let steps = degression_steps(commissioned);
    let band_value = |b: &Band| {
        let mut v = if full { b.full } else { b.partial };
        for _ in 0..steps {
            v *= DEGRESSION_FACTOR;
        }
        Price::ct_per_kwh(v).round2().as_ct_per_kwh()
    };
    let mut weighted = Decimal::ZERO;
    let mut touched = 0;
    let mut last = Decimal::ZERO;
    let mut from = Decimal::ZERO;
    for b in bands {
        let to = Decimal::from(b.up_to_kw);
        let (lo, hi) = (from.max(lower), to.min(upper));
        if hi > lo {
            last = band_value(b);
            weighted += (hi - lo) * last;
            touched += 1;
        }
        from = to;
    }
    let blended = touched > 1;
    let value = if blended {
        let mut v = weighted / (upper - lower);
        if v.scale() < 2 {
            v.rescale(2);
        }
        v
    } else {
        last
    };
    let solarpaket = commissioned >= SOLARPAKET_FROM;
    let mut basis = match (kind, solarpaket) {
        (Solar::Other, true) => Basis::from_slice(&[P23_48_1_F24, P23_101_1]),
        (Solar::Other, false) => Basis::from_slice(&[P23_48_1]),
        (_, true) => Basis::from_slice(&[P23_48_2_F24, P23_101_1]),
        (_, false) => Basis::from_slice(&[P23_48_2]),
    };
    if full {
        basis = basis.with(P23_48_2A);
    }
    if steps > 0 {
        basis = basis.with(P23_49_1);
    }
    if lower > Decimal::ZERO {
        basis = basis.with(P23_24_1);
    }
    if blended {
        basis = basis.with(P23_23C);
    }
    Cited::new(Price::ct_per_kwh(value), basis)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps() {
        let d = |y, m, d| Date::ymd(y, m, d).unwrap();
        assert_eq!(degression_steps(d(2024, 1, 31)), 0);
        assert_eq!(degression_steps(d(2024, 2, 1)), 1);
        assert_eq!(degression_steps(d(2024, 7, 31)), 1);
        assert_eq!(degression_steps(d(2024, 8, 1)), 2);
        assert_eq!(degression_steps(d(2025, 1, 31)), 2);
        assert_eq!(degression_steps(d(2026, 8, 15)), 6);
        assert_eq!(degression_steps(d(2026, 12, 31)), 6);
    }
}
