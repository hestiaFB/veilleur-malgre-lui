/**
 * The keeper's card: a small lighthouse story under the real weather of the home, by day as by night.
 *
 * The game runs in an iframe (veilleur.html, served by the integration): it owns its whole page. This element asks the integration for the
 * weather over the island, hands it on, and pauses the game when nobody can see it. It never calls a service.
 */
const PAGE = "/hestia_keeper-assets/veilleur.html";

const TEXTS = {
  fr: {
    name: "Veilleur malgré lui", description: "Un gardien de phare ronchon et ses petites catastrophes, sous la vraie météo de la maison, de jour comme de nuit.",
    place: "Lieu Hestia Weather", place_help: "Vide : celui choisi sur la page du Veilleur, dans Hestia-FB.",
    duration: "Durée d'une scénette", duration_help: "Il ne va pas plus vite : il lui arrive plus ou moins de choses.",
    shape: "Format", wide: "Panoramique (2:1)", screen: "Écran (16:9)", photo: "Photo (4:3)", square: "Carré",
    quality: "Fluidité", smooth: "Fluide (60 images par seconde)", balanced: "Équilibrée (30 images par seconde)", light: "Économe, pour une tablette modeste",
    full: "Plein écran", leave: "Quitter le plein écran", play: "Lancer l'histoire", failed: "Le gardien n'a pas pu démarrer ici. Il lui faut un navigateur récent, avec WebGL.",
    missing: "Le fichier du jeu est introuvable, ou trop long à charger.",
  },
  en: {
    name: "The Reluctant Keeper", description: "A grumpy lighthouse keeper and his small disasters, under the real weather of your home, day and night.",
    place: "Hestia Weather place", place_help: "Empty: the one chosen on the keeper’s page, in Hestia-FB.",
    duration: "Length of a sketch", duration_help: "He does not move faster: more or fewer things happen to him.",
    shape: "Shape", wide: "Panoramic (2:1)", screen: "Screen (16:9)", photo: "Photo (4:3)", square: "Square",
    quality: "Smoothness", smooth: "Smooth (60 frames per second)", balanced: "Balanced (30 frames per second)", light: "Light, for a modest tablet",
    full: "Full screen", leave: "Exit full screen", play: "Start the story", failed: "The keeper could not start here. He needs a recent browser with WebGL.",
    missing: "The game file cannot be found, or takes too long to load.",
  },
  de: {
    name: "Leuchtturmwärter wider Willen", description: "Ein mürrischer Leuchtturmwärter und seine kleinen Katastrophen, unter dem echten Wetter Ihres Zuhauses, bei Tag und Nacht.",
    place: "Ort von Hestia Weather", place_help: "Leer: der auf der Seite des Wärters in Hestia-FB gewählte Ort.",
    duration: "Dauer einer Szene", duration_help: "Er wird nicht schneller: Ihm passiert mehr oder weniger.",
    shape: "Format", wide: "Panorama (2:1)", screen: "Bildschirm (16:9)", photo: "Foto (4:3)", square: "Quadratisch",
    quality: "Bildrate", smooth: "Flüssig (60 Bilder pro Sekunde)", balanced: "Ausgewogen (30 Bilder pro Sekunde)", light: "Sparsam, für ein schwächeres Tablet",
    full: "Vollbild", leave: "Vollbild beenden", play: "Geschichte starten", failed: "Der Wärter konnte hier nicht starten. Er braucht einen aktuellen Browser mit WebGL.",
    missing: "Die Spieldatei fehlt oder lädt zu lange.",
  },
};
const texts = (hass) => TEXTS[(hass?.locale?.language ?? hass?.language ?? navigator.language ?? "en").slice(0, 2)] ?? TEXTS.en;

const SHAPES = { wide: "2 / 1", screen: "16 / 9", photo: "4 / 3", square: "1 / 1" };
/** Frames per second, pixels per point at least, and pixels a small picture may use to be as sharp as the screen allows. */
const QUALITIES = { smooth: { cadence: 60, finesse: 2, budget: 2.2e6 }, balanced: { cadence: 30, finesse: 1.5, budget: 1.4e6 }, light: { cadence: 20, finesse: 1, budget: .8e6 } };
const DEFAULTS = { duration: 3, shape: "screen", quality: "balanced" };

const between = (v, min, max) => Math.min(max, Math.max(min, v));

/** « pluie 0.5,vent 1 », as the game reads it. No line break: Home Assistant refuses them in an address. */
export function message(air, home, duration) {
  const values = { ...air, duree: between(Number(duration) || DEFAULTS.duration, 1, 5) * 60 };
  // Rounded to the degree tenth: enough for the sun, and nothing more precise leaves the card.
  for (const k of ["latitude", "longitude"]) if (Number.isFinite(home?.[k])) values[k] = home[k].toFixed(1);
  return Object.entries(values).map(([k, v]) => `${k} ${v}`).join(",");
}

const STYLE = `
  :host { display: block; height: 100% }
  ha-card { position: relative; overflow: hidden; height: 100%; min-height: 120px; border: 0; background: #5a5a90 }
  /* Full width on a large screen, the shape alone would be taller than the window. A height given by the dashboard wins. */
  .stage { position: relative; width: 100%; height: 100%; min-height: 100%; max-height: max(240px, 100vh - 104px); aspect-ratio: var(--shape) }
  iframe { position: absolute; inset: 0; width: 100%; height: 100%; border: 0; display: block; color-scheme: normal }
  .over { position: absolute; inset: 0; display: grid; place-content: center; padding: 16px; text-align: center; color: #fff6e4; background: #14131f99 }
  .over[hidden] { display: none }
  .over p { margin: 0; font-size: var(--ha-font-size-m, 14px); line-height: 1.4 }
  .stage.full { position: fixed; inset: 0; width: 100%; height: 100%; min-height: 0; max-height: none; aspect-ratio: auto; margin: 0; padding: 0; border: 0; background: #14131f; overflow: hidden; z-index: 9999 }
  .size { position: absolute; right: 6px; bottom: 6px; display: grid; place-content: center; width: 44px; height: 44px; min-height: 0; padding: 0; background: none; color: #fff; transition: opacity .3s }
  .size svg { box-sizing: border-box; width: 32px; height: 32px; padding: 6px; border-radius: 50%; background: #14131f73; fill: currentColor }
  .full .size { right: calc(10px + env(safe-area-inset-right, 0px)); bottom: calc(10px + env(safe-area-inset-bottom, 0px)) }
  .full.calm .size:not(:focus-visible) { opacity: 0 }
  button { min-height: 48px; padding: 0 22px; border: 0; border-radius: 999px; background: #fffdf6; color: #34405c; font-family: inherit; font-size: 15px; font-weight: 600; cursor: pointer }
  button:focus-visible { outline: 3px solid #f79a4c; outline-offset: 2px }
`;

class KeeperCard extends HTMLElement {
  #config = DEFAULTS; #hass; #air = {}; #stop; #place; #message = ""; #frame; #seen = false; #ready = false; #asked = false; #tries = 0; #timer; #watch; #still = matchMedia("(prefers-reduced-motion: reduce)");

  constructor() {
    super();
    this.attachShadow({ mode: "open" }).innerHTML = `<style>${STYLE}</style><ha-card><div class="stage"><div class="over" hidden></div><button type="button" class="size"><svg viewBox="0 0 24 24" aria-hidden="true"><path/></svg></button></div></ha-card>`;
    this.#size.addEventListener("click", () => this.#full ? this.#leave() : this.#enter());
  }

  setConfig(config) {
    const { duration, shape, quality } = config;
    if (duration !== undefined && !(Number(duration) >= 1 && Number(duration) <= 5)) throw new Error("duration: 1 – 5 (min)");
    if (shape !== undefined && !SHAPES[shape]) throw new Error(`shape: ${Object.keys(SHAPES).join(", ")}`);
    if (quality !== undefined && !QUALITIES[quality]) throw new Error(`quality: ${Object.keys(QUALITIES).join(", ")}`);
    this.#config = { ...DEFAULTS, ...config };
    this.style.setProperty("--shape", SHAPES[this.#config.shape]);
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
      ],
      computeLabel: (s) => t[s.name], computeHelper: (s) => t[`${s.name}_help`],
    };
  }

  connectedCallback() {
    // The dashboard's header covers the top 56 px: a card left only behind it is not seen.
    this.#watch = new IntersectionObserver((e) => { this.#seen = e.at(-1).isIntersecting; this.#update(); }, { rootMargin: "-56px 0px 0px" });
    this.#watch.observe(this);
    window.addEventListener("message", this.#hear);
    this.#still.addEventListener("change", this.#motion);
    document.addEventListener("fullscreenchange", this.#native);
    this.#label();
  }
  disconnectedCallback() {
    this.#leave();
    document.removeEventListener("fullscreenchange", this.#native);
    this.#watch.disconnect();
    window.removeEventListener("message", this.#hear);
    this.#still.removeEventListener("change", this.#motion);
    this.#close();
    this.#unfollow();
    this.#seen = false;
  }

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
  }

  /** The weather over the island, from the integration, each time it changes. The story starts without waiting for it. */
  #follow() {
    this.#unfollow();
    const place = this.#place = this.#config.place;
    const stop = this.#stop = this.#hass.connection.subscribeMessage((view) => { if (this.#stop === stop) { this.#air = view.air; this.#update(); } }, { type: "hestia_keeper/subscribe", ...(place ? { place } : {}) });
    // The integration is not there yet (Home Assistant starting): asked again with the next change of the home, a moment later.
    stop.catch(() => setTimeout(() => { if (this.#stop === stop) this.#stop = undefined; }, 10_000));
  }
  #unfollow() {
    this.#stop?.then((stop) => stop()).catch(() => {});
    this.#stop = undefined;
  }

  /** The scenes of the story, once it runs: « name, title, shelf » by line (0 a small breakdown, 1 a big disaster, 2 his daily life). */
  scenes = [];
  /** Plays one scene of the story now, or the next sketch without a name. Used by its page in the panel. */
  play(scene) {
    if (this.#ready) this.#frame.contentWindow?.postMessage({ veilleur: scene ? { scene } : { suivante: true } }, location.origin);
  }

  #sent = "";
  #send() {
    if (!this.#ready) return;
    const d = { ambiance: this.#message, pause: !(this.#seen || this.#full) || this.#waits, ...QUALITIES[this.#config.quality] }, key = JSON.stringify(d);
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
    this.#frame = undefined; this.#ready = false; this.#sent = "";
  }

  #hear = (e) => {
    if (!this.#frame || e.source !== this.#frame.contentWindow || e.origin !== location.origin) return;
    switch (e.data?.veilleur) {
      case "scenes":
        this.scenes = String(e.data.texte).split("\n").filter(Boolean).map((l) => { const [name, title, shelf] = l.split("\t"); return { name, title, shelf: Number(shelf) }; });
        this.dispatchEvent(new CustomEvent("keeper-scenes"));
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
  /** Shows the button, then hides it after three quiet seconds. */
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
