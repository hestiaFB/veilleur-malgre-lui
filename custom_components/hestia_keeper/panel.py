"""The « Veilleur » tab of the shared Hestia-FB panel (socle.py) and the card: one installation, nothing to declare by hand."""
import hashlib
from pathlib import Path

from aiohttp import web
from homeassistant.components.http import HomeAssistantView, StaticPathConfig

from . import sky
from .const import DOMAIN, VERSION
from .socle import async_register_brick, async_register_card
from .websocket import entry_of, options_of

FRONTEND = Path(__file__).parent / "frontend"
ASSETS = "/hestia_keeper-assets"
CARD_FILE = "hestia-keeper-card.js"
CARD_URL = f"{ASSETS}/{CARD_FILE}"
MENU = [["", "Vue d’ensemble", "home"], ["reglages", "Réglages", "settings"], ["a-propos", "À propos", "info"]]
# What the hub's home page says of the brick, in Home Assistant's language.
STATUS = {
    "fr": ("Pas encore activé.", "Sur l’île, le temps de {name}.", "Aucune météo trouvée : ciel calme sur l’île.",
           "Installez Hestia Weather, ou une intégration météo."),
    "en": ("Not enabled yet.", "On the island, the weather of {name}.", "No weather found: calm sky over the island.",
           "Install Hestia Weather, or any weather integration."),
    "de": ("Noch nicht aktiviert.", "Auf der Insel: das Wetter von {name}.", "Kein Wetter gefunden: ruhiger Himmel über der Insel.",
           "Installieren Sie Hestia Weather oder eine Wetter-Integration."),
}


class _LiveCardView(HomeAssistantView):
    """A beta's card at its usual address, always checked again by the browser: a beta is rebuilt often."""
    url = CARD_URL
    name = "hestia_keeper:live_card"
    requires_auth = False

    async def get(self, request):
        return web.FileResponse(FRONTEND / CARD_FILE, headers={"Cache-Control": "no-cache"})


def _fingerprint(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()[:8]


async def async_setup_panel(hass):
    if not hass.http or not hasattr(hass.http, "async_register_static_paths"):
        return  # Isolated tests and headless setups have no frontend.
    if not hass.data.get(DOMAIN + "_panel_asset"):
        hass.data[DOMAIN + "_panel_asset"] = True
        beta = "b" in VERSION
        if beta:
            hass.http.register_view(_LiveCardView())
        await hass.http.async_register_static_paths([StaticPathConfig(ASSETS, str(FRONTEND), not beta)])
    stamp = await hass.async_add_executor_job(_fingerprint, FRONTEND / CARD_FILE)
    # The card comes back too when the brick is removed, then added again without a restart.
    await async_register_card(hass, CARD_URL, f"{VERSION}-{stamp}")
    await async_register_brick(hass, {
        "domain": DOMAIN, "name": "Veilleur malgré lui", "slug": "veilleur", "tab": "Veilleur", "version": VERSION,
        "icon": "mdi:lighthouse-on", "navigation": 3, "menu": MENU,
        "module_url": f"{ASSETS}/panel.js?v={VERSION}", "element": "hestia-keeper-setup", "status": keeper_status,
    }, f"{ASSETS}/hestia-socle.js?v={VERSION}")


async def keeper_status(hass, lang=None):
    off, on, calm, install = STATUS.get((lang or "fr").split("-")[0], STATUS["en"])
    if entry_of(hass) is None:
        return {"level": "action", "summary": off, "details": [], "links": []}
    source = sky.read(hass, options_of(hass))["source"]
    if source is None:
        return {"level": "action", "summary": calm, "details": [install], "links": []}
    return {"level": "ok", "summary": on.format(name=source["name"]), "details": [], "links": []}
