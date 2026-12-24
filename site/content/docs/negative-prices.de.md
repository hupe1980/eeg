+++
title = "Negative Preise nach § 51"
description = "Wann sinkt der anzulegende Wert auf null? Entscheidend sind die für die Anlage geltende EEG-Fassung, Ausnahmen und die Dauer negativer Börsenpreise."
weight = 30
+++

## Welche Regel gilt?

Ein früherer Gebotstermin kann die Einordnung ändern. Anlagen mit Inbetriebnahme oder Gebotstermin vor dem 25. Februar 2025 können [in die Regel des EEG 2027 wechseln](@/docs/eeg-2027.de.md#wechsel-alterer-anlagen-ss-102).

| Zeitraum | Regel | Wesentliche Ausnahmen |
|---|---|---|
| Vor 2016 | Keine Kürzung | – |
| 2016–2020 | Mindestens sechs negative Stunden in Folge | Wind unter 3 MW, sonst unter 500 kW, Pilotwind und bestimmte Demonstrationsvorhaben |
| 2021–2022 | Mindestens vier Stunden | Unter 500 kW und Pilotwind |
| 01.01.2023–24.02.2025 | Schwelle nach Lieferjahr | Unter 400 kW und Pilotwind |
| 25.02.2025–31.12.2026 | Jede negative Viertelstunde | Unter 2 kW sowie unter 100 kW bis zum Ende des Einbaujahres des intelligenten Messsystems |
| 2027–2029 | Jede negative Viertelstunde | Unter 2 kW sowie unter 100 kW ohne Direktvermarktung bis zum Ende des Einbaujahres des intelligenten Messsystems |
| Biogas mit Gebot ab 24.02.2025 nach § 51b | Preis höchstens 2 ct/kWh | Sonderregel für ausgeschriebene Anlagen |

Bei `YearlyHours` gelten vier Stunden im Jahr 2023, drei in 2024 und 2025, zwei in 2026 und eine ab 2027. Für eine Folge über Silvester zählt das Jahr, in dem sie beginnt.

## Welche Anlagen zählen zusammen?

Bei der Prüfung der Leistung kann § 24 Abs. 1 die Zusammenfassung benachbarter Anlagen verlangen. Übergeben Sie die maßgebliche Summe mit `with_threshold_capacity`. Bei der Vierstundenregel zählt bis 26. Juli 2021 die Einzelleistung. Angaben zur Messung und zu Pilotanlagen gehören zu den [Anlagendaten](@/docs/answers-and-errors.de.md).

{{ <snippet file="np-exemptions.rs" /> }}

Für einen Vergleich der reinen Preisregel können Sie die Ausnahmen ausblenden. Prüfen Sie vor der Abrechnung die konkrete Anlage.

{{ <snippet file="np-without.rs" /> }}

## Wie zählt eine negative Stunde?

Das Vorzeichen des ungerundeten Mittels der vier Viertelstunden entscheidet. Selbst eine positive Viertelstunde kann damit in einen gekürzten Zeitraum fallen. Ein Mittelwert von genau null ist nicht negativ.

{{ <snippet file="home-rule.rs" /> }}

`Paid` bedeutet, dass § 51 den Wert unverändert lässt. `Zeroed` bedeutet eine Kürzung auf null. Bei `Undetermined` fehlt etwa der Anfang einer Preisfolge. Ergänzen Sie den fehlenden Zeitraum vor der Abrechnung.

## Wie grenze ich den Monat ab?

`within_month` verwendet den Berliner Kalender und berücksichtigt für die Prüfung auch die Preise außerhalb des Fensters. `runs()` zeigt die betroffenen Folgen, `sum_over` summiert die betroffene Energiemenge. `affected_days()` zählt Tage für § 51 Abs. 3.

## Wann endet die Förderung?

Bei gesetzlichen Werten endet die reguläre Förderung in der Regel am 31. Dezember des zwanzigsten Jahres nach der Inbetriebnahme. Für bezuschlagte Solar- und Windanlagen an Land gilt regelmäßig eine taggenaue Frist von 20 Jahren. Bei später Inbetriebnahme von Windanlagen kann die Frist bereits 30 Monate nach dem Zuschlag beginnen. Liefen diese am 1. Januar 2027 noch, sind es 36 Monate (§ 100 Abs. 8 EEG 2027).

{{ <snippet file="np-support.rs" /> }}

Bei der Vierstundenregel und der jahresabhängigen Regel verlängert § 51a die Förderung bezuschlagter Anlagen um die gekürzte Zeit, auf volle Tage aufgerundet. Bei der Viertelstundenregel gilt für Solar eine eigene Berechnung. Die Hälfte der gekürzten Viertelstunden wird als Volllastviertelstunden auf Monatskontingente verteilt. Berücksichtigt werden das Inbetriebnahmejahr und die folgenden 19 Kalenderjahre.

Verwenden Sie die Kürzungen der konkreten Anlage. Bis Ende September 2025 entspricht eine gekürzte Stunde vier Viertelstunden. Der [Datenvergleich](@/docs/scoreboard.de.md) zeigt die veröffentlichten Zeiträume.
