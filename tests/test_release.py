"""Offline publication checks. Synthetic reviews here never change the release record."""
import runpy
import tempfile
import unittest
from datetime import date
from pathlib import Path

release = runpy.run_path("tools/release.py")
check = release["blockers"]
digest = release["digest"]


class Release(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.example = Path(self.temp.name) / "rule.rs"
        self.example.write_text("before")
        self.review = release["read_review"]()
        self.review.update(reviewer="Test reviewer", reviewed=date.today())
        for name, row in self.review["rules"].items():
            for field in ("model", "approval", "scope", "decision", "applies_from", "before", "after"):
                row.pop(field, None)
            if name in release["AID"]:
                row["approval"] = "pending"
            row.update(
                gazette="https://www.recht.bund.de/bgbl/1/2026/999/regelungstext.pdf",
                comparison="unchanged",
            )
        self.bind()

    def bind(self):
        self.review["digest"] = digest(self.review, [self.example])

    def issues(self):
        return "\n".join(check(self.review, [self.example]))

    def test_model_requires_specific_source_and_pending_approval(self):
        row = self.review["rules"]["payments"]
        del row["gazette"]
        row.update(model=release["MODEL"], comparison="modelling-only")
        self.bind()
        self.assertEqual(self.issues(), "")
        row["approval"] = "approved"
        self.assertIn("modelling-only", self.issues())
        row.update(approval="pending", model="https://example.com")
        self.assertIn("modelling-only", self.issues())

    def test_model_cannot_replace_existing_law(self):
        row = self.review["rules"]["wind"]
        del row["gazette"]
        row.update(comparison="modelling-only", model=release["MODEL"])
        self.assertIn("modelling-only", self.issues())

    def test_draft(self):
        for row in self.review["rules"].values():
            row.update(gazette="https://dserver.bundestag.de/btd/21/096/2109691.pdf")
        self.bind()
        issues = self.issues()
        for scope in self.review["rules"]:
            self.assertIn(scope, issues)
        self.assertIn("Bundesgesetzblatt", issues)

    def test_old_gazette(self):
        self.review["rules"]["payments"]["gazette"] = "https://www.recht.bund.de/bgbl/1/2025/51/regelungstext.pdf"
        self.bind()
        self.assertIn("predates", self.issues())

    def test_future_publication(self):
        year = date.today().year + 1
        self.review["rules"]["caps"]["gazette"] = f"https://www.recht.bund.de/bgbl/1/{year}/1/regelungstext.pdf"
        self.bind()
        self.assertIn("after the review", self.issues())

    def test_unrelated_suite(self):
        self.review["rules"]["caps"]["examples"] = "tests/display.rs — no such example"
        self.bind()
        self.assertIn("test file", self.issues())

    def test_placeholder_approval(self):
        self.review["rules"]["payments"].update(
            approval="approved", decision="https://competition-cases.ec.europa.eu/cases/SA.999999",
            scope=" Unknown ", applies_from=date(2027, 1, 1), before="held", after="HELD ",
        )
        self.bind()
        self.assertIn("scope", self.issues())
        self.assertIn("boundary", self.issues())

    def test_missing_example(self):
        self.review["rules"]["caps"]["examples"] = "tests/unknown.rs — example"
        self.bind()
        self.assertIn("test file", self.issues())

    def test_unrelated_file_is_not_evidence(self):
        self.review["rules"]["caps"]["examples"] = "README.md — example"
        self.bind()
        self.assertIn("test file", self.issues())

    def test_missing_scope(self):
        del self.review["rules"]["caps"]
        self.bind()
        self.assertIn("caps", self.issues())

    def test_unresolved_example(self):
        self.review["rules"]["caps"]["comparison"] = "threshold changed, example still stale"
        self.bind()
        self.assertIn("comparison", self.issues())

    def test_changed_candidate(self):
        self.assertEqual(self.issues(), "")
        self.example.write_text("after")
        self.assertIn("digest", self.issues())

    def test_correction(self):
        self.review["rules"]["caps"]["gazette"] = "https://www.recht.bund.de/bgbl/1/2026/998/regelungstext.pdf"
        self.assertIn("digest", self.issues())

    def test_pending(self):
        self.assertEqual(self.issues(), "")
        self.review["rules"]["payments"]["approval"] = "none"
        self.bind()
        self.assertIn("approval", self.issues())

    def test_approval_scope(self):
        row = self.review["rules"]["payments"]
        row.update(approval="approved", decision="https://competition-cases.ec.europa.eu/cases/SA.999999")
        self.bind()
        self.assertIn("scope", self.issues())
        row.update(scope="2027 solar only", applies_from=date(2027, 5, 1))
        self.bind()
        self.assertIn("boundary", self.issues())
        row.update(before="30 April held", after="1 May payable for solar, wind remains held")
        self.bind()
        self.assertEqual(self.issues(), "")
        self.assertEqual(self.review["rules"]["post_support"]["approval"], "pending")

    def test_unchanged(self):
        # No records for unrelated bills, no Commission decision for the § 9 duty.
        self.assertNotIn("approval", self.review["rules"]["caps"])
        self.assertEqual(self.issues(), "")


if __name__ == "__main__":
    unittest.main()
