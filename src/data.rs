//! Dated data: every table, cut-off date and the provision it comes from.
//!
//! A new Bundesnetzagentur publication or a promulgated amendment changes this file and one
//! test, not the logic. Each row was read from the statute text (gesetze-im-internet.de, EEG
//! as last amended by Art. 23 G v. 18.12.2025; the Fassung of 24.02.2025) and reproduced
//! against the Bundesnetzagentur's file `VergSaetzeAug26bisDez26.xlsx`.

use rust_decimal::Decimal;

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
pub(crate) const fn fallback_deduction(law: Law) -> Provision {
    p(law, "§ 53 Abs. 3")
}

// ---- solar values, EEG 2023 ----------------------------------------------------------------

/// A size band of § 48: up to `up_to_kw`, the base value for partial and for full feed-in
/// (§ 48 Abs. 2 plus the § 48 Abs. 2a bonus), in ct/kWh, before degression.
pub(crate) struct Band {
    pub up_to_kw: u32,
    pub partial: Decimal,
    pub full: Decimal,
}

const fn ct(units: i64, scale: u32) -> Decimal {
    Decimal::from_parts(units as u32, 0, 0, units < 0, scale)
}

/// § 48 Abs. 2 and 2a: solar on, at or in a building.
pub(crate) const SOLAR_BUILDING: [Band; 5] = [
    Band { up_to_kw: 10, partial: ct(860, 2), full: ct(1340, 2) },
    Band { up_to_kw: 40, partial: ct(750, 2), full: ct(1130, 2) },
    Band { up_to_kw: 100, partial: ct(620, 2), full: ct(1130, 2) },
    Band { up_to_kw: 400, partial: ct(620, 2), full: ct(940, 2) },
    Band { up_to_kw: 1000, partial: ct(620, 2), full: ct(810, 2) },
];

/// § 48 Abs. 1: other solar, up to 1 MW.
pub(crate) const SOLAR_OTHER: [Band; 1] = [Band { up_to_kw: 1000, partial: ct(700, 2), full: ct(700, 2) }];

/// § 49 Abs. 1: the factor of one Absenkung.
pub(crate) const DEGRESSION_FACTOR: Decimal = ct(99, 2);

/// § 53 Abs. 1: the feed-in deduction for solar and wind, and for the others.
pub(crate) const DEDUCTION_SOLAR_WIND: Decimal = ct(4, 1);
pub(crate) const DEDUCTION_OTHER: Decimal = ct(2, 1);
/// § 53 Abs. 3: the Ausfallvergütung is the value less 20 %.
pub(crate) const FALLBACK_FACTOR: Decimal = ct(8, 1);

/// § 21 Abs. 1 Nr. 1: feed-in tariff up to and including 100 kW.
pub(crate) const FEED_IN_MAX_KW: Decimal = ct(100, 0);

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
        let bonus = [ct(48, 1), ct(38, 1), ct(51, 1), ct(32, 1), ct(19, 1)];
        for (band, bonus) in SOLAR_BUILDING.iter().zip(bonus) {
            assert_eq!(band.partial + bonus, band.full);
        }
    }
}
