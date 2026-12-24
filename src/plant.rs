//! The plant: what it is, when it started, how its value was set, and the facts rules ask for.

use core::fmt;

use rust_decimal::Decimal;

use crate::connection::GridArea;
use crate::data::*;
use crate::feed_in::{CapGroup, ControlTest, LegacyControl};
use crate::negative_prices::Regime;
use crate::provision::Provision;
use crate::{Date, Error, Fact, Kilowatt, Law, Price};

/// Below this a site quality is a ratio given as percent.
const LEAST_SITE_QUALITY: Decimal = Decimal::TWO;

/// The energy source and design of a plant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[doc(alias = "Energieträger")]
pub enum Technology {
    /// Solar radiation (§ 48).
    Solar(Solar),
    /// Wind on land (§ 46, § 36h).
    WindOnshore,
    /// Wind at sea (WindSeeG).
    WindOffshore,
    /// Hydropower (§ 40).
    Hydro,
    /// Landfill, sewage and mine gas (§ 41).
    Gas,
    /// Biomass (§§ 42–44).
    Biomass(Fuel),
    /// Geothermal energy (§ 45).
    Geothermal,
}

impl Technology {
    pub(crate) fn is_wind(self) -> bool {
        matches!(self, Technology::WindOnshore | Technology::WindOffshore)
    }

    pub(crate) fn is_solar(self) -> bool {
        matches!(self, Technology::Solar(_))
    }
}

/// Where a solar plant is installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Solar {
    /// On, at or in a building or noise barrier (§ 48 Abs. 2). `full_feed_in`: the operator
    /// told the grid operator before commissioning that all electricity is fed in (§ 48 Abs. 2a);
    /// it is paid more from 2022-07-30.
    #[doc(alias = "Gebäudeanlage")]
    Building {
        /// Volleinspeisung declared under § 48 Abs. 2a.
        #[doc(alias = "Volleinspeisung")]
        full_feed_in: bool,
    },
    /// A garden plant: on the plot of a residential building that cannot carry one, at most
    /// 20 kW (§ 48 Abs. 1 S. 1 Nr. 1a, from 16.05.2024). Paid the § 48 Abs. 1 value; in the
    /// second segment for § 9 (§ 3 Nr. 41b EEG 2027).
    #[doc(alias = "Garten-PV")]
    Garden,
    /// Every other solar plant, e.g. ground-mounted (§ 48 Abs. 1).
    #[doc(alias = "Freiflächenanlage")]
    Other,
}

/// The fuel of a biomass plant, as far as a rule distinguishes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Fuel {
    /// Biogas, not upgraded: subject to § 51b when tendered.
    Biogas,
    /// Biomethane (biogas upgraded to natural-gas quality).
    Biomethane,
    /// Solid or liquid biomass.
    Other,
}

/// A plant's tender (Ausschreibung): the bid round it won and, once known, the award.
///
/// The bid date (Gebotstermin) joins commissioning in choosing the law and the negative-price
/// rule; that needs no award. The award's date chooses the monthly or annual market value and
/// starts an onshore wind plant's support at the latest; its value is the anzulegender Wert.
/// An answer that reads an award not stated fails with [`Fact::Award`].
///
/// ```
/// use eeg::{Date, Kilowatt, Plant, Regime, Solar, Tender};
/// use rust_decimal_macros::dec;
/// // Commissioned after 24.02.2025 from a 2023 round: the 2023 cohort, no award needed.
/// let plant = Plant::solar(Solar::Other, Kilowatt::new(dec!(750))?, Date::ymd(2025, 4, 1)?)
///     .with_tender(Tender::bid(Date::ymd(2023, 6, 1)?));
/// assert_eq!(plant.regime()?, Regime::YearlyHours);
/// # Ok::<(), eeg::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(alias = "Ausschreibung")]
pub struct Tender {
    /// The Gebotstermin of the round.
    #[doc(alias = "Gebotstermin")]
    pub bid_date: Date,
    /// The award, if known.
    pub award: Option<Award>,
}

impl Tender {
    /// A won bid round whose award is not stated.
    pub const fn bid(bid_date: Date) -> Tender {
        Tender { bid_date, award: None }
    }

    /// A won bid round with its award.
    pub const fn awarded(bid_date: Date, award_date: Date, value: Price) -> Tender {
        Tender { bid_date, award: Some(Award { date: award_date, value }) }
    }
}

/// The award (Zuschlag) of a tender.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(alias = "Zuschlag")]
pub struct Award {
    /// The date the Zuschlag was announced.
    pub date: Date,
    /// The awarded value (Zuschlagswert), for onshore wind at the reference site.
    pub value: Price,
}

/// Whether a smart meter (intelligentes Messsystem) is installed, as the current § 51 Abs. 2
/// Nr. 1 asks: a plant under 100 kW is exempt until the end of the calendar year it gets one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(alias = "intelligentes Messsystem")]
#[doc(alias = "iMSys")]
pub enum SmartMeter {
    /// Installed on this date: exempt through the end of its year.
    Installed(Date),
    /// Installed in some year before this one, which one is not known: not exempt from this
    /// year on; before it, the exemption is unknown ([`Error::MissingFact`],
    /// [`Status::Undetermined`](crate::Status::Undetermined)).
    InstalledBefore(i32),
    /// Not installed.
    None,
}

/// A stated entitlement to statutory onshore wind valuation under § 46 EEG 2023.
/// Establish eligibility under § 22 Abs. 2 separately.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatutoryWind {
    /// Conventional turbine.
    Conventional,
    /// Flugwindenergieanlage. Its special rules under § 46 Abs. 3 are outside this calculation.
    Airborne,
}

/// The region of an onshore wind site: how far down § 36h corrects its award. The districts are
/// listed in Anlage 5 EEG 2023 (Südregion) and Anlage 4 EEG 2027 (all three).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Region {
    /// The Nordregion of EEG 2027: down to 80 %, for bids before 2029 to 70 %. Under earlier
    /// laws the same as [`Region::Other`].
    #[doc(alias = "Nordregion")]
    North,
    /// The Region Mitte-Nord of EEG 2027: down to 70 %, for bids before 2029 to 60 %. Under
    /// earlier laws the same as [`Region::Other`].
    #[doc(alias = "Region Mitte-Nord")]
    CentreNorth,
    /// The Südregion: down to 50 % from EEG 2023.
    #[doc(alias = "Südregion")]
    South,
    /// Elsewhere: down to 60 %.
    Other,
}

/// The area a turbine's rotor sweeps, in m²: § 8 Abs. 1 EEG 2027 limits onshore wind by it.
///
/// ```
/// use eeg::SweptArea;
/// use rust_decimal_macros::dec;
/// let stated = SweptArea::square_metres(dec!(20106))?;
/// let derived = SweptArea::from_rotor_diameter(dec!(160))?;
/// assert_eq!(derived.get().round(), stated.get());
/// # Ok::<(), eeg::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[doc(alias = "überstrichene Rotorfläche")]
pub struct SweptArea(Decimal);

impl SweptArea {
    /// An area in m². Fails with [`Error::InvalidSweptArea`] unless it is greater than zero.
    pub fn square_metres(area: Decimal) -> Result<SweptArea, Error> {
        if area > Decimal::ZERO { Ok(SweptArea(area)) } else { Err(Error::InvalidSweptArea) }
    }

    /// The circle of a rotor diameter in metres, as the Marktstammdatenregister lists it. π is
    /// taken to 28 digits: a circle has no exact decimal area.
    pub fn from_rotor_diameter(metres: Decimal) -> Result<SweptArea, Error> {
        if metres <= Decimal::ZERO {
            return Err(Error::InvalidSweptArea);
        }
        let radius = metres / Decimal::TWO;
        let area = radius.checked_mul(radius).and_then(|r2| r2.checked_mul(PI));
        SweptArea::square_metres(area.ok_or(Error::Overflow)?)
    }

    /// The area in m².
    pub const fn get(self) -> Decimal {
        self.0
    }
}

/// Whether a turbine has a permit under the Bundes-Immissionsschutzgesetz, which § 8 Abs. 1a
/// Nr. 2 EEG 2027 asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(alias = "BImSchG-Genehmigung")]
pub enum WindPermit {
    /// Granted on this date.
    Granted(Date),
    /// None yet, or none needed.
    None,
}

/// The site quality (Gütefaktor) of an onshore wind plant: its yield relative to the reference
/// yield, in percent (§ 36h Abs. 1, Anlage 2), and the region of the site.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(alias = "Gütefaktor")]
#[doc(alias = "Standortgüte")]
pub struct SiteQuality {
    percent: Decimal,
    region: Region,
}

impl SiteQuality {
    /// A site quality in percent: `dec!(75)` is 75 % of the reference yield. Fails with
    /// [`Error::InvalidSiteQuality`] at 2 % or less, where a ratio was given instead.
    pub fn percent(value: Decimal, region: Region) -> Result<SiteQuality, Error> {
        if value > LEAST_SITE_QUALITY {
            Ok(SiteQuality { percent: value, region })
        } else {
            Err(Error::InvalidSiteQuality)
        }
    }

    /// The quality in percent.
    pub const fn as_percent(self) -> Decimal {
        self.percent
    }

    /// The region of the site.
    pub const fn region(self) -> Region {
        self.region
    }
}

/// The version of the EEG a plant is governed by, derived from its dates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub enum Version {
    /// Commissioned before 01.08.2014: EEG 2000, 2004, 2009 or 2012.
    Before2014,
    /// EEG 2014.
    Eeg2014,
    /// EEG 2017.
    Eeg2017,
    /// EEG 2021.
    Eeg2021,
    /// EEG 2023.
    Eeg2023,
    /// EEG 2027: its payments are held by § 104 Abs. 1 until the EU approval ([`Cited::held`](crate::Cited::held)).
    Eeg2027,
}

impl Version {
    pub(crate) fn law(self) -> Option<Law> {
        match self {
            Version::Before2014 => None,
            Version::Eeg2014 => Some(Law::Eeg2014),
            Version::Eeg2017 => Some(Law::Eeg2017),
            Version::Eeg2021 => Some(Law::Eeg2021),
            Version::Eeg2023 => Some(Law::Eeg2023),
            Version::Eeg2027 => Some(Law::Eeg2027),
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.law() {
            Some(law) => law.fmt(f),
            None => f.write_str("EEG before 2014"),
        }
    }
}

/// A plant: technology, installed capacity, commissioning date, and the facts rules ask for.
///
/// Built from what every plant has; facts that only some rules need are added with `with_*`,
/// and [`Plant::missing_facts`] lists the ones its rules will ask for. Nothing has a default:
/// a rule that needs an unstated fact fails with [`Error::MissingFact`].
///
/// ```
/// use eeg::{ControlTest, Date, Fact, Kilowatt, Plant, SmartMeter, Solar};
/// use rust_decimal_macros::dec;
///
/// let plant = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(9.8))?, Date::ymd(2026, 8, 15)?)
///     .with_smart_meter(SmartMeter::None);
/// // § 9 asks how the electricity is sold and whether the control path is tested.
/// assert!(plant.missing_facts().eq([Fact::DirectMarketing, Fact::ControlTest]));
/// let plant = plant.with_direct_marketing(false).with_control_test(ControlTest::Pending);
/// assert_eq!(plant.missing_facts().count(), 0);
/// # Ok::<(), eeg::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(alias = "Anlage")]
pub struct Plant {
    pub(crate) technology: Technology,
    pub(crate) capacity: Kilowatt,
    pub(crate) commissioned: Date,
    pub(crate) tender: Option<Tender>,
    pub(crate) value: Option<Price>,
    pub(crate) smart_meter: Option<SmartMeter>,
    pub(crate) statutory_wind: Option<StatutoryWind>,
    pub(crate) site_quality: Option<SiteQuality>,
    pub(crate) swept_area: Option<SweptArea>,
    pub(crate) wind_permit: Option<WindPermit>,
    pub(crate) threshold: Option<Kilowatt>,
    pub(crate) opt_in: Option<Date>,
    pub(crate) pilot_wind: bool,
    pub(crate) demonstration: bool,
    pub(crate) legacy_control: Option<LegacyControl>,
    pub(crate) control_test: Option<ControlTest>,
    pub(crate) direct_marketing: Option<bool>,
    pub(crate) cap_group: Option<CapGroup>,
    pub(crate) zero_feed_in: Option<(Date, Option<Date>)>,
    pub(crate) plug_in: bool,
    pub(crate) premium_since: Option<Date>,
    pub(crate) waiver: Option<Date>,
    pub(crate) tariff_2020: Option<bool>,
}

impl Plant {
    /// A plant of any technology.
    pub fn new(technology: Technology, capacity: Kilowatt, commissioned: Date) -> Plant {
        Plant {
            technology,
            capacity,
            commissioned,
            tender: None,
            value: None,
            smart_meter: None,
            statutory_wind: None,
            site_quality: None,
            swept_area: None,
            wind_permit: None,
            threshold: None,
            opt_in: None,
            pilot_wind: false,
            demonstration: false,
            legacy_control: None,
            control_test: None,
            direct_marketing: None,
            cap_group: None,
            zero_feed_in: None,
            plug_in: false,
            premium_since: None,
            waiver: None,
            tariff_2020: None,
        }
    }

    /// A solar plant.
    pub fn solar(kind: Solar, capacity: Kilowatt, commissioned: Date) -> Plant {
        Plant::new(Technology::Solar(kind), capacity, commissioned)
    }

    /// It won a tender: the bid date joins commissioning in choosing the law, and the award, once
    /// stated, chooses the market value and replaces any table. For onshore wind the award is
    /// corrected by the site ([`Plant::with_site_quality`]).
    #[must_use]
    pub fn with_tender(mut self, tender: Tender) -> Plant {
        self.tender = Some(tender);
        self
    }

    /// The anzulegender Wert, where the crate does not compute it: solar above the size limit of
    /// its law or commissioned before 2014-08-01, or a plant whose statutory value needs the
    /// annual Bemessungsleistung known only at settlement. A stated value is final. It
    /// replaces the table, and the award with its site correction.
    #[must_use]
    pub fn with_value(mut self, value: Price) -> Plant {
        self.value = Some(value);
        self
    }

    /// Whether and when a smart meter was installed. Asked for plants under the current § 51
    /// with 2 – 100 kW, which are exempt until the end of the year one is installed.
    #[must_use]
    pub fn with_smart_meter(mut self, smart_meter: SmartMeter) -> Plant {
        self.smart_meter = Some(smart_meter);
        self
    }

    /// Confirm eligibility for statutory onshore wind valuation and state the turbine type.
    /// For conventional turbines above 50 kW commissioned in 2025 or 2026,
    /// [the reference](Plant::wind_reference) and [site quality](Plant::with_site_quality)
    /// determine the initial value. Stated final values and tenders take precedence.
    #[must_use]
    pub fn with_statutory_wind(mut self, kind: StatutoryWind) -> Plant {
        self.statutory_wind = Some(kind);
        self
    }

    /// The site quality of an onshore wind plant for its award or statutory value (§ 36h).
    ///
    /// Pass the quality of the period asked about: the grid operator re-sets it from the actual
    /// yield from the sixth, eleventh and sixteenth year on (§ 36h Abs. 2).
    #[must_use]
    pub fn with_site_quality(mut self, quality: SiteQuality) -> Plant {
        self.site_quality = Some(quality);
        self
    }

    /// The rotor's swept area of an onshore turbine: [`Plant::connection_limit`] is set by it.
    #[must_use]
    pub fn with_swept_area(mut self, area: SweptArea) -> Plant {
        self.swept_area = Some(area);
        self
    }

    /// The BImSchG permit of an onshore turbine, whose date can exempt it from
    /// [`Plant::connection_limit`].
    #[must_use]
    pub fn with_wind_permit(mut self, permit: WindPermit) -> Plant {
        self.wind_permit = Some(permit);
        self
    }

    /// The capacity that counts when § 24 Abs. 1 groups this plant with earlier ones: the sum
    /// of this plant and the same kind of plants on the same site (building, plot or premises)
    /// commissioned within twelve consecutive months. Without it, the plant's own capacity —
    /// which is the law's default too.
    ///
    /// It decides the size exemptions of § 51, the 100 kW limit between feed-in tariff and
    /// Ausfallvergütung, the size limit of the statutory solar value, and the bands of that value:
    /// this plant takes the slice above the earlier plants. Ground-mounted plants are not grouped
    /// with building plants, nor building plants behind different grid connection points.
    #[must_use]
    #[doc(alias = "Anlagenzusammenfassung")]
    pub fn with_threshold_capacity(mut self, capacity: Kilowatt) -> Plant {
        self.threshold = Some(capacity);
        self
    }

    /// The operator opted an older plant into §§ 51 and 51a EEG 2027, with effect from this day
    /// (§ 102 EEG 2027): the value rises by 0.6 ct/kWh, and every negative quarter hour is zeroed.
    /// Both begin on that day and are held by § 104 Abs. 1. The declaration is irrevocable.
    ///
    /// Open to plants whose own rule needs a run of negative hours, or that have none: those
    /// commissioned or bid before 2025-02-25. It takes effect at the earliest on 1 January after
    /// the year the smart meter was installed ([`Plant::with_smart_meter`]), and not before 2027.
    /// Otherwise value and rule fail with [`Error::NotEntitled`]; without a statement on the
    /// smart meter, with [`Error::MissingFact`].
    ///
    /// ```
    /// use eeg::{Date, Kilowatt, Plant, Price, QuarterHour, SmartMeter, Solar};
    /// use rust_decimal_macros::dec;
    /// let effective = Date::ymd(2027, 1, 1)?;
    /// let plant = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(300))?, Date::ymd(2023, 6, 1)?)
    ///     .with_smart_meter(SmartMeter::Installed(Date::ymd(2026, 5, 4)?))
    ///     .with_opt_in(effective);
    /// let ct = |day| plant.applicable_value(day).map(|value| value.value().as_ct_per_kwh());
    /// assert_eq!(ct(effective)? - ct(Date::ymd(2026, 12, 31)?)?, dec!(0.6));
    ///
    /// let rule = plant.negative_price_rule()?;
    /// assert_eq!(rule.zeroes(QuarterHour::start_of(effective), Price::ct_per_kwh(dec!(-0.01)))?, Some(true));
    /// # Ok::<(), eeg::Error>(())
    /// ```
    #[must_use]
    #[doc(alias = "§ 102")]
    pub fn with_opt_in(mut self, effective: Date) -> Plant {
        self.opt_in = Some(effective);
        self
    }

    /// The first day of a § 102 opt-in, if one was declared, with its conditions checked.
    pub(crate) fn opted_in(&self) -> Result<Option<Date>, Error> {
        let Some(from) = self.opt_in else { return Ok(None) };
        let open = matches!(
            self.regime()?,
            Regime::NotApplicable | Regime::SixHours | Regime::FourHours | Regime::YearlyHours
        );
        if !open || from < EEG2027_FROM {
            return Err(Error::NotEntitled { basis: P27_102 });
        }
        let metered = match self.smart_meter {
            None => return Err(Error::MissingFact { fact: Fact::SmartMeter, basis: P27_102 }),
            Some(SmartMeter::None) => false,
            Some(SmartMeter::Installed(d)) => from.year() > d.year(),
            Some(SmartMeter::InstalledBefore(year)) => from.year() >= year,
        };
        if metered { Ok(Some(from)) } else { Err(Error::NotEntitled { basis: P27_102 }) }
    }

    /// A pilot wind turbine, exempt from § 51 from EEG 2017 until 24.02.2025: on land one
    /// registered under § 3 Nr. 37 lit. b EEG (built mainly for research and development), at sea
    /// one under § 3 Nr. 6 WindSeeG (Nr. 7 since 23.12.2025). Read only for wind. Not for a
    /// type-test pilot under lit. a, which was exempt only until 24.07.2017.
    #[must_use]
    pub fn with_pilot_wind(mut self) -> Plant {
        self.pilot_wind = true;
        self
    }

    /// A demonstration project (Demonstrationsprojekt): exempt from § 24 EEG 2014 for negative
    /// prices in 2016.
    #[must_use]
    pub fn with_demonstration(mut self) -> Plant {
        self.demonstration = true;
        self
    }

    /// The actual arrangement for a solar site that could choose remote control or a 70% limit.
    /// See [`LegacyControl`] for the release window and [`Plant::feed_in_cap`] for the day assessed.
    #[must_use]
    pub fn with_legacy_control(mut self, control: LegacyControl) -> Plant {
        self.legacy_control = Some(control);
        self
    }

    /// Whether its control path through the smart meter and control box has been tested: the
    /// temporary § 9 caps end on the date of the first successful test.
    #[must_use]
    pub fn with_control_test(mut self, test: ControlTest) -> Plant {
        self.control_test = Some(test);
        self
    }

    /// Whether the operator sells the electricity through direct marketing (Direktvermarktung)
    /// on the day in question. It decides temporary § 9 limits and, under EEG 2027, the § 51
    /// exemption and the refinancing contribution.
    #[must_use]
    #[doc(alias = "Direktvermarktung")]
    pub fn with_direct_marketing(mut self, direct: bool) -> Plant {
        self.direct_marketing = Some(direct);
        self
    }

    /// The capacities § 9 Abs. 3 adds up for the § 9 thresholds. Without it, the plant's own.
    #[must_use]
    pub fn with_cap_group(mut self, group: CapGroup) -> Plant {
        self.cap_group = Some(group);
        self
    }

    /// The operator `declared` to the grid operator that the plant feeds in nothing
    /// (Nulleinspeiseanlage, § 3 Nr. 36b EEG 2027). Outside every § 9 cap from that day; for a
    /// plant commissioned before 2027, from 2027-01-01 (§ 100 Abs. 10 EEG 2027).
    ///
    /// `withdrawn` is the first day the declaration no longer stands, `None` while it does. An
    /// operator must withdraw it before exporting; the ordinary § 9 duties return that day.
    #[must_use]
    #[doc(alias = "Nulleinspeiseanlage")]
    pub fn with_zero_feed_in(mut self, declared: Date, withdrawn: Option<Date>) -> Plant {
        self.zero_feed_in = Some((declared, withdrawn));
        self
    }

    /// A plug-in solar device (Steckersolargerät) behind a consumer's connection, with at most
    /// 800 VA of inverter output. Under EEG 2023 and 2027, outside the § 9 caps up to 2 kW; above that the
    /// statement has no effect, as in the statute.
    #[must_use]
    #[doc(alias = "Steckersolargerät")]
    #[doc(alias = "Balkonkraftwerk")]
    pub fn with_plug_in(mut self) -> Plant {
        self.plug_in = true;
        self
    }

    /// The day the plant was first assigned to the market premium (§ 21b Abs. 6 EEG 2027): a
    /// roof under 20 kW so assigned by 2028-12-31 has no feed-in tariff from then on.
    #[must_use]
    #[doc(alias = "Marktprämie")]
    pub fn with_market_premium_since(mut self, first: Date) -> Plant {
        self.premium_since = Some(first);
        self
    }

    /// The operator notified the grid operator on this date that the plant gives up the market
    /// premium for good (§ 21e Abs. 1 EEG 2027). From 1 January of the second year after the
    /// notice, the premium and the refinancing contribution end. A notice after the ninth calendar
    /// year after commissioning has no effect. The compensation payment of § 21e Abs. 2 awaits the
    /// ordinance under § 95 Nr. 7 and is not computed.
    #[must_use]
    #[doc(alias = "Verzicht")]
    pub fn with_premium_waiver(mut self, notified: Date) -> Plant {
        self.waiver = Some(notified);
        self
    }

    /// The first day without premium and refinancing contribution under § 21e, if a valid
    /// waiver was notified.
    pub(crate) fn waived_from(&self) -> Option<Date> {
        let notified = self.waiver?;
        if self.version() != Version::Eeg2027 || notified.year() > self.commissioned.year() + WAIVER_YEARS {
            return None;
        }
        Date::ymd(notified.year() + 2, 1, 1).ok()
    }

    /// Whether the plant had a feed-in tariff claim on 2020-12-31. A plant commissioned before
    /// 2021 that did is paid the pass-through of EEG 2027 once its support has ended (§ 100 Abs. 5
    /// EEG 2027, [`Plant::pass_through`]); one that was direct-marketed then is not moved by it.
    #[must_use]
    pub fn with_tariff_on_2020_12_31(mut self, had: bool) -> Plant {
        self.tariff_2020 = Some(had);
        self
    }

    /// The technology.
    pub fn technology(&self) -> Technology {
        self.technology
    }

    /// The installed capacity.
    pub fn capacity(&self) -> Kilowatt {
        self.capacity
    }

    /// The commissioning date (Inbetriebnahme).
    #[doc(alias = "Inbetriebnahme")]
    pub fn commissioned(&self) -> Date {
        self.commissioned
    }

    /// The tender, if it won one.
    pub fn tender(&self) -> Option<Tender> {
        self.tender
    }

    /// The capacity that counts for size thresholds.
    pub(crate) fn threshold_kw(&self) -> Decimal {
        // The group includes the plant itself, so it is never smaller.
        self.threshold.map_or(self.capacity, |t| t.max(self.capacity)).get()
    }

    /// The date the transition provisions test: commissioning, or the bid date if earlier.
    /// They read "commissioned before X **or** value set with a Gebotstermin before X", so the
    /// earlier of the two decides (§ 100 Abs. 1 EEG 2021 and EEG 2023, § 100 Abs. 46 EEG 2023).
    pub(crate) fn key_date(&self) -> Date {
        match self.tender {
            Some(t) if t.bid_date < self.commissioned => t.bid_date,
            _ => self.commissioned,
        }
    }

    /// The version of the EEG that governs the plant, from its key date: commissioning, or the
    /// bid date if earlier.
    pub fn version(&self) -> Version {
        let key = self.key_date();
        if key < EEG2014_FROM {
            Version::Before2014
        } else if key < EEG2017_FROM {
            Version::Eeg2014
        } else if key < EEG2021_FROM {
            Version::Eeg2017
        } else if key < EEG2023_FROM {
            Version::Eeg2021
        } else if key < EEG2027_FROM {
            Version::Eeg2023
        } else {
            Version::Eeg2027
        }
    }

    /// What holds this plant's payments back: § 104 Abs. 1 EEG 2027 until the EU approval is
    /// announced, for every plant under EEG 2027.
    pub(crate) fn hold(&self) -> Option<Provision> {
        if self.version() == Version::Eeg2027 { eeg2027_hold() } else { None }
    }

    /// What holds the value on a day back: also § 104 Abs. 1 for a plant opted in by then.
    pub(crate) fn hold_on(&self, day: Date) -> Option<Provision> {
        if self.opt_in.is_some_and(|from| day >= from) { eeg2027_hold() } else { self.hold() }
    }

    /// A plug-in solar device of at most 2 kW (§ 3 Nr. 43 EEG 2027 with the 800 VA of
    /// [`Plant::with_plug_in`]).
    pub(crate) fn is_plug_in(&self) -> bool {
        self.plug_in && self.technology.is_solar() && self.capacity.get() <= PLUG_IN_KW
    }

    /// The facts this plant's rules will ask for and that are not stated yet, so a form can
    /// ask for all of them at once.
    pub fn missing_facts(&self) -> impl Iterator<Item = Fact> {
        let missing = |r: Result<(), Error>| match r {
            Err(Error::MissingFact { fact, .. }) => Some(fact),
            _ => None,
        };
        let day = self.key_date();
        // Each rule is probed with the facts it asks first stated, so the ones it asks after
        // them are listed too: not direct-marketed is the case that needs the smart meter and the
        // control test.
        let tariff = Plant { direct_marketing: self.direct_marketing.or(Some(false)), ..*self };
        let untested = Plant { control_test: self.control_test.or(Some(ControlTest::Pending)), ..*self };
        // A post-support plant is asked on the first day it is paid the pass-through.
        let post_support = |plant: &Plant| match self.support_end() {
            Ok(end) if self.version() != Version::Eeg2027 => {
                let after = end.into_value().add_days(1).max(EEG2023_FROM);
                missing(plant.pass_through(after, Price::ZERO, Price::ZERO).map(|_| ()))
            }
            _ => None,
        };
        // Even when the bid predates commissioning, § 9 requires an operating plant.
        let capped = self.commissioned.max(CURRENT_51_FROM);
        let claimed = Plant { tariff_2020: self.tariff_2020.or(Some(true)), ..*self };
        let wind =
            Plant { statutory_wind: self.statutory_wind.or(Some(StatutoryWind::Conventional)), ..*self };
        let unpermitted = Plant { wind_permit: self.wind_permit.or(Some(WindPermit::None)), ..*self };
        let limited = |plant: &Plant| missing(plant.connection_limit(GridArea::Open).map(|_| ()));
        let facts = [
            missing(self.negative_price_rule().map(|_| ())),
            missing(tariff.negative_price_rule().map(|_| ())),
            missing(self.applicable_value(day).map(|_| ())),
            (self.technology == Technology::WindOnshore && self.statutory_wind.is_none())
                .then(|| missing(wind.applicable_value(day).map(|_| ())))
                .flatten(),
            missing(self.refinancing_contribution(day, Price::ZERO).map(|_| ())),
            missing(untested.feed_in_cap(capped).map(|_| ())),
            missing(tariff.feed_in_cap(capped).map(|_| ())),
            limited(self),
            limited(&unpermitted),
            post_support(self),
            post_support(&claimed),
        ];
        (0..facts.len()).filter_map(move |i| facts[i].filter(|f| !facts[..i].contains(&Some(*f))))
    }
}
