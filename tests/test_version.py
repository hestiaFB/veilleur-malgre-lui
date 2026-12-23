"""The same version everywhere: Home Assistant, the card and the tab each carry it."""
import json
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]


class Version(unittest.TestCase):
    def test_one_version(self):
        read = lambda path: json.loads((ROOT / path).read_text(encoding="utf-8"))["version"]  # noqa: E731
        version = read("custom_components/hestia_keeper/manifest.json")
        for path in ("card/package.json", "card/package-lock.json", "frontend/package.json", "frontend/package-lock.json"):
            self.assertEqual(read(path), version, path)
        self.assertRegex((ROOT / "CHANGELOG.md").read_text(encoding="utf-8"), rf"(?m)^## {version} — ")


if __name__ == "__main__":
    unittest.main()
