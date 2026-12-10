//! The anzulegender Wert, the deductions from it, and the market premium on it.

use core::fmt;

use rust_decimal::Decimal;

use crate::data::*;
use crate::plant::{Region, Solar, Technology};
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
    /// - A stated value ([`Plant::with_value`]) is the answer.
    /// - A tendered plant's value is its award. For onshore wind it is the award times the
    ///   correction factor of the site (§ 36h Abs. 1), interpolated between the statute's values
    ///   for the plant's version and rounded to two places (Abs. 5); it needs
    ///   [`Plant::with_site_quality`].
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
        if let Some(v) = self.value {
            let basis = law.map(|l| Basis::from_slice(&[stated_value(l)])).unwrap_or(Basis::EMPTY);
            return Ok(Cited::new(v, basis));
        }
        if let Some(t) = self.tender {
            let basis = law.map(|l| Basis::from_slice(&[tendered_value(l)])).unwrap_or(Basis::EMPTY);
            if self.technology == Technology::WindOnshore {
                let law =
                    law.ok_or(Error::NoData { subject: Subject::WindCorrection, date: self.key_date() })?;
                let value = self.corrected_award(law, t.value)?;
                return Ok(Cited::new(value, basis.with(wind_value(law))));
            }
            return Ok(Cited::new(t.value, basis));
        }
        match self.technology {
            Technology::Solar(kind) if self.threshold_kw() <= Decimal::ONE_THOUSAND => {
                if self.commissioned < EEG2023_FROM {
                    return Err(Error::NoData { subject: Subject::SolarValue, date: self.commissioned });
                }
                let solarpaket = self.commissioned >= SOLARPAKET_FROM;
                let basis = match (kind, solarpaket) {
                    (Solar::Other, true) => Basis::from_slice(&[P23_48_1_F24, P23_101_1]),
                    (Solar::Other, false) => Basis::from_slice(&[P23_48_1]),
                    (_, true) => Basis::from_slice(&[P23_48_2_F24, P23_101_1]),
                    (_, false) => Basis::from_slice(&[P23_48_2]),
                };
                Ok(match kind {
                    Solar::Building { full_feed_in: true } => {
                        self.band_value(SOLAR_BUILDING_FULL, basis.with(P23_48_2A))
                    }
                    Solar::Building { full_feed_in: false } => self.band_value(SOLAR_BUILDING, basis),
                    Solar::Other => self.band_value(SOLAR_OTHER, basis),
                })
            }
            Technology::Solar(_) => Err(Error::MissingFact { fact: Fact::ApplicableValue, basis: P23_22_3 }),
            _ => Err(Error::MissingFact {
                fact: Fact::ApplicableValue,
                basis: stated_value(law.unwrap_or(Law::Eeg2023)),
            }),
        }
    }

    /// § 36h: an onshore wind award at the plant's site.
    fn corrected_award(&self, law: Law, award: Price) -> Result<Price, Error> {
        let no_data = Error::NoData { subject: Subject::WindCorrection, date: self.key_date() };
        wind_correction(law, Region::Other).ok_or(no_data)?;
        let quality = self
            .site_quality
            .ok_or(Error::MissingFact { fact: Fact::SiteQuality, basis: wind_value(law) })?;
        let table = wind_correction(law, quality.region()).ok_or(no_data)?;
        let factor = interpolate(table, quality.as_percent());
        let value = award.as_ct_per_kwh().checked_mul(factor).ok_or(Error::Overflow)?;
        Ok(Price::ct_per_kwh(value).round2())
    }

    /// The feed-in tariff (Einspeisevergütung): the value less 0.4 ct/kWh for solar and wind,
    /// 0.2 ct/kWh for the others (§ 53 Abs. 1).
    ///
    /// Only for plants whose value is statutory and whose capacity counting for the threshold
    /// is at most 100 kW (§ 21 Abs. 1 Nr. 1); others get [`Error::NotEntitled`]. Above 100 kW the
    /// Ausfallvergütung, [`Plant::fallback_tariff`], is open to them. Plants under EEG 2014 and
    /// earlier get [`Error::NoData`]: EEG 2014 deducted before the degression.
    #[doc(alias = "Einspeisevergütung")]
    pub fn feed_in_tariff(&self) -> Result<Cited<Price>, Error> {
        let law = self.tariff_law()?;
        if self.tender.is_some() || self.threshold_kw() > FEED_IN_MAX_KW {
            return Err(Error::NotEntitled { basis: feed_in_entitlement(law) });
        }
        let value = self.applicable_value()?;
        let deduction = match self.technology {
            Technology::Solar(_) | Technology::WindOnshore | Technology::WindOffshore => DEDUCTION_SOLAR_WIND,
            _ => DEDUCTION_OTHER,
        };
        let tariff = value.value().checked_sub(Price::ct_per_kwh(deduction))?;
        Ok(Cited::new(tariff, value.basis().with(feed_in_entitlement(law)).with(feed_in_deduction(law))))
    }

    /// The Ausfallvergütung: the value less 20 %, rounded to two places (§ 53 Abs. 3).
    ///
    /// Only for plants whose capacity counting for the threshold is more than 100 kW; smaller
    /// ones get [`Error::NotEntitled`]. At most three months in a row and six in a calendar year
    /// (§ 21 Abs. 1 Nr. 3 EEG 2023, Nr. 2 in EEG 2017 and 2021); counting them is the caller's.
    #[doc(alias = "Ausfallvergütung")]
    pub fn fallback_tariff(&self) -> Result<Cited<Price>, Error> {
        let law = self.tariff_law()?;
        let entitlement = fallback_entitlement(law);
        if self.threshold_kw() <= FEED_IN_MAX_KW {
            return Err(Error::NotEntitled { basis: entitlement });
        }
        let value = self.applicable_value()?;
        let v = value.value().as_ct_per_kwh().checked_mul(FALLBACK_FACTOR).ok_or(Error::Overflow)?;
        Ok(Cited::new(
            Price::ct_per_kwh(v).round2(),
            value.basis().with(entitlement).with(fallback_deduction(law)),
        ))
    }

    /// The Mieterstromzuschlag (§ 48a): paid on top, per kWh delivered to tenants in the building
    /// or its quarter without passing through a grid (§ 21 Abs. 3).
    ///
    /// For solar on, at or in a building up to 1 MW commissioned 2023-01-01 – 2026-12-31, with the
    /// degression, blending and grouping of [`Plant::applicable_value`]. Other plants get
    /// [`Error::NotEntitled`], among them those with full feed-in, which deliver nothing on site;
    /// plants under an earlier law get [`Error::NoData`].
    ///
    /// ```
    /// use eeg::{Date, Kilowatt, Plant, Solar};
    /// use rust_decimal_macros::dec;
    /// let roof = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(10))?, Date::ymd(2026, 8, 15)?);
    /// assert_eq!(roof.tenant_supplement()?.into_value().as_ct_per_kwh(), dec!(2.51));
    /// # Ok::<(), eeg::Error>(())
    /// ```
    #[doc(alias = "Mieterstromzuschlag")]
    #[doc(alias = "Mieterstrom")]
    pub fn tenant_supplement(&self) -> Result<Cited<Price>, Error> {
        let law = self.law()?;
        match self.technology {
            Technology::Solar(Solar::Building { full_feed_in: false }) => {}
            Technology::Solar(Solar::Building { full_feed_in: true }) => {
                return Err(Error::NotEntitled { basis: P23_48_2A });
            }
            _ => return Err(Error::NotEntitled { basis: P23_21_3 }),
        }
        if law != Some(Law::Eeg2023) {
            return Err(Error::NoData { subject: Subject::SolarValue, date: self.key_date() });
        }
        if self.threshold_kw() > Decimal::ONE_THOUSAND {
            return Err(Error::NotEntitled { basis: P23_48A });
        }
        Ok(self.band_value(TENANT_SUPPLEMENT, Basis::from_slice(&[P23_21_3, P23_48A])))
    }

    /// The value of this plant's capacity in a band table: each band degressed to commissioning
    /// (§ 49) and rounded, then weighted by capacity (§ 23c). Grouped with earlier plants (§ 24
    /// Abs. 1), this one takes the slice of the bands above them.
    fn band_value(&self, bands: &Bands, mut basis: Basis) -> Cited<Price> {
        let upper = self.threshold_kw();
        let lower = upper - self.capacity.get();
        let steps = degression_steps(self.commissioned);
        let mut weighted = Decimal::ZERO;
        let mut touched = 0;
        let mut last = Decimal::ZERO;
        let mut from = Decimal::ZERO;
        for &(to, base) in bands {
            let to = Decimal::from(to);
            let (lo, hi) = (from.max(lower), to.min(upper));
            if hi > lo {
                let value = (0..steps).fold(base, |v, _| v * DEGRESSION_FACTOR);
                last = Price::ct_per_kwh(value).round2().as_ct_per_kwh();
                weighted += (hi - lo) * last;
                touched += 1;
            }
            from = to;
        }
        if steps > 0 {
            basis = basis.with(P23_49_1);
        }
        if lower > Decimal::ZERO {
            basis = basis.with(P23_24_1);
        }
        let mut value = last;
        if touched > 1 {
            basis = basis.with(P23_23C);
            value = weighted / (upper - lower);
            if value.scale() < 2 {
                value.rescale(2);
            }
        }
        Cited::new(Price::ct_per_kwh(value), basis)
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

/// Linear between the neighbouring points, constant beyond the first and last.
fn interpolate(points: &[(u32, Decimal)], at: Decimal) -> Decimal {
    let mut below = None;
    for &(x, y) in points {
        let x = Decimal::from(x);
        if at <= x {
            return match below {
                Some((x0, y0)) => y0 + (y - y0) * (at - x0) / (x - x0),
                None => y,
            };
        }
        below = Some((x, y));
    }
    below.map_or(Decimal::ONE, |(_, y)| y)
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
