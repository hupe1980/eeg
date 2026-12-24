+++
title = "Solartarife 2014–2026"
description = "Anzulegender Wert, Einspeisevergütung und Mieterstromzuschlag nach Inbetriebnahmedatum von August 2014 bis Dezember 2026 in ct/kWh."
weight = 45

[extra]
dataset = true
covers = "2014-08-01/2026-12-31"
+++

## Wie lese ich die Tabelle?

Wählen Sie den Inbetriebnahmezeitraum und die Einspeiseart. Die Leistungsstufen gelten jeweils nur für den entsprechenden Anteil der Anlage. Bei einer Erweiterung zählen gegebenenfalls bereits installierte Anlagen mit. Die Beträge verwenden den Dezimalpunkt der Rust-Beispiele.

Für die Einspeisevergütung gilt grundsätzlich eine Grenze von 100 kW, vor 2016 von 500 kW. Das Zeichen „—“ markiert fehlende gesetzliche Werte für Freiflächenanlagen. Für den [Vergleich von Vergütung und Marktprämie](@/docs/values.de.md) ist der anzulegende Wert der Ausgangspunkt.

{{ <tables source="solar-rates" marker="rates" /> }}

## Quellen

Grundlage sind § 51 EEG 2014 und § 48 der späteren Fassungen mit der jeweiligen Degression. Die Berechnungen werden mit den [Veröffentlichungen der Bundesnetzagentur](https://www.bundesnetzagentur.de/DE/Fachthemen/ElektrizitaetundGas/ErneuerbareEnergien/EEG_Foerderung/start.html) abgeglichen. Die [Werte ab 2027](@/docs/eeg-2027.de.md) stehen auf einer eigenen Seite.
