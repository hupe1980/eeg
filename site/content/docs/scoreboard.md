+++
title = "Scoreboard"
description = "How many quarter hours each version of § 51 EEG zeroes per month since January 2025, compared slot by slot with the German TSOs."
weight = 48

[extra]
search_title = "Negative electricity prices in Germany by month: § 51 EEG"
dataset = true
+++

The four transmission system operators (TSOs) publish, for each version of § 51, the hours and
quarter hours in which the value falls to zero ("Negativer Spotmarktpreis" on
[netztransparenz.de](https://www.netztransparenz.de)). eeg computes the same from the day-ahead
prices on [SMARD.de](https://www.smard.de). This page compares
the two, quarter hour by quarter hour. It is generated, and a test fails if it is not what eeg computes.

## How to read it

- All numbers are **quarter hours**; an hour in an hourly table counts as four.
- **Zeroed** is eeg's count. **Differing** is the number of quarter hours where eeg and the TSOs
  disagree.
- **Without price**: SMARD has no day-ahead prices for that day, so nothing is compared.
- The yearly version needs three hours in a row in 2025 and two in 2026, so each year has its
  own table. The quarter-hour tables start with the quarter-hourly auction on 2025-10-01.

<!-- scoreboard:begin -->
## By version

| Version | TSO table | From | To | Compared | Zeroed | Differing | Without price |
|---|---|---|---|---:|---:|---:|---:|
| Six hours | 6 Stunden | 2025-01-01 | 2026-11-30 | 67 008 | 2 632 | **0** | 96 |
| Four hours | 4 Stunden | 2025-01-01 | 2026-11-30 | 67 008 | 3 768 | **0** | 96 |
| Yearly, 2025: three hours | 3 Stunden | 2025-01-01 | 2025-12-31 | 35 040 | 2 228 | **0** | 0 |
| Yearly, 2026: two hours | 2 Stunden | 2026-01-01 | 2026-11-30 | 31 968 | 1 876 | **0** | 96 |
| Every quarter hour | 1 Viertelstunde | 2025-10-01 | 2026-11-30 | 40 804 | 2 059 | **0** | 96 |
| Two cents, § 51b | 2ct Logik | 2025-10-01 | 2026-11-30 | 40 804 | 4 310 | **0** | 96 |

## Zeroed quarter hours by month

| Month | Six hours | Four hours | Yearly, 2025: three hours | Yearly, 2026: two hours | Every quarter hour | Two cents, § 51b |
|---|---:|---:|---:|---:|---:|---:|
| 2026-11 | 0 | 0 | – | 0 | 0 | 0 |
| 2026-10 | 0 | 0 | – | 0 | 7 | 184 |
| 2026-09 | 88 | 148 | – | 156 | 143 | 342 |
| 2026-08 | 108 | 212 | – | 220 | 226 | 414 |
| 2026-07 | 220 | 296 | – | 316 | 306 | 564 |
| 2026-06 | 120 | 188 | – | 208 | 199 | 368 |
| 2026-05 | 168 | 284 | – | 304 | 315 | 544 |
| 2026-04 | 368 | 456 | – | 492 | 492 | 702 |
| 2026-03 | 0 | 76 | – | 136 | 139 | 436 |
| 2026-02 | 0 | 20 | – | 28 | 23 | 58 |
| 2026-01 | 0 | 16 | – | 16 | 10 | 105 |
| 2025-12 | 0 | 0 | 0 | – | 0 | 45 |
| 2025-11 | 0 | 0 | 0 | – | 0 | 60 |
| 2025-10 | 180 | 180 | 180 | – | 199 | 488 |
| 2025-09 | 144 | 200 | 236 | – | – | – |
| 2025-08 | 172 | 208 | 256 | – | – | – |
| 2025-07 | 24 | 40 | 40 | – | – | – |
| 2025-06 | 416 | 544 | 556 | – | – | – |
| 2025-05 | 376 | 504 | 516 | – | – | – |
| 2025-04 | 128 | 276 | 300 | – | – | – |
| 2025-03 | 64 | 64 | 88 | – | – | – |
| 2025-02 | 0 | 0 | 0 | – | – | – |
| 2025-01 | 56 | 56 | 56 | – | – | – |

<!-- scoreboard:end -->

## Check it yourself

`just refresh` in a clone of the repository downloads both sources, checks them and rewrites this
page.

Prices: Bundesnetzagentur | SMARD.de, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
