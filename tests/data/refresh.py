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
import subprocess
import sys
import tempfile
import urllib.parse
import urllib.request
from datetime import date, datetime, time, timedelta, timezone
from decimal import Decimal
from pathlib import Path
from zoneinfo import ZoneInfo

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SCOREBOARD = ROOT / "site/content/docs/scoreboard.md"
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
        # A weekly series or a TSO table must fit comfortably in this bound.
        limit = 16 * 1024 * 1024
        data = response.read(limit + 1)
        stop_if(len(data) > limit, "unexpectedly large publication")
        return data


def stop_if(condition, message):
    if condition:
        sys.exit(f"refresh stopped, no file changed: {message}")


def day_slots(day, minutes):
    """The start of every slot of a Berlin day, in seconds since the epoch."""
    start = datetime.combine(day, time(), BERLIN).astimezone(timezone.utc)
    end = datetime.combine(day + timedelta(days=1), time(), BERLIN).astimezone(timezone.utc)
    return range(int(start.timestamp()), int(end.timestamp()), minutes * 60)


def price_text(value):
    # Decimal.normalize() rounds long prices to the current context precision.
    text = format(value, "f")
    if "." in text:
        text = text.rstrip("0").rstrip(".")
    return text if value else "0"


def prices():
    weeks = json.loads(fetch(SMARD + "index_quarterhour.json"))["timestamps"]
    first = day_slots(FIRST_PRICE_DAY, 15)[0]
    by_slot = {}
    seen = set()
    for week in weeks:
        if week // 1000 + 8 * 86_400 < first:
            continue
        # Exact decimals: a float would already have lost digits.
        data = json.loads(fetch(f"{SMARD}4169_DE-LU_quarterhour_{week}.json"), parse_float=Decimal)
        for ms, value in data["series"]:
            stop_if(type(ms) is not int, "invalid SMARD timestamp")
            instant = datetime.fromtimestamp(ms // 1000, BERLIN)
            stop_if(ms % 900000 or ms in seen, f"misaligned or duplicate price at {instant}")
            seen.add(ms)
            if value is not None:
                stop_if(type(value) not in (int, Decimal), f"invalid price at {instant}")
                price = Decimal(value)
                # Converting EUR/MWh to ct/kWh needs one additional decimal place.
                stop_if(price.adjusted() > 28 or price.as_tuple().exponent < -27, f"invalid price at {instant}")
                by_slot[ms // 1000] = price
    stop_if(not by_slot, "no prices")
    stop_if(max(by_slot) >= day_slots(datetime.now(BERLIN).date() + timedelta(days=2), 15)[0],
            "day-ahead prices beyond tomorrow")
    rows, missing, day = {}, [], FIRST_PRICE_DAY
    last = max(by_slot)
    while (slots := day_slots(day, 15))[0] <= last:
        known = [by_slot[s] for s in slots if s in by_slot]
        if len(known) == len(slots):
            rows[day] = ";".join(map(price_text, known))
        elif known:
            # Only the day still being published may be incomplete.
            stop_if(day < datetime.now(BERLIN).date() or slots[-1] < last, f"incomplete prices on {day}")
        else:
            missing.append(day)
        day += timedelta(days=1)
    print("prices.csv: days without any price at the source:", *(missing or ["none"]))
    return rows


def flags(day, minutes, cells):
    """The repeated Berlin hour is a pair per clock label, read one whole hour at a time."""
    per_hour = 60 // minutes
    extra = len(day_slots(day, minutes)) - 24 * per_hour
    start, end = 2 * per_hour, 3 * per_hour
    stop_if(len(cells) != 24 * per_hour, f"{day}: unexpected column count")
    words, second = [], []
    for i, cell in enumerate(cells):
        pair = [w.strip() for w in cell.split(",")] if cell.strip() else []
        count = 1 + extra // per_hour if start <= i < end else 1
        stop_if(len(pair) != count or set(pair) - {"Ja", "Nein"}, f"{day}: invalid column {i + 1}")
        words.extend(pair[:1])
        second.extend(pair[1:])
    words[end:end] = second
    return "".join("N" if w == "Nein" else "J" for w in words)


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
    labels = [f"{i // 60:02}" if minutes == 60 else f"{i // 60:02}:{i % 60:02}"
              for i in range(0, 1441, minutes)]
    header = ["Datum", *(f"{a} - {b} Uhr" for a, b in zip(labels, labels[1:]))]
    stop_if(next(lines, []) != header, f"{name}: unexpected or reordered columns")
    rows, previous = {}, None
    for line in filter(None, lines):
        day = datetime.strptime(line[0], "%d.%m.%Y").date()
        stop_if(previous and day != previous + timedelta(days=1), f"{name}: no row between {previous} and {day}")
        rows[day] = flags(day, minutes, line[1:])
        previous = day
    stop_if(not rows, f"{name}: no days")
    return {day: row for day, row in rows.items() if day >= FIRST_DAY.get(name, day)}


def read(file):
    rows = {}
    for line in (HERE / file).read_text(encoding="utf-8").splitlines():
        if not line.startswith("#"):
            key, row = line.split(";", 1)
            day = date.fromisoformat(key)
            stop_if(day in rows, f"{file}: duplicate date {day}")
            rows[day] = row
    return rows


def compare(file, old, new):
    """Report every changed observation, including a repair that leaves totals unchanged."""
    lost = sorted(old.keys() - new.keys())
    stop_if(lost, f"{file}: days lost " + " ".join(map(str, lost)))
    added = sorted(new.keys() - old.keys())
    changed = sorted(d for d in old if old[d] != new[d])
    for label, days in [("added", added), ("changed", changed)]:
        if days:
            print(f"{file}: {label}", *days)
    return bool(added or changed)


def relevant_prices(old, new, last):
    # The longest threshold is six hours, so one whole Berlin day supplies right context.
    end = last + timedelta(days=1)
    return {d: row if d <= end else old[d] for d, row in new.items() if d <= end or d in old}


def stage(texts):
    """Replay a private candidate. Failed downloads and mismatches leave the accepted files alone."""
    with tempfile.TemporaryDirectory(dir=HERE) as tmp:
        candidate = Path(tmp)
        for file, text in texts.items():
            (candidate / file).write_text(text, encoding="utf-8")
        subprocess.run(
            ["cargo", "test", "--locked", "--all-features", "--test", "tso_replay"],
            cwd=ROOT, check=True, env={**os.environ, "EEG_REPLAY_DIR": tmp, "EEG_BLESS": "1"},
        )
        # Include both editions even when a price changed without changing a single count.
        for label, page in [("Accepted", SCOREBOARD), ("Proposed", candidate / "scoreboard.md")]:
            summary = page.read_text(encoding="utf-8").split("## By version\n", 1)[1].split("\n## ", 1)[0]
            print(label, summary.rstrip())
        for file in texts:
            os.replace(candidate / file, HERE / file)
        os.replace(candidate / "scoreboard.md", SCOREBOARD)


def main():
    fetched = prices()
    tables = {f"nt_{name}.txt": table(name) for name in TABLES}
    last = max(day for rows in tables.values() for day in rows)
    old = read("prices.csv")
    selected = relevant_prices(old, fetched, last)
    changed = compare("prices.csv", old, selected)
    for file, rows in tables.items():
        changed |= compare(file, read(file), rows)
    if not changed:
        print("No changes to published comparisons or their context.")
        return
    texts = {}
    for file, rows in {"prices.csv": selected, **tables}.items():
        head = PRICES_HEAD if file == "prices.csv" else TABLE_HEAD
        texts[file] = head + "".join(f"{d};{rows[d]}\n" for d in sorted(rows))
    # Only the sections of the files written here. Other fixtures keep their own dates.
    notice = (HERE / "NOTICE").read_text(encoding="utf-8")
    ours, marker, rest = notice.partition("refresh.py downloads and rebuilds these.")
    ours, count = re.subn(r"retrieved \d{4}-\d\d-\d\d", f"retrieved {date.today()}", ours)
    stop_if(not marker or count != 2, "NOTICE must name two retrieval dates before 'refresh.py downloads'")
    texts["NOTICE"] = ours + marker + rest
    stage(texts)


if __name__ == "__main__":
    main()
