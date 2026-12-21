//! What a reader sees: every error and the citations of the main answers, as text.

use eeg::{Date, Error, Fact, Kilowatt, Plant, Price, QuarterHour, SmartMeter, Solar, Subject, Tender};
use rust_decimal_macros::dec;

fn d(y: i32, m: u8, day: u8) -> Date {
    Date::ymd(y, m, day).unwrap()
}

#[test]
fn values_cite_their_paragraphs() {
    let rooftop = Plant::solar(
        Solar::Building { full_feed_in: false },
        Kilowatt::new(dec!(9.8)).unwrap(),
        d(2026, 8, 15),
    );
    assert_eq!(
        rooftop.applicable_value(billed()).unwrap().to_string(),
        "8.10 ct/kWh — § 48 Abs. 2 EEG 2023 (F. 15.05.2024) · § 101 Abs. 1 EEG 2023 · § 49 Abs. 1 EEG 2023"
    );
    assert_eq!(
        rooftop.feed_in_tariff(billed()).unwrap().to_string(),
        "7.70 ct/kWh — § 48 Abs. 2 EEG 2023 (F. 15.05.2024) · § 101 Abs. 1 EEG 2023 · § 49 Abs. 1 EEG 2023 · § 21 Abs. 1 Nr. 1 EEG 2023 · § 53 Abs. 1 EEG 2023"
    );
    let full = Plant::solar(
        Solar::Building { full_feed_in: true },
        Kilowatt::new(dec!(100)).unwrap(),
        d(2023, 3, 1),
    );
    assert_eq!(
        full.applicable_value(billed()).unwrap().to_string(),
        "11.51 ct/kWh — § 48 Abs. 2 EEG 2023 · § 48 Abs. 2a EEG 2023 · § 23c EEG 2023"
    );
    assert_eq!(
        rooftop.market_premium(billed(), Price::ct_per_kwh(dec!(4.508))).unwrap().to_string(),
        "3.592 ct/kWh — § 48 Abs. 2 EEG 2023 (F. 15.05.2024) · § 101 Abs. 1 EEG 2023 · § 49 Abs. 1 EEG 2023 · § 23a EEG 2023 · Anlage 1 Nr. 2 EEG 2023"
    );
    assert_eq!(
        rooftop.market_value_basis().unwrap().to_string(),
        "Jahresmarktwert Solar — Anlage 1 Nr. 2 EEG 2023"
    );
}

#[test]
fn rules_cite_the_paragraph_of_the_day() {
    let rule = |c, kw| {
        Plant::solar(Solar::Other, Kilowatt::new(kw).unwrap(), c)
            .with_smart_meter(SmartMeter::None)
            .negative_price_rule()
            .unwrap()
    };
    let day = d(2026, 6, 1);
    let cases = [
        (d(2012, 1, 1), dec!(750), "§ 24 Abs. 3 Nr. 1 EEG 2014"),
        (
            d(2018, 1, 1),
            dec!(750),
            "§ 51 Abs. 1 EEG 2021 (F. 31.12.2022) · § 100 Abs. 2 Nr. 13 EEG 2021 · § 100 Abs. 45 EEG 2023",
        ),
        (d(2018, 1, 1), dec!(300), "§ 51 Abs. 3 EEG 2017"),
        (
            d(2022, 1, 1),
            dec!(750),
            "§ 51 Abs. 1 EEG 2021 (F. 31.12.2022) · § 100 Abs. 1 EEG 2023 · § 100 Abs. 45 EEG 2023",
        ),
        (d(2022, 1, 1), dec!(300), "§ 51 Abs. 2 EEG 2021 (F. 31.12.2022)"),
        (
            d(2024, 1, 1),
            dec!(750),
            "§ 51 Abs. 1 EEG 2023 (F. 24.02.2025) · § 100 Abs. 46 EEG 2023 · § 100 Abs. 45 EEG 2023",
        ),
        (d(2024, 1, 1), dec!(300), "§ 51 Abs. 2 EEG 2023 (F. 24.02.2025)"),
        (d(2026, 1, 1), dec!(750), "§ 51 Abs. 1 EEG 2023"),
        (d(2026, 1, 1), dec!(50), "§ 51 Abs. 2 Nr. 1 EEG 2023"),
        (d(2026, 1, 1), dec!(1.5), "§ 51 Abs. 2 Nr. 2 EEG 2023"),
    ];
    for (c, kw, expected) in cases {
        assert_eq!(rule(c, kw).basis_on(day).unwrap().to_string(), expected, "{c} {kw} kW");
    }
    assert_eq!(rule(d(2026, 1, 1), dec!(750)).regime().to_string(), "every negative quarter hour");
}

#[test]
fn every_error_names_what_to_fix() {
    let q = QuarterHour::start_of(d(2026, 3, 1)) + 41;
    let p = eeg::Provision { law: eeg::Law::Eeg2023, fassung: None, para: "§ 51 Abs. 2 Nr. 1" };
    let cases: [(Error, &str); 19] = [
        (
            Error::NoData { subject: Subject::IntradayReferencePrice, date: d(2030, 1, 1) },
            "no data for 2030-01-01: § 51 for bids and plants after 2029-12-31: the intraday reference price awaits its ordinance (§ 88e EEG 2027)",
        ),
        (
            Error::NoData { subject: Subject::SolarValue, date: d(2014, 7, 31) },
            "no data for 2014-07-31: statutory solar values before 2014-08-01",
        ),
        (
            Error::NoData { subject: Subject::TenantSupplement, date: d(2020, 12, 31) },
            "no data for 2020-12-31: tenant supplements (Mieterstromzuschlag) before 2021-01-01",
        ),
        (
            Error::NoData { subject: Subject::Tariff, date: d(2015, 6, 1) },
            "no data for 2015-06-01: tariffs under EEG 2014 and earlier, except the feed-in tariff of the statutory solar value since 2014-08-01",
        ),
        (
            Error::MissingFact { fact: Fact::SmartMeter, basis: p },
            "§ 51 Abs. 2 Nr. 1 EEG 2023 needs a fact not stated: whether and when a smart meter was installed",
        ),
        (
            Error::MissingFact { fact: Fact::ApplicableValue, basis: p },
            "§ 51 Abs. 2 Nr. 1 EEG 2023 needs a fact not stated: the anzulegender Wert",
        ),
        (
            Error::MissingFact { fact: Fact::Award, basis: p },
            "§ 51 Abs. 2 Nr. 1 EEG 2023 needs a fact not stated: the award (Zuschlag): its date and value",
        ),
        (
            Error::AwaitsStateAid { basis: p },
            "§ 51 Abs. 2 Nr. 1 EEG 2023 awaits EU state-aid approval and does not apply yet",
        ),
        (Error::NotEntitled { basis: p }, "not entitled under § 51 Abs. 2 Nr. 1 EEG 2023"),
        (Error::InvalidDate { year: 2025, month: 2, day: 29 }, "not a date in 1900 – 2200: 2025-02-29"),
        (Error::InvalidSweptArea, "swept area and rotor diameter must be greater than zero"),
        (
            Error::MissingFact { fact: Fact::SweptArea, basis: p },
            "§ 51 Abs. 2 Nr. 1 EEG 2023 needs a fact not stated: the rotor's swept area",
        ),
        (
            Error::MissingFact { fact: Fact::WindPermit, basis: p },
            "§ 51 Abs. 2 Nr. 1 EEG 2023 needs a fact not stated: whether and when the turbine got its BImSchG permit",
        ),
        (Error::InvalidCapacity, "capacity must be greater than zero"),
        (
            Error::InvalidTime { seconds: 7 },
            "not a quarter-hour boundary in 1900 – 2200: 7 s since the epoch",
        ),
        (Error::Unsorted { index: 3 }, "price series not in order at index 3"),
        (Error::Duplicate { at: q }, "price series has 2026-03-01 10:15 +01:00 twice"),
        (Error::Gap { after: q }, "price series has a gap after 2026-03-01 10:15 +01:00"),
        (
            Error::Resolution { at: q },
            "price series changes resolution at 2026-03-01 10:15 +01:00; it may change only at 2025-10-01 00:00 Berlin",
        ),
    ];
    for (e, text) in cases {
        assert_eq!(e.to_string(), text);
    }
    assert_eq!(
        Error::Misaligned { index: 0 }.to_string(),
        "hourly price at index 0 does not start on a full hour"
    );
    assert_eq!(Error::Overflow.to_string(), "decimal overflow");
    assert_eq!(
        Fact::LegacyControl.to_string(),
        "the solar site's 70 % limit, remote control or effective release date"
    );
    assert_eq!(
        Error::InvalidRelease { date: d(2025, 2, 26) }.to_string(),
        "invalid release on 2025-02-26 under § 100 Abs. 3a EEG 2023 (at most 7 kW, 2023-01-01 through 2025-02-25)"
    );
    assert_eq!(Error::InvalidDateText.to_string(), "not a date written YYYY-MM-DD");
    assert_eq!(
        Error::InvalidSiteQuality.to_string(),
        "site quality must be above 2 %: give percent of the reference yield, 75 not 0.75"
    );
    assert_eq!(
        Subject::StatutoryWind.to_string(),
        "§ 46 values are available for conventional onshore turbines above 50 kW commissioned in 2025 or 2026"
    );
    assert_eq!(Fact::StatutoryWind.to_string(), "eligibility for § 46 and whether the turbine is airborne");
    let wind = eeg::Provision { law: eeg::Law::Eeg2021, fassung: None, para: "§ 36h Abs. 1" };
    assert_eq!(
        Error::MissingFact { fact: Fact::SiteQuality, basis: wind }.to_string(),
        "§ 36h Abs. 1 EEG 2021 needs a fact not stated: the site quality (Gütefaktor)"
    );
    assert_eq!(
        Error::NoData { subject: Subject::SupportPeriod, date: d(2012, 6, 1) }.to_string(),
        "no data for 2012-06-01: the end of support of tendered plants other than solar and onshore wind, of bids under EEG 2014, or of hydropower before 2014-08-01"
    );
    assert_eq!(
        Error::NoData { subject: Subject::WindCorrection, date: d(2016, 6, 1) }.to_string(),
        "no data for 2016-06-01: the correction factor of onshore wind awards before EEG 2017"
    );
    assert_eq!(
        Error::NoData { subject: Subject::FeedInCap, date: d(2024, 6, 1) }.to_string(),
        "no data for 2024-06-01: the § 9 feed-in duties for this date or cohort"
    );
    let cap = eeg::Provision { law: eeg::Law::Eeg2027, fassung: None, para: "§ 9 Abs. 2 S. 1" };
    assert_eq!(
        Error::MissingFact { fact: Fact::ControlTest, basis: cap }.to_string(),
        "§ 9 Abs. 2 S. 1 EEG 2027 needs a fact not stated: whether and when the control path was first tested successfully"
    );
    assert_eq!(
        Error::MissingFact { fact: Fact::DirectMarketing, basis: cap }.to_string(),
        "§ 9 Abs. 2 S. 1 EEG 2027 needs a fact not stated: whether the electricity is direct-marketed"
    );
    let ü20 = eeg::Provision { law: eeg::Law::Eeg2027, fassung: None, para: "§ 100 Abs. 5" };
    assert_eq!(
        Error::MissingFact { fact: Fact::TariffAtEndOf2020, basis: ü20 }.to_string(),
        "§ 100 Abs. 5 EEG 2027 needs a fact not stated: whether the plant had a feed-in tariff claim on 2020-12-31"
    );
    let laws = [eeg::Law::Eeg2000, eeg::Law::Eeg2004, eeg::Law::Eeg2009, eeg::Law::Eeg2012];
    assert_eq!(laws.map(|l| l.to_string()), ["EEG 2000", "EEG 2004", "EEG 2009", "EEG 2012"]);
}

#[test]
fn caps_cite_the_paragraph() {
    let roof = Plant::solar(
        Solar::Building { full_feed_in: false },
        Kilowatt::new(dec!(30)).unwrap(),
        d(2027, 3, 1),
    );
    assert_eq!(
        roof.feed_in_cap(d(2027, 6, 1)).unwrap().to_string(),
        "50 % of installed capacity and remote control by the grid operator — § 9 Abs. 2b EEG 2027 · § 9 Abs. 2 S. 1 Nr. 2 lit. a EEG 2027 · § 9 Abs. 1 S. 1 Nr. 2 EEG 2027"
    );
    assert_eq!(eeg::Law::Eeg2027.to_string(), "EEG 2027");
    assert_eq!(eeg::Version::Eeg2027.to_string(), "EEG 2027");
}

#[test]
fn tendered_values_cite_the_tender() {
    let tender = Tender::awarded(d(2024, 6, 1), d(2024, 8, 1), Price::ct_per_kwh(dec!(4.9)));
    let plant =
        Plant::solar(Solar::Other, Kilowatt::new(dec!(5000)).unwrap(), d(2025, 6, 1)).with_tender(tender);
    assert_eq!(plant.applicable_value(billed()).unwrap().to_string(), "4.9 ct/kWh — § 22 EEG 2023");
}

#[test]
fn dates_parse_what_they_print() {
    for day in [d(1900, 1, 1), d(2024, 2, 29), d(2200, 12, 31)] {
        assert_eq!(day.to_string().parse(), Ok(day));
    }
    assert_eq!("2025-02-29".parse::<Date>(), Err(Error::InvalidDate { year: 2025, month: 2, day: 29 }));
    for text in [
        "",
        "2026-8-15",
        "15.08.2026",
        "2026-08-15 ",
        "+026-08-15",
        "2026/08/15",
        "2026-08-1５",
        "2026-08-15T00:00",
    ] {
        assert_eq!(text.parse::<Date>(), Err(Error::InvalidDateText), "{text:?}");
    }
}

#[cfg(feature = "serde")]
#[test]
fn serde_shapes() {
    let rooftop = Plant::solar(
        Solar::Building { full_feed_in: false },
        Kilowatt::new(dec!(9.8)).unwrap(),
        d(2026, 8, 15),
    );
    let json = serde_json::to_string(&rooftop.applicable_value(billed()).unwrap()).unwrap();
    assert_eq!(
        json,
        r#"{"value":{"ct_per_kwh":"8.10"},"basis":["§ 48 Abs. 2 EEG 2023 (F. 15.05.2024)","§ 101 Abs. 1 EEG 2023","§ 49 Abs. 1 EEG 2023"]}"#
    );
    let roof_2027 = Plant::solar(
        Solar::Building { full_feed_in: false },
        Kilowatt::new(dec!(9.8)).unwrap(),
        d(2027, 3, 1),
    );
    let json = serde_json::to_string(&roof_2027.applicable_value(d(2027, 6, 1)).unwrap()).unwrap();
    assert_eq!(
        json,
        r#"{"value":{"ct_per_kwh":"8.00"},"basis":["§ 48 Abs. 2 S. 1 Nr. 1 lit. a EEG 2027"],"held":"§ 104 Abs. 1 EEG 2027"}"#
    );
    let p: Price = serde_json::from_str(r#"{"eur_per_mwh":"-5"}"#).unwrap();
    assert_eq!(p, Price::ct_per_kwh(dec!(-0.5)));
    assert!(serde_json::from_str::<Price>(r#""-5""#).is_err());
    // Exact: strings and integers, never a float that has already lost digits.
    assert!(serde_json::from_str::<Price>(r#"{"ct_per_kwh":0.30000000000000004441}"#).is_err());
    assert_eq!(
        serde_json::from_str::<Price>(r#"{"eur_per_mwh":-5}"#).unwrap(),
        Price::ct_per_kwh(dec!(-0.5))
    );
    let long: Price = serde_json::from_str(r#"{"ct_per_kwh":"12345678901.2345678901"}"#).unwrap();
    assert_eq!(long.as_ct_per_kwh(), dec!(12345678901.2345678901));
    assert!(serde_json::from_str::<Price>(r#"{"ct_per_kwh":"1","eur_per_mwh":"10"}"#).is_err());
    assert_eq!(serde_json::from_str::<Date>(r#""2026-08-15""#).unwrap(), d(2026, 8, 15));
    assert!(serde_json::from_str::<Date>(r#""2026-02-30""#).is_err());
    assert!(serde_json::from_str::<QuarterHour>("1782856801").is_err());
}

#[cfg(feature = "serde")]
#[test]
fn every_answer_serialises() {
    let plant = Plant::solar(Solar::Other, Kilowatt::new(dec!(750)).unwrap(), d(2023, 6, 1));
    let rule = plant.negative_price_rule().unwrap();
    let day = d(2026, 5, 1);
    let json = |v: serde_json::Result<String>| v.unwrap();
    assert_eq!(json(serde_json::to_string(&plant.version())), r#""Eeg2023""#);
    assert_eq!(json(serde_json::to_string(&rule.regime())), r#""YearlyHours""#);
    assert_eq!(
        json(serde_json::to_string(&rule.granularity_on(day).unwrap())),
        r#"{"HourRuns":{"hours":2}}"#
    );
    assert_eq!(json(serde_json::to_string(&eeg::Law::Eeg2021)), r#""Eeg2021""#);
    assert_eq!(
        json(serde_json::to_string(&plant.support_end().unwrap())),
        r#"{"value":"2043-12-31","basis":["§ 25 Abs. 1 EEG 2023"]}"#
    );
    let park = Plant::solar(Solar::Other, Kilowatt::new(dec!(1000)).unwrap(), d(2027, 7, 1));
    assert_eq!(
        json(serde_json::to_string(&park.connection_limit(eeg::GridArea::Open).unwrap())),
        r#"{"value":{"Max":{"kw":"700"}},"basis":["§ 8 Abs. 1 S. 4 Nr. 1 EEG 2027"]}"#
    );
    let start = QuarterHour::start_of(day);
    let prices: Vec<_> = (0..8).map(|i| (start + i, Price::ct_per_kwh(dec!(-1)))).collect();
    let run = rule.apply(&prices).unwrap().runs().next().unwrap();
    assert_eq!(
        json(serde_json::to_string(&run)),
        r#"{"start":1777586400,"end":1777593600,"status":"Zeroed"}"#
    );
}

/// The day billed: no value before 2027 changes with it.
fn billed() -> Date {
    Date::ymd(2026, 12, 31).unwrap()
}
