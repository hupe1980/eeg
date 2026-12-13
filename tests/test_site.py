"""Check Zola's rendered language pairs and search metadata, offline."""
import json
import tomllib
import unittest
from html.parser import HTMLParser
from pathlib import Path
from xml.etree import ElementTree

PUBLIC = Path("site/public")


class Page(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.alternates = {}
        self.headings = 0
        self.cards = []
        self.schemas = []
        self.rows = 0
        self.schema = False
        self.feed(path.read_text(encoding="utf-8"))
        self.close()

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if tag == "html":
            self.language = attrs["lang"]
        elif tag == "link" and attrs.get("rel") == "canonical":
            self.canonical = attrs["href"]
        elif tag == "link" and "hreflang" in attrs:
            self.alternates[attrs["hreflang"]] = attrs["href"]
        elif tag == "a" and "hreflang" in attrs:
            self.switch = attrs["href"]
        elif tag == "a" and "card-link" in attrs.get("class", "").split():
            self.cards.append(attrs["href"])
        elif tag == "tr":
            self.rows += 1
        elif tag == "h1":
            self.headings += 1
        elif tag == "script":
            self.schema = attrs.get("type") == "application/ld+json"

    def handle_data(self, data):
        if self.schema:
            self.schemas.append(json.loads(data))

    def handle_endtag(self, tag):
        if tag == "script":
            self.schema = False


class Site(unittest.TestCase):
    def test_shared_tables(self):
        for topic in ["solar-rates", "scoreboard", "values", "eeg-2027"]:
            with self.subTest(topic=topic):
                page = Page(PUBLIC / "de" / "docs" / topic / "index.html")
                self.assertGreater(page.rows, 0)
                if topic == "scoreboard":
                    self.assertEqual(page.rows, Page(PUBLIC / "docs" / topic / "index.html").rows)

    def test_topic_index(self):
        for folder in (PUBLIC / "docs", PUBLIC / "de" / "docs"):
            page = Page(folder / "index.html")
            collection = page.schemas[0]
            self.assertEqual(collection["@type"], "CollectionPage")
            self.assertEqual(collection["inLanguage"], page.language)
            self.assertEqual(collection["url"], page.canonical)
            items = collection["mainEntity"]["itemListElement"]
            self.assertEqual([(i["position"], i["url"]) for i in items], list(enumerate(page.cards, 1)))
            self.assertCountEqual(page.cards, [Page(p).canonical for p in folder.glob("*/index.html")])

    def test_package_metadata(self):
        package = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]
        for folder in (PUBLIC, PUBLIC / "de"):
            page = Page(folder / "index.html")
            software = next(node for node in page.schemas[0]["@graph"]
                            if node["@type"] == "SoftwareSourceCode")
            self.assertEqual(software["softwareVersion"], package["version"])
            self.assertEqual(software["codeRepository"], package["repository"])
            self.assertIn(package["rust-version"], software["runtimePlatform"])
            self.assertEqual(software["inLanguage"], page.language)

    def test_language_pairs(self):
        sitemap = ElementTree.parse(PUBLIC / "sitemap.xml")
        urls = {node.text for node in sitemap.iterfind(".//{*}loc")}
        root = Page(PUBLIC / "index.html").canonical
        pages = {path.parent.relative_to(PUBLIC) for path in PUBLIC.rglob("index.html")}
        english = {path for path in pages if path.parts[:1] != ("de",)}
        self.assertEqual(pages, english | {Path("de") / path for path in english})
        for path in english:
            suffix = path.as_posix() + "/" if path.parts else ""
            links = {"en": root + suffix, "de": root + "de/" + suffix, "x-default": root + suffix}
            for lang, folder, other in [("en", path, "de"), ("de", "de" / path, "en")]:
                with self.subTest(page=folder):
                    page = Page(PUBLIC / folder / "index.html")
                    self.assertEqual(page.language, lang)
                    self.assertEqual(page.headings, 1)
                    self.assertEqual(page.canonical, links[lang])
                    self.assertIn(page.canonical, urls)
                    self.assertEqual(page.alternates, links)
                    self.assertEqual(page.switch, links[other])
                    self.assertTrue(page.schemas)
                    for schema in page.schemas:
                        self.assertEqual(schema["@context"], "https://schema.org")


if __name__ == "__main__":
    unittest.main()
