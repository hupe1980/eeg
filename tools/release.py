"""Check the reviewed snapshot before publication. Reviewers establish legal meaning."""
import argparse
import hashlib
import json
import re
import subprocess
import sys
import tomllib
from datetime import date
from pathlib import Path

# A missing review row must not remove that family from the publication check.
FAMILIES = {
    "caps": "tests/feed_in.rs",
    "earlier_caps": "tests/feed_in.rs",
    "payments": "tests/payments_2027.rs",
    "post_support": "tests/payments_2027.rs",
    "connection": "tests/eeg_2027_completion.rs",
    "deductions": "tests/deductions.rs",
    "wind": "tests/statutory_wind.rs",
}
MODEL = "https://dserver.bundestag.de/btd/21/096/2109691.pdf"
GRID = "https://dserver.bundestag.de/btd/21/096/2109679.pdf"
MODELS = {"caps": MODEL, "connection": GRID, "payments": MODEL, "post_support": MODEL}
AID = {"payments", "post_support"}
GAZETTE = r"https://www\.recht\.bund\.de/bgbl/1/(20\d\d)/[1-9]\d*/regelungstext\.pdf(?:\?__blob=publicationFile(?:&v=\d+)?)?"
EEG_2023 = "https://www.bgbl.de/xaver/bgbl/start.xav?start=%2F%2F%2A%5B%40attr_id%3D%27bgbl122s1237.pdf%27%5D&startbk=Bundesanzeiger_BGBl"
DECISION = r"https://competition-cases\.ec\.europa\.eu/cases/SA\.\d+"


def read_review():
    return tomllib.loads(Path("RELEASE.toml").read_text(encoding="utf-8"))


def candidate():
    """Include new files in a local rehearsal as well as committed files in CI."""
    files = subprocess.check_output([
        "git", "ls-files", "-co", "--exclude-standard", "-z", "--",
        "src", "tests", "examples", "site", "Cargo.toml", "Cargo.lock", "README.md", "CHANGELOG.md",
    ])
    paths = (Path(name) for name in files.decode().split("\0") if name)
    return sorted(p for p in paths if p.exists())


def digest(review, files):
    evidence = {k: v for k, v in review.items() if k != "digest"}
    hashes = [(str(p), hashlib.sha256(p.read_bytes()).hexdigest()) for p in files]
    payload = json.dumps([evidence, hashes], sort_keys=True, default=str)
    return hashlib.sha256(payload.encode()).hexdigest()


def text(value):
    return isinstance(value, str) and value.strip().casefold() not in {"", "unknown", "pending", "tbd", "n/a", "?"}


def blockers(review, files, *, signing=False):
    if not text(review.get("reviewer")) or type(review.get("reviewed")) is not date or review["reviewed"] > date.today():
        yield "Name the reviewer and give the review date (reviewed = YYYY-MM-DD)."

    rules = review.get("rules")
    if not isinstance(rules, dict):
        rules = {}
    for family in sorted(FAMILIES.keys() | rules.keys()):
        row = rules.get(family)
        if not isinstance(row, dict):
            yield f"{family}: missing rule review"
            continue
        name = f"{family} ({row.get('edition', '?')} {row.get('provisions', '?')})"
        for field in ("edition", "provisions", "transition"):
            if not text(row.get(field)):
                yield f"{name}: missing {field}"
        examples = str(row.get("examples", "")).split(" — ", 1)
        if (len(examples) != 2 or not text(examples[1])
                or examples[0] != FAMILIES.get(family)
                or not Path(examples[0]).is_file()):
            yield f"{name}: name the compared examples and their test file"
        if type(row.get("effective")) is not date:
            yield f"{name}: give the effective date"
        legacy = family in {"wind", "deductions"} and row.get("gazette") == EEG_2023
        gazette = str(row.get("gazette"))
        publication = re.fullmatch(GAZETTE, gazette)
        comparison = row.get("comparison")
        if comparison == "modelling-only":
            if (family not in MODELS or row.get("edition") != "EEG 2027"
                    or row.get("model") != MODELS[family] or "gazette" in row or row.get("approval") == "approved"):
                yield f"{name}: invalid modelling-only scope or source"
            readme = Path("README.md").read_text(encoding="utf-8")
            notice = Path("site/templates/_notice.html").read_text(encoding="utf-8")
            api = Path("src/lib.rs").read_text(encoding="utf-8")
            if ("EEG 2027 is for modelling only" not in readme or MODELS.get(family, MODEL) not in readme
                    or "For modelling only" not in notice or "Nur zur Simulation" not in notice
                    or MODELS.get(family, MODEL) not in api or "for simulation only" not in api):
                yield f"{name}: missing modelling warning"
        else:
            if "model" in row:
                yield f"{name}: remove model source after final comparison"
            if not legacy and not publication:
                yield f"{name}: missing official Bundesgesetzblatt text"
            elif publication and type(review.get("reviewed")) is date and int(publication[1]) > review["reviewed"].year:
                yield f"{name}: publication year is after the review"
            elif family in MODELS and int(publication[1]) < 2026:
                yield f"{name}: publication predates the 2026 bill"
            if comparison not in ("unchanged", "corrected") and not (
                family in {"earlier_caps", "wind", "deductions"} and row.get("edition") == "EEG 2023"
                and comparison == "published-examples"
            ):
                yield f"{name}: unresolved comparison with the final text and examples"

        status = row.get("approval")
        if family in AID and status is None:
            yield f"{name}: missing approval status"
        if status == "approved":
            if not re.fullmatch(DECISION, str(row.get("decision"))):
                yield f"{name}: missing Commission decision"
            if not text(row.get("scope")) or type(row.get("applies_from")) is not date:
                yield f"{name}: missing approval scope or application date"
            if not text(row.get("before")) or not text(row.get("after")) or (
                row["before"].casefold().split() == row["after"].casefold().split()
            ):
                yield f"{name}: demonstrate both sides of the approval boundary"
        elif status not in (None, "pending") or row.keys() & {"decision", "scope", "applies_from", "before", "after"}:
            yield f"{name}: conflicting approval terms"
    if not signing and review.get("digest") != digest(review, files):
        yield "Missing or stale digest. Recheck " + ", ".join(sorted(rules)) + " and rerun with --digest."


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--digest", action="store_true", help="print the digest to record after review")
    args = parser.parse_args()
    try:
        review = read_review()
        files = candidate()
        errors = list(blockers(review, files, signing=args.digest))
        if errors:
            sys.exit("Publication blocked\n" + "\n".join(errors))
        if args.digest:
            print(digest(review, files))
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        sys.exit(f"Publication blocked: {error}")


if __name__ == "__main__":
    main()
