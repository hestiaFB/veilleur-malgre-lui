"""The weather over the island, under a real Home Assistant and a stand-in for Hestia Weather's interface (version 1)."""
from datetime import timedelta
from pathlib import Path
import sys
import tempfile
from types import SimpleNamespace
import unittest

from homeassistant.config_entries import SIGNAL_CONFIG_ENTRY_CHANGED
from homeassistant.core import HomeAssistant
from homeassistant.helpers import device_registry as dr, entity_registry as er
from homeassistant.helpers.dispatcher import async_dispatcher_send
from homeassistant.util import dt as dt_util
from homeassistant.util.unit_system import US_CUSTOMARY_SYSTEM

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from custom_components.hestia_keeper import panel, sky  # noqa: E402


class Weather:
    """What Hestia Weather publishes (its api.py), with what each test needs in it."""
    version = 1

    def __init__(self, **said):
        self.said = {"sky_now": {"condition": "sunny", "cloud_coverage": None}, "station": {"sensors": {}}, "hourly": [], "lightning": None, **said}
        self.heard, self.bricks = [], []

    def places(self):
        return [{"entry_id": "a", "title": "Maison"}, {"entry_id": "b", "title": "Cabane"}]

    def sky_now(self, entry_id): return self.said["sky_now"]
    def station(self, entry_id): return self.said["station"]
    def hourly(self, entry_id): return self.said["hourly"]
    def lightning(self, entry_id): return self.said["lightning"]

    def add_listener(self, entry_id, update, brick=None):
        self.heard.append(update)
        self.bricks.append((entry_id, brick))
        return lambda: self.heard.remove(update)


class Air(unittest.TestCase):
    def test_the_condition_makes_the_sky(self):
        self.assertEqual(sky.air("snowy")["neige"], 1)
        self.assertEqual(sky.air("fog")["brume"], 1)
        self.assertEqual(sky.air("unavailable"), {**sky.CALM, "prudence": 0})

    def test_the_clouds_measured_refine_a_dry_sky_only(self):
        self.assertEqual(sky.air("partlycloudy", cover=62)["nuages"], .62)
        self.assertEqual(sky.air("rainy", cover=20)["nuages"], 1)
        # A clear sky stays clear, and bright spells always keep a few clouds: as on Hestia Weather's card.
        self.assertEqual([sky.air(c, cover=60) for c in ("sunny", "clear-night")], [sky.air(c) for c in ("sunny", "clear-night")])
        self.assertEqual(sky.air("partlycloudy", cover=2)["nuages"], .2)
        # Cloudy is a full sky, even when the service measures a little less.
        self.assertEqual([sky.air("cloudy", cover=c)["nuages"] for c in (60, 100)], [.95, 1])

    def test_the_rain_measured_never_makes_rain_alone(self):
        self.assertEqual(sky.air("rainy", rain=9)["pluie"], 1.8)
        self.assertEqual(sky.air("rainy", rain=.2)["pluie"], .8)
        self.assertEqual(sky.air("sunny", rain=9)["pluie"], 0)

    def test_the_wind(self):
        self.assertEqual(sky.air("sunny", wind=5)["vent"], 0)
        self.assertEqual(sky.air("sunny", wind=40)["vent"], .5)
        self.assertEqual(sky.air("sunny", wind=120)["vent"], 1)

    def test_the_heat_is_a_step(self):
        self.assertEqual([sky.air("sunny", temperature=t)["chaleur"] for t in (None, -5, 29.9, 30, 41)], [0, 0, 0, 1, 1])

    def test_the_frost_is_a_step_too(self):
        self.assertEqual([sky.air("sunny", temperature=t)["gel"] for t in (None, -5, 0, .1, 41)], [0, 1, 1, 0, 0])


    def test_the_nuances(self):
        self.assertEqual(sky.air("rainy", detail="drizzle", rain=.3), {**sky.air("rainy"), "nuages": .9, "pluie": .3, "bruine": 1})
        # A veil hides nothing, even when the weather service counts it as clouds.
        self.assertEqual((sky.air("partlycloudy", detail="veil", cover=95)["nuages"], sky.air("partlycloudy", detail="veil")["voile"]), (.12, 1))
        ice = sky.air("snowy-rainy", detail="freezing-rain", temperature=1)
        self.assertEqual((ice["neige"], ice["verglas"], ice["gel"]), (0, 1, 1))
        self.assertEqual(sky.air("snowy", detail="something new"), sky.air("snowy"))
        self.assertEqual(sky.air("snowy", detail=""), sky.air("snowy"))

    def test_a_risk_of_storms_is_no_storm(self):
        self.assertEqual(sky.air("lightning")["orage"], 1)
        self.assertEqual(sky.air("lightning", detail="storm-risk")["orage"], 0)
        self.assertEqual(sky.air("lightning", detail="storm-risk", storm=True)["orage"], 1)

    def test_the_game_reads_every_value(self):
        game = (Path(__file__).resolve().parents[1] / "jeu" / "src" / "air.rs").read_text(encoding="utf-8")
        said = {*sky.CALM, *(k for values in (*sky.CONDITIONS.values(), *sky.NUANCES.values()) for k in values)}
        self.assertEqual([k for k in said if f'"{k}" =>' not in game], [])


class Sky(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.hass = HomeAssistant(self.temp.name)
        dr.async_setup(self.hass)
        await dr.async_load(self.hass, load_empty=True)
        await er.async_load(self.hass, load_empty=True)

    async def asyncTearDown(self):
        await self.hass.async_stop()
        self.temp.cleanup()

    def weather(self, **said):
        self.hass.data[sky.API_KEY] = found = Weather(**said)
        return found

    async def test_hestia_weather_first_and_its_station(self):
        self.weather(station={"sensors": {"wind_speed": "sensor.vent"}})
        self.hass.states.async_set("weather.autre", "pouring")
        self.hass.states.async_set("sensor.vent", "11.11", {"unit_of_measurement": "m/s"})
        view = sky.read(self.hass, {})
        self.assertEqual(view["source"], {"kind": "hestia", "name": "Maison", "condition": "sunny"})
        self.assertEqual((view["air"]["pluie"], view["air"]["vent"]), (0, .5))

    async def test_the_nuance_hestia_weather_says(self):
        weather = self.weather(sky_now={"condition": "fog", "cloud_coverage": None, "detail": "patches"})
        self.assertEqual(sky.read(self.hass, {})["air"]["bancs"], 1)
        # An older Hestia Weather says none.
        weather.said["sky_now"].pop("detail")
        self.assertEqual((sky.read(self.hass, {})["air"]["bancs"], sky.read(self.hass, {})["air"]["brume"]), (0, 1))

    async def test_without_an_anemometer_the_wind_of_the_hour(self):
        now = dt_util.utcnow()
        self.weather(hourly=[{"time": (now + timedelta(minutes=m)).isoformat(), "wind_speed": v, "wind_gust": None}
                             for m, v in ((-70, 70), (-10, 40), (50, 70))])
        self.assertEqual(sky.read(self.hass, {})["air"]["vent"], .5)

    async def test_the_heat_from_the_station_the_trusted_value_or_the_hour(self):
        weather = self.weather(station={"sensors": {"temperature": "sensor.dehors"}})
        hot = lambda: sky.read(self.hass, {})["air"]["chaleur"]  # noqa: E731
        self.assertEqual(hot(), 0)
        self.hass.states.async_set("sensor.dehors", "90", {"unit_of_measurement": "°F"})
        self.assertEqual(hot(), 1)
        # The thermometer is in the sun: Hestia Weather takes the excess off.
        weather.station_trust = lambda entry_id: {"temperature": {"now": "corrected", "value": 27.5}}
        self.assertEqual(hot(), 0)
        weather.station_trust = lambda entry_id: {"temperature": {"now": "station"}}
        self.assertEqual(hot(), 1)
        self.hass.states.async_set("sensor.dehors", "14", {"unit_of_measurement": "°F"})
        weather.station_trust = lambda entry_id: None
        self.assertEqual((hot(), sky.read(self.hass, {})["air"]["gel"]), (0, 1))
        self.hass.states.async_set("sensor.dehors", "unavailable")
        self.assertEqual(hot(), 0)
        weather.said["hourly"] = [{"time": (dt_util.utcnow() - timedelta(minutes=5)).isoformat(), "temperature": 33}]
        self.assertEqual(hot(), 1)

    async def test_a_storm_near_and_an_orange_vigilance(self):
        self.weather(lightning={"near": True})
        entity = er.async_get(self.hass).async_get_or_create("sensor", "hestia_weather", "a_vigilance").entity_id
        self.hass.states.async_set(entity, "orange")
        found = sky.read(self.hass, {})["air"]
        self.assertEqual((found["orage"], found["nuages"], found["prudence"]), (1, .9, 1))
        self.hass.states.async_set(entity, "jaune")
        self.assertEqual(sky.read(self.hass, {})["air"]["prudence"], 0)

    async def test_the_place_of_the_card_then_of_the_settings_then_the_first(self):
        self.weather()
        name = lambda options, place=None: sky.read(self.hass, options, place)["source"]["name"]  # noqa: E731
        self.assertEqual([name({}), name({"place": "b"}), name({"place": "b"}, "a"), name({"place": "gone"})],
                         ["Maison", "Cabane", "Maison", "Maison"])

    async def test_without_hestia_weather_any_weather_entity(self):
        self.assertIsNone(sky.read(self.hass, {})["source"])
        self.hass.states.async_set("weather.b", "rainy", {"wind_speed": 40, "wind_speed_unit": "km/h"})
        self.hass.states.async_set("weather.a", "sunny")
        self.assertEqual(sky.read(self.hass, {})["source"]["condition"], "sunny")
        found = sky.read(self.hass, {"weather_entity": "weather.b"})["air"]
        self.assertEqual((found["pluie"], found["vent"], found["chaleur"]), (.8, .5, 0))
        self.hass.states.async_set("weather.a", "sunny", {"temperature": 95, "temperature_unit": "°F"})
        self.assertEqual(sky.read(self.hass, {})["air"]["chaleur"], 1)

    async def test_an_older_hestia_weather_is_left_alone(self):
        self.hass.data[sky.API_KEY] = SimpleNamespace(version=1, places=lambda: [{"entry_id": "a", "title": "Maison"}])
        self.assertIsNone(sky.read(self.hass, {})["source"])

    async def test_the_infos_only_for_the_card_that_shows_them(self):
        weather = self.weather(station={"sensors": {"temperature": "sensor.dehors"}})
        self.hass.states.async_set("sensor.dehors", "5.64", {"unit_of_measurement": "°C"})
        self.assertNotIn("infos", sky.read(self.hass, {}))
        infos = lambda: sky.read(self.hass, {}, None, True)["infos"]  # noqa: E731
        # A Hestia Weather without its summary: what its sensors say, and nothing invented.
        entity = er.async_get(self.hass).async_get_or_create("sensor", "hestia_weather", "a_bulletin").entity_id
        self.hass.states.async_set(entity, "Ce soir…", {"text": "Ce soir et cette nuit, ciel dégagé."})
        self.assertEqual(infos(), {"place": "Maison", "condition": "sunny", "label": None, "icon": None, "temperature": 5.6, "low": None, "high": None,
                                   "unit": "°C", "bulletin": "Ce soir et cette nuit, ciel dégagé.", "season": None})
        # With it: the words, the range and the season of its own banner.
        season = {"label": "C’est l’hiver", "icon": "mdi:snowflake"}
        weather.summary = lambda entry_id, language: {"location": "Phare", "label": "Nuit claire", "icon": "mdi:weather-night", "temperature": 5.5, "low": -.4,
                                            "high": 10.2, "bulletin": "Demain, soleil.", "season": season}
        self.assertEqual(infos(), {"place": "Phare", "condition": "sunny", "label": "Nuit claire", "icon": "mdi:weather-night", "temperature": 5.5,
                                   "low": 0, "high": 10, "unit": "°C", "bulletin": "Demain, soleil.", "season": season})
        # Before its first calculation, it has nothing to sum up yet.
        weather.summary = lambda entry_id, language: None
        self.assertEqual(infos()["bulletin"], "Ce soir et cette nuit, ciel dégagé.")

    async def test_the_infos_in_the_language_of_the_card(self):
        weather, seen, asked = self.weather(), [], []
        listen = weather.add_listener
        # An older Hestia Weather does not know the languages: nothing it would refuse.
        sky.follow(self.hass, dict, None, seen.append, True, "de")()
        weather.summary = lambda entry_id, language: {"label": {"de": "Klare Nacht"}.get(language)}
        weather.add_listener = lambda *a, language=None, **k: asked.append(language) or listen(*a, **k)
        sky.follow(self.hass, dict, None, seen.append, True, "de")()
        sky.follow(self.hass, dict, None, seen.append)()
        self.assertEqual(([v.get("infos", {}).get("label") for v in seen], asked), ([None, "Klare Nacht", None], ["de", None]))

    async def test_the_infos_of_a_weather_entity_in_the_unit_of_the_home(self):
        self.assertIsNone(sky.read(self.hass, {}, None, True)["infos"])
        self.hass.config.units = US_CUSTOMARY_SYSTEM
        self.hass.states.async_set("weather.a", "rainy", {"temperature": 10, "temperature_unit": "°C", "friendly_name": "Ici"})
        found = sky.read(self.hass, {}, None, True)["infos"]
        self.assertEqual((found["place"], found["condition"], found["temperature"], found["unit"]), ("Ici", "rainy", 50, "°F"))

    async def test_the_card_hears_only_changes_and_follows_the_source(self):
        seen = []
        stop = sky.follow(self.hass, dict, None, seen.append)
        self.assertIsNone(seen[-1]["source"])
        # A weather entity appears while Home Assistant starts.
        self.hass.states.async_set("weather.a", "rainy")
        await self.hass.async_block_till_done()
        self.assertEqual(seen[-1]["air"]["pluie"], .8)
        # Then Hestia Weather is ready.
        weather = self.weather()
        async_dispatcher_send(self.hass, SIGNAL_CONFIG_ENTRY_CHANGED, None, SimpleNamespace(domain="hestia_weather"))
        await self.hass.async_block_till_done()
        self.assertEqual((seen[-1]["source"]["kind"], weather.bricks), ("hestia", [("a", "hestia_keeper")]))
        count = len(seen)
        weather.heard[0]()
        self.assertEqual(len(seen), count)
        weather.said["sky_now"] = {"condition": "snowy", "cloud_coverage": None}
        weather.heard[0]()
        self.assertEqual((len(seen), seen[-1]["air"]["neige"]), (count + 1, 1))
        stop()
        self.assertEqual(weather.heard, [])

    async def test_the_hub_says_where_the_weather_comes_from(self):
        entry = SimpleNamespace(options={})
        self.hass.config_entries = SimpleNamespace(async_entries=lambda domain: [entry])
        self.assertEqual((await panel.keeper_status(self.hass))["level"], "action")
        self.weather()
        self.assertEqual((await panel.keeper_status(self.hass, "en-GB"))["summary"], "On the island, the weather of Maison.")
        self.hass.config_entries = SimpleNamespace(async_entries=lambda domain: [])
        self.assertEqual((await panel.keeper_status(self.hass, "fr"))["summary"], "Pas encore activé.")


if __name__ == "__main__":
    unittest.main()
