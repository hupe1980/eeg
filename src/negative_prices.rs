//! § 51 in every version in force, and § 51b: which quarter hours a plant is paid nothing for.

use core::cmp::Ordering;
use core::fmt;
use core::ops::Range;

use rust_decimal::Decimal;

use crate::data::*;
use crate::exact::Sum;
use crate::plant::{Fuel, SmartMeter, Technology};
use crate::provision::{Basis, Provision};
use crate::time::{HOUR, QH};
use crate::unit::Kilowatt;
use crate::{Date, Error, Fact, Plant, Price, QuarterHour, Subject, Version};

/// The version of the negative-price rule that governs a plant.
///
/// Chosen by commissioning date, bid date and technology — never by the date of the price,
/// except that [`Regime::YearlyHours`] takes its threshold from the year of the price.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub enum Regime {
    /// Commissioned before 2016: no negative-price rule (§ 24 Abs. 3 Nr. 1 EEG 2014).
    NotApplicable,
    /// Commissioned 2016 – 2020 (or bid before 2021): zero for runs of at least six
    /// consecutive negative hours.
    SixHours,
    /// Commissioned 2021 – 2022 (or bid before 2023): at least four hours (§ 51 EEG 2021).
    FourHours,
    /// Commissioned or bid 2023 – 24.02.2025 (§ 51 F. 24.02.2025): at least four hours in
    /// 2023, three in 2024 and 2025, two in 2026, one from 2027 — by the Berlin year in which
    /// a run of negative prices starts.
    YearlyHours,
    /// Commissioned from 25.02.2025 (§ 51 Abs. 1): every quarter hour with a negative price.
    EveryQuarterHour,
    /// Tendered biogas, bid from 24.02.2025 (§ 51b, also in EEG 2027): every quarter hour with a
    /// price of at most 2 ct/kWh.
    TwoCents,
    /// Commissioned or bid 2027 – 2029 (§ 51 Abs. 1 Nr. 1 EEG 2027): every quarter hour with a
    /// negative spot price. Plants under 100 kW are exempt only while the grid operator takes
    /// their electricity or it goes to tenants, not in direct marketing (Abs. 2 Nr. 1).
    Eeg2027,
}

impl fmt::Display for Regime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Regime::NotApplicable => "no negative-price rule",
            Regime::SixHours => "runs of at least six negative hours",
            Regime::FourHours => "runs of at least four negative hours",
            Regime::YearlyHours => "runs of negative hours, threshold by calendar year",
            Regime::EveryQuarterHour => "every negative quarter hour",
            Regime::TwoCents => "every quarter hour at or below 2 ct/kWh",
            Regime::Eeg2027 => "every negative quarter hour (EEG 2027)",
        })
    }
}

/// How a rule decides on a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub enum Granularity {
    /// The price rule has no effect on this day, either because it does not apply or because the plant is exempt.
    NotApplicable,
    /// Each quarter hour by its own price: [`Rule::zeroes`] answers without a series.
    PerQuarterHour,
    /// Runs of negative calendar hours of at least `hours`: needs the prices around the
    /// quarter hour, i.e. [`Rule::apply`].
    HourRuns {
        /// The threshold that day.
        hours: u8,
    },
}

/// Whether a quarter hour is paid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum Status {
    /// This price rule leaves the applicable value unchanged. Other payment conditions still apply.
    Paid,
    /// The anzulegender Wert is zero.
    Zeroed,
    /// Not yet known: a run of negative hours reaches the edge of the prices given and has not
    /// reached its threshold, the series covers only part of the calendar hour, or the price
    /// would be zeroed but the plant's exemption that day turns on a fact not known
    /// ([`SmartMeter::InstalledBefore`]).
    Undetermined,
}

/// The negative-price rule for one plant, [`Plant::negative_price_rule`], of a regime with
/// stated facts, [`Regime::rule`], or of a regime alone, [`Regime::rule_without_exemptions`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rule {
    regime: Regime,
    /// `None`: no exemption is looked at.
    exemptions: Option<Exemptions>,
    /// § 51b cited from EEG 2027: a plant of that version.
    eeg2027: bool,
    /// The first day of a § 102 opt-in: [`Regime::Eeg2027`] from then on.
    opt_in: Option<Date>,
}

/// The facts the exemptions of § 51 read, for a caller that knows them without the plant's
/// dates — an invoice that states its regime, say. Every field is required: there are no defaults.
///
/// ```
/// use eeg::{Date, Exemptions, Kilowatt, Regime, SmartMeter, Solar, Technology};
/// use rust_decimal_macros::dec;
/// let facts = |kw| Exemptions {
///     technology: Technology::Solar(Solar::Other),
///     capacity: Kilowatt::new(kw).unwrap(),
///     grouped_capacity: Kilowatt::new(kw).unwrap(),
///     smart_meter: Some(SmartMeter::None),
///     direct_marketing: Some(false),
///     pilot_wind: false,
///     demonstration: false,
/// };
/// let day = Date::ymd(2026, 5, 1)?;
/// let exempt = Regime::YearlyHours.rule(facts(dec!(399)))?.exemption_on(day)?;
/// assert_eq!(exempt.unwrap().to_string(), "§ 51 Abs. 2 EEG 2023 (F. 24.02.2025)");
/// assert_eq!(Regime::YearlyHours.rule(facts(dec!(400)))?.exemption_on(day)?, None);
/// # Ok::<(), eeg::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Exemptions {
    /// The technology: wind has its own thresholds and the pilot exemption.
    pub technology: Technology,
    /// The plant's own installed capacity.
    pub capacity: Kilowatt,
    /// The capacity § 24 Abs. 1 groups it into ([`Plant::with_threshold_capacity`]); the own
    /// capacity if nothing is grouped. The thresholds read it wherever § 51 refers to § 24 —
    /// everywhere but EEG 2021 before 27.07.2021.
    pub grouped_capacity: Kilowatt,
    /// The smart-meter state; `None` if not stated. Asked under the current rule for 2 – 100 kW.
    pub smart_meter: Option<SmartMeter>,
    /// Whether the electricity is direct-marketed ([`Plant::with_direct_marketing`]); `None` if
    /// not stated. Asked under [`Regime::Eeg2027`] for 2 – 100 kW: only a plant whose electricity
    /// the grid operator takes, or that supplies tenants, is exempt (§ 51 Abs. 2 S. 1 Nr. 1).
    pub direct_marketing: Option<bool>,
    /// A pilot wind turbine ([`Plant::with_pilot_wind`]).
    pub pilot_wind: bool,
    /// A demonstration project ([`Plant::with_demonstration`]).
    pub demonstration: bool,
}

impl Exemptions {
    fn grouped_kw(&self) -> Decimal {
        // The group includes the plant itself, so it is never smaller.
        self.grouped_capacity.max(self.capacity).get()
    }
}

const fn yearly_threshold(year: i32) -> u8 {
    match year {
        ..=2023 => 4,
        2024 | 2025 => 3,
        2026 => 2,
        _ => 1,
    }
}

impl Regime {
    /// The rule of this regime with every plant exemption left out: the size thresholds, the
    /// smart-meter rule, pilot wind and demonstration projects.
    ///
    /// For a caller that has already chosen the regime and applies the exemptions itself, e.g.
    /// one classification of the prices for many groups of plants. The answers are those for a
    /// plant that no exemption covers; an exempt plant is paid whatever they say. For one plant
    /// use [`Plant::negative_price_rule`], which derives the regime and applies its exemptions.
    ///
    /// ```
    /// use eeg::{Date, Granularity, Price, QuarterHour, Regime};
    /// use rust_decimal_macros::dec;
    /// let staged = Regime::YearlyHours.rule_without_exemptions();
    /// assert_eq!(staged.granularity_on(Date::ymd(2025, 12, 31)?)?, Granularity::HourRuns { hours: 3 });
    /// assert_eq!(staged.granularity_on(Date::ymd(2026, 1, 1)?)?, Granularity::HourRuns { hours: 2 });
    ///
    /// let biogas = Regime::TwoCents.rule_without_exemptions();
    /// let noon = QuarterHour::start_of(Date::ymd(2026, 5, 10)?) + 48;
    /// assert_eq!(biogas.zeroes(noon, Price::ct_per_kwh(dec!(2.000)))?, Some(true));
    /// assert_eq!(biogas.zeroes(noon, Price::ct_per_kwh(dec!(2.001)))?, Some(false));
    /// # Ok::<(), eeg::Error>(())
    /// ```
    pub const fn rule_without_exemptions(self) -> Rule {
        Rule { regime: self, exemptions: None, eeg2027: matches!(self, Regime::Eeg2027), opt_in: None }
    }

    /// The rule of this regime with the exemptions the facts grant: for a caller that knows the
    /// regime and the facts but not the plant's dates. Zeroes and exempts as
    /// [`Plant::negative_price_rule`] does for a plant with the same facts. Without the plant it
    /// cannot tell which law's § 51b a [`Regime::TwoCents`] plant is under, and cites EEG 2023;
    /// for biogas bid from 2027 the plant's own rule cites § 51b EEG 2027.
    ///
    /// Fails with [`Error::MissingFact`] under the current rule for 2 – 100 kW (grouped) without
    /// a smart-meter state, and under [`Regime::Eeg2027`] without the sale form; a
    /// direct-marketed plant needs no smart-meter state there.
    pub fn rule(self, facts: Exemptions) -> Result<Rule, Error> {
        let kw = facts.grouped_kw();
        let asked = kw >= Decimal::TWO && kw < Decimal::ONE_HUNDRED;
        let missing = |fact, basis| Err(Error::MissingFact { fact, basis });
        match self {
            Regime::EveryQuarterHour if asked && facts.smart_meter.is_none() => {
                return missing(Fact::SmartMeter, P23_51_2_NR1);
            }
            Regime::Eeg2027 if asked && facts.direct_marketing.is_none() => {
                return missing(Fact::DirectMarketing, P27_51_2_NR1);
            }
            Regime::Eeg2027
                if asked && facts.direct_marketing == Some(false) && facts.smart_meter.is_none() =>
            {
                return missing(Fact::SmartMeter, P27_51_2_NR1);
            }
            _ => {}
        }
        Ok(Rule { regime: self, exemptions: Some(facts), eeg2027: self == Regime::Eeg2027, opt_in: None })
    }
}

const ABS_45_FROM: Date = Date::new(2025, 1, 1);
const SWITCH_DAY: Date = Date::new(2025, 10, 1);

impl Plant {
    /// The version of the negative-price rule this plant is under, chosen by commissioning, bid
    /// date and technology. Needs no exemption facts: for a cohort decision.
    ///
    /// Never fails for a plant too old for one: that is [`Regime::NotApplicable`]. An opt-in
    /// ([`Plant::with_opt_in`]) leaves it unchanged; [`Rule::regime_on`] follows it. Fails with
    /// [`Error::NoData`] for a bid or a statutory plant commissioned after 2029-12-31, which § 51
    /// Abs. 1 Nr. 2 EEG 2027 also zeroes by an intraday reference price not yet defined.
    #[doc(alias = "Kohorte")]
    pub fn regime(&self) -> Result<Regime, Error> {
        let key = self.key_date();
        let biogas_51b = matches!(self.technology, Technology::Biomass(Fuel::Biogas))
            && self.tender.is_some_and(|t| t.bid_date >= BIOGAS_51B_BIDS_FROM);
        let intraday = match self.tender {
            Some(t) => t.bid_date >= INTRADAY_FROM,
            None => self.commissioned >= INTRADAY_FROM,
        };
        Ok(if biogas_51b {
            Regime::TwoCents
        } else if key >= EEG2027_FROM && intraday {
            return Err(Error::NoData { subject: Subject::IntradayReferencePrice, date: key });
        } else if key >= EEG2027_FROM {
            Regime::Eeg2027
        } else if self.commissioned < NEGATIVE_PRICES_FROM {
            // § 24 Abs. 3 Nr. 1 EEG 2014 asks for commissioning only, not the bid date.
            Regime::NotApplicable
        } else if key < EEG2021_FROM {
            Regime::SixHours
        } else if key < EEG2023_FROM {
            Regime::FourHours
        } else if key < CURRENT_51_FROM {
            Regime::YearlyHours
        } else {
            Regime::EveryQuarterHour
        })
    }

    /// The negative-price rule this plant is under: its [`regime`](Plant::regime) with the
    /// exemptions its facts grant.
    ///
    /// Fails as [`Plant::regime`] does, and with [`Error::MissingFact`] for a plant of 2 – 100 kW
    /// (grouped): under the current EEG 2023 rule without a smart-meter statement; under
    /// [`Regime::Eeg2027`] without the sale form ([`Plant::with_direct_marketing`]), and, if not
    /// direct-marketed, without a smart-meter statement. An opt-in that § 102 EEG 2027 does not
    /// allow fails as [`Plant::with_opt_in`] says.
    ///
    /// ```
    /// use eeg::{Date, Kilowatt, Plant, Regime, Solar};
    /// use rust_decimal_macros::dec;
    /// let plant = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(750))?, Date::ymd(2023, 6, 1)?);
    /// assert_eq!(plant.negative_price_rule()?.regime(), Regime::YearlyHours);
    /// # Ok::<(), eeg::Error>(())
    /// ```
    #[doc(alias = "§ 51")]
    #[doc(alias = "negative Preise")]
    pub fn negative_price_rule(&self) -> Result<Rule, Error> {
        let rule = self.regime()?.rule(Exemptions {
            technology: self.technology,
            capacity: self.capacity,
            grouped_capacity: self.threshold.unwrap_or(self.capacity),
            smart_meter: self.smart_meter,
            direct_marketing: self.direct_marketing,
            pilot_wind: self.pilot_wind,
            demonstration: self.demonstration,
        })?;
        Ok(Rule { eeg2027: self.version() == Version::Eeg2027, opt_in: self.opted_in()?, ..rule })
    }
}

impl Rule {
    /// The version of the rule, from commissioning, bid and technology.
    pub fn regime(&self) -> Regime {
        self.regime
    }

    /// The version that decides on a Berlin day: [`regime`](Self::regime), or
    /// [`Regime::Eeg2027`] once a § 102 opt-in has taken effect ([`Plant::with_opt_in`]).
    pub fn regime_on(&self, day: Date) -> Regime {
        if self.opted_in(day) { Regime::Eeg2027 } else { self.regime }
    }

    fn opted_in(&self, day: Date) -> bool {
        self.opt_in.is_some_and(|from| day >= from)
    }

    /// The provision that holds the rule back on a Berlin day, if one does: § 104 Abs. 1 for a
    /// plant under EEG 2027, or opted into its rule by that day, until the EU approval, as in
    /// [`Cited::held`](crate::Cited::held). What the rule zeroes is then provisional too.
    ///
    /// [`Regime::TwoCents`] without a plant cannot tell which law it is under and answers `None`.
    pub fn held_on(&self, day: Date) -> Option<Provision> {
        if self.eeg2027 || self.opted_in(day) { eeg2027_hold() } else { None }
    }

    /// The provision that exempts the plant on a Berlin day, if one does: it is then paid
    /// whatever the price. `Ok(None)` also where there is no rule to be exempt from
    /// ([`Regime::NotApplicable`], [`Regime::rule_without_exemptions`]).
    ///
    /// Fails with [`Error::MissingFact`] where the exemption that day turns on a fact not known:
    /// a day before the year of [`SmartMeter::InstalledBefore`].
    ///
    /// ```
    /// use eeg::{Date, Kilowatt, Plant, Solar};
    /// use rust_decimal_macros::dec;
    /// let plant = Plant::solar(Solar::Other, Kilowatt::new(dec!(300))?, Date::ymd(2023, 6, 1)?);
    /// let exemption = plant.negative_price_rule()?.exemption_on(Date::ymd(2026, 5, 1)?)?;
    /// assert_eq!(exemption.unwrap().to_string(), "§ 51 Abs. 2 EEG 2023 (F. 24.02.2025)");
    /// # Ok::<(), eeg::Error>(())
    /// ```
    pub fn exemption_on(&self, day: Date) -> Result<Option<Provision>, Error> {
        let Some(facts) = self.exemptions else { return Ok(None) };
        let grouped = facts.grouped_kw();
        let wind = facts.technology.is_wind();
        let year = day.year();
        let pilot = wind && facts.pilot_wind;
        let below = |t: Decimal, kw: i64, wind_kw: i64| t < Decimal::from(if wind { wind_kw } else { kw });
        Ok(match self.regime_on(day) {
            Regime::NotApplicable | Regime::TwoCents => None,
            Regime::SixHours if year <= 2016 => {
                (below(grouped, 500, 3000) || facts.demonstration).then_some(P14_24_3)
            }
            Regime::SixHours => (below(grouped, 500, 3000) || pilot).then_some(P17_51_3),
            Regime::FourHours if day < EEG2021_GROUPING_FROM => {
                (below(facts.capacity.get(), 500, 500) || pilot).then_some(P21_51_2_ORIG)
            }
            Regime::FourHours => (below(grouped, 500, 500) || pilot).then_some(P21_51_2),
            Regime::YearlyHours => (below(grouped, 400, 400) || pilot).then_some(P23_51_2_F25),
            Regime::Eeg2027 => {
                if grouped < Decimal::TWO && FESTLEGUNG_2KW.is_none_or(|d| year <= d.year()) {
                    Some(P27_51_2_NR2)
                } else if grouped < Decimal::ONE_HUNDRED && !self.opted_in(day) {
                    // An opt-in starts after the smart meter's year, which ends Nr. 1.
                    match facts.direct_marketing {
                        Some(true) => None,
                        None => {
                            return Err(Error::MissingFact {
                                fact: Fact::DirectMarketing,
                                basis: P27_51_2_NR1,
                            });
                        }
                        Some(false) => match facts.smart_meter {
                            Some(SmartMeter::Installed(d)) if year > d.year() => None,
                            Some(SmartMeter::InstalledBefore(from)) if year >= from => None,
                            Some(SmartMeter::InstalledBefore(_)) => {
                                return Err(Error::MissingFact {
                                    fact: Fact::SmartMeter,
                                    basis: P27_51_2_NR1,
                                });
                            }
                            _ => Some(P27_51_2_NR1),
                        },
                    }
                } else {
                    None
                }
            }
            Regime::EveryQuarterHour => {
                if grouped < Decimal::TWO && FESTLEGUNG_2KW.is_none_or(|d| year <= d.year()) {
                    Some(P23_51_2_NR2)
                } else if grouped < Decimal::ONE_HUNDRED {
                    match facts.smart_meter {
                        Some(SmartMeter::Installed(d)) if year > d.year() => None,
                        Some(SmartMeter::InstalledBefore(from)) if year >= from => None,
                        Some(SmartMeter::InstalledBefore(_)) => {
                            return Err(Error::MissingFact { fact: Fact::SmartMeter, basis: P23_51_2_NR1 });
                        }
                        _ => Some(P23_51_2_NR1),
                    }
                } else {
                    None
                }
            }
        })
    }

    /// The provisions that decide this plant's quarter hours on a Berlin day: the rule, or the
    /// exemption that day. The six-hour rule is cited by the paragraph in force on the day
    /// (EEG 2014 in 2016, EEG 2017 to 2020, EEG 2021 from 2021). Fails as
    /// [`exemption_on`](Self::exemption_on).
    pub fn basis_on(&self, day: Date) -> Result<Basis, Error> {
        let regime = self.regime_on(day);
        if regime == Regime::NotApplicable {
            return Ok(Basis::from_slice(&[P14_24_3_NR1]));
        }
        if let Some(exemption) = self.exemption_on(day)? {
            return Ok(Basis::from_slice(&[exemption]));
        }
        let base = match regime {
            Regime::SixHours if day.year() <= 2016 => Basis::from_slice(&[P14_24_1]),
            Regime::SixHours if day.year() <= 2020 => Basis::from_slice(&[P17_51_1]),
            Regime::SixHours => Basis::from_slice(&[P21_51_1, P21_100_2_NR13]),
            Regime::FourHours => Basis::from_slice(&[P21_51_1, P23_100_1]),
            Regime::YearlyHours => Basis::from_slice(&[P23_51_1_F25, P23_100_46]),
            Regime::EveryQuarterHour => Basis::from_slice(&[P23_51_1]),
            Regime::Eeg2027 if self.opted_in(day) => {
                return Ok(Basis::from_slice(&[P27_102, P27_51_1_NR1]));
            }
            Regime::Eeg2027 => return Ok(Basis::from_slice(&[P27_51_1_NR1])),
            Regime::TwoCents if self.eeg2027 => return Ok(Basis::from_slice(&[P27_51B])),
            Regime::TwoCents | Regime::NotApplicable => {
                return Ok(Basis::from_slice(&[P23_51B, P23_100_37]));
            }
        };
        let abs_45 = match regime {
            Regime::EveryQuarterHour => day >= ABS_45_FROM && day < SWITCH_DAY,
            _ => day >= ABS_45_FROM,
        };
        Ok(if abs_45 { base.with(P23_100_45) } else { base })
    }

    /// How the rule decides on a Berlin day. A run across New Year takes the hours of the day
    /// it starts on; one across the start of an opt-in counts in full for the hours before it.
    /// Fails as [`exemption_on`](Self::exemption_on).
    pub fn granularity_on(&self, day: Date) -> Result<Granularity, Error> {
        if self.exemption_on(day)?.is_some() {
            return Ok(Granularity::NotApplicable);
        }
        Ok(self.bare_granularity(day))
    }

    /// The granularity with no exemption looked at.
    fn bare_granularity(&self, day: Date) -> Granularity {
        match self.regime_on(day) {
            Regime::NotApplicable => Granularity::NotApplicable,
            Regime::SixHours => Granularity::HourRuns { hours: 6 },
            Regime::FourHours => Granularity::HourRuns { hours: 4 },
            Regime::YearlyHours => Granularity::HourRuns { hours: yearly_threshold(day.year()) },
            Regime::EveryQuarterHour | Regime::TwoCents | Regime::Eeg2027 => Granularity::PerQuarterHour,
        }
    }

    /// Whether one quarter hour is zeroed, from its own price — `Ok(None)` when the rule needs
    /// the run around it ([`Granularity::HourRuns`]); use [`Rule::apply`] then.
    ///
    /// Before delivery 2025-10-01 the spot price is the hourly price (§ 100 Abs. 45 S. 1):
    /// pass the hour's price for each of its quarter hours.
    ///
    /// Fails as [`exemption_on`](Self::exemption_on), but only for a price the rule would zero:
    /// a quarter hour paid either way is `Ok(Some(false))`.
    pub fn zeroes(&self, quarter_hour: QuarterHour, price: Price) -> Result<Option<bool>, Error> {
        let day = quarter_hour.berlin_date();
        let bare = match self.bare_granularity(day) {
            Granularity::NotApplicable => return Ok(Some(false)),
            Granularity::PerQuarterHour => self.zeroes_price(price.as_ct_per_kwh().cmp(&self.limit())),
            Granularity::HourRuns { .. } => {
                return Ok(if self.exemption_on(day)?.is_some() { Some(false) } else { None });
            }
        };
        if !bare {
            return Ok(Some(false));
        }
        Ok(Some(self.exemption_on(day)?.is_none()))
    }

    fn limit(&self) -> Decimal {
        if self.regime == Regime::TwoCents { BIOGAS_THRESHOLD_CT } else { Decimal::ZERO }
    }

    /// Whether a price comparing so to the limit zeroes: `< 0`, or `≤ 2 ct` for § 51b.
    fn zeroes_price(&self, ord: Ordering) -> bool {
        match self.regime {
            Regime::TwoCents => ord != Ordering::Greater,
            _ => ord == Ordering::Less,
        }
    }

    fn run_threshold(&self, run_start: Date) -> i64 {
        match self.regime {
            Regime::SixHours => 6,
            Regime::FourHours => 4,
            _ => yearly_threshold(run_start.year()) as i64,
        }
    }

    /// Classifies a series of day-ahead prices.
    ///
    /// `prices` are `(quarter hour, price)` in order, without gaps or duplicates. Until
    /// delivery 2025-10-01 00:00 Berlin entries may be hourly (each starting on a full hour
    /// and standing for its four quarter hours) or quarter-hourly repeating the hour's price;
    /// from then on they are quarter-hourly. A series may cross that switch; a change of
    /// resolution anywhere else is [`Error::Resolution`].
    ///
    /// The resolution before the switch is read from the first step: a series whose first two
    /// entries are an hour apart is hourly. A series of one entry is one quarter hour.
    ///
    /// Validation is eager and linear; classification is lazy and allocates nothing.
    ///
    /// Use quarter-hour prices after the switch: an hourly series published after it (e.g.
    /// SMARD's) is a rounded mean whose sign can differ from the exact mean of § 100 Abs. 45.
    pub fn apply<'a>(&self, prices: &'a [(QuarterHour, Price)]) -> Result<Classification<'a>, Error> {
        let switch = SWITCH.unix_seconds();
        let mut pre_step: Option<i64> = None;
        let mut last_step = 0;
        for i in 1..prices.len() {
            let (prev, cur) = (prices[i - 1].0, prices[i].0);
            let d = cur.unix_seconds() - prev.unix_seconds();
            if d < 0 {
                return Err(Error::Unsorted { index: i });
            }
            if d == 0 {
                return Err(Error::Duplicate { at: cur });
            }
            let expected = if prev.unix_seconds() < switch {
                *pre_step.get_or_insert(if d == HOUR { HOUR } else { QH })
            } else if d == HOUR && last_step == HOUR {
                return Err(Error::Resolution { at: prev });
            } else {
                QH
            };
            if expected == HOUR && prev.unix_seconds().rem_euclid(HOUR) != 0 {
                return Err(Error::Misaligned { index: i - 1 });
            }
            match d.cmp(&expected) {
                Ordering::Greater => return Err(Error::Gap { after: prev }),
                Ordering::Less => return Err(Error::Resolution { at: cur }),
                Ordering::Equal => {}
            }
            last_step = d;
        }
        let hourly = if pre_step == Some(HOUR) {
            prices.partition_point(|(q, _)| q.unix_seconds() < switch)
        } else {
            0
        };
        if let Some(i) = hourly.checked_sub(1) {
            if prices[i].0.unix_seconds().rem_euclid(HOUR) != 0 {
                return Err(Error::Misaligned { index: i });
            }
        }
        let len = (4 * hourly + (prices.len() - hourly)) as i64;
        Ok(Classification {
            rule: *self,
            prices,
            hourly,
            start: prices.first().map_or(0, |(q, _)| q.index()),
            len,
            from: 0,
            to: len,
        })
    }
}

/// A classified price series, or a window of one: [`Rule::apply`], [`Classification::within`].
///
/// Counts and sums cover the window; the runs that decide a quarter hour are judged on the
/// whole series, so a month passed with a day of prices on either side gets the runs across
/// its boundaries right.
#[derive(Debug, Clone, Copy)]
pub struct Classification<'a> {
    rule: Rule,
    prices: &'a [(QuarterHour, Price)],
    hourly: usize,
    start: i64,
    len: i64,
    from: i64,
    to: i64,
}

/// A maximal stretch of consecutive quarter hours with the same non-paid status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Run {
    /// The first quarter hour.
    pub start: QuarterHour,
    /// The quarter hour after the last.
    pub end: QuarterHour,
    /// `Zeroed` or `Undetermined`.
    pub status: Status,
}

impl Run {
    /// The number of quarter hours.
    pub fn quarter_hours(&self) -> u32 {
        u32::try_from(self.end.index() - self.start.index()).unwrap_or(u32::MAX)
    }
}

#[derive(Clone, Copy)]
struct Cached {
    lo: i64,
    hi: i64,
    status: Status,
}

impl<'a> Classification<'a> {
    /// The rule that classified the series.
    pub fn rule(&self) -> Rule {
        self.rule
    }

    /// The status of a quarter hour, or `None` outside the window.
    pub fn status(&self, quarter_hour: QuarterHour) -> Option<Status> {
        let off = quarter_hour.index() - self.start;
        (self.from..self.to).contains(&off).then(|| self.status_at(off, &mut None))
    }

    /// Every quarter hour of the window with its status, in order.
    pub fn iter(&self) -> impl Iterator<Item = (QuarterHour, Status)> + 'a {
        let c = *self;
        let mut cache = None;
        (c.from..c.to).map(move |off| (QuarterHour::from_index(c.start + off), c.status_at(off, &mut cache)))
    }

    /// The zeroed and undetermined stretches of the window, in order.
    pub fn runs(&self) -> impl Iterator<Item = Run> + 'a {
        let mut it = self.iter().peekable();
        core::iter::from_fn(move || {
            let (start, status) = it.find(|(_, s)| *s != Status::Paid)?;
            let mut end = start.next();
            while let Some((q, _)) = it.next_if(|(_, s)| *s == status) {
                end = q.next();
            }
            Some(Run { start, end, status })
        })
    }

    /// The same series, counting only the quarter hours in `window`. For calendar periods use
    /// [`within_day`](Self::within_day), [`within_month`](Self::within_month) and
    /// [`within_year`](Self::within_year).
    pub fn within(&self, window: Range<QuarterHour>) -> Classification<'a> {
        let from = (window.start.index() - self.start).clamp(self.from, self.to);
        let to = (window.end.index() - self.start).clamp(from, self.to);
        Classification { from, to, ..*self }
    }

    /// The quarter hours of one Berlin calendar day: 96, or 92 and 100 on the days summer
    /// time starts and ends.
    pub fn within_day(&self, day: Date) -> Classification<'a> {
        self.within(QuarterHour::start_of(day)..QuarterHour::end_of(day))
    }

    /// The Berlin calendar month that `day` lies in: the window a monthly settlement covers.
    ///
    /// ```
    /// # use eeg::{Date, Kilowatt, Plant, Price, QuarterHour, Solar};
    /// # use rust_decimal_macros::dec;
    /// # let plant = Plant::solar(Solar::Other, Kilowatt::new(dec!(750))?, Date::ymd(2023, 6, 1)?);
    /// # let start = QuarterHour::start_of(Date::ymd(2026, 4, 30)?);
    /// # let prices: Vec<_> = (0..3072).map(|i| (start + i, Price::eur_per_mwh(dec!(40)))).collect();
    /// let view = plant.negative_price_rule()?.apply(&prices)?; // 30 April – 1 June
    /// let may = view.within_month(Date::ymd(2026, 5, 1)?);
    /// assert_eq!(may.quarter_hours(), 31 * 96);
    /// assert_eq!(may.undetermined_quarter_hours(), 0);
    /// # Ok::<(), eeg::Error>(())
    /// ```
    pub fn within_month(&self, day: Date) -> Classification<'a> {
        let first = Date::new(day.year() as i16, day.month(), 1);
        self.within(QuarterHour::start_of(first)..QuarterHour::end_of(day.end_of_month()))
    }

    /// A Berlin calendar year: the count [`Plant::extension`] takes per year. Empty for a year
    /// outside 1900 – 2200.
    pub fn within_year(&self, year: i32) -> Classification<'a> {
        match (Date::ymd(year, 1, 1), Date::ymd(year, 12, 31)) {
            (Ok(first), Ok(last)) => self.within(QuarterHour::start_of(first)..QuarterHour::end_of(last)),
            _ => Classification { to: self.from, ..*self },
        }
    }

    /// The number of quarter hours in the window.
    pub fn quarter_hours(&self) -> u32 {
        u32::try_from(self.to - self.from).unwrap_or(u32::MAX)
    }

    /// Zeroed quarter hours in the window.
    pub fn zeroed_quarter_hours(&self) -> u32 {
        self.count(Status::Zeroed)
    }

    /// Undetermined quarter hours in the window: zero before a window is settled.
    pub fn undetermined_quarter_hours(&self) -> u32 {
        self.count(Status::Undetermined)
    }

    fn count(&self, status: Status) -> u32 {
        let n = self.iter().filter(|(_, s)| *s == status).count();
        u32::try_from(n).unwrap_or(u32::MAX)
    }

    /// Berlin calendar days of the window with at least one zeroed quarter hour: the days of
    /// § 51 Abs. 3. In a month the plant is paid the Ausfallvergütung, the operator reports
    /// the energy fed in while prices were negative; otherwise that month's payment drops by
    /// 5 % for each such day.
    pub fn affected_days(&self) -> u32 {
        let mut last = None;
        let mut days = 0u32;
        for (q, s) in self.iter() {
            if s == Status::Zeroed {
                let day = q.berlin_date();
                if last != Some(day) {
                    days = days.saturating_add(1);
                    last = Some(day);
                }
            }
        }
        days
    }

    /// The sum of a per-quarter-hour quantity (kWh fed in, say) over the zeroed quarter hours
    /// of the window. Quantities outside the window are ignored; check
    /// [`undetermined_quarter_hours`](Self::undetermined_quarter_hours) before settling.
    ///
    /// Exact and the same in every order; only a total with more digits than a decimal holds is
    /// rounded, once. [`Error::Overflow`] if the total is out of the range of a decimal.
    pub fn sum_over(
        &self,
        quantities: impl IntoIterator<Item = (QuarterHour, Decimal)>,
    ) -> Result<Decimal, Error> {
        let mut cache = None;
        let mut total = Sum::default();
        for (q, amount) in quantities {
            let off = q.index() - self.start;
            if (self.from..self.to).contains(&off) && self.status_at(off, &mut cache) == Status::Zeroed {
                total = total.add(amount).ok_or(Error::Overflow)?;
            }
        }
        total.to_decimal().ok_or(Error::Overflow)
    }

    fn price_at(&self, off: i64) -> Decimal {
        let off = off as usize;
        let i = if off < 4 * self.hourly { off / 4 } else { off - 3 * self.hourly };
        self.prices[i].1.as_ct_per_kwh()
    }

    /// How the mean price of the calendar hour starting at `hour_off` compares to `limit`;
    /// `None` if the series does not cover the whole hour.
    fn hour_cmp(&self, hour_off: i64, limit: Decimal) -> Option<Ordering> {
        if hour_off < 0 || hour_off + 4 > self.len {
            return None;
        }
        // The sum against four times the limit: no division, nothing rounded. Five terms fit.
        let excess = Sum::default().add(limit * Decimal::from(-4))?;
        (0..4).try_fold(excess, |sum, k| sum.add(self.price_at(hour_off + k))).map(Sum::sign)
    }

    fn status_at(&self, off: i64, cache: &mut Option<Cached>) -> Status {
        let abs = self.start + off;
        let day = QuarterHour::from_index(abs).berlin_date();
        let rule = &self.rule;
        let unknown = match rule.exemption_on(day) {
            Ok(Some(_)) => return Status::Paid,
            Ok(None) => false,
            Err(_) => true,
        };
        // An unknown exemption leaves a quarter hour paid if the rule would pay it anyway.
        let status = self.bare_status(off, abs, day, cache);
        if unknown && status != Status::Paid { Status::Undetermined } else { status }
    }

    fn bare_status(&self, off: i64, abs: i64, day: Date, cache: &mut Option<Cached>) -> Status {
        let rule = &self.rule;
        match rule.bare_granularity(day) {
            Granularity::NotApplicable => Status::Paid,
            Granularity::PerQuarterHour => {
                let ord = if abs >= SWITCH.index() {
                    Some(self.price_at(off).cmp(&rule.limit()))
                } else {
                    self.hour_cmp(off - abs.rem_euclid(4), rule.limit())
                };
                match ord {
                    None => Status::Undetermined,
                    Some(o) if rule.zeroes_price(o) => Status::Zeroed,
                    Some(_) => Status::Paid,
                }
            }
            Granularity::HourRuns { .. } => {
                if let Some(c) = cache {
                    if (c.lo..c.hi).contains(&off) {
                        return c.status;
                    }
                }
                self.run_status(off - abs.rem_euclid(4), cache)
            }
        }
    }

    fn run_status(&self, hour: i64, cache: &mut Option<Cached>) -> Status {
        let negative = |h| self.hour_cmp(h, Decimal::ZERO).map(|o| o == Ordering::Less);
        match negative(hour) {
            None => return Status::Undetermined,
            Some(false) => {
                *cache = Some(Cached { lo: hour, hi: hour + 4, status: Status::Paid });
                return Status::Paid;
            }
            Some(true) => {}
        }
        let (mut lo, mut hi) = (hour, hour);
        let open_lo = loop {
            match negative(lo - 4) {
                Some(true) => lo -= 4,
                Some(false) => break false,
                None => break true,
            }
        };
        let open_hi = loop {
            match negative(hi + 4) {
                Some(true) => hi += 4,
                Some(false) => break false,
                None => break true,
            }
        };
        let hours = (hi - lo) / 4 + 1;
        let start_day = QuarterHour::from_index(self.start + lo).berlin_date();
        let status = if hours >= self.rule.run_threshold(start_day) {
            Status::Zeroed
        } else if open_lo || open_hi {
            Status::Undetermined
        } else {
            Status::Paid
        };
        *cache = Some(Cached { lo, hi: hi + 4, status });
        status
    }
}
