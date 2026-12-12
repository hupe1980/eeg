"""Download the published prices and § 51 tables and rebuild the replay fixtures.

usage: python3 -I refresh.py        (just refresh: the same, then the scoreboard page)

Sources, both public and without a login:
  SMARD.de          day-ahead prices DE-LU, quarter-hourly (filter 4169)
  netztransparenz.de "Negativer Spotmarktpreis", one table per version of § 51

Output, one line per Berlin calendar day:
  prices.csv     YYYY-MM-DD;<EUR/MWh>;<EUR/MWh>;...   every quarter hour from 00:00 Berlin
  nt_<name>.txt  YYYY-MM-DD;<J|N>...                  per hour or quarter hour; N = no payment

Everything is checked before the first file is replaced: each day has all its slots, each cell is
a known word, no table lacks a day, and no day of today's fixtures is lost. Reported, not
refused: a day whose content changed, because the sources correct themselves and the diff shows
it, and a day for which SMARD has no price at all.
"""
import base64
import csv
import io
import json
import os
import re
import sys
import urllib.parse
import urllib.request
from datetime import date, datetime, time, timedelta, timezone
from decimal import Decimal
from zoneinfo import ZoneInfo

HERE = os.path.dirname(os.path.abspath(__file__))
BERLIN = ZoneInfo("Europe/Berlin")
# The day before the first table, so that a run across its first midnight is seen.
FIRST_PRICE_DAY = date(2024, 12, 31)

SMARD = "https://www.smard.de/app/chart_data/4169/DE-LU/"
TSO = (
    "https://www.netztransparenz.de/DesktopModules/LotesNetztransparenz/"
    "ErneuerbareEnergienGesetz/Marktpraemie/Marktwerte/CsvDownload.ashx?request="
)
# name: (slot minutes, hours in a row, logic)
TABLES = {
    "h_1h": (60, 1, 0),
    "h_2h": (60, 2, 0),
    "h_3h": (60, 3, 0),
    "h_4h": (60, 4, 0),
    "h_6h": (60, 6, 0),
    "qh_logic0": (15, 1, 0),
    "qh_logic1": (15, 1, 1),
}
# The yearly rule needs one hour from 2027; the TSOs also publish that table for earlier days, to
# which no plant's rule applies it.
FIRST_DAY = {"h_1h": date(2027, 1, 1)}
PRICES_HEAD = (
    "# Day-ahead DE-LU, EUR/MWh, per quarter hour from 00:00 Berlin.\n"
    "# Source: Bundesnetzagentur | SMARD.de, CC BY 4.0. See NOTICE.\n"
)
TABLE_HEAD = (
    "# netztransparenz.de, Negativer Spotmarktpreis - Uebersichtstabellen. "
    "J = Ja, N = Nein (no payment).\n"
)


def fetch(url):
    request = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0 (compatible; fixture refresh)"})
    with urllib.request.urlopen(request, timeout=60) as response:
        return response.read()


def stop_if(condition, message):
    if condition:
        sys.exit(f"refresh stopped, no file changed: {message}")


def day_slots(day, minutes):
    """The start of every slot of a Berlin day, in seconds since the epoch."""
    start = datetime.combine(day, time(), BERLIN).astimezone(timezone.utc)
    end = datetime.combine(day + timedelta(days=1), time(), BERLIN).astimezone(timezone.utc)
    return range(int(start.timestamp()), int(end.timestamp()), minutes * 60)


def prices():
    weeks = json.loads(fetch(SMARD + "index_quarterhour.json"))["timestamps"]
    first = day_slots(FIRST_PRICE_DAY, 15)[0]
    by_slot = {}
    for week in weeks:
        if week // 1000 + 8 * 86_400 < first:
            continue
        # Exact decimals: a float would already have lost digits.
        data = json.loads(fetch(f"{SMARD}4169_DE-LU_quarterhour_{week}.json"), parse_float=Decimal)
        for ms, value in data["series"]:
            if value is not None:
                stop_if(not isinstance(value, (int, Decimal)), f"price {value!r} is not a number")
                by_slot[ms // 1000] = Decimal(value)
    rows, missing, partial, day = {}, [], [], FIRST_PRICE_DAY
    while (slots := day_slots(day, 15))[0] <= max(by_slot):
        known = [by_slot[s] for s in slots if s in by_slot]
        if len(known) == len(slots):
            rows[day] = ";".join("0" if v == 0 else f"{v.normalize():f}" for v in known)
        else:
            (partial if known else missing).append(day)
        day += timedelta(days=1)
    # The day being published now may be incomplete; SMARD lacks others as a whole (2026-11-21).
    # The replay splits the series there and the scoreboard counts what it cannot compare.
    stop_if(partial and partial[0] < max(rows), f"prices are incomplete on {partial[:1]}")
    print("prices.csv: days without any price at the source:", *(missing or ["none"]))
    return rows


def table(name):
    minutes, hours, logic = TABLES[name]
    request = {
        "PublicationId": {
            "Type": 0,
            "Logic": logic,
            "AggregationPeriod": 0 if minutes == 60 else 1,
            "ConsecutiveCount": hours,
        },
        # The service cuts the range to the days it has.
        "FromDate": "2025-01-01T00:00:00",
        "ToDate": f"{date.today() + timedelta(days=1)}T00:00:00",
    }
    encoded = base64.b64encode(json.dumps(request).encode()).decode()
    text = fetch(TSO + urllib.parse.quote(encoded, safe="")).decode("utf-8-sig")
    lines = csv.reader(io.StringIO(text), delimiter=";")
    stop_if(next(lines, [""])[0] != "Datum", f"{name}: not the table expected")
    rows, previous = {}, None
    for line in filter(None, lines):
        day = datetime.strptime(line[0], "%d.%m.%Y").date()
        stop_if(previous and day != previous + timedelta(days=1), f"{name}: no row between {previous} and {day}")
        # The repeated hour in October shares a cell ("Ja, Ja"); the skipped one in March is empty.
        words = [w.strip() for cell in line[1:] if cell.strip() for w in cell.split(",")]
        unknown = set(words) - {"Ja", "Nein"}
        stop_if(unknown, f"{name}, {day}: unknown words {unknown}")
        stop_if(len(words) != len(day_slots(day, minutes)), f"{name}, {day}: {len(words)} slots")
        rows[day] = "".join("N" if w == "Nein" else "J" for w in words)
        previous = day
    stop_if(not rows, f"{name}: no days")
    return {day: row for day, row in rows.items() if day >= FIRST_DAY.get(name, day)}


def compare(file, new):
    """No published day may disappear; changed ones are named."""
    with open(os.path.join(HERE, file), encoding="utf-8") as f:
        old = dict(line.rstrip("\n").split(";", 1) for line in f if not line.startswith("#"))
    old = {date.fromisoformat(day): row for day, row in old.items()}
    lost = sorted(set(old) - set(new))
    stop_if(lost, f"{file}: {len(lost)} days lost, first {lost[0] if lost else ''}")
    changed = [str(day) for day in old if old[day] != new[day]]
    if not new:
        print(f"{file}: no days that apply")
        return
    print(f"{file}: {min(new)} to {max(new)}, {len(new) - len(old)} days added, {len(changed)} changed", *changed[:10])


def main():
    files = {"prices.csv": (PRICES_HEAD, prices())}
    files |= {f"nt_{name}.txt": (TABLE_HEAD, table(name)) for name in TABLES}
    for file, (_, rows) in files.items():
        compare(file, rows)
    texts = {f: head + "".join(f"{d};{rows[d]}\n" for d in sorted(rows)) for f, (head, rows) in files.items()}
    with open(os.path.join(HERE, "NOTICE"), encoding="utf-8") as f:
        # Only the sections of the files written here; other fixtures keep their own dates.
        ours, marker, rest = f.read().partition("refresh.py downloads and rebuilds these.")
    ours, count = re.subn(r"retrieved \d{4}-\d\d-\d\d", f"retrieved {date.today()}", ours)
    stop_if(not marker or count != 2, "NOTICE must name two retrieval dates before 'refresh.py downloads'")
    texts["NOTICE"] = ours + marker + rest
    for file, text in texts.items():
        with open(os.path.join(HERE, file + ".new"), "w", encoding="utf-8") as f:
            f.write(text)
    for file in texts:
        os.replace(os.path.join(HERE, file + ".new"), os.path.join(HERE, file))


if __name__ == "__main__":
    main()
