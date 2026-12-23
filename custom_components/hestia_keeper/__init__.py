"""Veilleur malgré lui: a grumpy lighthouse keeper and his small disasters, under the real weather of the home.

A Hestia-FB brick: a card, a tab of the shared panel, and the weather of Hestia Weather. It reads, and commands nothing.
"""
from homeassistant.helpers import config_validation as cv

from .const import DOMAIN
from .panel import CARD_URL, async_setup_panel
from .socle import async_remove_card
from .websocket import async_setup_websocket

CONFIG_SCHEMA = cv.config_entry_only_config_schema(DOMAIN)


async def async_setup(hass, config):
    async_setup_websocket(hass)
    await async_setup_panel(hass)
    return True


async def async_setup_entry(hass, entry):
    await async_setup_panel(hass)
    return True


async def async_unload_entry(hass, entry):
    return True


async def async_remove_entry(hass, entry):
    await async_remove_card(hass, CARD_URL)
