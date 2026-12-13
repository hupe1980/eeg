"""Offline publication checks. Run with python3 -I tests/data/test_refresh.py."""
import contextlib
import io
import json
import runpy
import subprocess
import tempfile
import unittest
from datetime import date, timedelta
from pathlib import Path
from unittest.mock import patch

refresh = runpy.run_path(str(Path(__file__).with_name("refresh.py")))
day = date(2026, 11, 21)


class Refresh(unittest.TestCase):
    def test_price_repair_and_repeat(self):
        old = {day - timedelta(days=1): "1", day + timedelta(days=1): "1"}
        repaired = {**old, day: "1"}
        compare = refresh["compare"]
        with contextlib.redirect_stdout(io.StringIO()) as log:
            self.assertTrue(compare("prices.csv", old, repaired))
            self.assertFalse(compare("prices.csv", repaired, repaired))
            self.assertTrue(compare("prices.csv", repaired, {**repaired, day: "2"}))
        self.assertIn("2026-11-21", log.getvalue())

    def test_proposes_price_only_change_once(self):
        main = refresh["main"]
        table = {day: "J" * 24}
        prices = {day: ";".join(["100"] * 96)}
        accepted, proposals = {}, []
        with patch.dict(
            main.__globals__,
            TABLES={"h_6h": (60, 6, 0)},
            stage=proposals.append,
            table=lambda _: table,
            prices=lambda: prices,
            read=lambda file: accepted if file == "prices.csv" else table,
        ), contextlib.redirect_stdout(io.StringIO()):
            main()
            self.assertIn("2026-11-21;100;", proposals[0]["prices.csv"])
            accepted.update(prices)
            main()
            self.assertEqual(len(proposals), 1)
            prices[day] = ";".join(["101"] * 96)
            main()
            self.assertEqual(len(proposals), 2)
            self.assertEqual(proposals[0]["nt_h_6h.txt"], proposals[1]["nt_h_6h.txt"])

    def test_context_and_future_prices(self):
        prices = {day + timedelta(days=i): str(i) for i in range(3)}
        select = refresh["relevant_prices"]
        self.assertEqual(select({}, prices, day), dict(list(prices.items())[:2]))
        # Keep a previously accepted tail without proposing a change for an unrelated future day.
        self.assertEqual(select(prices, {**prices, day + timedelta(days=2): "9"}, day), prices)

    def test_loss(self):
        with self.assertRaisesRegex(SystemExit, "2026-11-21"):
            refresh["compare"]("prices.csv", {day: "1"}, {})

    def test_duplicate_and_partial(self):
        prices = refresh["prices"]
        slots = [[s * 1000, 100] for s in refresh["day_slots"](day, 15)]
        for bad in [slots + slots[:1], slots[:-1], slots[:-1] + [[slots[-1][0] + 1, 0]]]:
            replies = iter([json.dumps({"timestamps": [slots[0][0]]}), json.dumps({"series": bad})])
            with patch.dict(prices.__globals__, fetch=lambda _: next(replies), FIRST_PRICE_DAY=day):
                with self.assertRaisesRegex(SystemExit, "2026-11-21"):
                    prices()

    def test_price_below_conversion_precision(self):
        prices = refresh["prices"]
        ms = refresh["day_slots"](day, 15)[0] * 1000
        data = '{"series":[[' + str(ms) + ',-1e-28]]}'
        replies = iter([json.dumps({"timestamps": [ms]}), data])
        with patch.dict(prices.__globals__, fetch=lambda _: next(replies), FIRST_PRICE_DAY=day):
            with self.assertRaisesRegex(SystemExit, "invalid price"):
                prices()

    def test_clock_changes(self):
        flags = refresh["flags"]
        cells = ["Ja"] * 96
        self.assertEqual(flags(day, 15, cells), "J" * 96)
        cells[8:12] = [""] * 4
        self.assertEqual(flags(date(2026, 3, 29), 15, cells), "J" * 92)
        cells[8:12] = ["Ja, Nein"] * 4
        self.assertEqual(flags(date(2026, 10, 25), 15, cells), "J" * 12 + "N" * 4 + "J" * 84)
        cells[7], cells[8] = cells[8], cells[7]
        with self.assertRaisesRegex(SystemExit, "2026-10-25"):
            flags(date(2026, 10, 25), 15, cells)

    def test_conflict_preserves_accepted_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            accepted = Path(tmp) / "prices.csv"
            accepted.write_text("original")
            stage = refresh["stage"]
            with patch.dict(stage.__globals__, HERE=Path(tmp)), patch.object(
                subprocess, "run", side_effect=subprocess.CalledProcessError(1, "cargo")
            ):
                with self.assertRaises(subprocess.CalledProcessError):
                    stage({"prices.csv": "changed"})
            self.assertEqual(accepted.read_text(), "original")


if __name__ == "__main__":
    unittest.main()
