+++
title = "German EEG in Rust · Solar tariffs and negative prices"
description = "Calculate German renewable energy support in Rust. Compare § 51 negative-price rules, solar tariffs and wind values with a citation for each decision."
template = "index.html"

# The hero figure: one real day through three versions of § 51. Prices: SMARD day-ahead DE-LU,
# in €/MWh. Statuses: computed by eeg; tests/tso_replay.rs pins them.
[extra.day]
prices = [129.53, 120.08, 119.66, 115.51, 118.26, 117.91, 115.95, 112.01, 111.26, 110.89, 110, 108.5, 109.3, 109.12, 107.9, 107.59, 106.86, 105.64, 106.06, 106.61, 104.7, 107.16, 107.14, 109.29, 107.83, 103.94, 102.74, 92.29, 119.77, 93.26, 69.1, 59.22, 87.76, 75.25, 67.29, 56.65, 62.23, 36.36, 25.82, 6.22, 6.35, 0, -0.59, -0.61, -0.36, -0.77, -1.45, -3.13, -5.34, -6.55, -7.27, -8, -12.59, -15, -15.15, -15, -11.63, -12.7, -9.6, -9.6, -10.01, -4.7, -1.09, -0.07, -0.85, -0.6, 0.19, 37.79, 21.26, 68.25, 99.69, 133.63, 101.69, 114.99, 127.99, 137.62, 123.52, 124.77, 137.89, 153, 139.64, 142.03, 141.98, 139.83, 147.94, 138.68, 133.94, 128.68, 140.07, 137.75, 124.87, 118.82, 133.96, 121.24, 115.95, 113.31]

[[extra.day.plants]]
year = "2018"
slots = "................................................................................................"

[[extra.day.plants]]
year = "2023"
slots = "............................................ZZZZZZZZZZZZZZZZZZZZ................................"

[[extra.day.plants]]
year = "2025"
slots = "..........................................ZZZZZZZZZZZZZZZZZZZZZZZZ.............................."

[[extra.faq]]
q = "What is the German EEG?"
a = "The Renewable Energy Sources Act (Erneuerbare-Energien-Gesetz) sets rules for supporting renewable electricity in Germany. The applicable tariff or premium depends on the plant and how its electricity is sold."

[[extra.faq]]
q = "Which EEG rules apply to my plant?"
a = "Start with the commissioning date. For a tender, also supply the bid and award dates. The transition rules determine which date matters for each calculation."

[[extra.faq]]
q = "Does a negative electricity price always cancel support?"
a = "No. Some plants are exempt. For others, the price must remain negative for a minimum number of consecutive hours. Newer installations can be affected by a single negative quarter hour."

[[extra.faq]]
q = "What does a 9.8 kW rooftop system earn?"
a = "For a qualifying roof commissioned on 15 August 2026 with partial feed-in, the applicable value is 8.10 ct/kWh. The 0.40 ct/kWh deduction leaves a feed-in tariff of 7.70 ct/kWh."

[[extra.faq]]
q = "Can I use the EEG 2027 calculations for settlement?"
a = "Not yet for payments that arise from 2027. EEG 2027 is law from 1 January 2027, but § 104 allows its payment rules only after EU approval. eeg computes these amounts and marks them as held. Export and connection limits apply without approval."
+++
