+++
title = "Umfang und Prüfung"
description = "Welche Regeln sind hinterlegt, wie werden sie geprüft und welche Entscheidungen bleiben beim Anwender?"
weight = 60
+++

## Geprüfte Bereiche

| Regel | Umfang und Vergleich |
|---|---|
| §§ 51, 51a und 51b | [Viertelstundenvergleich](@/docs/scoreboard.de.md) mit den Netzbetreibern seit Januar 2025. Die Verlängerung wird separat aus den anlagenspezifischen Zeiten berechnet. |
| Solar, §§ 48, 48a, 49 und 53 | [Fördersätze](@/docs/solar-rates.de.md) seit August 2014, Mieterstromzuschlag seit 2021, Abgleich mit der Bundesnetzagentur |
| Wind, §§ 36h und 46 | Korrekturfaktoren und gesetzliche Ausgangswerte für 2025 und 2026 |
| § 9 | [Anlagengruppen und Testzeitpunkt](@/docs/feed-in-caps.de.md) ab 25. Februar 2025, einschließlich einspeisender Solaranlagen ab 2012 |
| § 8 EEG 2027 | [Anschlussleistung](@/docs/feed-in-caps.de.md) für Freiflächen und Wind an Land, Vorschau |
| Ausgeförderte Anlagen | Veröffentlichte Abzüge für 2023 bis 2027 und Halbierung ab Einbau des intelligenten Messsystems |

## Grenzen

Eignung für die Förderung, tatsächliche Messwerte, Anlagenzusammenfassung und Vermarktungsweg müssen bekannt sein. Für Wasserkraft, Gase, Biomasse und Geothermie geben Sie gesetzliche Werte selbst an. Bei Wind sind auch die Standortgutachten und deren Aktualisierung erforderlich.

Für das Förderende bezuschlagter Biomasse, von Offshore-Wind und von Wasserkraft vor August 2014 liefert eeg `NoData`. Für neue Anlagen ab 2030 fehlt der untertägige Referenzpreis nach § 51. Gesetzliche Windwerte ab 2027 geben Sie mit `with_value` an. Das KWKG, Vereinbarungen nach § 8a und die Speicheroptionen nach § 19 Abs. 3b und 3c liegen außerhalb der Berechnung.

## Auslegungen

- Bei der zeitabhängigen Stundenregel zählt das Lieferjahr. Für jahresübergreifende Folgen zählt der Beginn.
- Für die Aufhebung einer Altbegrenzung gilt der 25. Februar 2025 einschließlich. Maßgeblich ist der Wortlaut von [§ 100 Abs. 3a](https://www.gesetze-im-internet.de/eeg_2014/__100.html). Bei der Testung zählt die erste erfolgreiche Prüfung.
- In der [Vorschau zum EEG 2027](@/docs/eeg-2027.de.md) gilt die Degression auch für die Dachtabelle, weil § 49 S. 1 „§ 48 Absatz 1 und 2“ nennt. Ein Dach vom September 2027 erhält danach 7,92 und als Vergütung 6,92 ct/kWh. Dagegen sprechen die Vergütungen von 7, 6,5 und 6 ct/kWh im Ausschussbericht. Sie entsprechen der Tabelle ohne Degression.
- Der Volleinspeisungszuschlag nach § 48 Abs. 2a besteht fort, weil das EEG 2027 ihn weder ändert noch aufhebt. Eine Dachanlage mit 9,8 kW erhält 2027 damit 12,80 ct/kWh.
- Von § 8 EEG 2027 ausgenommen sind Windenergieanlagen, die vor dem 1. Juli 2027 genehmigt wurden und deren Gebotstermin oder Inbetriebnahme vor 2030 liegt. Würde jede Inbetriebnahme vor 2030 genügen, wäre das Datum der Genehmigung kaum von Bedeutung.
- § 100 Abs. 6 EEG 2027 verweist auf „Anlage 1 Nummer 4“ und „§ 20 Satz 2“. Gemeint sind wohl Nummer 3 und § 20 Abs. 1. Keine Berechnung stützt sich darauf.

Die [englische Übersicht](@/docs/coverage.md) enthält weitere Einzelfälle mit Begründung.
