+++
title = "Security and correctness"
description = "The threats to a payment rule library, from silent defaults to wrong tables, and how eeg answers each."
weight = 70
+++

A wrong answer from eeg costs money: a plant paid for a quarter hour the law zeroes, or not paid
for one it does not. eeg treats every input as untrusted and every answer as something an auditor
will check.

| Threat | Answer |
|---|---|
| A default decides a payment no one stated | no input has a default; a missing fact is an error naming it; the version is derived, never passed |
| An answer beyond the data | commissioning from 2027 and provisions awaiting state aid are refused by name; nothing is extrapolated |
| An open run reported as paid | runs at the edge of the series are `Undetermined`; property tests show more prices never change a paid or zeroed slot |
| Floating-point error | decimals only; a CI check rejects `f32`/`f64` in the library; the hour mean is compared exactly and quantities are summed exactly, in any order |
| €/MWh read as ct/kWh | `Price` is built only with its unit |
| A site quality of 0.75 read as percent | 2 % or less is refused |
| A regime used where a plant is exempt | the rule of a regime alone says so in its name; a plant's rule, and a regime's rule from stated facts, apply the exemptions — one code path, property-tested equal |
| An exemption guessed | a fact not known (the smart meter installed in some earlier year) is `MissingFact`, and a quarter hour the rule would zero that day `Undetermined` |
| An award invented to get the version | the bid round is stated alone (`Tender::bid`); an answer that reads the award asks for it |
| A malformed series | sorted, gapless, duplicate-free and aligned, checked in one pass, refused naming the position |
| Crafted input | no panics on any input (property-tested with extreme decimals), no allocation, linear time; overflow is an error |
| An unattributable answer | every answer carries its provisions; their text is snapshot-tested |
| A wrong table | every rate since 08/2014 reproduces the Bundesnetzagentur's files; every § 51 version reproduces the TSOs' tables, published as a [scoreboard](@/docs/scoreboard.md) a test keeps true |
| A broken download of those tables | the refresh checks every cell and refuses to lose a day; a person reviews its diff |
| A compromised dependency | one runtime dependency; `cargo deny` in CI; releases only by trusted publishing from CI |

## Not legal advice

eeg is a careful reading of the statute, checked against published figures. The statute, the
Bundesnetzagentur and the Clearingstelle EEG|KWKG decide. Report a reading you believe is wrong as
an issue, with the provision and, ideally, a published figure.

## Reporting a vulnerability

See [SECURITY.md](https://github.com/hupe1980/eeg/blob/main/SECURITY.md).
