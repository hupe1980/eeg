+++
title = "What the EEG pays"
description = "Compare the German feed-in tariff and market premium for a 9.8 kW rooftop system. See which dates determine the applicable EEG rules."
weight = 10

[extra]
search_title = "German EEG feed-in tariff and market premium explained"
+++

## How much does a plant receive?

For a qualifying 9.8 kW rooftop system commissioned on 15 August 2026 with partial feed-in,
the **feed-in tariff is 7.70 ct/kWh**. With direct marketing, the operator sells the
electricity and can receive a market premium instead.

| Payment basis | Calculation in ct/kWh |
|---|---|
| Applicable value (*anzulegender Wert*, §§ 48–49) | 8.10 |
| Feed-in tariff after the § 53 deduction | 8.10 − 0.40 = 7.70 |
| Market premium assuming an annual solar market value of 4.508 | 8.10 − 4.508 = 3.592 |

The premium supplements sales revenue. The actual selling price can differ from the
published market value. See [payment options](@/docs/values.md) and the [EEG 2027 payments](@/docs/eeg-2027.md).

The [negative-price rule](@/docs/negative-prices.md) can reduce the applicable value to **zero**.
The [feed-in cap](@/docs/feed-in-caps.md) separately limits power at the grid connection.

## Which edition applies?

Transition rules determine which edition applies to each calculation. For example, a plant
that won a 2022 bid round and started operating in 2024 falls under EEG 2021.

| Date | What it determines |
|---|---|
| Commissioning | Starting edition, solar rate and support period |
| Bid round | Whether an earlier edition or negative-price rule applies |
| Award | Monthly or annual market value for tendered plants |
| Delivery | Time-dependent thresholds and annual deductions |

## Where the numbers come from

The library checks its [solar rates](@/docs/solar-rates.md) against Bundesnetzagentur tables.
The [§ 51 comparison](@/docs/scoreboard.md) uses SMARD prices and transmission system
operator records. Supply your own day-ahead prices and published market values at runtime.
