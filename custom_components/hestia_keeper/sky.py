"""The weather over the island, from what is observed at home now. A forecast or a mere risk never changes the sky.

Hestia Weather is read through its published interface only (`hass.data["hestia_weather_api"]`, version 1) and its
entities by their stable unique id. Without it, any weather entity of Home Assistant does.
"""
from __future__ import annotations

import math

from homeassistant.config_entries import SIGNAL_CONFIG_ENTRY_CHANGED
from homeassistant.core import callback
from homeassistant.helpers import entity_registry as er
from homeassistant.helpers.dispatcher import async_dispatcher_connect
from homeassistant.helpers.event import async_track_state_added_domain, async_track_state_change_event
from homeassistant.util import dt as dt_util
from homeassistant.util.unit_conversion import SpeedConverter, TemperatureConverter

from .const import DOMAIN, PLACE, SIGNAL_SETTINGS, WEATHER_ENTITY

WEATHER = "hestia_weather"
API_KEY = "hestia_weather_api"
API_VERSION = 1

# What each Home Assistant condition looks like on the island: 0 (none) to 1 (a lot), rain up to 2. The names are the game's.
CONDITIONS = {
    "clear-night": {"nuages": .08}, "sunny": {"nuages": .08}, "partlycloudy": {"nuages": .4}, "cloudy": {"nuages": .95},
    "exceptional": {"nuages": .6}, "fog": {"nuages": 0, "brume": 1}, "rainy": {"nuages": 1, "pluie": .8},
    "pouring": {"nuages": 1, "pluie": 1.8}, "lightning": {"nuages": 1, "orage": 1},
    "lightning-rainy": {"nuages": 1, "pluie": 1.2, "orage": 1}, "hail": {"nuages": 1, "grele": 1, "pluie": .3},
    "snowy": {"nuages": .9, "neige": 1}, "snowy-rainy": {"nuages": 1, "neige": .5, "pluie": .5},
    "windy": {"nuages": .2, "vent": .8}, "windy-variant": {"nuages": .95, "vent": .8},
}
# Hestia Weather's nuance of the condition (`detail`, from its 4.7.0): what it changes on the island. An older one says none,
# and an unknown one changes nothing. « A risk of storms » is no storm: dark clouds, never a bolt.
NUANCES = {
    "few": {"nuages": .2}, "veil": {"nuages": .12, "voile": 1}, "overcast": {"nuages": 1},
    "mist": {"brume": .55}, "patches": {"brume": .22, "bancs": 1}, "dense": {"brume": 1.5}, "freezing-fog": {"brume": .85, "gel": 1},
    "drizzle": {"nuages": .9, "pluie": .3, "bruine": 1}, "showers-light": {"nuages": .6, "pluie": .4}, "showers": {"nuages": .75, "pluie": .9},
    "sleet-showers": {"nuages": .75}, "freezing-rain": {"neige": 0, "pluie": .6, "verglas": 1, "gel": 1},
    "flurries": {"nuages": .8, "neige": .15}, "snow-showers": {"nuages": .7, "neige": .8}, "heavy-snow": {"nuages": 1, "neige": 2},
    "storm-risk": {"nuages": .85, "orage": 0}, "storm-hail": {"grele": .9}, "storm-showers": {"nuages": .85},
}
# The clouds measured only refine these: under rain or snow the sky stays covered.
DRY = ("partlycloudy", "cloudy")
CALM = {"nuages": .3, "pluie": 0, "neige": 0, "grele": 0, "brume": 0, "vent": 0, "orage": 0, "chaleur": 0, "gel": 0,
        "voile": 0, "bancs": 0, "bruine": 0, "verglas": 0}
# From here on, in °C, he suffers; from there down, the island freezes. Steps, not scales: the card hears nothing of
# each tenth of a degree.
HOT = 30
FREEZING = 0


def air(condition, *, detail=None, cover=None, wind=None, gust=None, rain=None, temperature=None, storm=False, alert=False) -> dict:
    """The island's air. `cover` in %, `wind` and `gust` in km/h, `rain` in mm/h, `temperature` in °C; None when unknown."""
    nuance = NUANCES.get(detail, {})
    a = {**CALM, **CONDITIONS.get(condition, {}), **nuance}
    # A thin veil counts as clouds for the weather service: it must not hide the sky it only blurs. Hestia Weather draws no
    # cloud under a veil or in a clear sky, whatever the cover says, always some otherwise, and a full sky of them when it
    # says cloudy: the island shows the same.
    if condition in DRY and cover is not None and detail != "veil":
        a["nuages"] = max(.95 if condition == "cloudy" else .2, cover / 100)
    # A breeze already ruffles the sea; from 70 km/h it blows a gale.
    a["vent"] = max(a["vent"], min(1, max(0, (max(wind or 0, (gust or 0) * .7) - 10) / 60)))
    if a["pluie"] and rain and not a["bruine"]:
        a["pluie"] = max(a["pluie"], min(1.8, .4 + rain / 6))
    if storm:
        a["orage"], a["nuages"] = 1, max(a["nuages"], .9)
    a["chaleur"] = int(temperature is not None and temperature >= HOT)
    a["gel"] = int(bool(nuance.get("gel")) or temperature is not None and temperature <= FREEZING)
    # Orange or red vigilance: no joke about the danger.
    a["prudence"] = int(alert)
    return {k: round(v, 2) for k, v in a.items()}


def api(hass):
    """Hestia Weather's interface, when it is installed and says the sky."""
    link = hass.data.get(API_KEY)
    return link if getattr(link, "version", None) == API_VERSION and hasattr(link, "sky_now") else None


def places(hass) -> list[dict]:
    link = api(hass)
    return link.places() if link else []


def _finite(value):
    try:
        value = float(value)
    except (TypeError, ValueError):
        return None
    return value if math.isfinite(value) else None


def _speed(value, unit):
    value = _finite(value)
    if value is None or unit not in SpeedConverter.VALID_UNITS:
        return value
    return SpeedConverter.convert(value, unit, "km/h")


def _celsius(value, unit):
    value = _finite(value)
    if value is None or unit not in TemperatureConverter.VALID_UNITS:
        return value
    return TemperatureConverter.convert(value, unit, "°C")


def _source(hass, options, place=None):
    """Where the weather comes from: (« hestia », a place), (« entity », a weather entity) or None."""
    if found := places(hass):
        wanted = place or options.get(PLACE)
        return "hestia", next((p for p in found if p["entry_id"] == wanted), found[0])
    entity = options.get(WEATHER_ENTITY)
    if not entity or hass.states.get(entity) is None:
        entity = next(iter(sorted(hass.states.async_entity_ids("weather"))), None)
    return ("entity", entity) if entity else None


def _from_hestia(hass, link, entry_id):
    """Hestia Weather's (condition, air, temperature in °C)."""
    sky = link.sky_now(entry_id) or {}
    sensors = (link.station(entry_id) or {}).get("sensors", {})

    def measured(role):
        state = hass.states.get(sensors.get(role, ""))
        return (state.state, state.attributes.get("unit_of_measurement")) if state else (None, None)

    wind, gust = _speed(*measured("wind_speed")), _speed(*measured("wind_gust"))
    # A thermometer in the sun reads too high: Hestia Weather then says the value to trust instead.
    trust = link.station_trust(entry_id) if hasattr(link, "station_trust") else None
    temperature = _finite(((trust or {}).get("temperature") or {}).get("value"))
    if temperature is None:
        temperature = _celsius(*measured("temperature"))
    if (wind is None and gust is None) or temperature is None:
        # No anemometer or no thermometer: what the forecast gives for the hour under way.
        now = dt_util.utcnow()
        hour = next((h for h in link.hourly(entry_id)
                     if (at := dt_util.parse_datetime(h["time"])) and 0 <= (now - at).total_seconds() < 3600), {})
        if wind is None and gust is None:
            wind, gust = hour.get("wind_speed"), hour.get("wind_gust")
        if temperature is None:
            temperature = _finite(hour.get("temperature"))
    rate, unit = measured("rain_rate")
    rate = _finite(rate)
    if rate is not None and unit == "in/h":
        rate *= 25.4
    vigilance = _said(hass, entry_id, "vigilance")
    return sky.get("condition"), air(
        sky.get("condition"), detail=sky.get("detail") or "", cover=sky.get("cloud_coverage"), wind=wind, gust=gust, rain=rate, temperature=temperature,
        storm=bool((link.lightning(entry_id) or {}).get("near")),
        alert=vigilance is not None and vigilance.state in ("orange", "rouge")), temperature


def _said(hass, entry_id, key):
    """The state of one of Hestia Weather's sensors, by its stable unique id; None when it is off or gone."""
    entity = er.async_get(hass).async_get_entity_id("sensor", WEATHER, f"{entry_id}_{key}")
    return hass.states.get(entity) if entity else None


def _infos(hass, name, condition, temperature, said=None) -> dict:
    """The words and figures written over the scene, in the home's own unit. `said`: Hestia Weather's own summary, in °C."""
    said = said or {}
    unit = hass.config.units.temperature_unit

    def degrees(value, digits):
        value = _finite(value)
        return None if value is None else round(TemperatureConverter.convert(value, "°C", unit), digits) + 0  # never « −0 »

    own = _finite(said.get("temperature"))
    return {"place": said.get("location") or name, "condition": condition, "label": said.get("label"), "icon": said.get("icon"),
            "temperature": degrees(temperature if own is None else own, 1), "low": degrees(said.get("low"), 0),
            "high": degrees(said.get("high"), 0), "unit": unit, "bulletin": said.get("bulletin"), "season": said.get("season")}


def _hestia_infos(hass, link, place, condition, temperature, language) -> dict:
    entry_id = place["entry_id"]
    said = link.summary(entry_id, language) if hasattr(link, "summary") else None
    if said is None:
        # An older Hestia Weather, or one still writing in this language: the bulletin from its sensor, and neither the day's range nor the season.
        bulletin = _said(hass, entry_id, "bulletin")
        said = {"bulletin": bulletin.attributes.get("text")} if bulletin else {}
    return _infos(hass, place["title"], condition, temperature, said)


def read(hass, options, place=None, infos=False, language=None) -> dict:
    """What a card needs: the island's `air`, and the `source` it comes from (None: a calm sky, no weather found).

    With `infos`, also what is written over the scene: they change more often than the sky, so only a card showing them asks,
    in its own `language`.
    """
    source = _source(hass, options, place)
    if source is None:
        return {"air": air(None), "source": None, **({"infos": None} if infos else {})}
    kind, target = source
    if kind == "hestia":
        link = api(hass)
        condition, found, temperature = _from_hestia(hass, link, target["entry_id"])
        return {"air": found, "source": {"kind": kind, "name": target["title"], "condition": condition},
                **({"infos": _hestia_infos(hass, link, target, condition, temperature, language)} if infos else {})}
    state = hass.states.get(target)
    a, unit = state.attributes, state.attributes.get("wind_speed_unit")
    condition = state.state if state.state in CONDITIONS else None
    temperature = _celsius(a.get("temperature"), a.get("temperature_unit"))
    return {"air": air(state.state, cover=_finite(a.get("cloud_coverage")), wind=_speed(a.get("wind_speed"), unit),
                       gust=_speed(a.get("wind_gust_speed"), unit), temperature=temperature),
            "source": {"kind": kind, "name": state.name, "condition": condition},
            **({"infos": _infos(hass, state.name, condition, temperature)} if infos else {})}


@callback
def follow(hass, options, place, send, infos=False, language=None):
    """Calls `send(view)` now, then each time the island's weather changes. `options()` gives the entry's options.

    Listens only while a card does: nothing runs when nobody looks. Returns what stops it.
    """
    stops, last = [], None

    @callback
    def update(*_):
        nonlocal last
        view = read(hass, options(), place, infos, language)
        if view != last:
            last = view
            send(view)

    @callback
    def unwire():
        while stops:
            stops.pop()()

    @callback
    def wire(*_):
        unwire()
        source = _source(hass, options(), place)
        if source is None:
            stops.append(async_track_state_added_domain(hass, "weather", wire))
        elif source[0] == "hestia":
            link = api(hass)
            # Its words are only kept ready in the languages somebody follows; an older one does not know the parameter.
            spoken = {"language": language} if infos and language and hasattr(link, "summary") else {}
            stops.append(link.add_listener(source[1]["entry_id"], update, brick=DOMAIN, **spoken))
        else:
            stops.append(async_track_state_change_event(hass, source[1], update))
        update()

    @callback
    def entry_changed(_change, entry):
        # Hestia Weather loaded, reloaded or removed: its former listener is gone with it.
        if entry.domain == WEATHER:
            wire()

    always = [async_dispatcher_connect(hass, SIGNAL_CONFIG_ENTRY_CHANGED, entry_changed),
              async_dispatcher_connect(hass, SIGNAL_SETTINGS, wire)]
    wire()

    @callback
    def stop():
        unwire()
        while always:
            always.pop()()
    return stop
