+++
title = "Answers and errors"
description = "Cited answers and their basis, the facts a plant may need, and every error eeg returns with what to do about it."
weight = 50

[extra]
search_title = "eeg API: cited answers, missing facts and errors"
+++

## Cited answers

Values come as `Cited<T>`: the answer and the provisions it rests on.

```rust
let value = plant.applicable_value()?;
value.value();               // &Price
value.basis().iter();        // Provision { law, fassung, para }
value.basis().cites(Law::Eeg2023, "§ 23c");
println!("{value}");         // 6.432 ct/kWh — § 48 Abs. 2 EEG 2023 (F. 15.05.2024) · … · § 23c EEG 2023
```

`Provision` prints the German citation: paragraph, law, and the Fassung where the provision is
applied as in force on a date. With the `serde` feature, a `Cited` serializes as
`{"value": …, "basis": ["§ 48 Abs. 2 EEG 2023 (F. 15.05.2024)", …]}` and a price as
`{"ct_per_kwh": "8.10"}`: the unit travels with the number. Regimes, versions, runs and the other
answers serialize too. Input prices take the number as a
string or an integer; a JSON float is refused, as it has already lost digits.

## Facts

Nothing has a default. When a rule needs a fact that was not stated, it fails with
`Error::MissingFact { fact, basis }`. To ask for everything at once:

```rust
for fact in plant.missing_facts() {
    match fact {
        Fact::SmartMeter => { /* ask: smart meter installed, and when? */ }
        Fact::SiteQuality => { /* ask: onshore wind, Gütefaktor in percent and region */ }
        Fact::ApplicableValue => { /* ask: the value from the award or the grid operator */ }
        Fact::Award => { /* ask: the Zuschlag date and value of the won tender */ }
        _ => {}
    }
}
```

## Errors

| Error | Means | Do |
|---|---|---|
| `NoData { subject, date }` | no law or table covers the date: commissioning from 2027, solar values before 08/2014, Mieterstromzuschläge before 2021, EEG 2014 tariffs of other technologies, the end of support of tendered biomass | state the value yourself where possible |
| `MissingFact { fact, basis }` | a rule needs an unstated fact | ask for it |
| `AwaitsStateAid { basis }` | the provision awaits EU approval (the § 100 Abs. 47 opt-in) | the declaration has no effect before the approval |
| `NotEntitled { basis }` | the law grants no such payment (feed-in tariff above 100 kW or for tendered plants, Ausfallvergütung up to 100 kW, Mieterstromzuschlag with full feed-in) | use another payment |
| `Gap`, `Duplicate`, `Unsorted`, `Misaligned`, `Resolution` | the price series is malformed at the named position | split or fix the series there |
| `InvalidDate`, `InvalidDateText`, `InvalidCapacity`, `InvalidTime` | an input is not a value | fix the input |
| `InvalidSiteQuality` | 2 % or less: a ratio was given | pass percent: 75, not 0.75 |
| `Overflow` | the result is beyond the range of a decimal | check the unit of the input |

Every error's `Display` names the date, fact, position or paragraph.
