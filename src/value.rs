//! The anzulegender Wert, the deductions from it, and the market premium on it.

use core::fmt;

use rust_decimal::Decimal;

use crate::data::*;
use crate::plant::{Region, Solar, Technology, Tender};
use crate::provision::{Basis, Law};
use crate::{Cited, Error, Fact, Plant, Price, Subject, Version};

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
    /// - Solar commissioned 2014-08-01 – 2026-12-31: the statutory value of each size band after
    ///   the degression to commissioning (§ 49), chained unrounded and rounded once to two places,
    ///   half away from zero — as the Bundesnetzagentur publishes them. A plant across bands is
    ///   paid the capacity-weighted mean of the rounded band values (§ 23c), not rounded itself.
    ///   The Bundesnetzagentur's example of 2021 does the same; its example of 2026 weights
    ///   unrounded values (6.4303 rather than 6.432 ct/kWh for 100 kW), against the wording.
    /// - The size limit is 10 MW until 2016, 750 kW until 2022 and 1 MW from 2023; above it the
    ///   value comes from a tender. Building plants above 300 kW commissioned 04/2021 – 2022 have a
    ///   claim for only part of their electricity (§ 48 Abs. 5 EEG 2021): the share is the caller's.
    /// - A plant grouped with earlier ones under § 24 Abs. 1
    ///   ([`Plant::with_threshold_capacity`]) takes the slice of the bands above them, at the
    ///   values of its own commissioning date: 5 kW added to 8 kW is paid 2 kW in the first band
    ///   and 3 kW in the second. This is the Clearingstelle EEG|KWKG's reading (FAQ 24); the
    ///   earlier plants keep their values.
    /// - Every other case: [`Error::MissingFact`] naming [`Fact::ApplicableValue`], or
    ///   [`Error::NoData`] for solar commissioned before 2014-08-01. [`Solar::Other`] from
    ///   2015-09-01 to 2016-12-31 is such a case: ground-mounted plants needed an award
    ///   (§ 55 Abs. 3 EEG 2014), plants on other structures kept 8.91 ct/kWh.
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
            let award = t.award.ok_or(Error::MissingFact {
                fact: Fact::Award,
                basis: tendered_value(law.unwrap_or(Law::Eeg2023)),
            })?;
            if self.technology == Technology::WindOnshore {
                let law =
                    law.ok_or(Error::NoData { subject: Subject::WindCorrection, date: self.key_date() })?;
                let value = self.corrected_award(law, award.value)?;
                return Ok(Cited::new(value, basis.with(wind_value(law))));
            }
            return Ok(Cited::new(award.value, basis));
        }
        match self.technology {
            Technology::Solar(kind) => Ok(self.banded(self.solar_rate(kind)?, Decimal::ZERO)),
            _ => Err(Error::MissingFact {
                fact: Fact::ApplicableValue,
                basis: stated_value(law.unwrap_or(Law::Eeg2023)),
            }),
        }
    }

    /// The statutory solar value at commissioning, if the plant is small enough for one.
    fn solar_rate(&self, kind: Solar) -> Result<&'static Rate, Error> {
        let period = SOLAR
            .iter()
            .rev()
            .find(|p| p.from <= self.commissioned)
            .ok_or(Error::NoData { subject: Subject::SolarValue, date: self.commissioned })?;
        let rate = match kind {
            Solar::Building { full_feed_in: false } => &period.building,
            Solar::Building { full_feed_in: true } => &period.full_feed_in,
            Solar::Other => &period.other,
        };
        if self.within(rate) {
            Ok(rate)
        } else {
            Err(Error::MissingFact { fact: Fact::ApplicableValue, basis: rate.beyond })
        }
    }

    fn within(&self, rate: &Rate) -> bool {
        rate.bands.last().is_some_and(|&(to, ..)| self.threshold_kw() <= Decimal::from(to))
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
    /// Ausfallvergütung, [`Plant::fallback_tariff`], is open to them.
    ///
    /// EEG 2014 took the 0.4 ct/kWh off before the degression and allowed 500 kW until the end of
    /// 2015 (§ 37). Its tariff is computed for solar with a statutory value; a stated value or
    /// another technology gets [`Error::NoData`], as do plants before 2014-08-01.
    #[doc(alias = "Einspeisevergütung")]
    pub fn feed_in_tariff(&self) -> Result<Cited<Price>, Error> {
        if self.version()? == Version::Eeg2014 {
            return self.feed_in_tariff_2014();
        }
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

    /// § 37 EEG 2014 takes the deduction off the statutory value before the degression, so the
    /// tariff has a chain of its own and cannot be had from a stated value.
    fn feed_in_tariff_2014(&self) -> Result<Cited<Price>, Error> {
        let no_data = Error::NoData { subject: Subject::Tariff, date: self.commissioned };
        let (Technology::Solar(kind), None, None) = (self.technology, self.value, self.tender) else {
            return Err(no_data);
        };
        let law = Law::Eeg2014;
        let limit =
            if self.commissioned < NEGATIVE_PRICES_FROM { FEED_IN_MAX_KW_2015 } else { FEED_IN_MAX_KW };
        if self.threshold_kw() > limit {
            return Err(Error::NotEntitled { basis: feed_in_entitlement(law) });
        }
        let tariff = self.banded(self.solar_rate(kind).map_err(|_| no_data)?, DEDUCTION_SOLAR_WIND);
        let basis = tariff.basis().with(feed_in_entitlement(law)).with(feed_in_deduction(law));
        Ok(Cited::new(tariff.into_value(), basis))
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
    /// For solar on, at or in a building commissioned 2021-01-01 – 2026-12-31, up to 100 kW until 2022
    /// and up to 1 MW from 2023, with the degression, blending and grouping of
    /// [`Plant::applicable_value`]. Other plants get [`Error::NotEntitled`], among them those with
    /// full feed-in, which deliver nothing on site; earlier plants get [`Error::NoData`].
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
        let rate = tenant_supplement(self.law()?)
            .ok_or(Error::NoData { subject: Subject::TenantSupplement, date: self.key_date() })?;
        if self.technology != Technology::Solar(Solar::Building { full_feed_in: false }) {
            // § 21 Abs. 3, which comes first in either law.
            return Err(Error::NotEntitled { basis: rate.basis[0] });
        }
        if !self.within(rate) {
            return Err(Error::NotEntitled { basis: rate.beyond });
        }
        Ok(self.banded(rate, Decimal::ZERO))
    }

    /// The rate of this plant's capacity: each band less the deduction, degressed to
    /// commissioning and rounded, then weighted by capacity. Grouped with earlier plants, this
    /// one takes the slice of the bands above them.
    fn banded(&self, rate: &Rate, deduction: Decimal) -> Cited<Price> {
        let law = rate.beyond.law;
        let upper = self.threshold_kw();
        let lower = upper - self.capacity.get();
        let mut weighted = Decimal::ZERO;
        let mut touched = 0;
        let mut last = Decimal::ZERO;
        let mut from = Decimal::ZERO;
        let mut degression_applied = false;
        for &(to, base, since) in rate.bands {
            let to = Decimal::from(to);
            let (lo, hi) = (from.max(lower), to.min(upper));
            if hi > lo {
                let (value, stepped) = degressed(base - deduction, since, self.commissioned);
                degression_applied |= stepped;
                last = Price::ct_per_kwh(value).round2().as_ct_per_kwh();
                weighted += (hi - lo) * last;
                touched += 1;
            }
            from = to;
        }
        let mut basis = Basis::from_slice(rate.basis);
        if degression_applied {
            basis = basis.with(degression(law));
        }
        if lower > Decimal::ZERO {
            basis = basis.with(grouping(law));
        }
        let mut value = last;
        if touched > 1 {
            basis = basis.with(blending(law));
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
        let monthly = self.commissioned < EEG2023_FROM
            || match self.tender {
                None => false,
                Some(Tender { award: Some(a), .. }) => a.date < EEG2023_FROM,
                Some(Tender { award: None, .. }) => {
                    return Err(Error::MissingFact { fact: Fact::Award, basis: P23_ANLAGE1_2 });
                }
            };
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
