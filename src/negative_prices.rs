//! § 51 in every version in force, and § 51b: which quarter hours a plant is paid nothing for.

use core::cmp::Ordering;
use core::fmt;
use core::ops::Range;

use rust_decimal::Decimal;

use crate::data::*;
use crate::plant::{Fuel, SmartMeter, Technology};
use crate::provision::{Basis, Provision};
use crate::time::{HOUR, QH};
use crate::{Date, Error, Fact, Plant, Price, QuarterHour};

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
    /// Tendered biogas, bid from 24.02.2025 (§ 51b): every quarter hour with a price of at most
    /// 2 ct/kWh.
    TwoCents,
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
        })
    }
}

/// How a rule decides on a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub enum Granularity {
    /// The plant is paid regardless of the price: no rule, or exempt that day.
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
    /// Paid as usual.
    Paid,
    /// The anzulegender Wert is zero.
    Zeroed,
    /// Not yet known: a run of negative hours reaches the edge of the prices given and has not
    /// reached its threshold, or the series covers only part of the calendar hour.
    Undetermined,
}

/// The negative-price rule for one plant, [`Plant::negative_price_rule`], or of a regime
/// alone, [`Regime::rule_without_exemptions`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rule {
    regime: Regime,
    /// `None`: no exemption is looked at.
    exemptible: Option<Exemptible>,
}

/// The plant facts the exemptions depend on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Exemptible {
    wind: bool,
    threshold_kw: Decimal,
    smart_meter: Option<SmartMeter>,
    pilot_wind: bool,
    demonstration: bool,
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
    /// assert_eq!(staged.granularity_on(Date::ymd(2025, 12, 31)?), Granularity::HourRuns { hours: 3 });
    /// assert_eq!(staged.granularity_on(Date::ymd(2026, 1, 1)?), Granularity::HourRuns { hours: 2 });
    ///
    /// let biogas = Regime::TwoCents.rule_without_exemptions();
    /// let noon = QuarterHour::start_of(Date::ymd(2026, 5, 10)?) + 48;
    /// assert_eq!(biogas.zeroes(noon, Price::ct_per_kwh(dec!(2.000))), Some(true));
    /// assert_eq!(biogas.zeroes(noon, Price::ct_per_kwh(dec!(2.001))), Some(false));
    /// # Ok::<(), eeg::Error>(())
    /// ```
    pub const fn rule_without_exemptions(self) -> Rule {
        Rule { regime: self, exemptible: None }
    }
}

const ABS_45_FROM: Date = Date::new(2025, 1, 1);
const SWITCH_DAY: Date = Date::new(2025, 10, 1);

impl Plant {
    /// The negative-price rule this plant is under.
    ///
    /// Never fails for a plant too old for one: that is [`Regime::NotApplicable`]. Fails with
    /// [`Error::MissingFact`] for a plant of 2 – 100 kW under the current version without a
    /// smart-meter statement, [`Error::AwaitsStateAid`] for a declared § 100 Abs. 47 opt-in,
    /// [`Error::NoData`] for commissioning from 2027.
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
        if self.opt_in.is_some() {
            return Err(Error::AwaitsStateAid { basis: P23_100_47 });
        }
        self.version()?;
        let key = self.key_date();
        let biogas_51b = matches!(self.technology, Technology::Biomass(Fuel::Biogas))
            && self.tender.is_some_and(|t| t.bid_date >= BIOGAS_51B_BIDS_FROM);
        let regime = if biogas_51b {
            Regime::TwoCents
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
        };
        let threshold_kw = self.threshold_kw();
        if regime == Regime::EveryQuarterHour
            && threshold_kw >= Decimal::TWO
            && threshold_kw < Decimal::ONE_HUNDRED
            && self.smart_meter.is_none()
        {
            return Err(Error::MissingFact { fact: Fact::SmartMeter, basis: P23_51_2_NR1 });
        }
        Ok(Rule {
            regime,
            exemptible: Some(Exemptible {
                wind: self.technology.is_wind(),
                threshold_kw,
                smart_meter: self.smart_meter,
                pilot_wind: self.pilot_wind,
                demonstration: self.demonstration,
            }),
        })
    }
}

impl Rule {
    /// The version of the rule.
    pub fn regime(&self) -> Regime {
        self.regime
    }

    /// The provision that exempts the plant on a Berlin day, if one does: it is then paid
    /// whatever the price. `None` also where there is no rule to be exempt from
    /// ([`Regime::NotApplicable`], [`Regime::rule_without_exemptions`]).
    ///
    /// ```
    /// use eeg::{Date, Kilowatt, Plant, Solar};
    /// use rust_decimal_macros::dec;
    /// let plant = Plant::solar(Solar::Other, Kilowatt::new(dec!(300))?, Date::ymd(2023, 6, 1)?);
    /// let exemption = plant.negative_price_rule()?.exemption_on(Date::ymd(2026, 5, 1)?);
    /// assert_eq!(exemption.unwrap().to_string(), "§ 51 Abs. 2 EEG 2023 (F. 24.02.2025)");
    /// # Ok::<(), eeg::Error>(())
    /// ```
    pub fn exemption_on(&self, day: Date) -> Option<Provision> {
        let plant = self.exemptible?;
        let t = plant.threshold_kw;
        let year = day.year();
        let pilot = plant.wind && plant.pilot_wind;
        let small = |kw: i64, wind_kw: i64| t < Decimal::from(if plant.wind { wind_kw } else { kw });
        match self.regime {
            Regime::NotApplicable | Regime::TwoCents => None,
            Regime::SixHours if year <= 2016 => (small(500, 3000) || plant.demonstration).then_some(P14_24_3),
            Regime::SixHours => (small(500, 3000) || pilot).then_some(P17_51_3),
            Regime::FourHours => (small(500, 500) || pilot).then_some(P21_51_2),
            Regime::YearlyHours => (small(400, 400) || pilot).then_some(P23_51_2_F25),
            Regime::EveryQuarterHour => {
                if t < Decimal::TWO && FESTLEGUNG_2KW.is_none_or(|d| year <= d.year()) {
                    Some(P23_51_2_NR2)
                } else if t < Decimal::ONE_HUNDRED {
                    match plant.smart_meter {
                        Some(SmartMeter::Installed(d)) if year > d.year() => None,
                        _ => Some(P23_51_2_NR1),
                    }
                } else {
                    None
                }
            }
        }
    }

    /// The provisions that decide this plant's quarter hours on a Berlin day: the rule, or the
    /// exemption that day. The six-hour rule is cited by the paragraph in force on the day
    /// (EEG 2014 in 2016, EEG 2017 to 2020, EEG 2021 from 2021).
    pub fn basis_on(&self, day: Date) -> Basis {
        if self.regime == Regime::NotApplicable {
            return Basis::from_slice(&[P14_24_3_NR1]);
        }
        if let Some(exemption) = self.exemption_on(day) {
            return Basis::from_slice(&[exemption]);
        }
        let base = match self.regime {
            Regime::SixHours if day.year() <= 2016 => Basis::from_slice(&[P14_24_1]),
            Regime::SixHours if day.year() <= 2020 => Basis::from_slice(&[P17_51_1]),
            Regime::SixHours => Basis::from_slice(&[P21_51_1, P21_100_2_NR13]),
            Regime::FourHours => Basis::from_slice(&[P21_51_1, P23_100_1]),
            Regime::YearlyHours => Basis::from_slice(&[P23_51_1_F25, P23_100_46]),
            Regime::EveryQuarterHour => Basis::from_slice(&[P23_51_1]),
            Regime::TwoCents | Regime::NotApplicable => {
                return Basis::from_slice(&[P23_51B, P23_100_37]);
            }
        };
        let abs_45 = match self.regime {
            Regime::EveryQuarterHour => day >= ABS_45_FROM && day < SWITCH_DAY,
            _ => day >= ABS_45_FROM,
        };
        if abs_45 { base.with(P23_100_45) } else { base }
    }

    /// How the rule decides on a Berlin day. A run across New Year takes the hours of the day
    /// it starts on.
    pub fn granularity_on(&self, day: Date) -> Granularity {
        if self.regime == Regime::NotApplicable || self.exemption_on(day).is_some() {
            return Granularity::NotApplicable;
        }
        match self.regime {
            Regime::SixHours => Granularity::HourRuns { hours: 6 },
            Regime::FourHours => Granularity::HourRuns { hours: 4 },
            Regime::YearlyHours => Granularity::HourRuns { hours: yearly_threshold(day.year()) },
            _ => Granularity::PerQuarterHour,
        }
    }

    /// Whether one quarter hour is zeroed, from its own price — `None` when the rule needs the
    /// run around it ([`Granularity::HourRuns`]); use [`Rule::apply`] then.
    ///
    /// Before delivery 2025-10-01 the spot price is the hourly price (§ 100 Abs. 45 S. 1):
    /// pass the hour's price for each of its quarter hours.
    pub fn zeroes(&self, quarter_hour: QuarterHour, price: Price) -> Option<bool> {
        match self.granularity_on(quarter_hour.berlin_date()) {
            Granularity::NotApplicable => Some(false),
            Granularity::PerQuarterHour => Some(self.zeroes_price(price.as_ct_per_kwh().cmp(&self.limit()))),
            Granularity::HourRuns { .. } => None,
        }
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
    /// Fails with [`Error::Overflow`] if the sum leaves the range of a decimal.
    pub fn sum_over(
        &self,
        quantities: impl IntoIterator<Item = (QuarterHour, Decimal)>,
    ) -> Result<Decimal, Error> {
        let mut cache = None;
        let mut total = Decimal::ZERO;
        for (q, amount) in quantities {
            let off = q.index() - self.start;
            if (self.from..self.to).contains(&off) && self.status_at(off, &mut cache) == Status::Zeroed {
                total = total.checked_add(amount).ok_or(Error::Overflow)?;
            }
        }
        Ok(total)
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
        let mut v = [0, 1, 2, 3].map(|k| self.price_at(hour_off + k));
        Some(cmp_sum4(&mut v, limit))
    }

    fn status_at(&self, off: i64, cache: &mut Option<Cached>) -> Status {
        let abs = self.start + off;
        let day = QuarterHour::from_index(abs).berlin_date();
        let rule = &self.rule;
        match rule.granularity_on(day) {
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

/// How the exact sum of four prices compares to four times `limit`, on any input. A positive
/// and a negative term are combined first — their sum cannot overflow — so what remains shares
/// one sign; if its sum still overflows, it lies beyond every limit.
fn cmp_sum4(v: &mut [Decimal; 4], limit: Decimal) -> Ordering {
    let positive = |x: &Decimal| x.is_sign_positive() && !x.is_zero();
    let negative = |x: &Decimal| x.is_sign_negative() && !x.is_zero();
    while let (Some(i), Some(j)) = (v.iter().position(positive), v.iter().position(negative)) {
        v[i] += v[j];
        v[j] = Decimal::ZERO;
    }
    match v.iter().try_fold(Decimal::ZERO, |acc, x| acc.checked_add(*x)) {
        Some(sum) => sum.cmp(&(limit * Decimal::from(4))),
        None if v.iter().any(positive) => Ordering::Greater,
        None => Ordering::Less,
    }
}
