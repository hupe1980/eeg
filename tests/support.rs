//! When support ends: § 25, § 36i and the § 51a extension.

use eeg::rust_decimal::Decimal;
use eeg::{Date, Error, Extension, Fuel, Kilowatt, Law, Plant, Price, Solar, Subject, Technology, Tender};
use rust_decimal_macros::dec;

fn d(y: i32, m: u8, day: u8) -> Date {
    Date::ymd(y, m, day).unwrap()
}

fn rooftop(kw: Decimal, commissioned: Date) -> Plant {
    Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(kw).unwrap(), commissioned)
}

fn awarded(technology: Technology, commissioned: Date, bid_date: Date, award_date: Date) -> Plant {
    let tender = Tender::awarded(bid_date, award_date, Price::ct_per_kwh(dec!(6)));
    Plant::new(technology, Kilowatt::new(dec!(4200)).unwrap(), commissioned).with_tender(tender)
}

#[test]
fn statutory_values_end_with_the_twentieth_year_after_commissioning() {
    let cases = [
        (d(2014, 8, 1), d(2034, 12, 31), "§ 22 EEG 2014"),
        (d(2017, 1, 1), d(2037, 12, 31), "§ 25 EEG 2017"),
        (d(2022, 12, 31), d(2042, 12, 31), "§ 25 Abs. 1 EEG 2021"),
        (d(2026, 8, 15), d(2046, 12, 31), "§ 25 Abs. 1 EEG 2023"),
    ];
    for (commissioned, end, basis) in cases {
        let answer = rooftop(dec!(9.8), commissioned).support_end().unwrap();
        assert_eq!((*answer.value(), answer.basis().to_string()), (end, basis.to_owned()), "{commissioned}");
    }
    // Every technology with a statutory value, not only solar.
    let hydro = Plant::new(Technology::Hydro, Kilowatt::new(dec!(80)).unwrap(), d(2024, 5, 1));
    assert_eq!(hydro.support_end().unwrap().into_value(), d(2044, 12, 31));
}

#[test]
fn tendered_plants_are_paid_for_twenty_years() {
    let solar = |c| awarded(Technology::Solar(Solar::Other), c, d(2024, 3, 1), d(2024, 5, 1));
    assert_eq!(solar(d(2025, 6, 1)).support_end().unwrap().into_value(), d(2045, 6, 1));
    assert_eq!(solar(d(2096, 2, 29)).support_end().unwrap().into_value(), d(2116, 2, 29));
    // 2100 is no leap year: the period ends with the last day of the month (§ 188 Abs. 3 BGB).
    assert_eq!(solar(d(2080, 2, 29)).support_end().unwrap().into_value(), d(2100, 2, 28));
}

#[test]
fn onshore_wind_starts_thirty_months_after_the_award_at_the_latest() {
    let wind = |c| awarded(Technology::WindOnshore, c, d(2023, 2, 1), d(2023, 3, 15)).support_end().unwrap();
    // 30 months after 15.03.2023 is 15.09.2025.
    let in_time = wind(d(2025, 9, 15));
    assert_eq!(*in_time.value(), d(2045, 9, 15));
    assert!(!in_time.basis().cites(Law::Eeg2023, "§ 36i"));
    let late = wind(d(2026, 4, 1));
    assert_eq!(late.to_string(), "2045-09-15 — § 25 Abs. 1 EEG 2023 · § 36i EEG 2023");
}

#[test]
fn periods_set_elsewhere_are_refused() {
    let refused = |plant: Plant| {
        let error = Error::NoData { subject: Subject::SupportPeriod, date: plant.commissioned() };
        assert_eq!(plant.support_end(), Err(error));
    };
    // Existing biomass plants have 10 or 12 years, offshore wind follows the WindSeeG.
    refused(awarded(Technology::Biomass(Fuel::Biogas), d(2025, 6, 1), d(2025, 4, 1), d(2025, 6, 1)));
    refused(awarded(Technology::WindOffshore, d(2025, 6, 1), d(2021, 9, 1), d(2021, 10, 1)));
    refused(awarded(Technology::Solar(Solar::Other), d(2016, 6, 1), d(2015, 8, 1), d(2015, 9, 1)));
    let wind_2027 = Plant::new(Technology::WindOnshore, Kilowatt::new(dec!(5600)).unwrap(), d(2028, 6, 1))
        .with_tender(Tender::awarded(d(2027, 2, 1), d(2027, 4, 1), Price::ct_per_kwh(dec!(7))));
    assert_eq!(
        wind_2027.support_end(),
        Err(Error::NoData { subject: Subject::SupportPeriod, date: d(2028, 6, 1) })
    );
}

/// "im Jahr der Inbetriebnahme und in den darauffolgenden 19 Kalenderjahren"
#[test]
fn the_commissioning_year_and_nineteen_more_count() {
    let tendered = |c, bid| {
        let wind = awarded(Technology::WindOnshore, c, bid, bid);
        move |year| wind.extension(&[(year, 96 * 4)]).unwrap().into_value()
    };
    let versions =
        [(d(2022, 6, 1), d(2022, 2, 1)), (d(2024, 6, 1), d(2024, 2, 1)), (d(2026, 6, 1), d(2025, 5, 1))];
    for (commissioned, bid) in versions {
        let extension = tendered(commissioned, bid);
        let year = commissioned.year();
        assert_eq!(extension(year - 1), Extension::Days(0), "{commissioned}");
        assert_eq!(extension(year), Extension::Days(4), "{commissioned}");
        assert_eq!(extension(year + 19), Extension::Days(4), "{commissioned}");
        assert_eq!(extension(year + 20), Extension::Days(0), "{commissioned}");
    }
}

#[test]
fn extension() {
    let solar = rooftop(dec!(500), d(2025, 3, 1));
    let ext = solar.extension(&[(2025, 2044), (2026, 1001), (2045, 9), (2024, 7)]).unwrap();
    assert_eq!(*ext.value(), Extension::FullLoadQuarterHours(1523)); // ⌈3045 / 2⌉
    assert!(ext.basis().cites(Law::Eeg2023, "§ 51a Abs. 2"));
    let wind = Plant::new(Technology::WindOnshore, Kilowatt::new(dec!(4200)).unwrap(), d(2025, 3, 1))
        .with_tender(Tender::awarded(d(2025, 5, 1), d(2025, 6, 1), Price::ct_per_kwh(dec!(6.8))));
    assert_eq!(wind.extension(&[(2025, 2044), (2026, 1001)]).unwrap().into_value(), Extension::Days(32)); // ⌈3045 / 96⌉
    // Hour-based versions: tendered only, hours rounded up to days.
    let tendered = rooftop(dec!(750), d(2023, 6, 1)).with_tender(Tender::awarded(
        d(2023, 3, 1),
        d(2023, 4, 1),
        Price::ct_per_kwh(dec!(5)),
    ));
    assert_eq!(tendered.extension(&[(2024, 4 * 425)]).unwrap().into_value(), Extension::Days(18)); // ⌈425 / 24⌉
    assert_eq!(
        rooftop(dec!(750), d(2023, 6, 1)).extension(&[(2024, 1700)]).unwrap().into_value(),
        Extension::None
    );
}

#[test]
fn full_load_quarter_hours_are_consumed_month_by_month() {
    let ext = Extension::FullLoadQuarterHours(1000);
    // Jan 87 + Feb 189 + Mar 340 = 616; April's 442 covers the rest.
    assert_eq!(ext.end_after(d(2045, 12, 31)), d(2046, 4, 30));
    assert_eq!(Extension::FullLoadQuarterHours(616).end_after(d(2045, 12, 31)), d(2046, 3, 31));
    assert_eq!(Extension::FullLoadQuarterHours(617).end_after(d(2045, 12, 31)), d(2046, 4, 30));
    // Ending 15 June: the rest of June counts 15/30 × 508 = 254.
    assert_eq!(Extension::FullLoadQuarterHours(254).end_after(d(2045, 6, 15)), d(2045, 6, 30));
    assert_eq!(Extension::FullLoadQuarterHours(255).end_after(d(2045, 6, 15)), d(2045, 7, 31));
    assert_eq!(Extension::Days(32).end_after(d(2045, 12, 31)), d(2046, 2, 1));
    assert_eq!(Extension::None.end_after(d(2045, 12, 31)), d(2045, 12, 31));
    assert_eq!(Extension::FullLoadQuarterHours(u32::MAX).end_after(d(2045, 12, 31)), d(2200, 12, 31));
}
