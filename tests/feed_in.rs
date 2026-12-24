//! § 9 EEG 2027 (BGBl. 2026 I Nr. 426): every row of the table, both sides of 20 kW, 100 kW and the control test.

use eeg::{
    CapGroup, ControlTest, Date, Error, Fact, FeedInCap, Kilowatt, Law, Plant, Provision, Solar, Subject,
    Technology, Version,
};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn d(y: i32, m: u8, day: u8) -> Date {
    Date::ymd(y, m, day).unwrap()
}

fn kw(v: Decimal) -> Kilowatt {
    Kilowatt::new(v).unwrap()
}

const ROOF: Solar = Solar::Building { full_feed_in: false };

fn plant(kind: Solar, size: Decimal) -> Plant {
    Plant::solar(kind, kw(size), d(2027, 3, 1))
}

fn cap(p: &Plant, on: Date) -> FeedInCap {
    p.feed_in_cap(on).unwrap().into_value()
}

fn basis(p: &Plant, on: Date) -> String {
    p.feed_in_cap(on).unwrap().basis().to_string()
}

const FIFTY: FeedInCap = FeedInCap { share: Some(dec!(50)), remote_control: false };
const SIXTY: FeedInCap = FeedInCap { share: Some(dec!(60)), remote_control: false };
const FIFTY_REMOTE: FeedInCap = FeedInCap { share: Some(dec!(50)), remote_control: true };
const SIXTY_REMOTE: FeedInCap = FeedInCap { share: Some(dec!(60)), remote_control: true };
const REMOTE: FeedInCap = FeedInCap::REMOTE_CONTROL;

#[test]
fn a_new_roof_holds_half_until_its_control_test() {
    let roof = plant(ROOF, dec!(9.8))
        .with_direct_marketing(false)
        .with_control_test(ControlTest::Passed(d(2028, 2, 10)));
    assert_eq!(cap(&roof, d(2027, 6, 1)), FIFTY);
    assert_eq!(basis(&roof, d(2027, 6, 1)), "§ 9 Abs. 2 S. 1 Nr. 3 lit. a EEG 2027");
    assert_eq!(cap(&roof, d(2028, 2, 9)), FIFTY);
    assert_eq!(cap(&roof, d(2028, 2, 10)), REMOTE);
    assert_eq!(basis(&roof, d(2028, 2, 10)), "§ 9 Abs. 1 S. 1 Nr. 2 EEG 2027");
    let pending = plant(ROOF, dec!(9.8)).with_direct_marketing(false).with_control_test(ControlTest::Pending);
    assert_eq!(cap(&pending, d(2040, 1, 1)), FIFTY);
}

#[test]
fn roofs_from_20_kw_hold_half_for_good_beside_remote_control() {
    for size in [dec!(20), dec!(30), dec!(99.99)] {
        // No facts asked: neither marketing nor the test changes it.
        let roof = plant(ROOF, size);
        assert_eq!(cap(&roof, d(2027, 6, 1)), FIFTY_REMOTE, "{size}");
        assert_eq!(
            basis(&roof, d(2027, 6, 1)),
            "§ 9 Abs. 2b EEG 2027 · § 9 Abs. 2 S. 1 Nr. 2 lit. a EEG 2027 · § 9 Abs. 1 S. 1 Nr. 2 EEG 2027"
        );
        let tested = roof.with_direct_marketing(true).with_control_test(ControlTest::Passed(d(2027, 4, 1)));
        assert_eq!(cap(&tested, d(2030, 1, 1)), FIFTY_REMOTE);
        assert_eq!(basis(&tested, d(2030, 1, 1)), "§ 9 Abs. 2b EEG 2027 · § 9 Abs. 1 S. 1 Nr. 2 EEG 2027");
    }
    assert_eq!(cap(&plant(Solar::Building { full_feed_in: true }, dec!(40)), d(2027, 6, 1)), FIFTY_REMOTE);
}

#[test]
fn from_100_kw_the_grid_operator_controls() {
    for size in [dec!(100), dec!(750)] {
        let p = plant(ROOF, size);
        assert_eq!(cap(&p, d(2027, 6, 1)), REMOTE);
        assert_eq!(
            basis(&p, d(2027, 6, 1)),
            "§ 9 Abs. 2 S. 1 Nr. 1 EEG 2027 · § 9 Abs. 1 S. 1 Nr. 2 EEG 2027"
        );
        let pending = p.with_control_test(ControlTest::Pending);
        assert_eq!(basis(&pending, d(2027, 6, 1)), "§ 9 Abs. 2 S. 1 Nr. 1 EEG 2027");
    }
}

#[test]
fn other_plants_from_20_kw_hold_60_percent_and_remote_control_unless_direct_marketed() {
    let ground = plant(Solar::Other, dec!(50)).with_control_test(ControlTest::Passed(d(2028, 1, 1)));
    let tariff = ground.with_direct_marketing(false);
    // Nr. 2: lit. a "und" lit. b — both duties at once.
    assert_eq!(cap(&tariff, d(2027, 6, 1)), SIXTY_REMOTE);
    assert_eq!(
        basis(&tariff, d(2027, 6, 1)),
        "§ 9 Abs. 2 S. 1 Nr. 2 lit. b EEG 2027 · § 9 Abs. 2 S. 1 Nr. 2 lit. a EEG 2027"
    );
    assert_eq!(cap(&tariff, d(2028, 1, 1)), REMOTE);
    assert_eq!(basis(&tariff, d(2028, 1, 1)), "§ 9 Abs. 1 S. 1 Nr. 2 EEG 2027");
    let direct = ground.with_direct_marketing(true);
    assert_eq!(cap(&direct, d(2027, 6, 1)), REMOTE);
    assert_eq!(basis(&direct, d(2027, 6, 1)), "§ 9 Abs. 2 S. 1 Nr. 2 lit. a EEG 2027");
    // Direct-marketed: the test is not asked.
    let wind = Plant::new(Technology::WindOnshore, kw(dec!(30)), d(2027, 3, 1)).with_direct_marketing(true);
    assert_eq!(cap(&wind, d(2027, 6, 1)), REMOTE);
    assert_eq!(
        basis(&wind, d(2027, 6, 1)),
        "§ 9 Abs. 2 S. 1 Nr. 2 lit. a EEG 2027 · § 9 Abs. 1 S. 1 Nr. 2 EEG 2027"
    );
}

#[test]
fn small_plants_by_segment_and_marketing() {
    let untested = |p: Plant| p.with_control_test(ControlTest::Pending);
    let ground = untested(plant(Solar::Other, dec!(15)));
    assert_eq!(cap(&ground.with_direct_marketing(false), d(2027, 6, 1)), SIXTY);
    assert_eq!(
        basis(&ground.with_direct_marketing(false), d(2027, 6, 1)),
        "§ 9 Abs. 2 S. 1 Nr. 3 lit. b EEG 2027"
    );
    assert_eq!(cap(&ground.with_direct_marketing(true), d(2027, 6, 1)), FeedInCap::NONE);
    let hydro = untested(Plant::new(Technology::Hydro, kw(dec!(10)), d(2027, 3, 1)));
    assert_eq!(cap(&hydro.with_direct_marketing(false), d(2027, 6, 1)), SIXTY);
    // Just under the band: Nr. 3, not Abs. 2b.
    let roof = untested(plant(ROOF, dec!(19.99))).with_direct_marketing(false);
    assert_eq!(cap(&roof, d(2027, 6, 1)), FIFTY);
    assert_eq!(basis(&roof, d(2027, 6, 1)), "§ 9 Abs. 2 S. 1 Nr. 3 lit. a EEG 2027");
    // Direct-marketed and tested: remote control.
    let direct = plant(ROOF, dec!(9.8))
        .with_direct_marketing(true)
        .with_control_test(ControlTest::Passed(d(2027, 5, 1)));
    assert_eq!(cap(&direct, d(2027, 4, 30)), FeedInCap::NONE);
    assert_eq!(cap(&direct, d(2027, 5, 1)), REMOTE);
}

#[test]
fn garden_plants_are_second_segment() {
    let garden =
        plant(Solar::Garden, dec!(12)).with_direct_marketing(false).with_control_test(ControlTest::Pending);
    assert_eq!(cap(&garden, d(2027, 6, 1)), FIFTY);
    assert_eq!(cap(&plant(Solar::Garden, dec!(20)), d(2027, 6, 1)), FIFTY_REMOTE);
}

#[test]
fn an_unstated_fact_is_asked_for_not_guessed() {
    let roof = plant(ROOF, dec!(9.8));
    assert_eq!(
        roof.feed_in_cap(d(2027, 6, 1)),
        Err(Error::MissingFact { fact: Fact::DirectMarketing, basis: provision("§ 9 Abs. 2 S. 1 Nr. 3") })
    );
    assert_eq!(
        roof.with_direct_marketing(false).feed_in_cap(d(2027, 6, 1)),
        Err(Error::MissingFact { fact: Fact::ControlTest, basis: provision("§ 9 Abs. 2 S. 1") })
    );
    assert_eq!(
        plant(Solar::Other, dec!(50)).feed_in_cap(d(2027, 6, 1)),
        Err(Error::MissingFact {
            fact: Fact::DirectMarketing,
            basis: provision("§ 9 Abs. 2 S. 1 Nr. 2 lit. b")
        })
    );
    // § 51 Abs. 2 Nr. 1 EEG 2027 asks the sale form and, without direct marketing, the smart meter.
    let all = [Fact::DirectMarketing, Fact::SmartMeter, Fact::ControlTest];
    assert_eq!(roof.missing_facts().collect::<Vec<_>>(), all);
    assert_eq!(roof.with_direct_marketing(true).missing_facts().collect::<Vec<_>>(), [Fact::ControlTest]);
    assert_eq!(plant(ROOF, dec!(30)).missing_facts().collect::<Vec<_>>(), all[..2]);
    assert_eq!(plant(Solar::Other, dec!(50)).missing_facts().collect::<Vec<_>>(), all);
}

fn provision(para: &'static str) -> eeg::Provision {
    eeg::Provision { law: Law::Eeg2027, fassung: None, para }
}

#[test]
fn zero_feed_in_from_the_declaration() {
    let roof = plant(ROOF, dec!(9.8)).with_zero_feed_in(d(2027, 3, 1), None);
    assert_eq!(cap(&roof, d(2027, 3, 1)), FeedInCap::ZERO);
    assert_eq!(basis(&roof, d(2027, 3, 1)), "§ 9 Abs. 2c EEG 2027 · § 3 Nr. 36b EEG 2027");
    let later = plant(ROOF, dec!(30)).with_zero_feed_in(d(2027, 3, 2), None);
    assert_eq!(cap(&later, d(2027, 3, 1)), FIFTY_REMOTE);
    assert_eq!(cap(&later, d(2027, 3, 2)), FeedInCap::ZERO);
}

/// The committee's report on § 3 Nr. 36b (BT-Drs. 21/9691, p. 192): an operator who wants to feed
/// in must withdraw the declaration first.
#[test]
fn zero_feed_in_until_withdrawn() {
    let roof = plant(ROOF, dec!(30)).with_zero_feed_in(d(2027, 3, 1), Some(d(2028, 6, 1)));
    assert_eq!(cap(&roof, d(2028, 5, 31)), FeedInCap::ZERO);
    assert_eq!(cap(&roof, d(2028, 6, 1)), FIFTY_REMOTE);
    assert_eq!(cap(&roof, d(2030, 6, 1)), FIFTY_REMOTE);
    // An older plant returns to § 9 EEG 2023.
    let old = Plant::solar(ROOF, kw(dec!(9.8)), d(2024, 6, 1)).with_control_test(ControlTest::Pending);
    let old = old.with_zero_feed_in(d(2026, 11, 1), Some(d(2028, 6, 1)));
    assert_eq!(cap(&old, d(2026, 12, 31)), FeedInCap::NONE);
    assert_eq!(cap(&old, d(2028, 5, 31)), FeedInCap::ZERO);
    assert_eq!(cap(&old, d(2028, 6, 1)), FeedInCap::NONE);
    // Withdrawn before it took effect: never zero.
    let never = plant(ROOF, dec!(30)).with_zero_feed_in(d(2027, 4, 1), Some(d(2027, 4, 1)));
    assert_eq!(cap(&never, d(2027, 4, 1)), FIFTY_REMOTE);
}

#[test]
fn no_duty_assessed_before_commissioning() {
    for year in [2026, 2027] {
        let start = d(year, 3, 1);
        let before = d(year, 2, 28);
        let roof = Plant::solar(ROOF, kw(dec!(30)), start).with_zero_feed_in(before, None);
        assert_eq!(
            roof.feed_in_cap(before),
            Err(Error::NoData { subject: Subject::FeedInCap, date: before })
        );
    }
    let roof = plant(ROOF, dec!(9)).with_tender(eeg::Tender::bid(d(2026, 12, 1)));
    assert!(roof.missing_facts().any(|f| f == Fact::ControlTest));
}

#[test]
fn zero_feed_in_of_older_plants_from_2027() {
    let old = Plant::solar(ROOF, kw(dec!(9.8)), d(2024, 6, 1)).with_zero_feed_in(d(2026, 11, 1), None);
    assert_eq!(cap(&old, d(2027, 1, 1)), FeedInCap::ZERO);
    assert_eq!(
        basis(&old, d(2027, 1, 1)),
        "§ 100 Abs. 10 EEG 2027 · § 9 Abs. 2c EEG 2027 · § 3 Nr. 36b EEG 2027"
    );
    // Before 2027 the declaration changes nothing: § 9 EEG 2023, and § 100 Abs. 3b for 2024.
    let untested = old.with_control_test(ControlTest::Pending);
    assert_eq!(cap(&untested, d(2026, 12, 31)), FeedInCap::NONE);
    let declared_later = untested.with_zero_feed_in(d(2027, 5, 1), None);
    assert_eq!(cap(&declared_later, d(2027, 4, 30)), FeedInCap::NONE);
    assert_eq!(cap(&declared_later, d(2027, 5, 1)), FeedInCap::ZERO);
    // A 2022 roof now asks which duties still apply.
    let of_2022 = Plant::solar(ROOF, kw(dec!(9.8)), d(2022, 6, 1));
    assert_eq!(
        of_2022.feed_in_cap(d(2027, 6, 1)),
        Err(Error::MissingFact {
            fact: Fact::ControlTest,
            basis: Provision { law: Law::Eeg2023, fassung: None, para: "§ 100 Abs. 3 S. 1 Nr. 1" }
        })
    );
}

#[test]
fn the_site_decides_the_band_the_operator_decides_2b() {
    let group = |site, operator| CapGroup::new(kw(site), kw(operator)).unwrap();
    // 15 kW of its operator's on a 25 kW site: Nr. 2 lit. b, not Abs. 2b.
    let shared = plant(ROOF, dec!(15))
        .with_cap_group(group(dec!(25), dec!(15)))
        .with_direct_marketing(false)
        .with_control_test(ControlTest::Pending);
    assert_eq!(cap(&shared, d(2027, 6, 1)), SIXTY_REMOTE);
    assert_eq!(
        basis(&shared, d(2027, 6, 1)),
        "§ 9 Abs. 2 S. 1 Nr. 2 lit. b EEG 2027 · § 9 Abs. 2 S. 1 Nr. 2 lit. a EEG 2027 · § 9 Abs. 3 S. 1 EEG 2027"
    );
    // 25 kW of its operator's on a 120 kW site: Abs. 2b and, from 100 kW at the site, Nr. 1.
    let large = plant(ROOF, dec!(10))
        .with_cap_group(group(dec!(120), dec!(25)))
        .with_control_test(ControlTest::Pending);
    assert_eq!(cap(&large, d(2027, 6, 1)), FIFTY_REMOTE);
    assert_eq!(
        basis(&large, d(2027, 6, 1)),
        "§ 9 Abs. 2b EEG 2027 · § 9 Abs. 3 S. 5 EEG 2027 · § 9 Abs. 2 S. 1 Nr. 1 EEG 2027 · § 9 Abs. 3 S. 1 EEG 2027"
    );
    // A group smaller than the plant counts as the plant.
    let small = plant(ROOF, dec!(30)).with_cap_group(group(dec!(5), dec!(5)));
    assert_eq!(cap(&small, d(2027, 6, 1)), FIFTY_REMOTE);
    assert_eq!(CapGroup::new(kw(dec!(20)), kw(dec!(25))), Err(Error::InvalidCapacity));
}

#[test]
fn plug_in_devices_up_to_2_kw() {
    let balcony = plant(ROOF, dec!(1.6)).with_plug_in();
    assert_eq!(cap(&balcony, d(2027, 6, 1)), FeedInCap::NONE);
    assert_eq!(basis(&balcony, d(2027, 6, 1)), "§ 9 Abs. 1 S. 3 EEG 2027 · § 9 Abs. 2 S. 4 EEG 2027");
    let above = plant(ROOF, dec!(2.5))
        .with_plug_in()
        .with_direct_marketing(false)
        .with_control_test(ControlTest::Pending);
    assert_eq!(cap(&above, d(2027, 6, 1)), FIFTY);
}

#[test]
fn the_bid_date_chooses_the_law() {
    let tender = eeg::Tender::bid(d(2026, 12, 1));
    let bid_2026 = plant(Solar::Other, dec!(150)).with_tender(tender);
    assert_eq!(bid_2026.version(), Version::Eeg2023);
    assert_eq!(
        bid_2026.feed_in_cap(d(2027, 6, 1)).unwrap().to_string(),
        "remote control by the grid operator — § 9 Abs. 2 S. 1 Nr. 1 EEG 2023 · § 9 Abs. 1 S. 1 Nr. 2 EEG 2023 · § 100 Abs. 1 EEG 2027"
    );
    assert_eq!(plant(Solar::Other, dec!(150)).version(), Version::Eeg2027);
}

#[test]
fn payments_under_eeg_2027_are_held_until_approval() {
    let roof = plant(ROOF, dec!(9.8));
    let held = Some(eeg::Provision { law: Law::Eeg2027, fassung: None, para: "§ 104 Abs. 1" });
    assert_eq!(roof.applicable_value(d(2027, 6, 1)).unwrap().held(), held);
    assert_eq!(roof.support_end().unwrap().held(), held);
    assert_eq!(roof.regime(), Ok(eeg::Regime::Eeg2027));
}

#[test]
fn ratio_and_display() {
    assert_eq!(FIFTY.ratio(), Some(dec!(0.5)));
    assert_eq!(SIXTY.ratio(), Some(dec!(0.6)));
    assert_eq!(SIXTY_REMOTE.ratio(), Some(dec!(0.6)));
    assert_eq!(FeedInCap::ZERO.ratio(), Some(Decimal::ZERO));
    assert_eq!(REMOTE.ratio(), None);
    assert_eq!(FeedInCap::NONE.ratio(), None);
    assert_eq!(FIFTY.to_string(), "50 % of installed capacity");
    assert_eq!(
        SIXTY_REMOTE.to_string(),
        "60 % of installed capacity and remote control by the grid operator"
    );
    assert_eq!(FeedInCap::ZERO.to_string(), "zero feed-in");
    assert_eq!(REMOTE.to_string(), "remote control by the grid operator");
    assert_eq!(FeedInCap::NONE.to_string(), "no cap");
}

/// § 9 EEG 2023 as amended from 2025-02-25 (BGBl. 2025 I Nr. 51) for plants of 2023 – 2026: 25 and
/// 100 kW, 60 % for the tariff, none for plants before 2025-02-25 (§ 100 Abs. 3b).
mod eeg_2023 {
    use super::*;

    fn roof(size: Decimal, commissioned: Date) -> Plant {
        Plant::solar(ROOF, kw(size), commissioned)
    }

    fn untested_tariff(p: Plant) -> Plant {
        p.with_direct_marketing(false).with_control_test(ControlTest::Pending)
    }

    #[test]
    fn a_roof_of_2025_today() {
        let on = d(2026, 6, 1);
        let small = untested_tariff(roof(dec!(9.8), d(2025, 6, 1)));
        assert_eq!(
            small.feed_in_cap(on).unwrap().to_string(),
            "60 % of installed capacity — § 9 Abs. 2 S. 1 Nr. 3 EEG 2023"
        );
        let tested = small.with_control_test(ControlTest::Passed(d(2026, 3, 1)));
        assert_eq!(basis(&tested, on), "§ 9 Abs. 1 S. 1 Nr. 2 EEG 2023");
        assert_eq!(cap(&tested, on), REMOTE);
        assert_eq!(cap(&small.with_direct_marketing(true), on), FeedInCap::NONE);

        let thirty = untested_tariff(roof(dec!(30), d(2025, 6, 1)));
        assert_eq!(cap(&thirty, on), SIXTY_REMOTE);
        assert_eq!(
            basis(&thirty, on),
            "§ 9 Abs. 2 S. 1 Nr. 2 lit. b EEG 2023 · § 9 Abs. 2 S. 1 Nr. 2 lit. a EEG 2023"
        );
        assert_eq!(cap(&thirty.with_direct_marketing(true), on), REMOTE);
        assert_eq!(cap(&thirty.with_control_test(ControlTest::Passed(on)), on), REMOTE);

        let large = roof(dec!(150), d(2025, 6, 1));
        assert_eq!(cap(&large, on), REMOTE);
        assert_eq!(basis(&large, on), "§ 9 Abs. 2 S. 1 Nr. 1 EEG 2023 · § 9 Abs. 1 S. 1 Nr. 2 EEG 2023");
    }

    #[test]
    fn twenty_five_kw_and_the_group() {
        let on = d(2026, 6, 1);
        assert_eq!(cap(&untested_tariff(roof(dec!(25), d(2025, 6, 1))), on), SIXTY_REMOTE);
        assert_eq!(cap(&untested_tariff(roof(dec!(24.9), d(2025, 6, 1))), on), SIXTY);
        let grouped = untested_tariff(roof(dec!(10), d(2025, 6, 1)))
            .with_cap_group(CapGroup::new(kw(dec!(30)), kw(dec!(10))).unwrap());
        assert_eq!(cap(&grouped, on), SIXTY_REMOTE);
        assert!(basis(&grouped, on).ends_with("§ 9 Abs. 3 S. 1 EEG 2023"));
        let balcony = roof(dec!(1.6), d(2025, 6, 1)).with_plug_in();
        assert_eq!(cap(&balcony, on), FeedInCap::NONE);
    }

    #[test]
    fn a_roof_of_2024_has_no_sixty_percent() {
        let on = d(2026, 6, 1);
        let small = untested_tariff(roof(dec!(9.8), d(2024, 5, 1)));
        assert_eq!(cap(&small, on), FeedInCap::NONE);
        assert_eq!(basis(&small, on), "§ 9 Abs. 2 S. 1 Nr. 3 EEG 2023 · § 100 Abs. 3b EEG 2023");
        assert_eq!(cap(&small.with_control_test(ControlTest::Passed(on)), on), REMOTE);
        let thirty = untested_tariff(roof(dec!(30), d(2024, 5, 1)));
        assert_eq!(cap(&thirty, on), REMOTE);
        assert_eq!(basis(&thirty, on), "§ 9 Abs. 2 S. 1 Nr. 2 lit. a EEG 2023 · § 100 Abs. 3b EEG 2023");
        // The day before the amendment and the day of it.
        let last = roof(dec!(9.8), d(2025, 2, 24));
        let first = untested_tariff(roof(dec!(9.8), d(2025, 2, 25)));
        assert_eq!(cap(&untested_tariff(last), on), FeedInCap::NONE);
        assert_eq!(cap(&first, on), SIXTY);
    }

    #[test]
    fn edges() {
        let small = untested_tariff(roof(dec!(9.8), d(2024, 5, 1)));
        assert_eq!(
            small.feed_in_cap(d(2025, 2, 24)),
            Err(Error::NoData { subject: Subject::FeedInCap, date: d(2025, 2, 24) })
        );
        let of_2025 = untested_tariff(roof(dec!(9.8), d(2025, 6, 1)));
        assert_eq!(cap(&of_2025, d(2027, 6, 1)), SIXTY);
        assert_eq!(basis(&of_2025, d(2027, 6, 1)), "§ 9 Abs. 2 S. 1 Nr. 3 EEG 2023 · § 100 Abs. 1 EEG 2027");
        assert_eq!(cap(&of_2025.with_zero_feed_in(d(2027, 1, 1), None), d(2027, 6, 1)), FeedInCap::ZERO);
        let bare = roof(dec!(9.8), d(2025, 6, 1));
        assert_eq!(
            bare.feed_in_cap(d(2026, 6, 1)),
            Err(Error::MissingFact {
                fact: Fact::ControlTest,
                basis: Provision { law: Law::Eeg2023, fassung: None, para: "§ 9 Abs. 2 S. 1" }
            })
        );
        assert_eq!(
            bare.missing_facts().filter(|f| matches!(f, Fact::ControlTest | Fact::DirectMarketing)).count(),
            2
        );
    }
}

/// Clearingstelle EEG|KWKG, Technische Vorgaben für PV-Anlagen, March 2025, pp. 3–4, 6.
/// https://www.clearingstelle-eeg-kwkg.de/sites/default/files/2025-03/grafik_technische_Vorgaben_PV-Anlagen_final.pdf
mod legacy {
    use super::*;
    use eeg::LegacyControl::{Limit70, Released, RemoteControl};

    fn roof(since: Date, size: Decimal) -> Plant {
        Plant::solar(ROOF, kw(size), since)
    }

    #[test]
    fn matrix() {
        let on = d(2026, 1, 1);
        for (start, end, limit, law, para) in [
            (d(2012, 1, 1), d(2014, 7, 31), dec!(30), Law::Eeg2014, "§ 9 Abs. 2 Nr. 2"),
            (d(2014, 8, 1), d(2016, 12, 31), dec!(30), Law::Eeg2014, "§ 9 Abs. 2 Nr. 2"),
            (d(2017, 1, 1), d(2020, 12, 31), dec!(30), Law::Eeg2017, "§ 9 Abs. 2 Nr. 2"),
            (d(2021, 1, 1), d(2021, 7, 26), dec!(25), Law::Eeg2021, "§ 9 Abs. 2 S. 1 Nr. 2"),
            (d(2021, 7, 27), d(2022, 9, 14), dec!(25), Law::Eeg2021, "§ 9 Abs. 2 S. 1 Nr. 3"),
        ] {
            for since in [start, end] {
                let p = roof(since, limit).with_control_test(ControlTest::Pending);
                let limited = p.with_legacy_control(Limit70).feed_in_cap(on).unwrap();
                assert_eq!(limited.value().ratio(), Some(dec!(0.7)));
                assert!(!limited.value().remote_control);
                assert!(limited.basis().cites(law, para));
                assert_eq!(cap(&p.with_legacy_control(RemoteControl), on), REMOTE);
                for size in [limit + dec!(0.001), dec!(100), dec!(100.001), Decimal::MAX] {
                    let large = roof(since, size).feed_in_cap(on).unwrap();
                    let para = if since < d(2021, 1, 1) {
                        if size <= dec!(100) { "§ 9 Abs. 2 Nr. 1" } else { "§ 9 Abs. 1" }
                    } else if since >= d(2021, 7, 27) && size <= dec!(100) {
                        "§ 9 Abs. 2 S. 1 Nr. 2"
                    } else {
                        "§ 9 Abs. 2 S. 1 Nr. 1"
                    };
                    assert!(large.basis().cites(law, para));
                    assert_eq!(large.into_value(), REMOTE);
                }
            }
        }
        for since in [d(2022, 9, 15), d(2022, 12, 31)] {
            let p = roof(since, dec!(25));
            assert_eq!(cap(&p.with_control_test(ControlTest::Pending), on), FeedInCap::NONE);
            assert_eq!(cap(&p.with_control_test(ControlTest::Passed(on)), on), REMOTE);
            assert_eq!(cap(&roof(since, dec!(25.001)), on), REMOTE);
        }
    }

    #[test]
    fn missing_choice() {
        let p = roof(d(2018, 1, 1), dec!(30));
        let on = d(2025, 2, 25);
        let facts: Vec<_> = p.missing_facts().collect();
        for f in [Fact::LegacyControl, Fact::ControlTest] {
            assert_eq!(facts.iter().filter(|&&v| v == f).count(), 1);
        }
        assert!(matches!(p.feed_in_cap(on), Err(Error::MissingFact { fact: Fact::ControlTest, .. })));
        assert!(matches!(
            p.with_control_test(ControlTest::Pending).feed_in_cap(on),
            Err(Error::MissingFact { fact: Fact::LegacyControl, .. })
        ));
        assert_eq!(cap(&p.with_legacy_control(RemoteControl), on), REMOTE);
        assert!(matches!(p.feed_in_cap(d(2025,2,24)),Err(Error::NoData{date,..}) if date==d(2025,2,24)));
        assert!(matches!(roof(d(2011, 12, 31), dec!(5)).feed_in_cap(on), Err(Error::NoData { .. })));
    }

    #[test]
    fn release_window_and_group() {
        let on = d(2025, 2, 25);
        let p = roof(d(2022, 9, 14), dec!(7)).with_control_test(ControlTest::Pending);
        for when in [d(2023, 1, 1), on] {
            let freed = p.with_legacy_control(Released(when)).with_threshold_capacity(kw(dec!(40)));
            assert_eq!(cap(&freed, on), FeedInCap::NONE);
            assert!(basis(&freed, on).contains("§ 100 Abs. 3a"));
            let larger = freed.with_cap_group(CapGroup::new(kw(dec!(7.001)), kw(dec!(7))).unwrap());
            assert!(matches!(larger.feed_in_cap(on), Err(Error::InvalidRelease { .. })));
        }
        for when in [d(2022, 12, 31), d(2025, 2, 26)] {
            assert!(matches!(
                p.with_legacy_control(Released(when)).feed_in_cap(d(2026, 1, 1)),
                Err(Error::InvalidRelease { .. })
            ));
        }
        for q in [roof(d(2022, 9, 15), dec!(7)), roof(d(2020, 1, 1), dec!(31))] {
            assert_eq!(
                q.with_control_test(ControlTest::Pending).with_legacy_control(Released(on)).feed_in_cap(on),
                Err(Error::InvalidRelease { date: on })
            );
        }
        let grouped = p.with_cap_group(CapGroup::new(kw(dec!(26)), kw(dec!(7))).unwrap());
        assert_eq!(cap(&grouped, on), REMOTE);
        assert!(basis(&grouped, on).contains("§ 100 Abs. 5"));
    }

    #[test]
    fn test_and_zero_take_priority() {
        let on = d(2026, 6, 1);
        let p = roof(d(2020, 1, 1), dec!(7)).with_control_test(ControlTest::Passed(on));
        assert_eq!(cap(&p, on), REMOTE);
        let limited = p.with_legacy_control(Limit70);
        assert_eq!(cap(&limited, d(2026, 5, 31)).ratio(), Some(dec!(0.7)));
        assert_eq!(cap(&limited, on), REMOTE);
        assert_eq!(cap(&p.with_legacy_control(Released(d(2024, 1, 1))), on), REMOTE);
        assert!(basis(&p, d(2027, 1, 1)).contains("§ 100 Abs. 1 EEG 2027"));
        assert_eq!(cap(&p.with_zero_feed_in(on, None), d(2027, 1, 1)), FeedInCap::ZERO);
        for y in [2025, 2027] {
            let day = d(y, 6, 1);
            for size in [dec!(9), dec!(30)] {
                let q = Plant::solar(Solar::Other, kw(size), day).with_control_test(ControlTest::Passed(day));
                assert_eq!(cap(&q, day), REMOTE);
            }
        }
    }
}
