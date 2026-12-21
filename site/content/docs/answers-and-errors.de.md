+++
title = "Ergebnisse und Fehler"
description = "So lesen Sie die Rechtsgrundlage, erkennen einen Zahlungsvorbehalt und behandeln fehlende Angaben."
weight = 50
+++

## Was enthält ein Ergebnis?

`Cited<T>` verbindet den Wert mit seiner Rechtsgrundlage. Prüfen Sie vor der Weiterverarbeitung `held()`. Ein Vorbehalt bleibt auch dann relevant, wenn der Betrag berechenbar ist. Für negative Preise nennt ihn `Rule::held()`.

{{ <snippet file="ae-value.rs" /> }}

## Welche Angaben fehlen?

`plant.missing_facts()` hilft bei der Datenerfassung. Für eine einzelne Berechnung ist die konkrete Fehlermeldung maßgeblich.

{{ <snippet file="ae-facts.rs" /> }}

| Rückmeldung | Nächster Schritt |
|---|---|
| `MissingFact` | Fehlende Tatsache zur genannten Vorschrift erfragen |
| `NoData` | [Abdeckung](@/docs/coverage.de.md) für Datum und Anlagentyp prüfen |
| `NotEntitled` | Voraussetzungen der gewünschten Zahlung prüfen |
| `AwaitsStateAid` | Entscheidung über die Genehmigung abwarten |
| `InvalidRelease` | Zulässigkeit, Gruppenleistung und Aufhebungsdatum nach § 100 Abs. 3a prüfen |
| `Gap`, `Duplicate`, `Unsorted`, `Misaligned`, `Resolution` | Zeitstempel und Auflösung an der genannten Stelle korrigieren |
| `InvalidDate`, `InvalidDateText`, `InvalidTime`, `InvalidCapacity`, `InvalidSweptArea` | Datum, Zeitraster, positive Leistung oder Rotorfläche prüfen |
| `InvalidSiteQuality` | Standortgüte als Prozentwert angeben |
| `Overflow` | Einheit und Größenordnung prüfen |

`Undetermined` ist ein Status der Viertelstunde. Ergänzen Sie die Preisfolge oder die Angaben zur Ausnahme, bevor Sie abrechnen.
