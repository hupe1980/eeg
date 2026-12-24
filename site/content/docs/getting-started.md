+++
title = "Getting started"
description = "Run a Rust example for a rooftop system, then calculate its tariff, market premium and negative-price periods."
weight = 20

[extra]
search_title = "Getting started with EEG calculations in Rust"
+++

## Calculate a rooftop tariff

Add eeg and the decimal crates used by the example to your Rust project (Rust 1.85 or newer).

```sh
cargo add eeg@0.7 rust_decimal rust_decimal_macros
```

The example roof earns a feed-in tariff of **7.70 ct/kWh**. The library works without
`std` or an allocator and re-exports `rust_decimal` as `eeg::rust_decimal`.

The extracts below use `?` inside a function returning `Result<(), eeg::Error>`.
Import additional types such as `Price` and `SmartMeter` from `eeg`. The
[README](https://github.com/hupe1980/eeg#quick-start) has a complete program.

## Describe the plant

{{ <snippet file="gs-plant.rs" /> }}

Other technologies use `Plant::new(Technology::WindOnshore, …)`. Facts only some rules need
are added with `with_*`: a tender (`with_tender`), the site quality of an onshore wind plant
(`with_site_quality`), a smart meter (`with_smart_meter`), the capacity that counts for thresholds when neighbouring plants are grouped
(`with_threshold_capacity`). `plant.missing_facts()` lists what its rules will ask for.

## Calculate the feed-in tariff

{{ <snippet file="gs-values.rs" /> }}

The 9.8 kW system fits in the first [capacity band](@/docs/solar-rates.md). Subtracting
0.40 ct/kWh from its applicable value gives the tariff.

## Calculate the market premium

The example uses a hypothetical annual market value of 4.508 ct/kWh. Supply the actual value for the delivery year when available.

{{ <snippet file="gs-premium.rs" /> }}

## Check one quarter hour

For the roof above, assume a smart meter was installed in 2026. From 2027 the exemption
has expired and one quarter-hour price suffices.

{{ <snippet file="gs-quarter-hour.rs" /> }}

`zeroes` returns `Ok(None)` for plants under an hour-based rule: they need the run around the
quarter hour, i.e. a series. See the
[`tomorrow` example](https://github.com/hupe1980/eeg/blob/main/examples/tomorrow.rs).

## Settle a month

{{ <snippet file="gs-month.rs" /> }}

Pass a day of prices on either side of the month: runs across its boundaries are then judged on
their full length. See the
[`settle_month` example](https://github.com/hupe1980/eeg/blob/main/examples/settle_month.rs).

## Wind without an award

For an eligible conventional turbine above 50 kW commissioned in 2025 or 2026,
use the [statutory reference](@/docs/values.md#statutory-onshore-wind).

{{ <snippet file="statutory-wind.rs" /> }}

## Adjust an onshore wind award for site quality

{{ <snippet file="gs-wind.rs" /> }}

See the [`support_end` example](https://github.com/hupe1980/eeg/blob/main/examples/support_end.rs).

## Prices and dates

Build prices with their unit — `Price::eur_per_mwh(dec!(-5.2))` or `Price::ct_per_kwh(…)` — and
quarter hours from UTC seconds (`QuarterHour::from_unix_seconds`) or from a Berlin day
(`QuarterHour::start_of(date) + n`). Dates come from `Date::ymd(2026, 8, 15)` or text: `"2026-08-15".parse::<Date>()`.

With the `time` or `jiff` feature, dates and quarter hours convert both ways: `try_into()` from
their types, `into()` back, as in
`let end: time::Date = plant.support_end()?.into_value().into();`.

Use **quarter-hour** prices for deliveries from 1 October 2025. SMARD's hourly series after that
date is a rounded mean and can have the wrong sign.
