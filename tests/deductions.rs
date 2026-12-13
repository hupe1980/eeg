//! Annual TSO notices, Ausgeförderte Anlagen, Abzugsbetrag 2023–2027.
//! https://www.netztransparenz.de/de-de/Erneuerbare-Energien-und-Umlagen/EEG/EEG-Abrechnungen/Ausgef%C3%B6rderte-Anlagen
use eeg::rust_decimal::Decimal;
use eeg::{AnnualDeduction, Date, Error, Fact, Kilowatt, Law, Plant, Price, SmartMeter, Solar, Subject};
use rust_decimal_macros::dec;

fn day(year: i32) -> Date {
    Date::ymd(year, 1, 1).unwrap()
}
fn roof(year: i32) -> Plant {
    Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(5)).unwrap(), day(year))
        .with_tariff_on_2020_12_31(true)
}
fn ct(v: Decimal) -> Price {
    Price::ct_per_kwh(v)
}

#[test]
fn annual_publications_and_bounds() {
    for (year, amount) in [
        (2023, dec!(0.000)),
        (2024, dec!(1.808)),
        (2025, dec!(0.715)),
        (2026, dec!(0.228)),
        (2027, dec!(0.601)),
    ] {
        for date in [day(year), Date::ymd(year, 12, 31).unwrap()] {
            let notice = AnnualDeduction::on(date).unwrap();
            assert_eq!(notice.year, year);
            assert_eq!(notice.amount, ct(amount));
            assert_eq!(
                notice.source,
                format!(
                    "https://www.netztransparenz.de/de-de/Erneuerbare-Energien-und-Umlagen/EEG/EEG-Abrechnungen/Ausgef%C3%B6rderte-Anlagen/Abzugsbetrag-{year}"
                )
            );
        }
    }
    for date in [day(2022), day(2028)] {
        let err = AnnualDeduction::on(date).unwrap_err();
        assert_eq!(err, Error::NoData { subject: Subject::AnnualDeduction, date });
        assert!(err.to_string().contains("deduction"));
    }
}

#[test]
fn meter_on_installation_day() {
    let date = Date::ymd(2025, 6, 2).unwrap();
    let plant = roof(2002).with_smart_meter(SmartMeter::Installed(date));
    let jw = ct(dec!(4.508));
    for (d, v) in [(Date::ymd(2025, 6, 1).unwrap(), dec!(3.793)), (date, dec!(4.1505))] {
        let paid = plant.post_support_tariff(d, jw).unwrap();
        assert_eq!(*paid.value(), ct(v));
        assert!(paid.basis().cites(Law::Eeg2023, "§ 53 Abs. 4"));
        assert_eq!(paid.held(), None);
    }
    let plant = roof(2002).with_smart_meter(SmartMeter::None);
    for (value, net) in [(dec!(12), dec!(9.772)), (dec!(0.1), dec!(0))] {
        assert_eq!(*plant.post_support_tariff(day(2026), ct(value)).unwrap().value(), ct(net));
    }
    assert_eq!(*plant.pass_through(day(2028), jw, ct(dec!(0.4))).unwrap().value(), ct(dec!(4.108)));
    assert!(matches!(
        plant.post_support_tariff(day(2028), jw),
        Err(Error::NoData { subject: Subject::AnnualDeduction, .. })
    ));
}

#[test]
fn preserve_claim_boundaries() {
    let jw = ct(dec!(4.508));
    for plant in [roof(2002), roof(2002).with_smart_meter(SmartMeter::InstalledBefore(2026))] {
        assert!(matches!(
            plant.post_support_tariff(day(2025), jw),
            Err(Error::MissingFact { fact: Fact::SmartMeter, .. })
        ));
    }
    for year in [2008, 2027] {
        assert!(matches!(roof(year).post_support_tariff(day(2027), jw), Err(Error::NotEntitled { .. })));
    }
    for (year, held) in [(2002, false), (2006, true)] {
        let plant = roof(year).with_smart_meter(SmartMeter::None);
        let paid = plant.post_support_tariff(day(2027), jw).unwrap();
        assert_eq!(paid.held().is_some(), held);
        assert!(paid.basis().cites(Law::Eeg2027, "§ 53 Abs. 3"));
        assert_eq!(*paid.value(), ct(dec!(3.907)));
        assert_eq!(paid, plant.pass_through(day(2027), jw, ct(dec!(0.601))).unwrap());
    }
}

#[test]
fn explicit_deductions_do_not_round_silently() {
    let plant = roof(2002).with_smart_meter(SmartMeter::None);
    let tiny = ct(Decimal::new(1, 28));
    let date = day(2026);
    assert_eq!(plant.pass_through(date, ct(dec!(10)), tiny), Err(Error::Overflow));
    assert_eq!(
        plant.with_smart_meter(SmartMeter::Installed(date)).pass_through(date, ct(dec!(1)), tiny),
        Err(Error::Overflow)
    );
    assert_eq!(*plant.pass_through(date, ct(Decimal::MIN), ct(Decimal::MAX)).unwrap().value(), Price::ZERO);
}
