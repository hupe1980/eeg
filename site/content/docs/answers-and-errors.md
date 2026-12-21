+++
title = "Answers and errors"
description = "Cited answers and their basis, the facts a plant may need, and every error eeg returns with what to do about it."
weight = 50

[extra]
search_title = "eeg API: cited answers, missing facts and errors"
+++

## Cited answers

Values come as `Cited<T>`: the answer and the provisions it rests on.

{{ <snippet file="ae-value.rs" /> }}

Check `held()` before extracting the amount. The example above uses EEG 2023 and has no hold.
For a new payment covered by the [EEG 2027 preview](@/docs/eeg-2027.md), `held()` identifies
§ 104 Abs. 1. The amount is provisional. `Rule::held()` does the same for negative prices.
Feed-in and connection limits need no approval.

`Provision` prints the German citation: paragraph, law, and the Fassung where the provision is
applied as in force on a date. With the `serde` feature, a `Cited` serializes as
`{"value": …, "basis": ["§ 48 Abs. 2 EEG 2023 (F. 15.05.2024)", …]}`, with `"held"` when held, and a price as
`{"ct_per_kwh": "8.10"}`: the unit travels with the number. Regimes, versions, runs and the other
answers serialize too. Input prices take the number as a
string or an integer; a JSON float is refused, as it has already lost digits.

## Facts

When a rule needs a fact that was not stated, it fails with
`Error::MissingFact { fact, basis }`. To ask for everything at once:

{{ <snippet file="ae-facts.rs" /> }}

## Errors

| Error | Means | Do |
|---|---|---|
| `InvalidRelease { date }` | the claimed removal falls outside the former choice, 7 kW site limit or statutory window | verify the [site and effective date](@/docs/feed-in-caps.md) |
| `NoData { subject, date }` | the date or cohort is outside the available rules or tables | check [coverage](@/docs/coverage.md) and supply a published value where supported |
| `MissingFact { fact, basis }` | a rule needs an unstated fact | ask for it |
| `AwaitsStateAid { basis }` | the provision awaits EU approval (the § 100 Abs. 47 opt-in) | the declaration has no effect before the approval |
| `NotEntitled { basis }` | the plant fails a condition for this payment or contribution | check the cited provision and the marketing arrangement |
| `Gap`, `Duplicate`, `Unsorted`, `Misaligned`, `Resolution` | the price series is malformed at the named position | split or fix the series there |
| `InvalidDate`, `InvalidDateText`, `InvalidCapacity`, `InvalidSweptArea`, `InvalidTime` | an input is not a value | fix the input |
| `InvalidSiteQuality` | 2 % or less: a ratio was given | pass percent: 75, not 0.75 |
| `Overflow` | the result is beyond the range of a decimal | check the unit of the input |

Use `Display` for the diagnostic and match the error variant for program logic.
