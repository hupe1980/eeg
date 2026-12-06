# eeg

The German Renewable Energy Sources Act (EEG) for Rust.

> Experimental: pre-1.0, the API can change.

The Erneuerbare-Energien-Gesetz sets what a German renewable plant is paid: the
anzulegender Wert by commissioning date, technology and size, its degression, the
deductions, and the rule that suspends payment while prices are negative (§ 51), which
changed with every EEG. Grid operators, direct marketers, installers and energy managers
all compute it. The goal of this crate is those rules, each cited by paragraph and EEG
version, checked against the Bundesnetzagentur's published rate tables and the monthly
market values on netztransparenz.de. KWKG rates follow.

This release reserves the name; it holds no rule yet. The first rules come in 0.1, each
with the published values it reproduces.

This is not legal advice. The statute and the Bundesnetzagentur's publications decide;
a difference from them is a bug.

Dual-licensed under MIT or Apache-2.0.
