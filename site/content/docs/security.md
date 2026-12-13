+++
title = "Security and correctness"
description = "The threats to a payment rule library, from silent defaults to wrong tables, and how eeg answers each."
weight = 70
+++

## Before settlement

1. Verify the plant facts, meter history, market values and price units against their sources.
2. Resolve `MissingFact` errors and `Undetermined` intervals. A gap can hide the start of a negative-price run.
3. Keep the statutory basis and any approval hold with each result. A computed amount can be provisional.
4. Save the input data, publication date and crate version so you can reproduce a calculation after a correction.

## What the library checks

| Risk | Check |
|---|---|
| Wrong price resolution | The series must be ordered, aligned, gapless and free of duplicates. Errors identify the affected position. |
| Rounding or unit errors | Prices carry a unit. Hourly signs and quantity sums use decimal arithmetic. Overflow is reported explicitly. |
| Incomplete facts | Rules request missing inputs where they affect the calculation. Dates select the edition. |
| Stale figures | Tests compare [solar rates](@/docs/solar-rates.md) and [negative-price intervals](@/docs/scoreboard.md) with public data. Missing periods are reported separately. |

The core has no network access, clock or allocator. It cannot authenticate the data you supply.
See [coverage](@/docs/coverage.md) for calculation boundaries and disputed readings.

## Report a problem

For a calculation discrepancy, include a minimal example, the expected result and a public source.
Use the [security reporting instructions](https://github.com/hupe1980/eeg/blob/main/SECURITY.md)
for confidential issues. Keep customer and billing data out of public reports.
