+++
title = "Getting started"
description = "Install eeg and compute a solar value, a feed-in tariff, a market premium, the zeroed quarter hours of a month or the last day of support."
weight = 20

[extra]
search_title = "Getting started: EEG payments in Rust"
+++

## Install

```sh
cargo add eeg
cargo add rust_decimal_macros   # for dec!(…) literals
```

eeg needs Rust 1.85 or newer, builds without `std` and allocates nothing. Its one dependency,
`rust_decimal`, is re-exported as `eeg::rust_decimal`.

## Describe the plant

```rust
use eeg::{Date, Kilowatt, Plant, Solar};
use rust_decimal_macros::dec;

let plant = Plant::solar(
    Solar::Building { full_feed_in: false },
    Kilowatt::new(dec!(9.8))?,
    Date::ymd(2026, 8, 15)?,
);
```

Other technologies use `Plant::new(Technology::WindOnshore, …)`. Facts only some rules need
are added with `with_*`: a tender (`with_tender`), the site quality of an onshore wind plant
(`with_site_quality`), a smart meter (`with_smart_meter`), the capacity that counts for thresholds when neighbouring plants are grouped
(`with_threshold_capacity`). `plant.missing_facts()` lists what its rules will ask for.

## Installer: what it earns

```rust
println!("{}", plant.applicable_value()?);
// 8.10 ct/kWh — § 48 Abs. 2 EEG 2023 (F. 15.05.2024) · § 101 Abs. 1 EEG 2023 · § 49 Abs. 1 EEG 2023
println!("{}", plant.feed_in_tariff()?.value());   // 7.70 ct/kWh
```

Run the [`rate` example](https://github.com/hupe1980/eeg/blob/main/examples/rate.rs):
`cargo run --example rate -- --kw 9.8 --since 2026-08-15`.

## Direct marketer: the premium

```rust
let basis = plant.market_value_basis()?;                  // Jahresmarktwert Solar
let premium = plant.market_premium(Price::ct_per_kwh(dec!(4.508)))?;
assert_eq!(*premium.value(), Price::ct_per_kwh(dec!(3.592)));
```

## Energy manager: which quarter hours pay nothing

Under the current rule each quarter hour decides by its own price, so a controller can ask
slot by slot without a series:

```rust
let rule = plant.with_smart_meter(SmartMeter::Installed(Date::ymd(2025, 9, 1)?)).negative_price_rule()?;
if rule.zeroes(quarter_hour, price)? == Some(true) {
    // store instead of feeding in
}
```

`zeroes` returns `Ok(None)` for plants under an hour-based rule: they need the run around the
quarter hour, i.e. a series. See the
[`tomorrow` example](https://github.com/hupe1980/eeg/blob/main/examples/tomorrow.rs).

## Grid operator: settle a month

```rust
let rule = plant.negative_price_rule()?;
let view = rule.apply(&prices)?;           // &[(QuarterHour, Price)], 30 April – 1 June
let may = view.within_month(Date::ymd(2026, 5, 1)?);
assert_eq!(may.undetermined_quarter_hours(), 0);
may.zeroed_quarter_hours();
may.affected_days();                       // § 51 Abs. 3, for the Ausfallvergütung
may.sum_over(metered_kwh.iter().copied())?; // kWh fed in while zeroed
```

Pass a day of prices on either side of the month: runs across its boundaries are then judged on
their full length. See the
[`settle_month` example](https://github.com/hupe1980/eeg/blob/main/examples/settle_month.rs).

## Wind farm: the award at the site, and the last day

```rust
let turbine = turbine.with_site_quality(SiteQuality::percent(dec!(75), Region::Other)?);
turbine.applicable_value()?;   // the award × the § 36h correction factor
turbine.support_end()?;        // the last day of regular support
```

See the [`support_end` example](https://github.com/hupe1980/eeg/blob/main/examples/support_end.rs).

## Prices and dates

Build prices with their unit — `Price::eur_per_mwh(dec!(-5.2))` or `Price::ct_per_kwh(…)` — and
quarter hours from UTC seconds (`QuarterHour::from_unix_seconds`) or from a Berlin day
(`QuarterHour::start_of(date) + n`). With the `time` or `jiff` feature, convert from their
timestamps with `try_into()`.

Dates come from `Date::ymd(2026, 8, 15)` or text: `"2026-08-15".parse::<Date>()`.

Use **quarter-hour** prices for deliveries from 1 October 2025. SMARD's hourly series after that
date is a rounded mean and can have the wrong sign.
