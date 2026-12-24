+++
title = "EEG in Rust · Einspeisevergütung und negative Strompreise"
description = "EEG-Förderung in Rust berechnen. Regeln für negative Preise, Solartarife und Windwerte mit genauer Fundstelle vergleichen."
template = "index.html"

[[extra.faq]]
q = "Was regelt das EEG?"
a = "Das Erneuerbare-Energien-Gesetz regelt unter anderem die Förderung von Strom aus erneuerbaren Quellen. Welche Vergütung oder Prämie gilt, hängt von der Anlage und der Vermarktungsform ab."

[[extra.faq]]
q = "Welche EEG-Fassung gilt für meine Anlage?"
a = "Ausgangspunkt ist die Inbetriebnahme. Bei Ausschreibungen können auch Gebotstermin und Zuschlag maßgeblich sein. Für jede Berechnung prüft eeg die jeweilige Übergangsregel."

[[extra.faq]]
q = "Entfällt bei negativen Preisen immer die Förderung?"
a = "Nein. Für manche Anlagen gelten Ausnahmen. Bei anderen zählt erst eine Folge negativer Stunden. Bei neueren Anlagen kann schon eine einzelne negative Viertelstunde genügen."

[[extra.faq]]
q = "Wie hoch ist die Einspeisevergütung für 9,8 kW auf dem Dach?"
a = "Bei Inbetriebnahme am 15. August 2026 und Teileinspeisung beträgt der anzulegende Wert für eine förderfähige Anlage 8,10 ct/kWh. Nach Abzug von 0,40 ct/kWh bleiben 7,70 ct/kWh."

[[extra.faq]]
q = "Kann ich mit den Berechnungen zum EEG 2027 abrechnen?"
a = "Neue Zahlungsansprüche ab 2027 noch nicht. Das EEG 2027 gilt ab dem 1. Januar 2027, seine Zahlungsregeln dürfen nach § 104 aber erst nach der EU-Genehmigung angewandt werden. eeg berechnet diese Beträge und kennzeichnet den Vorbehalt. Einspeisegrenzen und Anschlussleistung gelten ohne Genehmigung."
+++
