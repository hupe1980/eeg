# use eeg::*;
# use rust_decimal_macros::dec;
let rule = Regime::YearlyHours.rule(Exemptions {
    technology: Technology::Solar(Solar::Other),
    capacity: Kilowatt::new(dec!(399))?,
    grouped_capacity: Kilowatt::new(dec!(399))?,
    smart_meter: None,       // not asked under this regime
    direct_marketing: None,  // asked only under EEG 2027
    pilot_wind: false,
    demonstration: false,
})?;
rule.exemption_on(Date::ymd(2026, 5, 1)?)?; // Some(§ 51 Abs. 2 EEG 2023 (F. 24.02.2025)); at 400 kW: None
# assert_eq!(rule.exemption_on(Date::ymd(2026, 5, 1)?)?.map(|p| p.to_string()).as_deref(), Some("§ 51 Abs. 2 EEG 2023 (F. 24.02.2025)"));
# Ok::<(), Error>(())
