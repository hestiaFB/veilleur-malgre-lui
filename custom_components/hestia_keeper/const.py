"""Names shared by the brick's files."""
import json
from pathlib import Path

DOMAIN = "hestia_keeper"
VERSION = json.loads((Path(__file__).parent / "manifest.json").read_text(encoding="utf-8"))["version"]
# The entry's options: the Hestia Weather place, or the weather entity read without Hestia Weather. Empty: the first found.
PLACE, WEATHER_ENTITY = "place", "weather_entity"
SIGNAL_SETTINGS = f"{DOMAIN}_settings"
