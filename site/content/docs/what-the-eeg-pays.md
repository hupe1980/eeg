+++
title = "What the EEG pays"
description = "The anzulegender Wert, the feed-in tariff and the market premium, why the version of the law depends on the plant, and the three dates that decide it."
weight = 10

[extra]
search_title = "How the German EEG pays: feed-in tariff, market premium, versions"
+++

## One number, its payments

EEG payments derive from the plant's **anzulegender Wert** (the applicable value, in ct/kWh):

| Payment | Who | Amount |
|---|---|---|
| Feed-in tariff (Einspeisevergütung) | statutory plants up to 100 kW (500 kW if commissioned before 2016) | the value less 0.4 ct/kWh (solar, wind) or 0.2 ct/kWh |
| Market premium (Marktprämie) | plants in direct marketing | the value less the market value, never below zero |
| Ausfallvergütung | plants above 100 kW, for a limited time | the value less 20 % |
| Tenant supplement (Mieterstromzuschlag) | building solar, on electricity delivered to tenants | its own value (§ 48a) |

The negative-price rule (§ 51) sets the value to **zero** for certain periods of negative
prices, and with it every payment derived from it.

## The law a plant is under

The EEG has been rewritten many times (2014, 2017, 2021, 2023) and amended within each
version. A plant stays under the version in force when it started, by the **transition
provisions** of each later version. So in the same hour of 2026, a plant of 2018, one of 2023
and one of 2025 are under three different negative-price rules.

eeg never takes the version as input. It derives it from three dates, kept apart because
they decide different things:

| Date | Decides |
|---|---|
| Commissioning (Inbetriebnahme) | the version, the negative-price rule, the degression step |
| Bid date (Gebotstermin), tendered plants | the version and the rule, if earlier than commissioning |
| Award date (Zuschlag), tendered plants | monthly or annual market value |

"Commissioned before X **or** value set in a tender with a bid date before X": the older
regime applies if either date is before the cut. A plant that bid in 2022 and started in 2024
is an EEG 2021 plant.

## Where the numbers come from

| Figure | Published by | eeg |
|---|---|---|
| Solar values per half year | Bundesnetzagentur | computes them; reproduces the published ones since 08/2014 |
| Which hours pay nothing | the TSOs, on netztransparenz.de, per § 51 version | computes them from your prices; reproduces every slot since January 2025 ([scoreboard](@/docs/scoreboard.md)) |
| Market values (MW, JW) | the TSOs, on netztransparenz.de | you pass them in |
| Day-ahead prices | EPEX SPOT; free copies on SMARD.de and ENTSO-E | you pass them in |

eeg holds no prices and fetches nothing.
