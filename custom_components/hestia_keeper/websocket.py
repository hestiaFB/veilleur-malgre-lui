"""The card's and the tab's commands: the weather over the island as it changes, and where it comes from."""
from __future__ import annotations

import voluptuous as vol
from homeassistant.components import websocket_api
from homeassistant.core import callback
from homeassistant.helpers.dispatcher import async_dispatcher_send

from . import sky
from .const import DOMAIN, PLACE, SIGNAL_SETTINGS, WEATHER_ENTITY


def entry_of(hass):
    return next(iter(hass.config_entries.async_entries(DOMAIN)), None)


def options_of(hass) -> dict:
    entry = entry_of(hass)
    return dict(entry.options) if entry else {}


@callback
def async_setup_websocket(hass) -> None:
    for command in (ws_subscribe, ws_settings, ws_set_settings):
        websocket_api.async_register_command(hass, command)


@websocket_api.websocket_command({vol.Required("type"): "hestia_keeper/subscribe", vol.Optional("place"): vol.Any(str, None),
                                  vol.Optional("infos", default=False): bool, vol.Optional("language"): str})
@callback
def ws_subscribe(hass, connection, msg):
    @callback
    def send(view):
        connection.send_message(websocket_api.event_message(msg["id"], view))

    connection.send_result(msg["id"])
    connection.subscriptions[msg["id"]] = sky.follow(hass, lambda: options_of(hass), msg.get("place"), send, msg["infos"], msg.get("language"))


@websocket_api.websocket_command({vol.Required("type"): "hestia_keeper/settings"})
@callback
def ws_settings(hass, connection, msg):
    options = options_of(hass)
    connection.send_result(msg["id"], {
        "place": options.get(PLACE), "weather_entity": options.get(WEATHER_ENTITY), "places": sky.places(hass),
        "entities": [{"entity_id": s.entity_id, "name": s.name}
                     for s in sorted(hass.states.async_all("weather"), key=lambda s: s.name.lower())]})


@websocket_api.websocket_command({vol.Required("type"): "hestia_keeper/set_settings", vol.Optional(PLACE): vol.Any(str, None),
                                  vol.Optional(WEATHER_ENTITY): vol.Any(str, None)})
@websocket_api.require_admin
@callback
def ws_set_settings(hass, connection, msg):
    entry = entry_of(hass)
    if entry is None:
        connection.send_error(msg["id"], websocket_api.ERR_NOT_FOUND, "Veilleur malgré lui n'est pas activé.")
        return
    options = {**entry.options, **{k: msg[k] for k in (PLACE, WEATHER_ENTITY) if k in msg}}
    hass.config_entries.async_update_entry(entry, options={k: v for k, v in options.items() if v})
    async_dispatcher_send(hass, SIGNAL_SETTINGS)
    connection.send_result(msg["id"])
