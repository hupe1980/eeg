//! EEG 2027 beside the payments of `payments_2027.rs`: the connection limit of § 8, onshore wind
//! under §§ 36h and 36i with § 100 Abs. 8, the tenant supplement of § 48a, and the exact scope of
//! § 104 Abs. 1. BGBl. 2026 I Nr. 426, § 8 from Nr. 425.

use eeg::rust_decimal::Decimal;
use eeg::{
    ConnectionLimit, ControlTest, Date, Error, Fact, Fuel, GridArea, Kilowatt, Law, Plant, Price, Provision,
    Regime, Region, SiteQuality, SmartMeter, Solar, SweptArea, Technology, Tender, WindPermit,
};
use rust_decimal_macros::dec;

const ROOF: Solar = Solar::Building { full_feed_in: false };

fn d(y: i32, m: u8, day: u8) -> Date {
    Date::ymd(y, m, day).unwrap()
}

fn ct(v: Decimal) -> Price {
    Price::ct_per_kwh(v)
}

fn solar(kind: Solar, kw: Decimal, commissioned: Date) -> Plant {
    Plant::solar(kind, Kilowatt::new(kw).unwrap(), commissioned)
}

fn p(para: &'static str) -> Provision {
    Provision { law: Law::Eeg2027, fassung: None, para }
}

/// The limits in an open and in a capacity-limited area.
fn limits(plant: &Plant) -> [Option<Decimal>; 2] {
    [GridArea::Open, GridArea::CapacityLimited]
        .map(|area| plant.connection_limit(area).unwrap().value().kilowatts())
}

fn turbine(commissioned: Date) -> Plant {
    Plant::new(Technology::WindOnshore, Kilowatt::new(dec!(6000)).unwrap(), commissioned)
}

/// § 8 Abs. 1 S. 4 Nr. 1, S. 5 Nr. 1, Abs. 1a Nr. 1: 70 % and 50 % for first-segment solar bid or
/// commissioned from 2027-07-01.
#[test]
fn first_segment_solar_is_connected_for_a_share_of_its_capacity() {
    let park = |c| solar(Solar::Other, dec!(1000), c);
    assert_eq!(limits(&park(d(2027, 7, 1))), [Some(dec!(700)), Some(dec!(500))]);
    assert_eq!(limits(&park(d(2027, 6, 30))), [None, None]);
    // Every size of it, a small structure included.
    assert_eq!(limits(&solar(Solar::Other, dec!(9.9), d(2027, 7, 1))), [Some(dec!(6.93)), Some(dec!(4.95))]);
    // The bid date counts, not the commissioning.
    let tendered = |bid| {
        solar(Solar::Other, dec!(1000), d(2028, 6, 1)).with_tender(Tender::awarded(bid, bid, ct(dec!(5))))
    };
    assert_eq!(limits(&tendered(d(2027, 6, 30))), [None, None]);
    assert_eq!(limits(&tendered(d(2027, 7, 1))), [Some(dec!(700)), Some(dec!(500))]);

    let cites = |plant: &Plant, area| plant.connection_limit(area).unwrap().to_string();
    let limited = park(d(2027, 7, 1));
    assert_eq!(cites(&limited, GridArea::Open), "at most 700 kW — § 8 Abs. 1 S. 4 Nr. 1 EEG 2027");
    assert_eq!(cites(&limited, GridArea::CapacityLimited), "at most 500 kW — § 8 Abs. 1 S. 5 Nr. 1 EEG 2027");
    let earlier = park(d(2027, 6, 30));
    assert_eq!(cites(&earlier, GridArea::Open), "no connection limit — § 8 Abs. 1a Nr. 1 EEG 2027");
}

/// § 8 Abs. 1 S. 4 names first-segment solar and onshore wind only; § 100 Abs. 1 keeps earlier
/// plants under their law.
#[test]
fn other_plants_have_no_connection_limit() {
    let day = d(2028, 6, 1);
    let kw = Kilowatt::new(dec!(500)).unwrap();
    let free = [
        solar(ROOF, dec!(500), day),
        solar(Solar::Building { full_feed_in: true }, dec!(500), day),
        solar(Solar::Garden, dec!(15), day),
        Plant::new(Technology::Hydro, kw, day),
        Plant::new(Technology::Biomass(Fuel::Biogas), kw, day),
        Plant::new(Technology::WindOffshore, kw, day),
    ];
    for plant in free {
        assert_eq!(limits(&plant), [None, None], "{plant:?}");
    }
    let old = solar(Solar::Other, dec!(1000), d(2026, 12, 31)).connection_limit(GridArea::Open).unwrap();
    assert_eq!(old.value(), &ConnectionLimit::None);
    assert!(old.basis().cites(Law::Eeg2027, "§ 100 Abs. 1"));
}

/// § 8 Abs. 1 S. 4 Nr. 2, S. 5 Nr. 2: 280 and 245 W/m². Abs. 1a Nr. 2 as read on the coverage
/// page: the early permit counts only with a bid or commissioning before 2030.
#[test]
fn onshore_wind_is_connected_by_its_swept_area() {
    let area = SweptArea::square_metres(dec!(20000)).unwrap();
    let of = |c, permit| turbine(c).with_swept_area(area).with_wind_permit(permit);
    let limited = [Some(dec!(5600)), Some(dec!(4900))];
    let (early, late) = (WindPermit::Granted(d(2027, 6, 30)), WindPermit::Granted(d(2027, 7, 1)));
    assert_eq!(limits(&of(d(2028, 6, 1), late)), limited);
    assert_eq!(limits(&of(d(2028, 6, 1), WindPermit::None)), limited);
    assert_eq!(limits(&of(d(2028, 6, 1), early)), [None, None]);
    assert_eq!(limits(&of(d(2029, 12, 31), early)), [None, None]);
    assert_eq!(limits(&of(d(2030, 1, 1), early)), limited);
    let bid = |bid| of(d(2031, 6, 1), early).with_tender(Tender::awarded(bid, bid, ct(dec!(6))));
    assert_eq!(limits(&bid(d(2029, 12, 31))), [None, None]);
    assert_eq!(limits(&bid(d(2030, 1, 1))), limited);
}

/// A fact is asked for only where it decides.
#[test]
fn the_connection_limit_names_what_it_needs() {
    let area = SweptArea::square_metres(dec!(20000)).unwrap();
    let missing = |plant: Plant| match plant.connection_limit(GridArea::Open) {
        Err(Error::MissingFact { fact, basis }) => Some((fact, basis.para)),
        _ => None,
    };
    let of_2028 = turbine(d(2028, 6, 1));
    assert_eq!(missing(of_2028), Some((Fact::WindPermit, "§ 8 Abs. 1a Nr. 2")));
    assert_eq!(missing(of_2028.with_swept_area(area)), Some((Fact::WindPermit, "§ 8 Abs. 1a Nr. 2")));
    let late = WindPermit::Granted(d(2027, 7, 1));
    assert_eq!(missing(of_2028.with_wind_permit(late)), Some((Fact::SweptArea, "§ 8 Abs. 1 S. 4 Nr. 2")));
    assert_eq!(missing(of_2028.with_wind_permit(WindPermit::Granted(d(2026, 1, 1)))), None);
    // From 2030 the permit no longer matters.
    assert_eq!(missing(turbine(d(2030, 1, 1)).with_swept_area(area)), None);
    // Intake asks for both at once, and for neither before 2027.
    let asks = |plant: Plant| {
        [Fact::WindPermit, Fact::SweptArea].map(|f| plant.missing_facts().any(|missing| missing == f))
    };
    assert_eq!(asks(of_2028), [true, true]);
    assert_eq!(asks(turbine(d(2030, 1, 1))), [false, true]);
    assert_eq!(asks(turbine(d(2026, 6, 1))), [false, false]);
}

#[test]
fn a_swept_area_is_positive() {
    for bad in [dec!(0), dec!(-1), Decimal::MIN] {
        assert_eq!(SweptArea::square_metres(bad), Err(Error::InvalidSweptArea));
        assert_eq!(SweptArea::from_rotor_diameter(bad), Err(Error::InvalidSweptArea));
    }
    assert_eq!(SweptArea::from_rotor_diameter(Decimal::MAX), Err(Error::Overflow));
    // π · 81².
    let area = SweptArea::from_rotor_diameter(dec!(162)).unwrap().get();
    assert_eq!(area.round_dp(4), dec!(20611.9894));
}

/// § 36h Abs. 1 – 1b EEG 2027: the factors of EEG 2023 (1.55 at 50 %, 1.42 at 60 %, 1.29 at 70 %,
/// 1.16 at 80 %) down to the least quality of the region; bids before 2029 ten points lower in the north.
#[test]
fn wind_awards_are_corrected_by_region_and_bid() {
    let value = |bid, region, quality| {
        let plant = turbine(d(2030, 6, 1))
            .with_tender(Tender::awarded(bid, bid, ct(dec!(7))))
            .with_site_quality(SiteQuality::percent(quality, region).unwrap());
        plant.applicable_value(d(2030, 7, 1)).unwrap()
    };
    let regions = [Region::North, Region::CentreNorth, Region::Other, Region::South];
    let at = |bid, quality| regions.map(|r| value(bid, r, quality).into_value().as_ct_per_kwh());
    let (last_2028, first_2029) = (d(2028, 12, 31), d(2029, 1, 1));
    assert_eq!(at(last_2028, dec!(60)), [dec!(9.03), dec!(9.94), dec!(9.94), dec!(9.94)]);
    assert_eq!(at(first_2029, dec!(60)), [dec!(8.12), dec!(9.03), dec!(9.94), dec!(9.94)]);
    assert_eq!(at(first_2029, dec!(50)), [dec!(8.12), dec!(9.03), dec!(9.94), dec!(10.85)]);
    // Above the least quality the region does not matter.
    assert_eq!(at(first_2029, dec!(100)), [dec!(7.00); 4]);
    let basis = |bid, region| value(bid, region, dec!(60)).basis().to_string();
    assert_eq!(basis(last_2028, Region::North), "§ 22 EEG 2027 · § 36h Abs. 1a EEG 2027");
    assert_eq!(basis(last_2028, Region::CentreNorth), "§ 22 EEG 2027 · § 36h Abs. 1b EEG 2027");
    assert_eq!(basis(first_2029, Region::North), "§ 22 EEG 2027 · § 36h Abs. 1 EEG 2027");
    // Under EEG 2023 the northern regions are "elsewhere".
    let of_2025 = [Region::North, Region::CentreNorth, Region::Other]
        .map(|r| value(d(2025, 5, 1), r, dec!(50)).into_value().as_ct_per_kwh());
    assert_eq!(of_2025, [dec!(9.94); 3]);
}

/// § 36i EEG 2027: 36 months; § 100 Abs. 8: also for an earlier award whose 30 months had not run
/// out on 2027-01-01.
#[test]
fn wind_support_starts_36_months_after_the_award() {
    let end = |commissioned, awarded| {
        let tender = Tender::awarded(awarded, awarded, ct(dec!(6)));
        turbine(commissioned).with_tender(tender).support_end().unwrap()
    };
    let late = end(d(2030, 6, 1), d(2027, 4, 1));
    assert_eq!(
        late.to_string(),
        "2050-04-01 — § 25 Abs. 1 EEG 2027 · § 36i EEG 2027, held by § 104 Abs. 1 EEG 2027"
    );
    let in_time = end(d(2030, 4, 1), d(2027, 4, 1));
    assert_eq!(in_time.to_string(), "2050-04-01 — § 25 Abs. 1 EEG 2027, held by § 104 Abs. 1 EEG 2027");

    let moved = end(d(2027, 10, 1), d(2024, 7, 1));
    assert_eq!(
        moved.to_string(),
        "2047-07-01 — § 25 Abs. 1 EEG 2023 · § 36i EEG 2027 · § 100 Abs. 8 EEG 2027"
    );
    // Commissioned after 30 months and within 36: the full 20 years, by the same rule.
    let between = end(d(2027, 3, 1), d(2024, 7, 1));
    assert_eq!(
        between.to_string(),
        "2047-03-01 — § 25 Abs. 1 EEG 2023 · § 36i EEG 2027 · § 100 Abs. 8 EEG 2027"
    );
    let run_out = end(d(2027, 10, 1), d(2024, 6, 30));
    assert_eq!(run_out.to_string(), "2046-12-30 — § 25 Abs. 1 EEG 2023 · § 36i EEG 2023");
}

/// § 48a, § 49 S. 1: 1 % every half-year since 2024-02-01, unrounded from 2.67, 2.48 and 1.67;
/// above 1 MW for the share of 1 MW.
#[test]
fn the_tenant_supplement_continues() {
    let supplement = |kw, day| solar(ROOF, kw, day).tenant_supplement().unwrap();
    let ct_of = |kw, day| supplement(kw, day).into_value().as_ct_per_kwh();
    // The step of 2026-08-01 is the Bundesnetzagentur's 2.51; 2027-02-01 is the next.
    assert_eq!(ct_of(dec!(10), d(2027, 1, 31)), dec!(2.51));
    assert_eq!(ct_of(dec!(10), d(2027, 2, 1)), dec!(2.49));
    assert_eq!(ct_of(dec!(10), d(2027, 8, 1)), dec!(2.46));
    let megawatt = ct_of(dec!(1000), d(2027, 2, 1));
    assert_eq!(ct_of(dec!(2000), d(2027, 2, 1)) * dec!(2), megawatt);
    // In 2026 a larger plant has none.
    assert_eq!(
        solar(ROOF, dec!(2000), d(2026, 12, 31)).tenant_supplement().map(|_| ()),
        Err(Error::NotEntitled { basis: Provision { law: Law::Eeg2023, fassung: None, para: "§ 48a" } })
    );
    let full = solar(Solar::Building { full_feed_in: true }, dec!(10), d(2027, 2, 1));
    assert_eq!(full.tenant_supplement(), Err(Error::NotEntitled { basis: p("§ 21 Abs. 3") }));
}

/// § 104 Abs. 1 holds Part 3 and the annexes "soweit sie Strom aus Anlagen betreffen, für den
/// … nach dem 31. Dezember 2026 ein Anspruch begründet wird". §§ 8 and 9 (Part 2) and § 100
/// Abs. 8 are not listed.
#[test]
fn the_exact_scope_of_the_hold() {
    let day = d(2027, 9, 1);
    let jw = ct(dec!(4.508));
    let holds = |c: Date| {
        let roof = solar(ROOF, dec!(9.8), c);
        let park = solar(Solar::Other, dec!(750), c).with_direct_marketing(true);
        [
            ("value", roof.applicable_value(day).unwrap().held()),
            ("tariff", roof.feed_in_tariff(day).unwrap().held()),
            ("supplement", roof.tenant_supplement().unwrap().held()),
            ("premium", park.market_premium(day, jw).unwrap().held()),
            ("market value", park.market_value_basis().unwrap().held()),
            ("support end", park.support_end().unwrap().held()),
            ("extension", park.extension(&[]).unwrap().held()),
            ("§ 51 rule", park.negative_price_rule().unwrap().held_on(day)),
        ]
    };
    let hold = Some(p("§ 104 Abs. 1"));
    for (answer, held) in holds(d(2026, 12, 31)) {
        assert_eq!(held, None, "{answer} of 2026");
    }
    for (answer, held) in holds(d(2027, 1, 1)) {
        assert_eq!(held, hold, "{answer} of 2027");
    }
    // Only EEG 2027 has these two.
    let thirty = solar(ROOF, dec!(30), d(2027, 1, 1)).with_smart_meter(SmartMeter::None);
    assert_eq!(thirty.pass_through(day, jw, ct(dec!(0.4))).unwrap().held(), hold);
    let park = solar(Solar::Other, dec!(750), d(2027, 8, 1)).with_direct_marketing(true);
    assert_eq!(park.refinancing_contribution(day, jw).unwrap().held(), hold);

    // Tenders: § 100 Abs. 1 Nr. 1 lit. b asks for the Gebotstermin. A round of 2026 stays under
    // EEG 2023 whatever the award day and the commissioning; one of 2027 is held.
    let tendered = |bid, award| {
        turbine(d(2029, 6, 1))
            .with_tender(Tender::awarded(bid, award, ct(dec!(7))))
            .with_site_quality(SiteQuality::percent(dec!(100), Region::Other).unwrap())
    };
    for (bid, award, expected) in [
        (d(2026, 11, 1), d(2026, 12, 15), None),
        (d(2026, 12, 1), d(2027, 1, 15), None),
        (d(2027, 2, 1), d(2027, 3, 15), hold),
    ] {
        let wind = tendered(bid, award);
        assert_eq!(wind.applicable_value(day).unwrap().held(), expected, "{bid}");
        assert_eq!(wind.support_end().unwrap().held(), expected, "{bid}");
        assert_eq!(wind.negative_price_rule().unwrap().held_on(day), expected, "{bid}");
    }

    // Part 2 applies at once.
    assert_eq!(park.connection_limit(GridArea::Open).unwrap().held(), None);
    let controlled = thirty.with_control_test(ControlTest::Passed(d(2027, 2, 1)));
    assert_eq!(controlled.feed_in_cap(day).unwrap().held(), None);

    // The § 51b rule of a biogas award is held as well; a bare regime cannot tell.
    let biogas =
        Plant::new(Technology::Biomass(Fuel::Biogas), Kilowatt::new(dec!(500)).unwrap(), d(2028, 6, 1))
            .with_tender(Tender::awarded(d(2027, 4, 1), d(2027, 6, 1), ct(dec!(19))));
    assert_eq!(biogas.negative_price_rule().unwrap().held_on(day), hold);
    assert_eq!(Regime::Eeg2027.rule_without_exemptions().held_on(day), hold);
    assert_eq!(Regime::TwoCents.rule_without_exemptions().held_on(day), None);
    assert_eq!(Regime::EveryQuarterHour.rule_without_exemptions().held_on(day), None);
}

/// § 21b Abs. 6: assigned to the market premium by 2028-12-31, both sides of the day. § 51 Abs. 1:
/// bids up to 2029 do not need the intraday reference price.
#[test]
fn the_dates_of_2028_and_2029() {
    let roof = solar(ROOF, dec!(9.8), d(2027, 3, 1));
    let day = d(2029, 6, 1);
    let since = |date| roof.with_market_premium_since(date).feed_in_tariff(day);
    assert_eq!(since(d(2028, 12, 31)), Err(Error::NotEntitled { basis: p("§ 21b Abs. 6") }));
    assert!(since(d(2029, 1, 1)).is_ok());

    let bid = |bid| {
        solar(Solar::Other, dec!(5000), d(2031, 6, 1)).with_tender(Tender::awarded(bid, bid, ct(dec!(5))))
    };
    assert_eq!(bid(d(2029, 12, 31)).regime(), Ok(Regime::Eeg2027));
    assert!(bid(d(2030, 1, 1)).regime().is_err());
}
