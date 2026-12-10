//! Dated data: every table, cut-off date and the provision it comes from.
//!
//! A new Bundesnetzagentur publication or a promulgated amendment changes this file and one
//! test, not the logic. Each row was read from the statute text (gesetze-im-internet.de, EEG
//! as last amended by Art. 23 G v. 18.12.2025; the Fassung of 24.02.2025) and reproduced
//! against the Bundesnetzagentur's file `VergSaetzeAug26bisDez26.xlsx`.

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
pub(crate) const EEG2023_FROM: Date = Date::new(2023, 1, 1);
/// Solarspitzengesetz: the current § 51 for plants from here (§ 100 Abs. 46 EEG 2023).
pub(crate) const CURRENT_51_FROM: Date = Date::new(2025, 2, 25);
/// § 51b for tendered biogas with a Gebotstermin from here (§ 100 Abs. 37 S. 2 EEG 2023).
pub(crate) const BIOGAS_51B_BIDS_FROM: Date = Date::new(2025, 2, 24);
/// Nothing is promulgated for commissioning from here; EU approval SA.102084 ends 31.12.2026.
pub(crate) const NO_LAW_FROM: Date = Date::new(2027, 1, 1);
/// § 48 Abs. 2 is applied as in force on 15.05.2024 from here: Solarpaket I's version is held
/// by § 101 Abs. 1 until EU approval, which is not recorded.
pub(crate) const SOLARPAKET_FROM: Date = Date::new(2024, 5, 16);
/// § 49 Abs. 1: 1 % on 1 February and 1 August, from 01.02.2024.
pub(crate) const DEGRESSION_FROM: Date = Date::new(2024, 2, 1);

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
pub(crate) const P17_51_1: Provision = p(Law::Eeg2017, "§ 51 Abs. 1");
pub(crate) const P17_51_3: Provision = p(Law::Eeg2017, "§ 51 Abs. 3");
pub(crate) const P21_51_1: Provision = Provision::as_of(Law::Eeg2021, "§ 51 Abs. 1", F_2022_12_31);
pub(crate) const P21_51_2: Provision = Provision::as_of(Law::Eeg2021, "§ 51 Abs. 2", F_2022_12_31);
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
pub(crate) const P23_100_47: Provision = p(Law::Eeg2023, "§ 100 Abs. 47");
pub(crate) const P23_101_1: Provision = p(Law::Eeg2023, "§ 101 Abs. 1");
pub(crate) const P23_48_1: Provision = p(Law::Eeg2023, "§ 48 Abs. 1");
pub(crate) const P23_48_1_F24: Provision = Provision::as_of(Law::Eeg2023, "§ 48 Abs. 1", F_2024_05_15);
pub(crate) const P23_48_2: Provision = p(Law::Eeg2023, "§ 48 Abs. 2");
pub(crate) const P23_48_2_F24: Provision = Provision::as_of(Law::Eeg2023, "§ 48 Abs. 2", F_2024_05_15);
pub(crate) const P23_48_2A: Provision = p(Law::Eeg2023, "§ 48 Abs. 2a");
pub(crate) const P23_48A: Provision = p(Law::Eeg2023, "§ 48a");
pub(crate) const P23_21_3: Provision = p(Law::Eeg2023, "§ 21 Abs. 3");
pub(crate) const P23_49_1: Provision = p(Law::Eeg2023, "§ 49 Abs. 1");
pub(crate) const P23_23C: Provision = p(Law::Eeg2023, "§ 23c");
pub(crate) const P23_24_1: Provision = p(Law::Eeg2023, "§ 24 Abs. 1");
pub(crate) const P23_22_3: Provision = p(Law::Eeg2023, "§ 22 Abs. 3");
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
    p(law, "§ 21 Abs. 1 Nr. 1")
}
pub(crate) const fn feed_in_deduction(law: Law) -> Provision {
    p(law, "§ 53 Abs. 1")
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

// ---- solar values, EEG 2023 ----------------------------------------------------------------

/// Size bands: up to so many kW, so many ct/kWh, before degression.
pub(crate) type Bands = [(u32, Decimal)];

/// `units` / 10^`scale`, for non-negative table values.
const fn ct(units: u64, scale: u32) -> Decimal {
    Decimal::from_parts(units as u32, (units >> 32) as u32, 0, false, scale)
}

/// § 48 Abs. 2: solar on, at or in a building.
pub(crate) const SOLAR_BUILDING: &Bands = &[(10, ct(860, 2)), (40, ct(750, 2)), (1000, ct(620, 2))];

/// The same with the § 48 Abs. 2a bonus for full feed-in.
pub(crate) const SOLAR_BUILDING_FULL: &Bands =
    &[(10, ct(1340, 2)), (100, ct(1130, 2)), (400, ct(940, 2)), (1000, ct(810, 2))];

/// § 48 Abs. 1: other solar, up to 1 MW.
pub(crate) const SOLAR_OTHER: &Bands = &[(1000, ct(700, 2))];

/// § 48a: the Mieterstromzuschlag for commissioning from 01.01.2023, which the statute takes
/// from the Bundesnetzagentur's publication. Unrounded, as its workbook holds them: § 49 chains
/// from unrounded values, and from the rounded 2.48 the published 2.45 of 02/2024 is missed.
pub(crate) const TENANT_SUPPLEMENT: &Bands = &[
    (10, ct(266_924_776_094_198, 14)),
    (40, ct(24_790_902_687_376_701, 16)),
    (1000, ct(16_691_602_093_489_399, 16)),
];

/// § 49 Abs. 1: the factor of one Absenkung.
pub(crate) const DEGRESSION_FACTOR: Decimal = ct(99, 2);

/// § 53 Abs. 1: the feed-in deduction for solar and wind, and for the others.
pub(crate) const DEDUCTION_SOLAR_WIND: Decimal = ct(4, 1);
pub(crate) const DEDUCTION_OTHER: Decimal = ct(2, 1);
/// § 53 Abs. 3: the Ausfallvergütung is the value less 20 %.
pub(crate) const FALLBACK_FACTOR: Decimal = ct(8, 1);

/// § 21 Abs. 1: feed-in tariff up to and including 100 kW, Ausfallvergütung above.
pub(crate) const FEED_IN_MAX_KW: Decimal = ct(100, 0);

// ---- onshore wind, § 36h Abs. 1 -------------------------------------------------------------

/// Gütefaktor in percent, Korrekturfaktor. EEG 2023; the first point only in the Südregion.
const WIND_CORRECTION_2023: &[(u32, Decimal)] = &[
    (50, ct(155, 2)),
    (60, ct(142, 2)),
    (70, ct(129, 2)),
    (80, ct(116, 2)),
    (90, ct(107, 2)),
    (100, ct(100, 2)),
    (110, ct(94, 2)),
    (120, ct(89, 2)),
    (130, ct(85, 2)),
    (140, ct(81, 2)),
    (150, ct(79, 2)),
];

/// EEG 2021; without its first point, EEG 2017.
const WIND_CORRECTION_2021: &[(u32, Decimal)] = &[
    (60, ct(135, 2)),
    (70, ct(129, 2)),
    (80, ct(116, 2)),
    (90, ct(107, 2)),
    (100, ct(100, 2)),
    (110, ct(94, 2)),
    (120, ct(89, 2)),
    (130, ct(85, 2)),
    (140, ct(81, 2)),
    (150, ct(79, 2)),
];

/// The Stützwerte of a law, ascending; none before tenders began with EEG 2017.
pub(crate) fn wind_correction(law: Law, region: Region) -> Option<&'static [(u32, Decimal)]> {
    match (law, region) {
        (Law::Eeg2014, _) => None,
        (Law::Eeg2017, _) => Some(&WIND_CORRECTION_2021[1..]),
        (Law::Eeg2021, _) => Some(WIND_CORRECTION_2021),
        (Law::Eeg2023, Region::South) => Some(WIND_CORRECTION_2023),
        (Law::Eeg2023, Region::Other) => Some(&WIND_CORRECTION_2023[1..]),
    }
}

// ---- support period -----------------------------------------------------------------------

/// § 25 Abs. 1, § 22 EEG 2014: the years of support.
pub(crate) const SUPPORT_YEARS: i32 = 20;
/// § 51a: the calendar years after the commissioning year whose zeroed time counts.
pub(crate) const EXTENSION_YEARS: i32 = 19;
/// § 36i: support for onshore wind starts at the latest this many months after the award.
pub(crate) const WIND_START_MONTHS: i32 = 30;

/// § 51a Abs. 2 S. 3: Volllastviertelstunden per month, January to December.
pub(crate) const FULL_LOAD_QUARTER_HOURS: [u32; 12] =
    [87, 189, 340, 442, 490, 508, 498, 453, 371, 231, 118, 73];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_is_delivery_2025_10_01_berlin() {
        assert_eq!(SWITCH, QuarterHour::start_of(Date::new(2025, 10, 1)));
    }

    #[test]
    fn full_is_partial_plus_bonus() {
        let at = |bands: &Bands, kw: u32| bands.iter().find(|(to, _)| kw <= *to).unwrap().1;
        for (kw, bonus) in [(10, 48), (40, 38), (100, 51), (400, 32), (1000, 19)] {
            assert_eq!(at(SOLAR_BUILDING, kw) + ct(bonus, 1), at(SOLAR_BUILDING_FULL, kw));
        }
    }
}
