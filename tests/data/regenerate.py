"""Rebuild the replay fixtures from the downloaded originals.

usage: python3 -I regenerate.py <download dir> <out dir>

<download dir> holds SMARD's chart_data JSON (smard/quarterhour_*.json, filter 4169, region
DE-LU) and netztransparenz's "Negativer Spotmarktpreis" CSV downloads (nt_h_{2,3,4,6}h.csv,
nt_qh_logic{0,1}.csv). Output, one line per Berlin calendar day:

  prices.csv   YYYY-MM-DD;<€/MWh>;<€/MWh>;...   every quarter hour from 00:00 Berlin
  nt_<name>.txt YYYY-MM-DD;<J|N>...              per hour or quarter hour; N = no payment
"""
import csv, glob, json, os, sys
from datetime import datetime, timedelta, timezone
from zoneinfo import ZoneInfo

BER = ZoneInfo("Europe/Berlin")
src, out = sys.argv[1], sys.argv[2]


def day_slots(day, minutes):
    start = day.replace(tzinfo=BER).astimezone(timezone.utc)
    end = (day + timedelta(days=1)).replace(tzinfo=BER).astimezone(timezone.utc)
    t, slots = start, []
    while t < end:
        slots.append(int(t.timestamp()))
        t += timedelta(minutes=minutes)
    return slots


qh = {}
for f in glob.glob(os.path.join(src, "smard", "quarterhour_*.json")):
    for ms, v in json.load(open(f))["series"]:
        if v is not None:
            qh[ms // 1000] = v

first = datetime.fromtimestamp(min(qh), BER).date() + timedelta(days=1)
last = datetime.fromtimestamp(max(qh), BER).date() - timedelta(days=1)
with open(os.path.join(out, "prices.csv"), "w") as w:
    w.write("# Day-ahead DE-LU, EUR/MWh, per quarter hour from 00:00 Berlin.\n")
    w.write("# Source: Bundesnetzagentur | SMARD.de, CC BY 4.0. See NOTICE.\n")
    d = datetime(first.year, first.month, first.day)
    while d.date() <= last:
        slots = day_slots(d, 15)
        if all(s in qh for s in slots):
            w.write(d.strftime("%Y-%m-%d") + ";" + ";".join(repr(qh[s]).rstrip("0").rstrip(".") if "." in repr(qh[s]) else repr(qh[s]) for s in slots) + "\n")
        else:
            break  # the downloads end here
        d += timedelta(days=1)

for name, minutes in [("h_2h", 60), ("h_3h", 60), ("h_4h", 60), ("h_6h", 60), ("qh_logic0", 15), ("qh_logic1", 15)]:
    with open(os.path.join(src, f"nt_{name}.csv"), encoding="utf-8-sig") as f, open(os.path.join(out, f"nt_{name}.txt"), "w") as w:
        w.write("# netztransparenz.de, Negativer Spotmarktpreis - Uebersichtstabellen. J = Ja, N = Nein (no payment).\n")
        r = csv.reader(f, delimiter=";")
        next(r)
        for row in r:
            day = datetime.strptime(row[0], "%d.%m.%Y")
            vals = []
            for c in row[1:]:
                if c.strip():
                    vals += [x.strip() for x in c.split(",")]
            assert len(vals) == len(day_slots(day, minutes)), (name, row[0])
            w.write(day.strftime("%Y-%m-%d") + ";" + "".join("N" if v == "Nein" else "J" for v in vals) + "\n")
