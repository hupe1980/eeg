//! Dated data: every table, cut-off date and the provision it comes from.
//!
//! A new Bundesnetzagentur publication or a promulgated amendment changes this file and one
//! test, not the logic. Rows come from the statute (gesetze-im-internet.de, EEG as last amended
//! by Art. 23 G v. 18.12.2025, and the Clearingstelle EEG|KWKG's editions of earlier versions);
//! the tests reproduce every rate the Bundesnetzagentur has published since 08/2014 from them.

use rust_decimal::Decimal;

use crate::plant::Region;
use crate::provision::{Law, Provision};
use crate::time::{Date, QuarterHour};

// ---- cut-off dates ----------------------------------------------------------------------

/// EEG 2014 applies from this commissioning date (§ 100 Abs. 1 EEG 2014).
pub(crate) const EEG2014_FROM: Date = Date::new(2014, 8, 1);
/// § 51-type rules apply to plants commissioned from here (§ 24 Abs. 3 Nr. 1 EEG 2014).
pub(crate) const NEGATIVE_PRICES_FROM: Date = Date::new(2016, 1, 1);
pub(crate) const EEG2017_FROM: Date = Date::new(2017, 1, 1);
pub(crate) const EEG2021_FROM: Date = Date::new(2021, 1, 1);
/// § 51 Abs. 2 Nr. 1 EEG 2021 groups by § 24 Abs. 1 from this day (Art. 11 of the Act of 16.07.2021).
pub(crate) const EEG2021_GROUPING_FROM: Date = Date::new(2021, 7, 27);
pub(crate) const EEG2023_FROM: Date = Date::new(2023, 1, 1);
/// Solarspitzengesetz: the current § 51 for plants from here (§ 100 Abs. 46 EEG 2023).
pub(crate) const CURRENT_51_FROM: Date = Date::new(2025, 2, 25);
/// § 51b for tendered biogas with a Gebotstermin from here (§ 100 Abs. 37 S. 2 EEG 2023).
pub(crate) const BIOGAS_51B_BIDS_FROM: Date = Date::new(2025, 2, 24);
/// EEG 2027 (Act of 21.12.2026, BGBl. 2026 I Nr. 426) applies from this commissioning or bid date
/// (Art. 9, § 100 Abs. 1 EEG 2027).
pub(crate) const EEG2027_FROM: Date = Date::new(2027, 1, 1);
/// The day the EU Commission's state-aid approval of EEG 2027 was announced in the Bundesanzeiger
/// (§ 104 Abs. 2 EEG 2027). None announced: every EEG 2027 payment is held (§ 104 Abs. 1).
pub(crate) const EEG2027_APPROVAL: Option<Date> = None;
/// § 48 Abs. 2 is applied as in force on 15.05.2024 from here: Solarpaket I's version is held
/// by § 101 Abs. 1 until EU approval, which is not recorded.
pub(crate) const SOLARPAKET_FROM: Date = Date::new(2024, 5, 16);

/// Delivery 2025-10-01 00:00 Berlin, the first quarter-hour day-ahead delivery (§ 100 Abs. 45).
pub(crate) const SWITCH: QuarterHour = QuarterHour::from_index(1_759_269_600 / 900);

/// The BNetzA Festlegung under § 85 Abs. 2 Nr. 12 that ends the < 2 kW exemption of § 51 Abs. 2
/// Nr. 2. None issued.
pub(crate) const FESTLEGUNG_2KW: Option<Date> = None;

/// The 2 ct threshold of § 51b, in ct/kWh.
pub(crate) const BIOGAS_THRESHOLD_CT: Decimal = Decimal::TWO;

// ---- provisions -------------------------------------------------------------------------

const F_2022_12_31: Date = Date::new(2022, 12, 31);
const F_2024_05_15: Date = Date::new(2024, 5, 15);
const F_2025_02_24: Date = Date::new(2025, 2, 24);

pub(crate) const fn p(law: Law, para: &'static str) -> Provision {
    Provision::of(law, para)
}

pub(crate) const P14_24_1: Provision = p(Law::Eeg2014, "§ 24 Abs. 1");
pub(crate) const P14_24_3: Provision = p(Law::Eeg2014, "§ 24 Abs. 3");
pub(crate) const P14_24_3_NR1: Provision = p(Law::Eeg2014, "§ 24 Abs. 3 Nr. 1");
const P14_51_1: Provision = p(Law::Eeg2014, "§ 51 Abs. 1");
const P14_51_2: Provision = p(Law::Eeg2014, "§ 51 Abs. 2");
const P14_51: Provision = p(Law::Eeg2014, "§ 51");
const P14_55_3: Provision = p(Law::Eeg2014, "§ 55 Abs. 3");
const P17_22_3: Provision = p(Law::Eeg2017, "§ 22 Abs. 3");
const P17_48_1: Provision = p(Law::Eeg2017, "§ 48 Abs. 1");
const P17_48_2: Provision = p(Law::Eeg2017, "§ 48 Abs. 2");
pub(crate) const P17_51_1: Provision = p(Law::Eeg2017, "§ 51 Abs. 1");
pub(crate) const P17_51_3: Provision = p(Law::Eeg2017, "§ 51 Abs. 3");
const P21_21_3: Provision = p(Law::Eeg2021, "§ 21 Abs. 3");
const P21_22_3: Provision = p(Law::Eeg2021, "§ 22 Abs. 3");
const P21_48_1: Provision = p(Law::Eeg2021, "§ 48 Abs. 1");
const P21_48_2: Provision = p(Law::Eeg2021, "§ 48 Abs. 2");
const P21_48A: Provision = p(Law::Eeg2021, "§ 48a");
const P21_100_14: Provision = p(Law::Eeg2021, "§ 100 Abs. 14");
pub(crate) const P21_51_1: Provision = Provision::as_of(Law::Eeg2021, "§ 51 Abs. 1", F_2022_12_31);
pub(crate) const P21_51_2: Provision = Provision::as_of(Law::Eeg2021, "§ 51 Abs. 2", F_2022_12_31);
/// § 51 Abs. 2 EEG 2021 as enacted, until 26.07.2021: without grouping.
pub(crate) const P21_51_2_ORIG: Provision = p(Law::Eeg2021, "§ 51 Abs. 2");
pub(crate) const P21_51A_1: Provision = Provision::as_of(Law::Eeg2021, "§ 51a Abs. 1", F_2022_12_31);
pub(crate) const P21_100_2_NR13: Provision = p(Law::Eeg2021, "§ 100 Abs. 2 Nr. 13");
pub(crate) const P23_51_1_F25: Provision = Provision::as_of(Law::Eeg2023, "§ 51 Abs. 1", F_2025_02_24);
pub(crate) const P23_51_2_F25: Provision = Provision::as_of(Law::Eeg2023, "§ 51 Abs. 2", F_2025_02_24);
pub(crate) const P23_51A_1_F25: Provision = Provision::as_of(Law::Eeg2023, "§ 51a Abs. 1", F_2025_02_24);
pub(crate) const P23_51_1: Provision = p(Law::Eeg2023, "§ 51 Abs. 1");
pub(crate) const P23_51_2_NR1: Provision = p(Law::Eeg2023, "§ 51 Abs. 2 Nr. 1");
pub(crate) const P23_51_2_NR2: Provision = p(Law::Eeg2023, "§ 51 Abs. 2 Nr. 2");
pub(crate) const P23_51A_1: Provision = p(Law::Eeg2023, "§ 51a Abs. 1");
pub(crate) const P23_51A_2: Provision = p(Law::Eeg2023, "§ 51a Abs. 2");
pub(crate) const P23_51B: Provision = p(Law::Eeg2023, "§ 51b");
pub(crate) const P23_100_1: Provision = p(Law::Eeg2023, "§ 100 Abs. 1");
pub(crate) const P23_100_37: Provision = p(Law::Eeg2023, "§ 100 Abs. 37");
pub(crate) const P23_100_43: Provision = p(Law::Eeg2023, "§ 100 Abs. 43");
pub(crate) const P23_100_45: Provision = p(Law::Eeg2023, "§ 100 Abs. 45");
pub(crate) const P23_100_46: Provision = p(Law::Eeg2023, "§ 100 Abs. 46");
const P23_101_1: Provision = p(Law::Eeg2023, "§ 101 Abs. 1");
const P23_48_1: Provision = p(Law::Eeg2023, "§ 48 Abs. 1");
/// Garden plants (Solarpaket I, from 16.05.2024); not held by § 101 Abs. 1.
const P23_48_1_NR1A: Provision = p(Law::Eeg2023, "§ 48 Abs. 1 S. 1 Nr. 1a");
/// Until the ordinance under § 95 Nr. 3 (none issued), the house need not be unsuitable.
const P23_100_21: Provision = p(Law::Eeg2023, "§ 100 Abs. 21");
const P23_48_2: Provision = p(Law::Eeg2023, "§ 48 Abs. 2");
const P23_48_2_F24: Provision = Provision::as_of(Law::Eeg2023, "§ 48 Abs. 2", F_2024_05_15);
const P23_48_2A: Provision = p(Law::Eeg2023, "§ 48 Abs. 2a");
const P23_48A: Provision = p(Law::Eeg2023, "§ 48a");
const P27_21_3: Provision = p27("§ 21 Abs. 3");
const P27_48A: Provision = p27("§ 48a");
const P23_21_3: Provision = p(Law::Eeg2023, "§ 21 Abs. 3");
const P23_22_3: Provision = p(Law::Eeg2023, "§ 22 Abs. 3");
pub(crate) const P23_23A: Provision = p(Law::Eeg2023, "§ 23a");
pub(crate) const P23_ANLAGE1_2: Provision = p(Law::Eeg2023, "Anlage 1 Nr. 2");

/// § 23 Abs. 1 (the value as the basis of every payment) and § 22 (values set by tender),
/// per law.
pub(crate) const fn stated_value(law: Law) -> Provision {
    p(law, "§ 23 Abs. 1")
}
pub(crate) const fn tendered_value(law: Law) -> Provision {
    p(law, "§ 22")
}
pub(crate) const fn feed_in_entitlement(law: Law) -> Provision {
    match law {
        Law::Eeg2014 => p(law, "§ 37 Abs. 2"),
        _ => p(law, "§ 21 Abs. 1 Nr. 1"),
    }
}
pub(crate) const fn feed_in_deduction(law: Law) -> Provision {
    match law {
        Law::Eeg2014 => p(law, "§ 37 Abs. 3"),
        _ => p(law, "§ 53 Abs. 1"),
    }
}
pub(crate) const fn degression(law: Law) -> Provision {
    match law {
        // The laws before 2014 are cited for the support period only.
        Law::Eeg2000 | Law::Eeg2004 | Law::Eeg2009 | Law::Eeg2012 | Law::Eeg2014 => p(law, "§ 31"),
        Law::Eeg2017 | Law::Eeg2021 => p(law, "§ 49"),
        Law::Eeg2023 => p(law, "§ 49 Abs. 1"),
        Law::Eeg2027 => p(law, "§ 49 S. 1"),
    }
}
/// The value of a plant across size bands.
pub(crate) const fn blending(law: Law) -> Provision {
    match law {
        Law::Eeg2000 | Law::Eeg2004 | Law::Eeg2009 | Law::Eeg2012 | Law::Eeg2014 => {
            p(law, "§ 23 Abs. 2 Nr. 1")
        }
        Law::Eeg2021 => p(law, "§ 23d"),
        Law::Eeg2017 | Law::Eeg2023 | Law::Eeg2027 => p(law, "§ 23c"),
    }
}
/// Plants that count as one.
pub(crate) const fn grouping(law: Law) -> Provision {
    match law {
        Law::Eeg2014 => p(law, "§ 32 Abs. 1"),
        _ => p(law, "§ 24 Abs. 1"),
    }
}
/// § 21 Abs. 1: the Ausfallvergütung, renumbered from Nr. 2 to Nr. 3 in EEG 2023 (16.05.2024).
pub(crate) const fn fallback_entitlement(law: Law) -> Provision {
    match law {
        Law::Eeg2023 => p(law, "§ 21 Abs. 1 Nr. 3"),
        _ => p(law, "§ 21 Abs. 1 Nr. 2"),
    }
}
pub(crate) const fn wind_value(law: Law) -> Provision {
    p(law, "§ 36h Abs. 1")
}
pub(crate) const fn wind_start(law: Law) -> Provision {
    p(law, "§ 36i")
}
pub(crate) const fn support_period(law: Law) -> Provision {
    match law {
        Law::Eeg2014 => p(law, "§ 22"),
        Law::Eeg2017 => p(law, "§ 25"),
        _ => p(law, "§ 25 Abs. 1"),
    }
}
pub(crate) const fn fallback_deduction(law: Law) -> Provision {
    p(law, "§ 53 Abs. 3")
}

// ---- solar values ---------------------------------------------------------------------------

/// `units` / 10^`scale`, for non-negative table values.
const fn ct(units: u64, scale: u32) -> Decimal {
    Decimal::from_parts(units as u32, (units >> 32) as u32, 0, false, scale)
}

/// Base rate in ct/kWh up to the capacity threshold, before subsequent degression.
pub(crate) type Band = (u32, Decimal, Date);

/// A statutory value by size.
pub(crate) struct Rate {
    /// What sets it.
    pub basis: &'static [Provision],
    /// Ascending; the last one is the size limit.
    pub bands: &'static [Band],
    /// What denies it to a plant above the limit.
    pub beyond: Provision,
}

/// The solar values of § 48 and its predecessors for commissioning from a date on.
pub(crate) struct SolarPeriod {
    pub from: Date,
    pub building: Rate,
    pub full_feed_in: Rate,
    pub other: Rate,
}

const fn rate(basis: &'static [Provision], bands: &'static [Band], beyond: Provision) -> Rate {
    Rate { basis, bands, beyond }
}

const EEG2014_BUILDING: Rate = rate(
    &[P14_51_2],
    &[
        (10, ct(1315, 2), EEG2014_FROM),
        (40, ct(1280, 2), EEG2014_FROM),
        (1000, ct(1149, 2), EEG2014_FROM),
        (10_000, ct(923, 2), EEG2014_FROM),
    ],
    P14_51,
);
const EEG2014_OTHER: Rate = rate(&[P14_51_1], &[(10_000, ct(923, 2), EEG2014_FROM)], P14_51);

/// EEG 2017 up to 40 kW; the Energiesammelgesetz changed only the band above.
const EEG2017_10: Band = (10, ct(1270, 2), EEG2017_FROM);
const EEG2017_40: Band = (40, ct(1236, 2), EEG2017_FROM);
const EEG2017_OTHER: Rate = rate(&[P17_48_1], &[(750, ct(891, 2), EEG2017_FROM)], P17_22_3);

/// A period of EEG 2017, which like every law before 30.07.2022 knows no bonus for full feed-in.
const fn eeg2017(from: Date, building: &'static [Band]) -> SolarPeriod {
    SolarPeriod {
        from,
        building: rate(&[P17_48_2], building, P17_22_3),
        full_feed_in: rate(&[P17_48_2], building, P17_22_3),
        other: EEG2017_OTHER,
    }
}

const EEG2021_BUILDING: Rate = rate(
    &[P21_48_2],
    &[(10, ct(856, 2), EEG2021_FROM), (40, ct(833, 2), EEG2021_FROM), (750, ct(662, 2), EEG2021_FROM)],
    P21_22_3,
);
const EEG2021_OTHER: Rate = rate(&[P21_48_1], &[(750, ct(601, 2), EEG2021_FROM)], P21_22_3);

/// The values § 100 Abs. 14 EEG 2021 brought forward are the ones EEG 2023 degresses from 2024.
const BUILDING_10: Band = (10, ct(860, 2), EEG2023_FROM);
const BUILDING_40: Band = (40, ct(750, 2), EEG2023_FROM);
const FULL_10: Band = (10, ct(1340, 2), EEG2023_FROM);
const FULL_100: Band = (100, ct(1130, 2), EEG2023_FROM);

const EEG2023_BUILDING: &[Band] = &[BUILDING_10, BUILDING_40, (1000, ct(620, 2), EEG2023_FROM)];
/// With the § 48 Abs. 2a bonus.
const EEG2023_FULL: &[Band] =
    &[FULL_10, FULL_100, (400, ct(940, 2), EEG2023_FROM), (1000, ct(810, 2), EEG2023_FROM)];
const EEG2023_OTHER: &[Band] = &[(1000, ct(700, 2), EEG2023_FROM)];

/// Garden plants (§ 48 Abs. 1 S. 1 Nr. 1a, from 16.05.2024): the § 48 Abs. 1 value, at most 20 kW.
pub(crate) static GARDEN: Rate =
    rate(&[P23_48_1_NR1A, P23_100_21], &[(20, ct(700, 2), EEG2023_FROM)], P23_48_1_NR1A);

/// Ascending by date; the last period that has begun at commissioning applies.
pub(crate) static SOLAR: &[SolarPeriod] = &[
    SolarPeriod {
        from: EEG2014_FROM,
        building: EEG2014_BUILDING,
        full_feed_in: EEG2014_BUILDING,
        other: EEG2014_OTHER,
    },
    // § 55 Abs. 3 EEG 2014: ground-mounted plants are paid only an award from the seventh month
    // after the first tender was announced (24.02.2015). Plants on other structures kept their
    // value; `Solar::Other` holds both, so it has to be stated.
    SolarPeriod {
        from: Date::new(2015, 9, 1),
        building: EEG2014_BUILDING,
        full_feed_in: EEG2014_BUILDING,
        other: rate(&[], &[], P14_55_3),
    },
    eeg2017(EEG2017_FROM, &[EEG2017_10, EEG2017_40, (750, ct(1109, 2), EEG2017_FROM)]),
    eeg2017(Date::new(2019, 2, 1), &[EEG2017_10, EEG2017_40, (750, ct(987, 2), Date::new(2019, 2, 1))]),
    eeg2017(Date::new(2019, 3, 1), &[EEG2017_10, EEG2017_40, (750, ct(939, 2), Date::new(2019, 3, 1))]),
    eeg2017(Date::new(2019, 4, 1), &[EEG2017_10, EEG2017_40, (750, ct(890, 2), Date::new(2019, 4, 1))]),
    SolarPeriod {
        from: EEG2021_FROM,
        building: EEG2021_BUILDING,
        full_feed_in: EEG2021_BUILDING,
        other: EEG2021_OTHER,
    },
    SolarPeriod {
        from: Date::new(2022, 7, 30),
        building: rate(&[P21_100_14], &[BUILDING_10, BUILDING_40, (750, ct(620, 2), EEG2023_FROM)], P21_22_3),
        full_feed_in: rate(
            &[P21_100_14],
            &[FULL_10, FULL_100, (300, ct(940, 2), EEG2023_FROM), (750, ct(620, 2), EEG2023_FROM)],
            P21_22_3,
        ),
        other: EEG2021_OTHER,
    },
    SolarPeriod {
        from: EEG2023_FROM,
        building: rate(&[P23_48_2], EEG2023_BUILDING, P23_22_3),
        full_feed_in: rate(&[P23_48_2, P23_48_2A], EEG2023_FULL, P23_22_3),
        other: rate(&[P23_48_1], EEG2023_OTHER, P23_22_3),
    },
    SolarPeriod {
        from: SOLARPAKET_FROM,
        building: rate(&[P23_48_2_F24, P23_101_1], EEG2023_BUILDING, P23_22_3),
        full_feed_in: rate(&[P23_48_2_F24, P23_101_1, P23_48_2A], EEG2023_FULL, P23_22_3),
        // § 101 Abs. 1 holds § 48 Abs. 1b, 2 and 4 S. 2 of Solarpaket I, not Abs. 1.
        other: rate(&[P23_48_1], EEG2023_OTHER, P23_22_3),
    },
];

/// § 48a: the Mieterstromzuschlag, one chain since 2021. EEG 2023 sends readers to the
/// Bundesnetzagentur's values, which continue it; they set the third band to 1 MW. Before, only
/// plants up to 100 kW were entitled, so the band ends there and not at the statute's 750 kW.
static TENANT_2021: Rate = rate(
    &[P21_21_3, P21_48A],
    &[(10, ct(379, 2), EEG2021_FROM), (40, ct(352, 2), EEG2021_FROM), (100, ct(237, 2), EEG2021_FROM)],
    P21_21_3,
);
static TENANT_2023: Rate = rate(
    &[P23_21_3, P23_48A],
    &[(10, ct(379, 2), EEG2021_FROM), (40, ct(352, 2), EEG2021_FROM), (1000, ct(237, 2), EEG2021_FROM)],
    P23_48A,
);

/// § 48a EEG 2027 names the same published values and § 49 keeps their degression.
static TENANT_2027: Rate = rate(&[P27_21_3, P27_48A], TENANT_2023.bands, P27_48A);

/// The Mieterstromzuschlag of a law.
pub(crate) fn tenant_supplement(law: Option<Law>) -> Option<&'static Rate> {
    match law {
        Some(Law::Eeg2021) => Some(&TENANT_2021),
        Some(Law::Eeg2023) => Some(&TENANT_2023),
        Some(Law::Eeg2027) => Some(&TENANT_2027),
        _ => None,
    }
}

/// A run of degression steps, each on the first of a month.
struct Steps {
    first: u32,
    last: u32,
    /// Months from one step to the next.
    every: u32,
    factor: Decimal,
}

/// Months since year 0.
const fn month(year: i32, month: u8) -> u32 {
    year as u32 * 12 + month as u32 - 1
}

const fn monthly(first: u32, last: u32, factor: Decimal) -> Steps {
    Steps { first, last, every: 1, factor }
}

/// § 31 EEG 2014, § 49 EEG 2017 and 2021: the monthly rate followed the capacity added and the
/// Bundesnetzagentur announced it each quarter; months not listed had none. § 49 Abs. 1 EEG 2023:
/// 1 % on 1 February and 1 August from 2024.
const DEGRESSION: &[Steps] = &[
    monthly(month(2014, 9), month(2014, 9), ct(995, 3)),
    monthly(month(2014, 10), month(2015, 9), ct(9975, 4)),
    monthly(month(2017, 5), month(2017, 7), ct(9975, 4)),
    monthly(month(2018, 8), month(2019, 4), ct(99, 2)),
    monthly(month(2019, 5), month(2019, 10), ct(986, 3)),
    monthly(month(2019, 11), month(2020, 1), ct(99, 2)),
    monthly(month(2020, 2), month(2020, 10), ct(986, 3)),
    monthly(month(2020, 11), month(2020, 12), ct(982, 3)),
    monthly(month(2021, 2), month(2022, 10), ct(986, 3)),
    monthly(month(2022, 11), month(2023, 1), ct(982, 3)),
    Steps { first: month(2024, 2), last: u32::MAX, every: 6, factor: ct(99, 2) },
];

/// `base`, set on `since`, after every degression up to and including `commissioned`: unrounded,
/// and whether there was any.
pub(crate) fn degressed(base: Decimal, since: Date, commissioned: Date) -> (Decimal, bool) {
    let mut value = base;
    let mut any = false;
    for steps in DEGRESSION {
        let until = |date: Date| match month(date.year(), date.month()).min(steps.last) {
            m if m < steps.first => 0,
            m => (m - steps.first) / steps.every + 1,
        };
        for _ in until(since)..until(commissioned) {
            value *= steps.factor;
            any = true;
        }
    }
    (value, any)
}

/// § 53 Abs. 1: the feed-in deduction for solar and wind, and for the others.
pub(crate) const DEDUCTION_SOLAR_WIND: Decimal = ct(4, 1);
pub(crate) const DEDUCTION_OTHER: Decimal = ct(2, 1);
/// § 53 Abs. 3: the Ausfallvergütung is the value less 20 %.
pub(crate) const FALLBACK_FACTOR: Decimal = ct(8, 1);

/// § 21 Abs. 1: feed-in tariff up to and including 100 kW, Ausfallvergütung above.
pub(crate) const FEED_IN_MAX_KW: Decimal = ct(100, 0);
/// § 37 Abs. 2 EEG 2014: the feed-in tariff for plants commissioned before 2016.
pub(crate) const FEED_IN_MAX_KW_2015: Decimal = ct(500, 0);

// ---- onshore wind, § 46 EEG 2023 -----------------------------------------------------------
pub(crate) const P23_46_1: Provision = p(Law::Eeg2023, "§ 46 Abs. 1");
pub(crate) const P23_46_2: Provision = p(Law::Eeg2023, "§ 46 Abs. 2");
pub(crate) const SMALL_WIND_KW: Decimal = ct(50, 0); // § 46 Abs. 3

/// BNetzA, EEG-Förderung und -Fördersätze, Windenergieanlagen an Land. Each commissioning
/// year takes the mean of round maxima two years earlier. § 100 Abs. 35 concerns 2024 only.
pub(crate) fn statutory_wind_reference(commissioning_year: i32) -> Option<crate::WindReference> {
    let (auction_year, rate, source) = match commissioning_year {
        2025 => (
            2023,
            ct(735, 2),
            "https://www.bundesnetzagentur.de/DE/Fachthemen/ElektrizitaetundGas/ErneuerbareEnergien/EEG_Foerderung/Archiv_VergSaetze/start.html",
        ),
        2026 => (
            2024,
            ct(732, 2),
            "https://www.bundesnetzagentur.de/DE/Fachthemen/ElektrizitaetundGas/ErneuerbareEnergien/EEG_Foerderung/start.html",
        ),
        _ => return None,
    };
    Some(crate::WindReference { auction_year, value: crate::Price::ct_per_kwh(rate), source })
}

// ---- onshore wind, § 36h Abs. 1 -------------------------------------------------------------

/// Gütefaktor in percent, Korrekturfaktor in hundredths. EEG 2023; the first point only in the Südregion.
const WIND_CORRECTION_2023: &[(u32, u32)] = &[
    (50, 155),
    (60, 142),
    (70, 129),
    (80, 116),
    (90, 107),
    (100, 100),
    (110, 94),
    (120, 89),
    (130, 85),
    (140, 81),
    (150, 79),
];

/// EEG 2021; without its first point, EEG 2017.
const WIND_CORRECTION_2021: &[(u32, u32)] = &[
    (60, 135),
    (70, 129),
    (80, 116),
    (90, 107),
    (100, 100),
    (110, 94),
    (120, 89),
    (130, 85),
    (140, 81),
    (150, 79),
];

/// § 36h Abs. 1a, 1b EEG 2027: until this bid date the two northern regions are corrected ten
/// points further down.
const NORTHERN_TRANSITION_UNTIL: Date = Date::new(2029, 1, 1);

/// The Stützwerte of a law from the least site quality of the region up, and the provision that
/// sets it; none before tenders began with EEG 2017. EEG 2027 keeps the factors of EEG 2023.
pub(crate) fn wind_correction(
    law: Law,
    region: Region,
    bid: Date,
) -> Option<(&'static [(u32, u32)], Provision)> {
    let early = bid < NORTHERN_TRANSITION_UNTIL;
    let (points, para) = match (law, region) {
        (Law::Eeg2000 | Law::Eeg2004 | Law::Eeg2009 | Law::Eeg2012 | Law::Eeg2014, _) => return None,
        (Law::Eeg2017, _) => (&WIND_CORRECTION_2021[1..], "§ 36h Abs. 1"),
        (Law::Eeg2021, _) => (WIND_CORRECTION_2021, "§ 36h Abs. 1"),
        (Law::Eeg2023 | Law::Eeg2027, Region::South) => (WIND_CORRECTION_2023, "§ 36h Abs. 1"),
        (Law::Eeg2027, Region::North) if early => (&WIND_CORRECTION_2023[2..], "§ 36h Abs. 1a"),
        (Law::Eeg2027, Region::North) => (&WIND_CORRECTION_2023[3..], "§ 36h Abs. 1"),
        (Law::Eeg2027, Region::CentreNorth) if early => (&WIND_CORRECTION_2023[1..], "§ 36h Abs. 1b"),
        (Law::Eeg2027, Region::CentreNorth) => (&WIND_CORRECTION_2023[2..], "§ 36h Abs. 1"),
        (Law::Eeg2023 | Law::Eeg2027, _) => (&WIND_CORRECTION_2023[1..], "§ 36h Abs. 1"),
    };
    Some((points, p(law, para)))
}

// ---- support period -----------------------------------------------------------------------

/// § 25 Abs. 1, § 22 EEG 2014: the years of support.
pub(crate) const SUPPORT_YEARS: i32 = 20;
/// § 51a: the calendar years after the commissioning year whose zeroed time counts.
pub(crate) const EXTENSION_YEARS: i32 = 19;
/// § 36i: support for onshore wind starts at the latest this many months after the award.
pub(crate) const WIND_START_MONTHS: i32 = 30;
/// § 36i EEG 2027; by § 100 Abs. 8 also for earlier rounds whose 30 months had not run out on
/// 2027-01-01.
pub(crate) const WIND_START_MONTHS_2027: i32 = 36;
pub(crate) const P27_100_8: Provision = p27("§ 100 Abs. 8");

/// § 51a Abs. 2 S. 3: Volllastviertelstunden per month, January to December.
pub(crate) const FULL_LOAD_QUARTER_HOURS: [u32; 12] =
    [87, 189, 340, 442, 490, 508, 498, 453, 371, 231, 118, 73];

// ---- EEG 2027 payments (BGBl. 2026 I Nr. 426) ---------------------------------------------

pub(crate) const P27_20_1_S3: Provision = p27("§ 20 Abs. 1 S. 3");
pub(crate) const P27_21_1: Provision = p27("§ 21 Abs. 1");
pub(crate) const P27_21_1_NR1: Provision = p27("§ 21 Abs. 1 S. 1 Nr. 1");
pub(crate) const P27_21_1_NR3: Provision = p27("§ 21 Abs. 1 S. 1 Nr. 3");
pub(crate) const P27_21_1_S2: Provision = p27("§ 21 Abs. 1 S. 2");
pub(crate) const P27_21B_6: Provision = p27("§ 21b Abs. 6");
pub(crate) const P27_21D_1: Provision = p27("§ 21d Abs. 1");
pub(crate) const P27_21D_2: Provision = p27("§ 21d Abs. 2");
pub(crate) const P27_21E_1: Provision = p27("§ 21e Abs. 1");
pub(crate) const P27_22_3: Provision = p27("§ 22 Abs. 3");
/// The support period before EEG 2014: 20 calendar years after the commissioning year; plants
/// commissioned before 2000-04-01 count as commissioned in 2000. Not for hydro, whose periods
/// differ (§ 9 Abs. 1 EEG 2000, § 12 Abs. 3 EEG 2004, § 21 Abs. 2 EEG 2009).
pub(crate) fn early_support(commissioned: Date) -> (i32, Provision) {
    let year = if commissioned.year() < 2000 { 2000 } else { commissioned.year() };
    let cite = if commissioned < Date::new(2004, 8, 1) {
        Provision::of(Law::Eeg2000, "§ 9 Abs. 1")
    } else if commissioned.year() < 2009 {
        Provision::of(Law::Eeg2004, "§ 12 Abs. 3")
    } else if commissioned.year() < 2012 {
        Provision::of(Law::Eeg2009, "§ 21 Abs. 2")
    } else {
        Provision::of(Law::Eeg2012, "§ 21 Abs. 2")
    };
    (year + SUPPORT_YEARS, cite)
}
pub(crate) const P27_3_3A: Provision = p27("§ 3 Nr. 3a");
pub(crate) const P27_25_2: Provision = p27("§ 25 Abs. 2");
pub(crate) const P27_100_5: Provision = p27("§ 100 Abs. 5");
pub(crate) const P27_21_1_NR3C: Provision = p27("§ 21 Abs. 1 S. 1 Nr. 3 lit. c");
/// Post-support plants under EEG 2023 (§ 100 Abs. 7): the same pass-through, law in force.
pub(crate) const P23_3_3A: Provision = p(Law::Eeg2023, "§ 3 Nr. 3a");
pub(crate) const P23_100_7: Provision = p(Law::Eeg2023, "§ 100 Abs. 7");
pub(crate) const P23_21_1_NR4: Provision = p(Law::Eeg2023, "§ 21 Abs. 1 S. 1 Nr. 4");
pub(crate) const P23_23B: Provision = p(Law::Eeg2023, "§ 23b");
pub(crate) const P23_53_4: Provision = p(Law::Eeg2023, "§ 53 Abs. 4");
pub(crate) const P23_25_2: Provision = p(Law::Eeg2023, "§ 25 Abs. 2");
/// § 3 Nr. 3a: post-support plants are commissioned before this day, up to 100 kW, not onshore
/// wind.
pub(crate) const POST_SUPPORT_BEFORE: Date = Date::new(2021, 1, 1);
pub(crate) const POST_SUPPORT_MAX_KW: Decimal = ct(100, 0);
/// § 25 Abs. 2 EEG 2027: their pass-through is paid until this day.
pub(crate) const POST_SUPPORT_UNTIL: Date = Date::new(2032, 12, 31);
/// § 21e Abs. 1 S. 2: the waiver can be notified until the end of the ninth calendar year after
/// commissioning.
pub(crate) const WAIVER_YEARS: i32 = 9;
pub(crate) const P27_23B: Provision = p27("§ 23b");
pub(crate) const P27_48_1: Provision = p27("§ 48 Abs. 1");
pub(crate) const P27_48_1_NR1A: Provision = p27("§ 48 Abs. 1 S. 1 Nr. 1a");
/// Until the ordinance under § 95 Nr. 3 (none issued), the house need not be unsuitable.
pub(crate) const P27_48_1_S4: Provision = p27("§ 48 Abs. 1 S. 4");
/// The full-feed-in bonus of EEG 2023, neither amended nor repealed by EEG 2027.
pub(crate) const P27_48_2A: Provision = p27("§ 48 Abs. 2a");
pub(crate) const P27_53_1: Provision = p27("§ 53 Abs. 1");
pub(crate) const P27_53_3: Provision = p27("§ 53 Abs. 3");
pub(crate) const P27_ANLAGE1_2: Provision = p27("Anlage 1 Nr. 2");
pub(crate) const P27_ANLAGE1_3: Provision = p27("Anlage 1 Nr. 3");
pub(crate) const P27_ANLAGE1_4_1: Provision = p27("Anlage 1 Nr. 4.1");
pub(crate) const P27_ANLAGE1_4_2: Provision = p27("Anlage 1 Nr. 4.2");
pub(crate) const P27_51_1_NR1: Provision = p27("§ 51 Abs. 1 Nr. 1");
pub(crate) const P27_51_2_NR1: Provision = p27("§ 51 Abs. 2 S. 1 Nr. 1");
pub(crate) const P27_51_2_NR2: Provision = p27("§ 51 Abs. 2 S. 1 Nr. 2");
pub(crate) const P27_51A_1: Provision = p27("§ 51a Abs. 1");
pub(crate) const P27_51A_2: Provision = p27("§ 51a Abs. 2");
pub(crate) const P27_51B: Provision = p27("§ 51b");
pub(crate) const P27_104_1: Provision = p27("§ 104 Abs. 1");
/// § 102: an older plant that opts into §§ 51 and 51a has its value raised by this, in ct/kWh.
pub(crate) const P27_102: Provision = p27("§ 102");
pub(crate) const OPT_IN_RAISE: Decimal = ct(6, 1);

/// What holds an EEG 2027 payment back: § 104 Abs. 1 until the approval is announced.
pub(crate) const fn eeg2027_hold() -> Option<Provision> {
    match EEG2027_APPROVAL {
        None => Some(P27_104_1),
        Some(_) => None,
    }
}

/// § 48 Abs. 1: the value of solar outside Abs. 2 and of garden plants, up to 1 MW (§ 22 Abs. 3).
pub(crate) const VALUE_2027: Decimal = ct(620, 2);
pub(crate) const STATUTORY_MAX_KW_2027: Decimal = ct(1000, 0);
pub(crate) const GARDEN_MAX_KW_2027: Decimal = ct(20, 0);
/// § 48 Abs. 2, § 21 Abs. 1 S. 1 Nr. 1 and 3: "weniger als 20 Kilowatt"; Nr. 3 lit. b up to "weniger
/// als 50 Kilowatt".
pub(crate) const SMALL_KW_2027: Decimal = ct(20, 0);
pub(crate) const PASS_THROUGH_MAX_KW: Decimal = ct(50, 0);
/// § 21 Abs. 1 S. 1 Nr. 1: the tariff for plants commissioned before this day; Nr. 3 lit. a the
/// pass-through from it.
pub(crate) const TARIFF_UNTIL: Date = Date::new(2031, 1, 1);
/// § 21b Abs. 6: first assigned to the market premium up to and including this day.
pub(crate) const ONE_WAY_UNTIL: Date = Date::new(2028, 12, 31);
/// § 23b: the pass-through is the annual market value, at most 10 ct/kWh.
pub(crate) const PASS_THROUGH_CAP: Decimal = ct(10, 0);
/// § 21d Abs. 1: the refinancing contribution from 200 kW.
pub(crate) const CONTRIBUTION_MIN_KW: Decimal = ct(200, 0);
/// Anlage 1 Nr. 4.2: the Mindesterlös.
pub(crate) const MIN_REVENUE_OFFSHORE: Decimal = ct(15, 1);
pub(crate) const MIN_REVENUE_SOLAR: Decimal = ct(5, 1);
pub(crate) const MIN_REVENUE_OTHER: Decimal = ct(1, 0);
/// § 51 Abs. 1 Nr. 2: bids and statutory commissioning after 2029-12-31 also by the intraday
/// reference price, which the ordinance under § 88e defines; none issued.
pub(crate) const INTRADAY_FROM: Date = Date::new(2030, 1, 1);

/// § 48 Abs. 2 S. 1: the value of a roof under 20 kW by its commissioning and the calendar year of
/// the electricity, before § 49.
pub(crate) const fn roof_value_2027(commissioned: Date, year: i32) -> (Decimal, Provision) {
    if commissioned.year() < 2029 {
        match year {
            ..=2028 => (ct(800, 2), p27("§ 48 Abs. 2 S. 1 Nr. 1 lit. a")),
            2029 => (ct(750, 2), p27("§ 48 Abs. 2 S. 1 Nr. 1 lit. b")),
            _ => (ct(740, 2), p27("§ 48 Abs. 2 S. 1 Nr. 1 lit. c")),
        }
    } else if commissioned.year() == 2029 {
        match year {
            ..=2029 => (ct(700, 2), p27("§ 48 Abs. 2 S. 1 Nr. 2 lit. a")),
            _ => (ct(690, 2), p27("§ 48 Abs. 2 S. 1 Nr. 2 lit. b")),
        }
    } else {
        (ct(640, 2), p27("§ 48 Abs. 2 S. 1 Nr. 3"))
    }
}

/// § 53 Abs. 2: what the tariff of a roof under 20 kW deducts, by calendar year.
pub(crate) const fn roof_deduction_2027(year: i32) -> (Decimal, Provision) {
    match year {
        ..=2028 => (ct(1, 0), p27("§ 53 Abs. 2 Nr. 1")),
        2029 => (ct(5, 1), p27("§ 53 Abs. 2 Nr. 2")),
        _ => (ct(4, 1), p27("§ 53 Abs. 2 Nr. 3")),
    }
}

/// § 48 Abs. 2a: the full-feed-in bonus up to so many kW; above 20 kW Abs. 2 no longer applies.
pub(crate) const FULL_FEED_IN_BONUS_2027: &[(u32, Decimal)] = &[(10, ct(48, 1)), (40, ct(38, 1))];

/// § 49 S. 1 EEG 2027: 1 % on 1 August 2027 and every six months after, for plants commissioned
/// after each step; unrounded, and whether there was any.
pub(crate) fn degressed_2027(base: Decimal, commissioned: Date) -> (Decimal, bool) {
    let first = month(2027, 8);
    let at = month(commissioned.year(), commissioned.month());
    let steps = if at < first { 0 } else { (at - first) / 6 + 1 };
    let mut value = base;
    for _ in 0..steps {
        value *= ct(99, 2);
    }
    (value, steps > 0)
}

// ---- § 8 EEG 2027 (BGBl. 2026 I Nr. 425 Art. 2) -------------------------------------------

/// π to 28 decimals (`rust_decimal` has it only with its `maths` feature).
pub(crate) const PI: Decimal = Decimal::from_parts(1102470953, 185874565, 1703060790, false, 28);

/// § 8 Abs. 1 S. 4 and 5: first-segment solar in percent of installed capacity, onshore wind in
/// W/m² of swept area; in open and in capacity-limited areas.
pub(crate) const CONNECTION_SOLAR_PERCENT: Decimal = ct(70, 0);
pub(crate) const CONNECTION_SOLAR_PERCENT_LIMITED: Decimal = ct(50, 0);
pub(crate) const CONNECTION_WIND_W_M2: Decimal = ct(280, 0);
pub(crate) const CONNECTION_WIND_W_M2_LIMITED: Decimal = ct(245, 0);
/// § 8 Abs. 1a: solar bid or commissioned, wind permitted before this day.
pub(crate) const CONNECTION_FROM: Date = Date::new(2027, 7, 1);
/// § 8 Abs. 1a Nr. 2: a permitted turbine must also be bid or commissioned before this day.
pub(crate) const CONNECTION_WIND_UNTIL: Date = Date::new(2030, 1, 1);
pub(crate) const P27_8_1_S4: Provision = p27("§ 8 Abs. 1 S. 4");
pub(crate) const P27_8_1_S4_NR1: Provision = p27("§ 8 Abs. 1 S. 4 Nr. 1");
pub(crate) const P27_8_1_S4_NR2: Provision = p27("§ 8 Abs. 1 S. 4 Nr. 2");
pub(crate) const P27_8_1_S5_NR1: Provision = p27("§ 8 Abs. 1 S. 5 Nr. 1");
pub(crate) const P27_8_1_S5_NR2: Provision = p27("§ 8 Abs. 1 S. 5 Nr. 2");
pub(crate) const P27_8_1A_NR1: Provision = p27("§ 8 Abs. 1a Nr. 1");
pub(crate) const P27_8_1A_NR2: Provision = p27("§ 8 Abs. 1a Nr. 2");

// ---- § 9 EEG 2027 (BGBl. 2026 I Nr. 426) ---------------------------------------------------

/// § 9 Abs. 2 S. 1 Nr. 2 and 3: the bands of the temporary caps, in kW.
pub(crate) const CAP_SMALL_KW: Decimal = Decimal::from_parts(20, 0, 0, false, 0);
pub(crate) const CAP_LARGE_KW: Decimal = Decimal::ONE_HUNDRED;
/// § 9 Abs. 2 S. 4: plug-in devices up to 2 kW (and 800 VA) are outside Nr. 3.
pub(crate) const PLUG_IN_KW: Decimal = Decimal::TWO;
/// The shares, in percent of installed capacity.
pub(crate) const SHARE_SECOND_SEGMENT: Decimal = Decimal::from_parts(50, 0, 0, false, 0);
pub(crate) const SHARE_OTHER: Decimal = Decimal::from_parts(60, 0, 0, false, 0);

const fn p27(para: &'static str) -> Provision {
    p(Law::Eeg2027, para)
}
pub(crate) const P27_9_1_NR2: Provision = p27("§ 9 Abs. 1 S. 1 Nr. 2");
pub(crate) const P27_9_1_S3: Provision = p27("§ 9 Abs. 1 S. 3");
pub(crate) const P27_9_2: Provision = p27("§ 9 Abs. 2 S. 1");
pub(crate) const P27_9_2_NR1: Provision = p27("§ 9 Abs. 2 S. 1 Nr. 1");
pub(crate) const P27_9_2_NR2A: Provision = p27("§ 9 Abs. 2 S. 1 Nr. 2 lit. a");
pub(crate) const P27_9_2_NR2B: Provision = p27("§ 9 Abs. 2 S. 1 Nr. 2 lit. b");
pub(crate) const P27_9_2_NR3: Provision = p27("§ 9 Abs. 2 S. 1 Nr. 3");
pub(crate) const P27_9_2_NR3A: Provision = p27("§ 9 Abs. 2 S. 1 Nr. 3 lit. a");
pub(crate) const P27_9_2_NR3B: Provision = p27("§ 9 Abs. 2 S. 1 Nr. 3 lit. b");
pub(crate) const P27_9_2_S4: Provision = p27("§ 9 Abs. 2 S. 4");
pub(crate) const P27_9_2B: Provision = p27("§ 9 Abs. 2b");
pub(crate) const P27_9_2C: Provision = p27("§ 9 Abs. 2c");
pub(crate) const P27_9_3_S1: Provision = p27("§ 9 Abs. 3 S. 1");
pub(crate) const P27_9_3_S5: Provision = p27("§ 9 Abs. 3 S. 5");
pub(crate) const P27_100_1: Provision = p27("§ 100 Abs. 1");
/// § 9 EEG 2023 as amended from 2025-02-25 (BGBl. 2025 I Nr. 51): 25 and 100 kW, 60 %.
pub(crate) const CAP_SMALL_KW_2023: Decimal = Decimal::from_parts(25, 0, 0, false, 0);
pub(crate) const P23_9_1_NR2: Provision = p(Law::Eeg2023, "§ 9 Abs. 1 S. 1 Nr. 2");
pub(crate) const P23_9_1_S3: Provision = p(Law::Eeg2023, "§ 9 Abs. 1 S. 3");
pub(crate) const P23_9_2: Provision = p(Law::Eeg2023, "§ 9 Abs. 2 S. 1");
pub(crate) const P23_9_2_NR1: Provision = p(Law::Eeg2023, "§ 9 Abs. 2 S. 1 Nr. 1");
pub(crate) const P23_9_2_NR2A: Provision = p(Law::Eeg2023, "§ 9 Abs. 2 S. 1 Nr. 2 lit. a");
pub(crate) const P23_9_2_NR2B: Provision = p(Law::Eeg2023, "§ 9 Abs. 2 S. 1 Nr. 2 lit. b");
pub(crate) const P23_9_2_NR3: Provision = p(Law::Eeg2023, "§ 9 Abs. 2 S. 1 Nr. 3");
pub(crate) const P23_9_2_S4: Provision = p(Law::Eeg2023, "§ 9 Abs. 2 S. 4");
pub(crate) const P23_9_3_S1: Provision = p(Law::Eeg2023, "§ 9 Abs. 3 S. 1");
pub(crate) const P23_100_3B: Provision = p(Law::Eeg2023, "§ 100 Abs. 3b");
pub(crate) const P27_3_36B: Provision = p27("§ 3 Nr. 36b");
pub(crate) const P27_100_10: Provision = p27("§ 100 Abs. 10");

// Solar technical duties in force before the first successful control test.
// Clearingstelle EEG|KWKG, Technische Vorgaben für PV-Anlagen, March 2025, pp. 3–4.
pub(crate) const LEGACY_SOLAR_FROM: Date = Date::new(2012, 1, 1);
pub(crate) const LEGACY_CHOICE_END: Date = Date::new(2022, 9, 15);
pub(crate) const LEGACY_RELEASE_KW: Decimal = ct(7, 0);
pub(crate) const SHARE_LEGACY: Decimal = ct(70, 0);
pub(crate) const P23_100_3: Provision = p(Law::Eeg2023, "§ 100 Abs. 3 S. 1 Nr. 1");
pub(crate) const P23_100_3_LIMIT: Provision = p(Law::Eeg2023, "§ 100 Abs. 3 S. 2 Nr. 2");
pub(crate) const P23_100_3A: Provision = p(Law::Eeg2023, "§ 100 Abs. 3a");
pub(crate) const P23_100_5: Provision = p(Law::Eeg2023, "§ 100 Abs. 5");

pub(crate) const P14_100_1: Provision = p(Law::Eeg2014, "§ 100 Abs. 1");

pub(crate) enum SolarDuty {
    Choice,
    Remote,
    None,
}

pub(crate) fn solar_duty(since: Date, site: Decimal) -> (SolarDuty, Provision) {
    use SolarDuty::{Choice, None, Remote};
    if since < EEG2021_FROM {
        let law = if since < EEG2017_FROM { Law::Eeg2014 } else { Law::Eeg2017 };
        return if site <= ct(30, 0) {
            (Choice, p(law, "§ 9 Abs. 2 Nr. 2"))
        } else if site <= CAP_LARGE_KW {
            (Remote, p(law, "§ 9 Abs. 2 Nr. 1"))
        } else {
            (Remote, p(law, "§ 9 Abs. 1"))
        };
    }
    let small = site <= ct(25, 0);
    // Art. 11 of the Act of 16 July 2021 also changed the numbering in § 9.
    if since < EEG2021_GROUPING_FROM {
        let (duty, para) =
            if small { (Choice, "§ 9 Abs. 2 S. 1 Nr. 2") } else { (Remote, "§ 9 Abs. 2 S. 1 Nr. 1") };
        return (duty, Provision::as_of(Law::Eeg2021, para, Date::new(2021, 7, 26)));
    }
    let (duty, para) = if small && since >= LEGACY_CHOICE_END {
        (None, "§ 9 Abs. 2 S. 1 Nr. 3 Hs. 2")
    } else if small {
        (Choice, "§ 9 Abs. 2 S. 1 Nr. 3")
    } else if site <= CAP_LARGE_KW {
        (Remote, "§ 9 Abs. 2 S. 1 Nr. 2")
    } else {
        (Remote, "§ 9 Abs. 2 S. 1 Nr. 1")
    };
    (duty, Provision::as_of(Law::Eeg2021, para, F_2022_12_31))
}

/// TSO notices under § 53 Abs. 4 EEG 2023 for ausgeförderte Anlagen.
/// The year is the delivery year, even when the notice appeared the previous October.
pub(crate) fn annual_deduction(year: i32) -> Option<(Decimal, &'static str)> {
    macro_rules! notice {
        ($year:literal, $mills:literal) => {
            (
                ct($mills, 3),
                concat!(
                    "https://www.netztransparenz.de/de-de/Erneuerbare-Energien-und-Umlagen/",
                    "EEG/EEG-Abrechnungen/Ausgef%C3%B6rderte-Anlagen/Abzugsbetrag-",
                    $year
                ),
            )
        };
    }
    Some(match year {
        2023 => notice!(2023, 0),
        2024 => notice!(2024, 1808),
        2025 => notice!(2025, 715),
        2026 => notice!(2026, 228),
        2027 => notice!(2027, 601),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_is_delivery_2025_10_01_berlin() {
        assert_eq!(SWITCH, QuarterHour::start_of(Date::new(2025, 10, 1)));
    }

    /// § 48 Abs. 2a: the full feed-in values are the others plus the bonus.
    #[test]
    fn full_is_partial_plus_bonus() {
        let at = |bands: &[Band], kw: u32| bands.iter().find(|(to, ..)| kw <= *to).unwrap().1;
        for (kw, bonus) in [(10, 48), (40, 38), (100, 51), (400, 32), (1000, 19)] {
            assert_eq!(at(EEG2023_BUILDING, kw) + ct(bonus, 1), at(EEG2023_FULL, kw));
        }
    }

    #[test]
    fn tables_ascend() {
        assert!(SOLAR.windows(2).all(|w| w[0].from < w[1].from));
        assert!(DEGRESSION.windows(2).all(|w| w[0].last < w[1].first));
        for period in SOLAR {
            for rate in [&period.building, &period.full_feed_in, &period.other] {
                assert!(rate.bands.windows(2).all(|w| w[0].0 < w[1].0));
                // A step counts in whole months, so a value set within a month would be wrong.
                assert!(rate.bands.iter().all(|(.., since)| since.day() == 1));
            }
        }
    }

    #[test]
    fn steps() {
        let count = |y, m, d| {
            let (value, any) = degressed(Decimal::ONE, EEG2023_FROM, Date::new(y, m, d));
            assert_eq!(any, value != Decimal::ONE);
            (0..9).find(|n| (0..*n).fold(Decimal::ONE, |v, _| v * ct(99, 2)) == value).unwrap()
        };
        assert_eq!(count(2024, 1, 31), 0);
        assert_eq!(count(2024, 2, 1), 1);
        assert_eq!(count(2024, 7, 31), 1);
        assert_eq!(count(2024, 8, 1), 2);
        assert_eq!(count(2025, 1, 31), 2);
        assert_eq!(count(2026, 12, 31), 6);
    }
}
