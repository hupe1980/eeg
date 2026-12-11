"""Rebuilds solar-archive.csv from the Bundesnetzagentur's archive of EEG rates.

    uv run --with openpyxl --with xlrd tests/data/bnetza/extract.py

Downloads every file on solar values for commissioning from August 2014 to January 2023 and writes
each published, rounded cell once. Stops if two files disagree, a month is missing or a number is
not in its place; the old fixture then stays.
"""

import html
import io
import pathlib
import re
import sys
import urllib.parse
import urllib.request
from datetime import date
from decimal import ROUND_HALF_UP, Decimal

import openpyxl
import xlrd

HOST = "https://www.bundesnetzagentur.de"
START = HOST + "/DE/Fachthemen/ElektrizitaetundGas/ErneuerbareEnergien/EEG_Foerderung/Archiv_VergSaetze/start.html"
# Published before the amendment of 20.07.2022, which replaced its values from 30.07.2022.
SUPERSEDED = "DegressionsVergSaetze_08bis1022.xlsx"
AMENDMENT = date(2022, 7, 30)


def get(url):
    request = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0 (test fixture refresh)"})
    with urllib.request.urlopen(request, timeout=60) as r:
        return r.read()


def rows(data):
    """The rows of the first sheet; the others hold worked examples."""
    if data[:2] == b"PK":
        sheet = openpyxl.load_workbook(io.BytesIO(data), data_only=True).worksheets[0]
        return [[*r] for r in sheet.iter_rows(values_only=True)]
    sheet = xlrd.open_workbook(file_contents=data).sheet_by_index(0)
    return [sheet.row_values(i) for i in range(sheet.nrows)]


def numbers(row, at):
    return [x for x in row[at + 1 : at + 7] if isinstance(x, (int, float)) and not isinstance(x, bool)]


def cents(x):
    # The workbooks hold binary floats: 8.60 - 0.4 is 8.1999999….
    return Decimal(repr(round(x, 9))).quantize(Decimal("0.01"), ROUND_HALF_UP)


def cells(table):
    """(table, feed-in, commissioned, values) for each row of published values."""
    kind, day = None, None
    for i, row in enumerate(table):
        for at, cell in enumerate(row):
            if not isinstance(cell, str) or at < 1:
                continue
            text = " ".join(cell.split())
            if "Mieterstromzuschlag" in text:
                kind = "supplement"
            elif re.search(r"Vergütungssätze.*Cent|Feste Einspeisevergütung", text):
                kind = "tariff"
            elif re.search(r"Erlösobergrenze|Anzulegende Werte.*Cent/kWh", text):
                kind = "value"
            if m := re.match(r"ab (\d\d)\.(\d\d)\.(\d{4})", text):
                day = date(int(m[3]), int(m[2]), int(m[1]))
                below = table[i + 1] if i + 1 < len(table) else []
                label = str(below[at]) if at < len(below) else ""
                if kind and label.startswith("Rundung"):
                    yield kind, "partial", day, numbers(below, at)
                elif kind and not label.startswith("Teileinspeisung") and numbers(row, at):
                    yield kind, "partial", day, numbers(row, at)
            elif kind and text.startswith("Teileinspeisung"):
                yield kind, "partial", day, numbers(row, at)
            elif kind and text.startswith("Volleinspeisung"):
                yield kind, "full", day, numbers(row, at)


def main():
    page = get(START).decode("utf-8")
    links = {html.unescape(h) for h in re.findall(r'href="([^"]*\.xlsx?\?[^"]*)"', page)}
    published, files = {}, 0
    for link in sorted(links):
        name = urllib.parse.unquote(link.split("?")[0].rsplit("/", 1)[-1])
        if "Wind" in name or "2012" in name or name.startswith("VergSaetze"):
            continue
        files += 1
        for kind, feed, day, values in cells(rows(get(HOST + link))):
            if not values or (name == SUPERSEDED and day >= AMENDMENT):
                continue
            if day >= date(2023, 1, 1):
                continue  # tests/values.rs holds the EEG 2023 tables
            if kind == "supplement":
                want = {"10": 0, "40": 1, "750": 2}
            elif len(values) == 6:  # bands to 10, 40, 100, 300, 750 kW, other
                want = {"10": 0, "40": 1, "100": 2, "300": 3, "750": 4, "other": 5}
            elif len(values) == 4:
                want = {"10": 0, "40": 1, "100": 2, "other": 3}
            elif len(values) == 3 and day == AMENDMENT:
                want = {"10": 0, "40": 1, "100": 2}
            else:
                sys.exit(f"{name}: {len(values)} values for {kind} {day}")
            if feed == "full":
                want.pop("other", None)
            for band, at in want.items():
                if at >= len(values):
                    sys.exit(f"{name}: {kind} {day} lacks the band {band}")
                value = cents(values[at])
                if published.setdefault((kind, feed, day, band), value) != value:
                    sys.exit(f"{name}: {kind} {feed} {day} {band}: {value}, elsewhere {published[kind, feed, day, band]}")
    months = {(k, day) for k, _, day, _ in published}
    for y in range(2014, 2023):
        for m in range(1, 13):
            if (y, m) >= (2014, 8):
                for kind in ("value", "tariff", *(["supplement"] if y >= 2021 else [])):
                    if (kind, date(y, m, 1)) not in months:
                        sys.exit(f"no {kind} for {y}-{m:02}")
    band = {"10": 1, "40": 2, "100": 3, "300": 4, "750": 5, "other": 6}
    lines = ["# table,feed-in,commissioned from,band up to kW,ct/kWh"]
    for key in sorted(published, key=lambda k: (k[0], k[2], k[1], band[k[3]])):
        kind, feed, day, b = key
        lines.append(f"{kind},{feed},{day},{b},{published[key]}")
    out = pathlib.Path(__file__).with_name("solar-archive.csv")
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{files} files, {len(published)} cells -> {out.name}")


if __name__ == "__main__":
    main()
