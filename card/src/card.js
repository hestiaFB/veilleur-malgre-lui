/**
 * The keeper's card: a small lighthouse story under the real weather of the home, by day as by night.
 *
 * The game runs in an iframe (veilleur.html, served by the integration): it owns its whole page. This element asks the integration for the
 * weather over the island, hands it on, and pauses the game when nobody can see it. It never calls a service.
 */
const PAGE = "/hestia_keeper-assets/veilleur.html";
/** Where the small heart leads: the page to encourage the author. */
const SPONSOR = "https://github.com/sponsors/hestiaFB";

const TEXTS = {
  fr: {
    name: "Veilleur malgré lui", description: "Un gardien de phare ronchon et ses petites catastrophes, sous la vraie météo de la maison, de jour comme de nuit.",
    place: "Lieu Hestia Weather", place_help: "Vide : celui choisi sur la page du Veilleur, dans Hestia-FB.",
    duration: "Durée d'une scénette", duration_help: "Il ne va pas plus vite : il lui arrive plus ou moins de choses.",
    shape: "Format", wide: "Panoramique (2:1)", screen: "Écran (toute la place)", photo: "Photo (4:3)", square: "Carré",
    quality: "Fluidité", smooth: "Fluide (60 images par seconde)", balanced: "Équilibrée (30 images par seconde)", light: "Économe, pour une tablette modeste",
    infos: "Météo au-dessus de la scène", infos_help: "L'heure, le bulletin du jour et le temps du moment, comme en haut de la carte complète de Hestia Weather.",
    glass_effect: "Effet verre dépoli", glass_effect_help: "Dans le cadre « En ce moment », la scène se devine à travers, floutée. Le flou demande beaucoup de ressources : à couper sur un appareil lent.",
    bulletin: "Bulletin du jour", now: "En ce moment", outside: "Température dehors",
    thanks: "Soutenir le projet", full: "Plein écran", leave: "Quitter le plein écran", play: "Lancer l'histoire", failed: "Le gardien n'a pas pu démarrer ici. Il lui faut un navigateur récent, avec WebGL.",
    missing: "Le fichier du jeu est introuvable, ou trop long à charger.",
  },
  en: {
    name: "The Reluctant Keeper", description: "A grumpy lighthouse keeper and his small disasters, under the real weather of your home, day and night.",
    place: "Hestia Weather place", place_help: "Empty: the one chosen on the keeper’s page, in Hestia-FB.",
    duration: "Length of a sketch", duration_help: "He does not move faster: more or fewer things happen to him.",
    shape: "Shape", wide: "Panoramic (2:1)", screen: "Screen (all the room)", photo: "Photo (4:3)", square: "Square",
    quality: "Smoothness", smooth: "Smooth (60 frames per second)", balanced: "Balanced (30 frames per second)", light: "Light, for a modest tablet",
    infos: "Weather above the scene", infos_help: "The time, today’s bulletin and the weather now, as at the top of Hestia Weather’s full card.",
    glass_effect: "Frosted glass effect", glass_effect_help: "In the “Now” frame, the scene shows through, blurred. The blur takes a lot of power: switch it off on a slow device.",
    bulletin: "Today’s bulletin", now: "Now", outside: "Temperature outside",
    thanks: "Support the project", full: "Full screen", leave: "Exit full screen", play: "Start the story", failed: "The keeper could not start here. He needs a recent browser with WebGL.",
    missing: "The game file cannot be found, or takes too long to load.",
  },
  de: {
    name: "Leuchtturmwärter wider Willen", description: "Ein mürrischer Leuchtturmwärter und seine kleinen Katastrophen, unter dem echten Wetter Ihres Zuhauses, bei Tag und Nacht.",
    place: "Ort von Hestia Weather", place_help: "Leer: der auf der Seite des Wärters in Hestia-FB gewählte Ort.",
    duration: "Dauer einer Szene", duration_help: "Er wird nicht schneller: Ihm passiert mehr oder weniger.",
    shape: "Format", wide: "Panorama (2:1)", screen: "Bildschirm (ganzer Platz)", photo: "Foto (4:3)", square: "Quadratisch",
    quality: "Bildrate", smooth: "Flüssig (60 Bilder pro Sekunde)", balanced: "Ausgewogen (30 Bilder pro Sekunde)", light: "Sparsam, für ein schwächeres Tablet",
    infos: "Wetter über der Szene", infos_help: "Uhrzeit, Bericht des Tages und das Wetter jetzt, wie oben auf der vollständigen Karte von Hestia Weather.",
    glass_effect: "Milchglas-Effekt", glass_effect_help: "Im Rahmen „Aktuell“ scheint die Szene verschwommen durch. Die Unschärfe braucht viel Leistung: auf einem langsamen Gerät ausschalten.",
    bulletin: "Bericht des Tages", now: "Aktuell", outside: "Außentemperatur",
    thanks: "Das Projekt unterstützen", full: "Vollbild", leave: "Vollbild beenden", play: "Geschichte starten", failed: "Der Wärter konnte hier nicht starten. Er braucht einen aktuellen Browser mit WebGL.",
    missing: "Die Spieldatei fehlt oder lädt zu lange.",
  },
};
const speech = (hass) => hass?.locale?.language ?? hass?.language ?? navigator.language ?? "en";
const texts = (hass) => TEXTS[speech(hass).slice(0, 2)] ?? TEXTS.en;

/** Width over height. « screen » is the only one that gives its shape up to fill the room it has. */
const SHAPES = { wide: 2, screen: 16 / 9, photo: 4 / 3, square: 1 };
/** Frames per second, pixels per point at least, and pixels a small picture may use to be as sharp as the screen allows. */
const QUALITIES = { smooth: { cadence: 60, finesse: 2, budget: 2.2e6 }, balanced: { cadence: 30, finesse: 1.5, budget: 1.4e6 }, light: { cadence: 20, finesse: 1, budget: .8e6 } };
const DEFAULTS = { duration: 3, shape: "screen", quality: "balanced", infos: false, glass_effect: false };
/** Home Assistant's conditions whose icon does not carry their name. */
const ICONS = { "clear-night": "night", partlycloudy: "partly-cloudy", exceptional: "cloudy-alert" };

/** The largest picture of a shape in the room it has. Without a height from the dashboard, it stays shorter than the window. */
export function fitted(ratio, width, height, window) {
  const room = height > 1 ? height : Math.max(240, window - 104), w = Math.min(width, room * ratio), h = w / ratio;
  return { width: Math.round(w), height: Math.round(h), above: height > 1 ? Math.max(0, Math.round((height - h) / 2)) : 0 };
}

const between = (v, min, max) => Math.min(max, Math.max(min, v));

/** « pluie 0.5,vent 1 », as the game reads it. No line break: Home Assistant refuses them in an address. */
export function message(air, home, duration) {
  const values = { ...air, duree: between(Number(duration) || DEFAULTS.duration, 1, 5) * 60 };
  // Rounded to the degree tenth: enough for the sun, and nothing more precise leaves the card.
  for (const k of ["latitude", "longitude"]) if (Number.isFinite(home?.[k])) values[k] = home[k].toFixed(1);
  return Object.entries(values).map(([k, v]) => `${k} ${v}`).join(",");
}

/** What is written over the scene, from the integration's `infos`, in the words and figures of the home. */
export function headline(infos, hass, now = new Date()) {
  const { time_format, time_zone } = hass?.locale ?? {}, lang = speech(hass);
  const zone = time_zone === "server" ? hass.config?.time_zone : undefined, date = (o) => new Intl.DateTimeFormat(lang, { timeZone: zone, ...o }).format(now);
  const number = (v, digits) => new Intl.NumberFormat(lang, { maximumFractionDigits: digits }).format(v).replace("-", "−");
  const day = date({ weekday: "long", day: "numeric", month: "long" }), known = (v) => v !== null && v !== undefined;
  return {
    place: infos.place ?? "", date: day[0].toUpperCase() + day.slice(1),
    time: date({ hour: "2-digit", minute: "2-digit", ...({ 12: { hour12: true }, 24: { hour12: false, hourCycle: "h23" } }[time_format] ?? {}) }),
    words: infos.label ?? (infos.condition && hass?.localize?.(`component.weather.entity_component._.state.${infos.condition}`)) ?? "",
    icon: infos.icon ?? (infos.condition ? `mdi:weather-${ICONS[infos.condition] ?? infos.condition}` : ""),
    temperature: known(infos.temperature) ? number(infos.temperature, 1) : "", unit: infos.unit ?? "°C",
    range: known(infos.low) && known(infos.high) ? `${number(infos.low, 0)} – ${number(infos.high, 0)}°` : "",
    // A figure is never cut from its unit at the end of a line.
    bulletin: (infos.bulletin ?? "").replace(/(\d) (°C|°F|km\/h|mm|%|hPa)/g, "$1\u00a0$2"), season: infos.season?.label ?? "", seasonIcon: infos.season?.icon ?? "",
  };
}

/** The game's scenes, one by line: « name, title, shelf, number, events », in the order of the scripts. Each event says the weather it needs, or « - ». */
export const shelves = (text) => text.split("\n").filter(Boolean).map((l) => {
  const [name, title, shelf, number, events] = l.split("\t");
  return { name, title, shelf: Number(shelf), number: Number(number), events: events ? events.split(",").map((w) => (w === "-" ? null : w)) : [] };
});
/** What is playing: `state` 0 nothing for a moment, 1 a scene, 2 the curtain. */
export function nowPlaying(text) {
  const [state, name, title, shelf, number, event, step, steps, doing, taps, tapped] = text.split("\t");
  return { state: Number(state), name, title, shelf: Number(shelf), number: Number(number), event: Number(event), step: Number(step), steps: Number(steps), doing, taps: Number(taps), tapped };
}

const STYLE = `
  :host { display: block; height: 100% }
  ha-card { display: block; position: relative; overflow: hidden; height: 100%; min-height: 120px; border: 0; background: #5a5a90 }
  /* Full width on a large screen, the shape alone would be taller than the window. A height given by the dashboard wins. */
  .stage { position: relative; width: 100%; height: 100%; min-height: 100%; max-height: max(240px, 100vh - 104px); aspect-ratio: var(--shape) }
  iframe { position: absolute; inset: 0; width: 100%; height: 100%; border: 0; display: block; color-scheme: normal }
  .over { position: absolute; inset: 0; display: grid; place-content: center; padding: 16px; text-align: center; color: #fff6e4; background: #14131f99 }
  .over[hidden] { display: none }
  .over p { margin: 0; font-size: var(--ha-font-size-m, 14px); line-height: 1.4 }
  .stage.full { position: fixed; inset: 0; width: 100%; height: 100%; min-height: 0; max-height: none; aspect-ratio: auto; margin: 0; padding: 0; border: 0; background: #14131f; overflow: hidden; z-index: 9999 }
  /* The weather over the scene, as the banner of Hestia Weather's full card: white letters on a night-blue shade with no edge.
     Everything follows the size of the picture, in the dashboard as in full screen; a tap goes through to the game. */
  .infos { position: absolute; inset: 0; container-type: size; pointer-events: none; color: #fff; font-family: "Manrope Veilleur", var(--ha-font-family-body, sans-serif); text-shadow: 0 1px 2px rgb(8 12 24 / .5), 0 0 6px rgb(8 12 24 / .6), 0 0 16px rgb(8 12 24 / .6) }
  .infos[hidden], .infos [hidden] { display: none !important }
  /* In full screen the letters keep clear of the camera and the rounded corners; the shade and the glass still reach the edge of the screen. */
  .infos { --top: 0px; --right: 0px; --left: 0px }
  .full .infos { --top: env(safe-area-inset-top, 0px); --right: env(safe-area-inset-right, 0px); --left: env(safe-area-inset-left, 0px); inset: var(--top) var(--right) env(safe-area-inset-bottom, 0px) var(--left) }
  .bar { --u: clamp(12px, 1.9cqmin, 36px); font-size: var(--u); display: grid; grid-template: "head season now" auto "time time now" auto "told told now" 1fr / minmax(0, 1fr) auto auto; gap: .4em 1.4em; padding: 1.25em 1.6em 3.5em; position: relative; isolation: isolate }
  /* The shade fades out well under the last line: never an edge across the sky. */
  .bar::before { content: ""; position: absolute; z-index: -1; inset: calc(-1 * var(--top)) calc(-1 * var(--right)) -40% calc(-1 * var(--left)); background: radial-gradient(ellipse 72% 100% at 0 0, rgb(12 17 32 / .62), rgb(12 17 32 / .56) 25%, rgb(12 17 32 / .42) 50%, rgb(12 17 32 / .14) 80%, transparent) }
  .bar p, .bar h2 { margin: 0 }
  .head { grid-area: head; display: flex; flex-wrap: wrap; align-items: baseline; gap: 0 .7em; min-width: 0; line-height: 1.4 }
  .head h2 { font-size: 1.3em; font-weight: 700; letter-spacing: -.02em }
  .time { grid-area: time; font-size: 4em; font-weight: 300; line-height: 1; letter-spacing: -.02em; font-variant-numeric: tabular-nums }
  .kicker { font-size: .8em; font-weight: 650; letter-spacing: .08em; text-transform: uppercase }
  .told { grid-area: told; min-width: 0; margin-top: .5em }
  .text { max-width: 46ch; margin-top: .45em !important; font-weight: 500; line-height: 1.5; text-wrap: pretty }
  .season { grid-area: season; align-self: start; display: flex; align-items: center; gap: .4em; padding: .3em .8em; border-radius: 99px; background: rgb(12 17 32 / .45); font-size: .92em; font-weight: 500 }
  .now { grid-area: now; align-self: start; display: grid; justify-items: end; margin-top: calc(-1.25em - var(--top)); padding: calc(1em + var(--top)) 1em .9em 1.2em; border: 1px solid rgb(255 255 255 / .16); border-top: 0; border-radius: 0 0 16px 16px; background: rgb(12 17 32 / .5) }
  /* The charter's frosted glass, as in Hestia Weather. Off unless asked for: the scene moves behind it, so the blur is drawn again at every frame. */
  .glass .now { background: rgb(12 17 32 / .42); -webkit-backdrop-filter: blur(14px) saturate(1.6); backdrop-filter: blur(14px) saturate(1.6) }
  .words { display: flex; align-items: center; gap: .4em; margin-top: .35em !important; max-width: 11em; text-wrap: balance; font-weight: 600; line-height: 1.3; text-align: right }
  .degrees { display: grid; justify-items: center; padding-right: 1.5em }
  .value { position: relative; font-size: 3.6em; font-weight: 300; line-height: 1.1; letter-spacing: -.05em; font-variant-numeric: tabular-nums }
  .value sup { position: absolute; left: 100%; top: .35em; margin-left: .2em; font-size: .28em; font-weight: 500; line-height: 1; letter-spacing: 0 }
  .range { font-size: .92em; font-weight: 500; font-variant-numeric: tabular-nums; white-space: nowrap }
  /* Upright, there is sky to spare: larger letters, and the bulletin across the whole width. */
  @container (max-aspect-ratio: 4/5) { .bar { --u: clamp(13px, 3.7cqw, 26px); grid-template: "head now" auto "time now" 1fr "told told" auto "season season" auto / minmax(0, 1fr) auto }
    .bar::before { background: linear-gradient(rgb(12 17 32 / .6), rgb(12 17 32 / .45) 60%, transparent) }
    .head { display: block } .season { justify-self: start; margin-top: .6em } }
  /* In a small card the story comes first: the time and the figures only. */
  @container (max-height: 300px) { .bar { --u: 12px; padding: .8em 1em 2em } .now { margin-top: calc(-.8em - var(--top)); padding: calc(.7em + var(--top)) .8em .6em .9em } .time { font-size: 2.6em } .value { font-size: 2.5em } .value sup { font-size: .4em } .told, .season, .now .kicker { display: none } .words { margin-top: 0 !important } }
  .infos ha-icon { --mdc-icon-size: 1.25em; display: inline-flex }
  .size, .heart { position: absolute; bottom: 6px; display: grid; place-content: center; width: 44px; height: 44px; min-height: 0; padding: 0; background: none; color: #fff; transition: opacity .3s }
  .size { right: 6px }
  .heart { left: 6px; color: #ff9aa8; border-radius: 999px }
  .size svg, .heart svg { box-sizing: border-box; width: 32px; height: 32px; padding: 6px; border-radius: 50%; background: #14131f73; fill: currentColor }
  .full :is(.size, .heart) { bottom: calc(10px + env(safe-area-inset-bottom, 0px)) }
  .full .size { right: calc(10px + env(safe-area-inset-right, 0px)) }
  .full .heart { left: calc(10px + env(safe-area-inset-left, 0px)) }
  .full.calm :is(.size, .heart):not(:focus-visible) { opacity: 0 }
  /* Out of sight, the heart cannot be touched by mistake: the first tap only brings it back. */
  .full.calm .heart { pointer-events: none }
  button { min-height: 48px; padding: 0 22px; border: 0; border-radius: 999px; background: #fffdf6; color: #34405c; font-family: inherit; font-size: 15px; font-weight: 600; cursor: pointer }
  :is(button, a):focus-visible { outline: 3px solid #f79a4c; outline-offset: 2px }
`;

/** The charter's letters, from the integration, declared once for the whole page: the browser fetches them only when they are written. */
let lettered = false;
function letters() {
  if (lettered) return;
  lettered = true;
  document.fonts.add(new FontFace("Manrope Veilleur", "url(/hestia_keeper-assets/manrope-variable.woff2)", { weight: "200 800", display: "swap" }));
}

class KeeperCard extends HTMLElement {
  #config = DEFAULTS; #hass; #air = {}; #stop; #place; #message = ""; #frame; #seen = false; #ready = false; #asked = false; #tries = 0; #timer; #watch; #still = matchMedia("(prefers-reduced-motion: reduce)");

  constructor() {
    super();
    this.attachShadow({ mode: "open" }).innerHTML = `<style>${STYLE}</style><ha-card><div class="stage"><div class="infos" hidden></div><div class="over" hidden></div><a class="heart" href="${SPONSOR}" target="_blank" rel="noopener noreferrer"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 20.3l-1.3-1.2C6 14.9 3 12.2 3 8.8 3 6.1 5.1 4 7.8 4c1.6 0 3.1.7 4.2 1.9C13.1 4.7 14.6 4 16.2 4 18.9 4 21 6.1 21 8.8c0 3.4-3 6.1-7.7 10.3z"/></svg></a><button type="button" class="size"><svg viewBox="0 0 24 24" aria-hidden="true"><path/></svg></button></div></ha-card>`;
    this.#size.addEventListener("click", () => this.#full ? this.#leave() : this.#enter());
  }

  setConfig(config) {
    const { duration, shape, quality } = config;
    if (duration !== undefined && !(Number(duration) >= 1 && Number(duration) <= 5)) throw new Error("duration: 1 – 5 (min)");
    if (shape !== undefined && !SHAPES[shape]) throw new Error(`shape: ${Object.keys(SHAPES).join(", ")}`);
    if (quality !== undefined && !QUALITIES[quality]) throw new Error(`quality: ${Object.keys(QUALITIES).join(", ")}`);
    this.#config = { ...DEFAULTS, ...config };
    if (this.#config.infos !== this.#told) this.#unfollow();
    this.shadowRoot.querySelector(".infos").classList.toggle("glass", Boolean(this.#config.glass_effect));
    this.style.setProperty("--shape", SHAPES[this.#config.shape]);
    if (this.isConnected) this.#fit();
    this.#update();
  }

  set hass(hass) { this.#hass = hass; this.#update(); }
  getCardSize() { return 6; }
  getGridOptions() { return { columns: "full", rows: "auto", min_columns: 6, min_rows: 3 }; }

  static getStubConfig() { return { ...DEFAULTS }; }
  static getConfigForm() {
    const hass = document.querySelector("home-assistant")?.hass, t = texts(hass);
    const select = (name, options) => ({ name, selector: { select: { mode: "dropdown", options } } });
    const choice = (name, keys) => select(name, keys.map((value) => ({ value, label: t[value] })));
    const places = Object.values(hass?.devices ?? {}).filter((d) => d.identifiers?.some(([domain]) => domain === "hestia_weather"));
    return {
      schema: [
        // With a single place there is nothing to choose.
        ...(places.length > 1 ? [{ name: "place", selector: { config_entry: { integration: "hestia_weather" } } }] : []),
        { name: "duration", selector: { number: { min: 1, max: 5, step: .5, mode: "slider", unit_of_measurement: "min" } } },
        choice("shape", Object.keys(SHAPES)), choice("quality", Object.keys(QUALITIES)),
        { name: "infos", selector: { boolean: {} } }, { name: "glass_effect", selector: { boolean: {} } },
      ],
      computeLabel: (s) => t[s.name], computeHelper: (s) => t[`${s.name}_help`],
    };
  }

  connectedCallback() {
    // The dashboard's header covers the top 56 px: a card left only behind it is not seen.
    this.#watch = new IntersectionObserver((e) => { this.#seen = e.at(-1).isIntersecting; this.#update(); }, { rootMargin: "-56px 0px 0px" });
    this.#watch.observe(this);
    this.#room.observe(this);
    window.addEventListener("resize", this.#fit);
    window.addEventListener("message", this.#hear);
    this.#still.addEventListener("change", this.#motion);
    document.addEventListener("fullscreenchange", this.#native);
    this.#label();
  }
  disconnectedCallback() {
    this.#leave();
    document.removeEventListener("fullscreenchange", this.#native);
    this.#watch.disconnect();
    this.#room.disconnect();
    window.removeEventListener("resize", this.#fit);
    window.removeEventListener("message", this.#hear);
    this.#still.removeEventListener("change", this.#motion);
    this.#close();
    this.#unfollow();
    this.#seen = false;
  }

  /** A chosen shape is kept everywhere: across a wide dashboard, in a panel view or with a set number of rows, the card gets narrower, in the middle. */
  #fit = () => {
    if (this.#full) return;
    const card = this.shadowRoot.querySelector("ha-card"), ratio = SHAPES[this.#config.shape];
    if (this.#config.shape === "screen") { card.style.cssText = ""; return; }
    // Out of the flow for a moment, the card says nothing of its height: what is left comes from the dashboard.
    card.style.position = "absolute";
    const { clientWidth, clientHeight } = this;
    card.style.position = "";
    if (!clientWidth) return;
    const { width, height, above } = fitted(ratio, clientWidth, clientHeight, innerHeight);
    card.style.cssText = `width: ${width}px; height: ${height}px; min-height: 0; margin: 0 auto; top: ${above}px`;
  };
  #room = new ResizeObserver(this.#fit);

  #motion = () => { this.#asked = false; this.#update(); };
  /** On a device that asks for less motion, the story waits for a tap. */
  get #waits() { return this.#still.matches && !this.#asked; }

  #update() {
    if (!this.#hass || !this.isConnected) return;
    if (this.#language !== texts(this.#hass)) this.#label();
    if (!this.#stop || this.#place !== this.#config.place) this.#follow();
    const text = message(this.#air, this.#hass.config, this.#config.duration), changed = text !== this.#message;
    this.#message = text;
    if (this.#waits) this.#button();
    else if (!this.#frame && this.#seen && this.#tries < 6) this.#open();
    if (changed || this.#ready) this.#send();
    const shown = Boolean(this.#infos) && this.#visible;
    if (shown !== this.#ticking) this.#tick();
  }

  /** The weather over the island, from the integration, each time it changes. The story starts without waiting for it. */
  #follow() {
    this.#unfollow();
    const place = this.#place = this.#config.place, infos = this.#told = this.#config.infos;
    const stop = this.#stop = this.#hass.connection.subscribeMessage((view) => {
      if (this.#stop !== stop) return;
      this.#air = view.air; this.#infos = infos ? view.infos : undefined;
      this.#update(); this.#tick();
    }, { type: "hestia_keeper/subscribe", ...(place ? { place } : {}), ...(infos ? { infos, language: speech(this.#hass).slice(0, 2) } : {}) });
    // The integration is not there yet (Home Assistant starting): asked again with the next change of the home, a moment later.
    stop.catch(() => setTimeout(() => { if (this.#stop === stop) this.#stop = undefined; }, 10_000));
  }
  #unfollow() {
    this.#stop?.then((stop) => stop()).catch(() => {});
    this.#stop = undefined; this.#infos = undefined;
    this.#tick();
  }

  // The weather over the scene: written again when it changes and on each new minute, only while someone can see it.
  #infos; #told = false; #ticking = false; #clock; #written = "";
  get #visible() { return this.#seen || this.#full; }
  #tick = () => {
    clearTimeout(this.#clock);
    const box = this.shadowRoot.querySelector(".infos");
    this.#ticking = Boolean(this.#infos) && this.#visible;
    box.hidden = !this.#infos;
    if (!this.#ticking) return;
    const now = new Date(), said = headline(this.#infos, this.#hass, now), key = JSON.stringify(said);
    if (key !== this.#written) { this.#written = key; this.#write(box, said); }
    this.#clock = setTimeout(this.#tick, 60_050 - now.getSeconds() * 1000 - now.getMilliseconds());
  };
  #write(box, s) {
    const t = texts(this.#hass);
    letters();
    const el = (tag, name, ...inside) => { const e = document.createElement(tag); if (name) e.className = name; e.append(...inside.filter(Boolean)); return e; };
    const icon = (name) => { if (!name) return ""; const e = el("ha-icon"); e.icon = name; e.setAttribute("aria-hidden", "true"); return e; };
    const value = s.temperature && el("p", "value", s.temperature, el("sup", "", s.unit));
    value && value.setAttribute("aria-label", `${t.outside} : ${s.temperature} ${s.unit}`);
    box.replaceChildren(el("div", "bar",
      el("header", "head", s.place && el("h2", "", s.place), el("p", "", s.date)),
      s.season && el("p", "season", icon(s.seasonIcon), s.season),
      el("p", "time", s.time),
      s.bulletin && el("div", "told", el("p", "kicker", t.bulletin), el("p", "text", s.bulletin)),
      (s.words || value) && el("div", "now", el("p", "kicker", t.now), s.words && el("p", "words", icon(s.icon), el("span", "", s.words)),
        value && el("div", "degrees", value, s.range && el("p", "range", s.range)))));
  }

  // For its page in the panel. The scenes of the story, once it runs, and what is playing, only for a page that asks for it.
  scenes = []; playing; #telling = false; #held = false;
  get telling() { return this.#telling; }
  set telling(on) { this.#telling = Boolean(on); this.#send(); }
  /** Stops the picture, for a page that shows what is playing. The story goes on from the same moment. */
  get held() { return this.#held; }
  set held(on) { this.#held = Boolean(on); this.#send(); }
  /** One step back (-1) or forward (1) in the story, or a whole scene with `scene`, held or not. */
  step(way, scene = false) {
    if (this.#ready) this.#frame.contentWindow?.postMessage({ veilleur: { pas: (way < 0 ? -1 : 1) * (scene ? 2 : 1) } }, location.origin);
  }
  /** Plays one scene of the story now, or the next sketch without a name. `event`: 0 for the scene alone, 1 for its first event; without it, chance decides. */
  play(scene, event) {
    this.held = false;
    if (this.#ready) this.#frame.contentWindow?.postMessage({ veilleur: scene ? { scene: event === undefined ? scene : `${scene} ${event}` } : { suivante: true } }, location.origin);
  }

  #sent = "";
  #send() {
    if (!this.#ready) return;
    const d = { ambiance: this.#message, pause: !this.#visible || this.#waits, ...(this.#telling ? { suivi: true, fige: this.#held } : {}), ...QUALITIES[this.#config.quality] }, key = JSON.stringify(d);
    if (key === this.#sent) return;
    this.#sent = key;
    this.#frame.contentWindow?.postMessage({ veilleur: d }, location.origin);
  }

  #open() {
    const q = QUALITIES[this.#config.quality], url = new URL(PAGE, location.origin);
    url.search = new URLSearchParams({ carte: "", v: VERSION, ambiance: this.#message, ...q });
    this.#frame = Object.assign(document.createElement("iframe"), { src: url.href, title: texts(this.#hass).name });
    this.#over();
    this.shadowRoot.querySelector(".stage").prepend(this.#frame);
    this.#timer = setTimeout(() => this.#over(texts(this.#hass).missing), 45_000);
  }
  #close() {
    clearTimeout(this.#timer);
    this.#frame?.remove();
    this.#frame = undefined; this.#ready = false; this.#sent = ""; this.#held = false;
  }

  #hear = (e) => {
    if (!this.#frame || e.source !== this.#frame.contentWindow || e.origin !== location.origin) return;
    switch (e.data?.veilleur) {
      case "scenes":
        this.scenes = shelves(String(e.data.texte));
        this.dispatchEvent(new CustomEvent("keeper-scenes"));
        break;
      case "joue":
        this.playing = nowPlaying(String(e.data.texte));
        this.dispatchEvent(new CustomEvent("keeper-playing"));
        break;
      case "touche": this.#wake(); break;
      case "pret": clearTimeout(this.#timer); this.#over(); this.#ready = true; this.#send(); break;
      // The tablet took its graphics back, or the game stopped: start again, less and less often.
      case "perdu": case "arrete":
        this.#close(); this.#tries++;
        this.#timer = setTimeout(() => this.#update(), 3000 * 2 ** this.#tries);
        if (this.#tries >= 6) this.#over(texts(this.#hass).failed);
        break;
      case "impossible": this.#tries = 6; this.#close(); this.#over(texts(this.#hass).failed); break;
    }
  };

  // Full screen. The phone's own when it has one, so that the browser's bars go away; elsewhere (iPhone, some apps) the picture
  // covers the whole window. The frame never moves in the page: moving it would start the story again.
  #full = false; #language; #calm; #lock;
  get #stage() { return this.shadowRoot.querySelector(".stage"); }
  get #size() { return this.shadowRoot.querySelector(".size"); }

  async #enter() {
    if (this.#full) return;
    const stage = this.#stage, card = stage.parentNode;
    // The card keeps its place in the dashboard behind.
    card.style.height = `${card.offsetHeight}px`;
    this.#full = true;
    stage.classList.add("full");
    this.#label(); this.#wake(); this.#send();
    this.#awake();
    if (document.fullscreenEnabled && stage.requestFullscreen) {
      // An app may accept and do nothing: after a moment, do without it.
      await Promise.race([stage.requestFullscreen({ navigationUI: "hide" }).catch(() => {}), new Promise((r) => setTimeout(r, 800))]);
      if (this.shadowRoot.fullscreenElement || !this.#full) return;
    }
    document.addEventListener("keydown", this.#escape);
    if (stage.showPopover) { stage.setAttribute("popover", "manual"); stage.showPopover(); }
  }
  #leave() {
    if (!this.#full) return;
    const stage = this.#stage;
    this.#full = false;
    clearTimeout(this.#calm);
    document.removeEventListener("keydown", this.#escape);
    if (this.shadowRoot.fullscreenElement) document.exitFullscreen().catch(() => {});
    if (stage.hasAttribute("popover")) { if (stage.matches(":popover-open")) stage.hidePopover(); stage.removeAttribute("popover"); }
    stage.classList.remove("full", "calm");
    stage.parentNode.style.height = "";
    this.#fit();
    this.#lock?.release().catch(() => {}); this.#lock = undefined;
    this.#label(); this.#send();
  }
  // The phone's back gesture and the Escape key leave the real full screen by themselves.
  #native = () => { if (this.#full && !this.shadowRoot.fullscreenElement && !this.#stage.hasAttribute("popover")) this.#leave(); };
  #escape = (e) => { if (e.key === "Escape") this.#leave(); };
  /** The screen stays on while the story fills it, where the browser allows it (https). */
  async #awake() {
    const lock = await navigator.wakeLock?.request("screen").catch(() => undefined);
    if (this.#full) this.#lock = lock; else lock?.release().catch(() => {});
  }
  /** Shows the buttons, then hides them after three quiet seconds. */
  #wake() {
    if (!this.#full) return;
    clearTimeout(this.#calm);
    this.#stage.classList.remove("calm");
    this.#calm = setTimeout(() => this.#stage.classList.add("calm"), 3000);
  }
  #label() {
    const t = this.#language = texts(this.#hass), b = this.#size;
    b.title = this.#full ? t.leave : t.full;
    b.setAttribute("aria-label", b.title);
    const heart = this.shadowRoot.querySelector(".heart");
    heart.title = t.thanks; heart.setAttribute("aria-label", t.thanks);
    b.querySelector("path").setAttribute("d", this.#full ? "M5 16h3v3h2v-5H5v2zm3-8H5v2h5V5H8v3zm6 11h2v-3h3v-2h-5v5zm2-11V5h-2v5h5V8h-3z" : "M7 14H5v5h5v-2H7v-3zm-2-4h2V7h3V5H5v5zm12 7h-3v2h5v-5h-2v3zM14 5v2h3v3h2V5h-5z");
  }

  #over(text) {
    const o = this.shadowRoot.querySelector(".over");
    o.hidden = !text;
    o.replaceChildren(...(text ? [Object.assign(document.createElement("p"), { textContent: text })] : []));
  }
  #button() {
    const o = this.shadowRoot.querySelector(".over");
    if (o.querySelector("button")) return;
    const b = Object.assign(document.createElement("button"), { type: "button", textContent: texts(this.#hass).play });
    b.addEventListener("click", () => { this.#asked = true; this.#over(); this.#update(); });
    o.hidden = false;
    o.replaceChildren(b);
  }
}

if (!customElements.get("hestia-keeper-card")) {
  customElements.define("hestia-keeper-card", KeeperCard);
  const t = texts(document.querySelector("home-assistant")?.hass);
  (window.customCards ??= []).push({ type: "hestia-keeper-card", name: t.name, description: t.description, preview: false, documentationURL: "https://github.com/hestiaFB/veilleur-malgre-lui" });
}
