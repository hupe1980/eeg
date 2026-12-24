//! The anzulegender Wert, the deductions from it, and the market premium on it.

use core::fmt;

use rust_decimal::Decimal;

use crate::data::*;
use crate::plant::{SmartMeter, Solar, Technology, Tender};
use crate::provision::{Basis, Law, Provision};
use crate::{Cited, Date, Error, Fact, Plant, Price, Subject, Version};

/// The TSOs’ unhalved deduction for post-support plants (Ausgeförderte Anlagen).
/// A notice establishes a price only. Use [`Plant::post_support_tariff`] to check the claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[doc(alias = "Abzugsbetrag")]
pub struct AnnualDeduction {
    /// Calendar year of delivery.
    pub year: i32,
    /// Published deduction before the smart-meter reduction.
    pub amount: Price,
    /// The TSOs’ notice for this delivery year.
    pub source: &'static str,
}

impl AnnualDeduction {
    /// Look up the publication for `day`. Unknown years return [`Subject::AnnualDeduction`].
    pub fn on(day: Date) -> Result<Self, Error> {
        let year = day.year();
        let (amount, source) =
            annual_deduction(year).ok_or(Error::NoData { subject: Subject::AnnualDeduction, date: day })?;
        Ok(Self { year, amount: Price::ct_per_kwh(amount), source })
    }
}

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

/// The refinancing contribution (Refinanzierungsbeitrag) of § 21d EEG 2027: what a plant pays
/// back when the annual market value exceeds its value (Anlage 1 Nr. 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[doc(alias = "Refinanzierungsbeitrag")]
pub struct RefinancingContribution {
    /// The annual market value less the anzulegender Wert, never below zero (Anlage 1 Nr. 4.1).
    pub yearly: Price,
    /// The Mindesterlös the plant keeps in a quarter hour (Anlage 1 Nr. 4.2): 1.5 ct/kWh for
    /// offshore wind, 0.5 for solar, 1 for the others.
    #[doc(alias = "Mindesterlös")]
    pub minimum_revenue: Price,
}

impl RefinancingContribution {
    /// The contribution in a quarter hour with this spot price: the yearly one, unless the
    /// spot price is at most it plus the minimum revenue; then the spot price less the minimum
    /// revenue, never below zero (Anlage 1 Nr. 4.2 EEG 2027). A negative spot price gives zero, as
    /// § 51 Abs. 1 EEG 2027 also zeroes the contribution.
    ///
    /// ```
    /// use eeg::{Price, RefinancingContribution};
    /// use rust_decimal_macros::dec;
    /// let rb = RefinancingContribution { yearly: Price::ct_per_kwh(dec!(1.30)), minimum_revenue: Price::ct_per_kwh(dec!(0.5)) };
    /// assert_eq!(rb.at(Price::ct_per_kwh(dec!(1.00)))?, Price::ct_per_kwh(dec!(0.50)));
    /// assert_eq!(rb.at(Price::ct_per_kwh(dec!(5.00)))?, rb.yearly);
    /// # Ok::<(), eeg::Error>(())
    /// ```
    pub fn at(&self, spot: Price) -> Result<Price, Error> {
        let limit = self
            .yearly
            .as_ct_per_kwh()
            .checked_add(self.minimum_revenue.as_ct_per_kwh())
            .ok_or(Error::Overflow)?;
        if spot.as_ct_per_kwh() <= limit {
            Ok(spot.checked_sub(self.minimum_revenue)?.max(Price::ZERO))
        } else {
            Ok(self.yearly)
        }
    }
}

impl fmt::Display for RefinancingContribution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} a year, minimum revenue {}", self.yearly, self.minimum_revenue)
    }
}

impl Plant {
    fn law(&self) -> Option<Law> {
        self.version().law()
    }

    fn eeg2027(&self) -> bool {
        self.version() == Version::Eeg2027
    }

    /// The anzulegender Wert for electricity fed in on `day`: the value every payment derives
    /// from. Only roofs under 20 kW from 2027 and plants with an opt-in ([`Plant::with_opt_in`],
    /// 0.6 ct/kWh more from its day) change with the day; every other plant answers the same for
    /// any day, and a day before commissioning is read as the commissioning year.
    ///
    /// - A stated value ([`Plant::with_value`]) is the answer, before the 0.6 ct/kWh of an opt-in.
    /// - A tendered plant's value is its award. For onshore wind it is the award times the
    ///   correction factor of the site (§ 36h Abs. 1), interpolated between the statute's values
    ///   for the plant's version and rounded to two places (Abs. 5); it needs
    ///   [`Plant::with_site_quality`].
    /// - Conventional onshore wind above 50 kW commissioned in 2025 or 2026 needs
    ///   [`Plant::with_statutory_wind`] and [`Plant::with_site_quality`]. The § 46 reference
    ///   replaces the award for the initial site correction. See [`Plant::wind_reference`].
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
    /// - EEG 2027 (commissioning from 2027): 6.20 ct/kWh up to 1 MW (§ 48 Abs. 1), garden plants
    ///   up to 20 kW. A roof under 20 kW (grouped, § 48 Abs. 2 S. 2) takes the table of § 48
    ///   Abs. 2 by its commissioning year and the calendar year of `day`. § 49 S. 1 degresses both
    ///   by 1 % each six months from 2027-08-01, unrounded and rounded once. A full-feed-in roof
    ///   under 20 kW adds the bonus of § 48 Abs. 2a, which EEG 2027 neither amends nor repeals:
    ///   4.8 ct/kWh up to 10 kW, 3.8 above, by capacity, not degressed. Every answer is held by
    ///   § 104 Abs. 1 until the EU approval ([`Cited::held`]).
    /// - Every other case: [`Error::MissingFact`] naming [`Fact::ApplicableValue`], or
    ///   [`Error::NoData`] for solar commissioned before 2014-08-01. [`Solar::Other`] from
    ///   2015-09-01 to 2016-12-31 is such a case: ground-mounted plants needed an award
    ///   (§ 55 Abs. 3 EEG 2014), plants on other structures kept 8.91 ct/kWh.
    ///
    /// ```
    /// use eeg::{Date, Kilowatt, Plant, Solar};
    /// use rust_decimal_macros::dec;
    /// let day = Date::ymd(2026, 9, 1)?;
    /// let rooftop = |kw| Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(kw).unwrap(), Date::ymd(2026, 8, 15).unwrap());
    /// assert_eq!(rooftop(dec!(9.8)).applicable_value(day)?.into_value().as_ct_per_kwh(), dec!(8.10));
    /// assert_eq!(rooftop(dec!(100)).applicable_value(day)?.into_value().as_ct_per_kwh(), dec!(6.432));
    /// # Ok::<(), eeg::Error>(())
    /// ```
    #[doc(alias = "anzulegender Wert")]
    pub fn applicable_value(&self, day: Date) -> Result<Cited<Price>, Error> {
        Ok(self.value_on(day)?.held_by(self.hold_on(day)))
    }

    /// The value, not yet marked held.
    fn value_on(&self, day: Date) -> Result<Cited<Price>, Error> {
        self.raised(self.value_before_opt_in(day)?, day)
    }

    /// § 102 EEG 2027: 0.6 ct/kWh more from the day an opt-in takes effect.
    fn raised(&self, value: Cited<Price>, day: Date) -> Result<Cited<Price>, Error> {
        if self.opted_in()?.is_none_or(|from| day < from) {
            return Ok(value);
        }
        let raised = value.value().as_ct_per_kwh().checked_add(OPT_IN_RAISE).ok_or(Error::Overflow)?;
        Ok(Cited::new(Price::ct_per_kwh(raised), value.basis().with(P27_102)))
    }

    fn value_before_opt_in(&self, day: Date) -> Result<Cited<Price>, Error> {
        let law = self.law();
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
                let (value, correction) = self.correct_wind(law, award.value)?;
                return Ok(Cited::new(value, basis.with(correction)));
            }
            return Ok(Cited::new(award.value, basis));
        }
        match self.technology {
            Technology::WindOnshore
                if self.statutory_wind.is_some()
                    || statutory_wind_reference(self.commissioned.year()).is_some() =>
            {
                let reference = self.wind_reference()?;
                let (value, correction) = self.correct_wind(Law::Eeg2023, reference.value().value)?;
                Ok(Cited::new(value, reference.basis().with(correction)))
            }
            Technology::Solar(kind) if law == Some(Law::Eeg2027) => self.solar_2027(kind, day),
            Technology::Solar(kind) => Ok(self.banded(self.solar_rate(kind)?, Decimal::ZERO)),
            _ => Err(Error::MissingFact {
                fact: Fact::ApplicableValue,
                basis: stated_value(law.unwrap_or(Law::Eeg2023)),
            }),
        }
    }

    /// § 48 EEG 2027 with § 49 S. 1.
    fn solar_2027(&self, kind: Solar, day: Date) -> Result<Cited<Price>, Error> {
        let law = Law::Eeg2027;
        let kw = self.threshold_kw();
        let degressed = |base: Decimal, basis: Basis| {
            let (value, stepped) = degressed_2027(base, self.commissioned);
            let basis = if stepped { basis.with(degression(law)) } else { basis };
            (Price::ct_per_kwh(value).round2(), basis)
        };
        let (value, basis) = match kind {
            Solar::Building { full_feed_in } if kw < SMALL_KW_2027 => {
                let year = day.max(self.commissioned).year();
                let (base, cite) = roof_value_2027(self.commissioned, year);
                let (roof, mut basis) = degressed(base, Basis::from_slice(&[cite]));
                if kw > self.capacity.get() {
                    basis = basis.with(grouping(law));
                }
                if !full_feed_in {
                    return Ok(Cited::new(roof, basis));
                }
                let (bonus, touched) = self.full_feed_in_bonus()?;
                basis = basis.with(P27_48_2A);
                if touched > 1 {
                    basis = basis.with(blending(law));
                }
                let value = roof.as_ct_per_kwh().checked_add(bonus).ok_or(Error::Overflow)?;
                return Ok(Cited::new(Price::ct_per_kwh(value), basis));
            }
            Solar::Garden if kw > GARDEN_MAX_KW_2027 => {
                return Err(Error::MissingFact { fact: Fact::ApplicableValue, basis: P27_48_1_NR1A });
            }
            Solar::Garden => degressed(VALUE_2027, Basis::from_slice(&[P27_48_1_NR1A, P27_48_1_S4])),
            _ if kw > STATUTORY_MAX_KW_2027 => {
                return Err(Error::MissingFact { fact: Fact::ApplicableValue, basis: P27_22_3 });
            }
            _ => degressed(VALUE_2027, Basis::from_slice(&[P27_48_1])),
        };
        Ok(Cited::new(value, basis))
    }

    /// § 48 Abs. 2a: the bonus of this plant's slice of the bands, weighted by capacity, and how
    /// many bands it touches.
    fn full_feed_in_bonus(&self) -> Result<(Decimal, usize), Error> {
        let upper = self.threshold_kw();
        let lower = upper.checked_sub(self.capacity.get()).ok_or(Error::Overflow)?;
        let (mut weighted, mut touched, mut last, mut from) =
            (Decimal::ZERO, 0, Decimal::ZERO, Decimal::ZERO);
        for &(to, bonus) in FULL_FEED_IN_BONUS_2027 {
            let to = Decimal::from(to);
            let (lo, hi) = (from.max(lower), to.min(upper));
            if hi > lo {
                let slice = (hi - lo).checked_mul(bonus).ok_or(Error::Overflow)?;
                weighted = weighted.checked_add(slice).ok_or(Error::Overflow)?;
                last = bonus;
                touched += 1;
            }
            from = to;
        }
        if touched > 1 {
            let width = upper.checked_sub(lower).ok_or(Error::Overflow)?;
            Ok((weighted.checked_div(width).ok_or(Error::Overflow)?, touched))
        } else {
            Ok((last, touched))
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
            Solar::Garden if self.commissioned >= SOLARPAKET_FROM => &GARDEN,
            // No provision names garden plants before 16.05.2024: the value is the caller's, under
            // the plant's own law for other solar plants.
            Solar::Garden => {
                let basis = period.other.basis.first().copied().unwrap_or(period.other.beyond);
                return Err(Error::MissingFact { fact: Fact::ApplicableValue, basis });
            }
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

    /// The feed-in tariff (Einspeisevergütung) for electricity fed in on `day`: the value less
    /// 0.4 ct/kWh for solar and wind, 0.2 ct/kWh for the others (§ 53 Abs. 1).
    ///
    /// Under EEG 2023, the value must be statutory and the capacity counting for the threshold
    /// must be at most 100 kW (§ 21 Abs. 1 Nr. 1); others get [`Error::NotEntitled`]. Above 100 kW the
    /// Ausfallvergütung, [`Plant::fallback_tariff`], is open to them.
    ///
    /// Under EEG 2027 only plants under 20 kW commissioned before 2031 have one (§ 21 Abs. 1 S. 1
    /// Nr. 1), never a plug-in device (S. 2), and no roof under 20 kW from the day it was first assigned
    /// to the market premium, if that was by 2028-12-31 (§ 21b Abs. 6,
    /// [`Plant::with_market_premium_since`]). A roof under 20 kW deducts 1 ct/kWh in 2027 and
    /// 2028, 0.5 in 2029 and 0.4 after (§ 53 Abs. 2). Held by § 104 Abs. 1.
    ///
    /// EEG 2014 took the 0.4 ct/kWh off before the degression and allowed 500 kW until the end of
    /// 2015 (§ 37). Its tariff is computed for solar with a statutory value; a stated value or
    /// another technology gets [`Error::NoData`], as do plants before 2014-08-01.
    #[doc(alias = "Einspeisevergütung")]
    pub fn feed_in_tariff(&self, day: Date) -> Result<Cited<Price>, Error> {
        match self.version() {
            Version::Eeg2014 => self.feed_in_tariff_2014().and_then(|tariff| self.raised(tariff, day)),
            Version::Eeg2027 => self.feed_in_tariff_2027(day),
            _ => self.feed_in_tariff_since_2017(day),
        }
        .map(|tariff| tariff.held_by(self.hold_on(day)))
    }

    fn feed_in_tariff_since_2017(&self, day: Date) -> Result<Cited<Price>, Error> {
        let law = self.tariff_law()?;
        if self.tender.is_some() || self.threshold_kw() > FEED_IN_MAX_KW {
            return Err(Error::NotEntitled { basis: feed_in_entitlement(law) });
        }
        let value = self.value_on(day)?;
        let tariff = value.value().checked_sub(Price::ct_per_kwh(self.deduction()))?;
        Ok(Cited::new(tariff, value.basis().with(feed_in_entitlement(law)).with(feed_in_deduction(law))))
    }

    /// § 53 Abs. 1: 0.4 ct/kWh for solar and wind, 0.2 for the others.
    fn deduction(&self) -> Decimal {
        match self.technology {
            Technology::Solar(_) | Technology::WindOnshore | Technology::WindOffshore => DEDUCTION_SOLAR_WIND,
            _ => DEDUCTION_OTHER,
        }
    }

    /// A roof of § 48 Abs. 2 EEG 2027: on a building or noise barrier, under 20 kW grouped.
    fn small_roof_2027(&self) -> bool {
        matches!(self.technology, Technology::Solar(Solar::Building { .. }))
            && self.threshold_kw() < SMALL_KW_2027
    }

    fn feed_in_tariff_2027(&self, day: Date) -> Result<Cited<Price>, Error> {
        if self.is_plug_in() {
            return Err(Error::NotEntitled { basis: P27_21_1_S2 });
        }
        if self.tender.is_some() || self.threshold_kw() >= SMALL_KW_2027 || self.commissioned >= TARIFF_UNTIL
        {
            return Err(Error::NotEntitled { basis: P27_21_1_NR1 });
        }
        let roof = self.small_roof_2027();
        if let Some(first) = self.premium_since {
            if roof && first <= ONE_WAY_UNTIL && day >= first {
                return Err(Error::NotEntitled { basis: P27_21B_6 });
            }
        }
        let value = self.value_on(day)?;
        let (deduction, cite) = if roof {
            roof_deduction_2027(day.max(self.commissioned).year())
        } else {
            (self.deduction(), P27_53_1)
        };
        let tariff = value.value().checked_sub(Price::ct_per_kwh(deduction))?;
        Ok(Cited::new(tariff, value.basis().with(P27_21_1_NR1).with(cite)))
    }

    /// The rate for an eligible post-support plant using the [`AnnualDeduction`] for
    /// the delivery year. Supply the annual market value, before the § 23b cap.
    ///
    /// The deduction is halved from smart-meter installation (§ 53 Abs. 4 EEG 2023,
    /// § 53 Abs. 3 EEG 2027). See [`Plant::pass_through`] for eligibility, approval
    /// holds and the alternative with an explicit deduction.
    pub fn post_support_tariff(&self, day: Date, annual_market_value: Price) -> Result<Cited<Price>, Error> {
        let claim = self.post_support(day)?;
        let deduction = AnnualDeduction::on(day)?.amount;
        self.net_pass_through(day, annual_market_value, deduction, claim)
    }

    /// The pass-through (Weitergabe) for electricity fed in on `day`: the annual market value,
    /// at most 10 ct/kWh (§ 23b EEG 2027), less the deduction the TSOs publish under § 51
    /// Abs. 1 Nr. 3 lit. b EnFG, halved from the day a smart meter is installed (§ 53 Abs. 3).
    /// Never below zero.
    ///
    /// Open under EEG 2027 to statutory plants from 20 to under 50 kW, and to those under 20 kW
    /// commissioned from 2031 (§ 21 Abs. 1 S. 1 Nr. 3); others get [`Error::NotEntitled`]. Held
    /// by § 104 Abs. 1.
    ///
    /// Open also to post-support plants (ausgeförderte Anlagen, § 3 Nr. 3a): up to 100 kW, not
    /// onshore wind, commissioned before 2021, past the end of their support, from 2023-01-01 to
    /// 2032-12-31, if they had a feed-in tariff claim on 2020-12-31
    /// ([`Plant::with_tariff_on_2020_12_31`]): § 100 Abs. 7 EEG 2023 until 2026, § 100 Abs. 5
    /// EEG 2027 after, with the same formula. From 2027 held by § 104 Abs. 1 only if support ends
    /// on 2026-12-31 or later: a claim that existed before 2027 is not one "begründet" after it. Days before
    /// 2023, and plants without a tariff claim on 2020-12-31, which neither transition moves, get
    /// [`Error::NoData`].
    ///
    /// Returns [`Error::Overflow`] when the half deduction or positive net rate
    /// cannot be represented exactly.
    ///
    /// Supply the full, unhalved deduction. This uses your figure even when a notice
    /// is available. For post-support plants, [`Plant::post_support_tariff`] looks it up.
    /// Needs [`Plant::with_smart_meter`].
    ///
    /// ```
    /// use eeg::{Date, Kilowatt, Plant, Price, SmartMeter, Solar};
    /// use rust_decimal_macros::dec;
    /// let roof = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(30))?, Date::ymd(2027, 3, 1)?)
    ///     .with_smart_meter(SmartMeter::None);
    /// let paid = roof.pass_through(Date::ymd(2027, 6, 1)?, Price::ct_per_kwh(dec!(4.508)), Price::ct_per_kwh(dec!(0.4)))?;
    /// assert_eq!(paid.into_value(), Price::ct_per_kwh(dec!(4.108)));
    /// # Ok::<(), eeg::Error>(())
    /// ```
    #[doc(alias = "Weitergabe")]
    pub fn pass_through(
        &self,
        day: Date,
        annual_market_value: Price,
        deduction: Price,
    ) -> Result<Cited<Price>, Error> {
        let claim = if self.eeg2027() {
            let kw = self.threshold_kw();
            let small = kw < SMALL_KW_2027;
            if self.tender.is_some()
                || kw >= PASS_THROUGH_MAX_KW
                || (small && self.commissioned < TARIFF_UNTIL)
            {
                return Err(Error::NotEntitled { basis: P27_21_1_NR3 });
            }
            (Basis::from_slice(&[P27_21_1_NR3, P27_23B, P27_53_3]), self.hold(), P27_53_3)
        } else {
            self.post_support(day)?
        };
        self.net_pass_through(day, annual_market_value, deduction, claim)
    }

    fn net_pass_through(
        &self,
        day: Date,
        annual_market_value: Price,
        deduction: Price,
        (basis, hold, halving): (Basis, Option<Provision>, Provision),
    ) -> Result<Cited<Price>, Error> {
        let metered = match self.smart_meter {
            None => return Err(Error::MissingFact { fact: Fact::SmartMeter, basis: halving }),
            Some(SmartMeter::None) => false,
            Some(SmartMeter::Installed(d)) => day >= d,
            Some(SmartMeter::InstalledBefore(year)) if day.year() >= year => true,
            Some(SmartMeter::InstalledBefore(_)) => {
                return Err(Error::MissingFact { fact: Fact::SmartMeter, basis: halving });
            }
        };
        let capped = annual_market_value.min(Price::ct_per_kwh(PASS_THROUGH_CAP));
        // § 53 specifies no rounding. A checked decimal division can still lose digits.
        let deduction = if metered {
            let full = deduction.as_ct_per_kwh();
            let half = full.checked_div(Decimal::TWO).ok_or(Error::Overflow)?;
            if half.checked_mul(Decimal::TWO) != Some(full) {
                return Err(Error::Overflow);
            }
            Price::ct_per_kwh(half)
        } else {
            deduction
        };
        let paid = if capped <= deduction {
            Price::ZERO
        } else {
            let net = capped.checked_sub(deduction)?;
            let residual = crate::exact::Sum::default()
                .add(capped.as_ct_per_kwh())
                .and_then(|s| s.add(-deduction.as_ct_per_kwh()))
                .and_then(|s| s.add(-net.as_ct_per_kwh()))
                .ok_or(Error::Overflow)?;
            if !residual.sign().is_eq() {
                return Err(Error::Overflow);
            }
            net
        };
        Ok(Cited::new(paid, basis).held_by(hold))
    }

    /// The basis, hold and § 53 provision of a post-support plant's pass-through on `day`:
    /// § 100 Abs. 7 EEG 2023 from 2023, § 100 Abs. 5 EEG 2027 from 2027.
    fn post_support(&self, day: Date) -> Result<(Basis, Option<Provision>, Provision), Error> {
        let no_data = Error::NoData { subject: Subject::PassThrough, date: day };
        if day < EEG2023_FROM {
            return Err(no_data);
        }
        let eeg2027 = day >= EEG2027_FROM;
        let [definition, transition, entitled, value, deduction, until] = if eeg2027 {
            [P27_3_3A, P27_100_5, P27_21_1_NR3C, P27_23B, P27_53_3, P27_25_2]
        } else {
            [P23_3_3A, P23_100_7, P23_21_1_NR4, P23_23B, P23_53_4, P23_25_2]
        };
        let not_post_support = Error::NotEntitled { basis: definition };
        if self.technology == Technology::WindOnshore
            || self.commissioned >= POST_SUPPORT_BEFORE
            || self.threshold_kw() > POST_SUPPORT_MAX_KW
        {
            return Err(not_post_support);
        }
        let end = self.support_end()?.into_value();
        if day <= end {
            return Err(not_post_support);
        }
        if day > POST_SUPPORT_UNTIL {
            return Err(Error::NotEntitled { basis: until });
        }
        match self.tariff_2020 {
            None => return Err(Error::MissingFact { fact: Fact::TariffAtEndOf2020, basis: transition }),
            Some(false) => return Err(no_data),
            Some(true) => {}
        }
        // § 104 Abs. 1 EEG 2027 holds a claim that arises under EEG 2027: support ending from
        // 2026-12-31 on.
        let hold = if eeg2027 && end >= EEG2027_FROM.add_days(-1) { eeg2027_hold() } else { None };
        Ok((Basis::from_slice(&[transition, entitled, value, deduction, until]), hold, deduction))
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

    /// The Ausfallvergütung on `day`: the value less 20 %, rounded to two places (§ 53 Abs. 3).
    ///
    /// Only for plants whose capacity counting for the threshold is more than 100 kW; smaller
    /// ones get [`Error::NotEntitled`]. At most three months in a row and six in a calendar year
    /// (§ 21 Abs. 1 Nr. 3 EEG 2023, Nr. 2 in EEG 2017 and 2021); counting them is the caller's.
    /// EEG 2027 has none (§ 21 Abs. 1): [`Error::NotEntitled`].
    #[doc(alias = "Ausfallvergütung")]
    pub fn fallback_tariff(&self, day: Date) -> Result<Cited<Price>, Error> {
        if self.eeg2027() {
            return Err(Error::NotEntitled { basis: P27_21_1 });
        }
        let law = self.tariff_law()?;
        let entitlement = fallback_entitlement(law);
        if self.threshold_kw() <= FEED_IN_MAX_KW {
            return Err(Error::NotEntitled { basis: entitlement });
        }
        let value = self.value_on(day)?;
        let v = value.value().as_ct_per_kwh().checked_mul(FALLBACK_FACTOR).ok_or(Error::Overflow)?;
        Ok(Cited::new(
            Price::ct_per_kwh(v).round2(),
            value.basis().with(entitlement).with(fallback_deduction(law)),
        )
        .held_by(self.hold_on(day)))
    }

    /// The Mieterstromzuschlag (§ 48a): paid on top, per kWh delivered to tenants in the building
    /// or its quarter without passing through a grid (§ 21 Abs. 3).
    ///
    /// For solar on, at or in a building commissioned from 2021-01-01, up to 100 kW until 2022
    /// and up to 1 MW from 2023, with the degression, blending and grouping of
    /// [`Plant::applicable_value`]. EEG 2027 continues the chain and pays larger plants for the
    /// share of 1 MW in their capacity (§ 48a S. 2): the answer is then the rate per kWh of the
    /// whole delivery. Held by § 104 Abs. 1. An opt-in under § 102 does not raise it: that adds to
    /// the anzulegender Wert, and § 48a sets a value of its own.
    ///
    /// Other plants get [`Error::NotEntitled`], among them those with full feed-in, which deliver
    /// nothing on site; earlier plants get [`Error::NoData`].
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
        let rate = tenant_supplement(self.law())
            .ok_or(Error::NoData { subject: Subject::TenantSupplement, date: self.key_date() })?;
        if self.technology != Technology::Solar(Solar::Building { full_feed_in: false }) {
            // § 21 Abs. 3, which comes first in either law.
            return Err(Error::NotEntitled { basis: rate.basis[0] });
        }
        if !self.eeg2027() && !self.within(rate) {
            return Err(Error::NotEntitled { basis: rate.beyond });
        }
        Ok(self.banded(rate, Decimal::ZERO).held_by(self.hold()))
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
        // Capacity above the last band earns nothing, and dilutes the rate of the whole.
        let beyond = upper > from;
        if touched > 1 || beyond {
            if touched > 1 {
                basis = basis.with(blending(law));
            }
            value = weighted / (upper - lower);
            if value.scale() < 2 {
                value.rescale(2);
            }
        }
        Cited::new(Price::ct_per_kwh(value), basis)
    }

    fn tariff_law(&self) -> Result<Law, Error> {
        match self.law() {
            Some(l @ (Law::Eeg2017 | Law::Eeg2021 | Law::Eeg2023)) => Ok(l),
            _ => Err(Error::NoData { subject: Subject::Tariff, date: self.commissioned }),
        }
    }

    /// Which market value the premium is computed on: the monthly value for plants
    /// commissioned before 2023 or awarded before 2023, the annual value for the others; the
    /// technology's series for solar and wind, the plain spot mean for the rest (Anlage 1 Nr. 2,
    /// applied to every plant from 2025 by § 100 Abs. 43; Anlage 1 Nr. 2 EEG 2027, held by
    /// § 104 Abs. 1).
    pub fn market_value_basis(&self) -> Result<Cited<MarketValueBasis>, Error> {
        let anlage = if self.eeg2027() { P27_ANLAGE1_2 } else { P23_ANLAGE1_2 };
        let monthly = self.commissioned < EEG2023_FROM
            || match self.tender {
                None => false,
                Some(Tender { award: Some(a), .. }) => a.date < EEG2023_FROM,
                Some(Tender { award: None, .. }) => {
                    return Err(Error::MissingFact { fact: Fact::Award, basis: anlage });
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
            Basis::from_slice(&[anlage])
        };
        Ok(Cited::new(MarketValueBasis { period, series }, basis).held_by(self.hold()))
    }

    /// The Marktprämie for electricity fed in on `day` at a market value: the anzulegender Wert
    /// less the market value, never below zero (§ 23a; Anlage 1 Nr. 3 EEG 2027). Pass the value
    /// of the series and period [`market_value_basis`](Plant::market_value_basis) names. A
    /// plug-in device under EEG 2027 has none (§ 20 Abs. 1 S. 3), nor a plant after its waiver
    /// takes effect ([`Plant::with_premium_waiver`], § 21e): [`Error::NotEntitled`].
    ///
    /// ```
    /// use eeg::{Date, Kilowatt, Plant, Price, Solar};
    /// use rust_decimal_macros::dec;
    /// let plant = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(9.8))?, Date::ymd(2026, 8, 15)?);
    /// let premium = plant.market_premium(Date::ymd(2026, 9, 1)?, Price::ct_per_kwh(dec!(4.508)))?;
    /// assert_eq!(premium.into_value(), Price::ct_per_kwh(dec!(3.592)));
    /// # Ok::<(), eeg::Error>(())
    /// ```
    #[doc(alias = "Marktprämie")]
    pub fn market_premium(&self, day: Date, market_value: Price) -> Result<Cited<Price>, Error> {
        if self.eeg2027() && self.is_plug_in() {
            return Err(Error::NotEntitled { basis: P27_20_1_S3 });
        }
        if self.waived_from().is_some_and(|from| day >= from) {
            return Err(Error::NotEntitled { basis: P27_21E_1 });
        }
        let value = self.value_on(day)?;
        let mv = self.market_value_basis()?;
        let premium = value.value().checked_sub(market_value)?.max(Price::ZERO);
        let rule = if self.eeg2027() { P27_ANLAGE1_3 } else { P23_23A };
        Ok(Cited::new(premium, value.basis().with(rule).extend(*mv.basis())).held_by(self.hold_on(day)))
    }

    /// The refinancing contribution (§ 21d EEG 2027) for electricity fed in on `day`, from the
    /// annual market value of the series [`market_value_basis`](Plant::market_value_basis) names.
    /// [`RefinancingContribution::at`] gives a quarter hour's.
    ///
    /// Owed by plants of 200 kW and more under EEG 2027 with an award, or with a statutory value
    /// in direct marketing ([`Plant::with_direct_marketing`]); not by biomass other than sewage
    /// and landfill gas (§ 21d Abs. 2); not after a waiver takes effect (§ 21e). A plant that owes
    /// none gets [`Error::NotEntitled`] naming the provision whose condition it does not meet.
    /// Held by § 104 Abs. 1.
    ///
    /// ```
    /// use eeg::{Date, Kilowatt, Plant, Price, Solar};
    /// use rust_decimal_macros::dec;
    /// let park = Plant::solar(Solar::Other, Kilowatt::new(dec!(750))?, Date::ymd(2027, 3, 1)?).with_direct_marketing(true);
    /// let rb = park.refinancing_contribution(Date::ymd(2027, 6, 1)?, Price::ct_per_kwh(dec!(7.5)))?.into_value();
    /// assert_eq!(rb.yearly, Price::ct_per_kwh(dec!(1.30)));
    /// assert_eq!(rb.at(Price::ct_per_kwh(dec!(1.00)))?, Price::ct_per_kwh(dec!(0.50)));
    /// # Ok::<(), eeg::Error>(())
    /// ```
    #[doc(alias = "Refinanzierungsbeitrag")]
    #[doc(alias = "Rückzahlung")]
    pub fn refinancing_contribution(
        &self,
        day: Date,
        annual_market_value: Price,
    ) -> Result<Cited<RefinancingContribution>, Error> {
        if !self.eeg2027() || self.threshold_kw() < CONTRIBUTION_MIN_KW {
            return Err(Error::NotEntitled { basis: P27_21D_1 });
        }
        if matches!(self.technology, Technology::Biomass(_)) {
            return Err(Error::NotEntitled { basis: P27_21D_2 });
        }
        if self.waived_from().is_some_and(|from| day >= from) {
            return Err(Error::NotEntitled { basis: P27_21E_1 });
        }
        match (self.tender, self.direct_marketing) {
            (Some(Tender { award: None, .. }), _) => {
                return Err(Error::MissingFact { fact: Fact::Award, basis: P27_21D_1 });
            }
            (Some(_), _) | (None, Some(true)) => {}
            (None, Some(false)) => return Err(Error::NotEntitled { basis: P27_21D_1 }),
            (None, None) => return Err(Error::MissingFact { fact: Fact::DirectMarketing, basis: P27_21D_1 }),
        }
        let value = self.value_on(day)?;
        let yearly = annual_market_value.checked_sub(*value.value())?.max(Price::ZERO);
        let minimum = match self.technology {
            Technology::WindOffshore => MIN_REVENUE_OFFSHORE,
            Technology::Solar(_) => MIN_REVENUE_SOLAR,
            _ => MIN_REVENUE_OTHER,
        };
        let contribution = RefinancingContribution { yearly, minimum_revenue: Price::ct_per_kwh(minimum) };
        let basis = value.basis().with(P27_21D_1).with(P27_ANLAGE1_4_1).with(P27_ANLAGE1_4_2);
        Ok(Cited::new(contribution, basis).held_by(self.hold()))
    }
}
