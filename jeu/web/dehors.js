// Le Veilleur sans Home Assistant : le lieu, la vraie météo d'Open-Meteo et les réglages.
// Ce fichier n'est pas dans la page que la carte Home Assistant affiche.
"use strict";
{
  const $ = (i) => document.getElementById(i), racine = document.documentElement, adresse = new URLSearchParams(location.search);
  // ?veille : rien par-dessus l'île (l'écran de veille Android). ?app : dans l'application Android.
  const veille = adresse.has("veille"), app = adresse.has("app") || veille;
  racine.classList.toggle("veille", veille); racine.classList.toggle("app", app);
  const CLES = { reglages: "veilleur.reglages", releve: "veilleur.releve" };
  const lire = (c) => { try { return JSON.parse(localStorage.getItem(c)); } catch { return null; } };
  const ecrire = (c, v) => { try { localStorage.setItem(c, JSON.stringify(v)); } catch { /* navigation privée */ } };
  const tactile = matchMedia("(pointer:coarse)").matches;
  const reglages = { lieu: null, duree: 3, cadence: tactile ? 30 : 60, infos: false, vu: false, ...lire(CLES.reglages) };
  const garder = () => ecrire(CLES.reglages, reglages);
  const dire = (t) => { $("etat").textContent = t; };

  // Une image sur deux suffit à une tablette, et elle chauffe moins.
  const image = window.requestAnimationFrame.bind(window);
  let prochaine = 0;
  const tourner = (f) => image((t) => {
    const pas = 1000 / reglages.cadence;
    if (t < prochaine - 2) { tourner(f); return; }
    prochaine = Math.max(prochaine + pas, t);
    f(t);
  });
  window.requestAnimationFrame = (f) => { tourner(f); return 0; };
  // Au-delà de deux points par pixel, l'œil ne voit plus rien et la carte graphique travaille pour rien.
  const finesse = window.devicePixelRatio;
  if (finesse > 2) Object.defineProperty(window, "devicePixelRatio", { configurable: true, get: () => 2 });

  // Le relevé brut part au jeu, qui le traduit lui-même (src/dehors.rs).
  const AGE = 15 * 60e3, TROP_VIEUX = 3 * 3600e3;
  const envoyer = (r) => {
    const l = reglages.lieu;
    if (!l && reglages.duree === 3) return;
    const m = l && r && Date.now() - r.quand < TROP_VIEUX && r.lieu === `${l.lat},${l.lon}` ? r.mots : "nuages 0.3";
    carte.ambiance = `${m}${l ? `,latitude ${l.lat},longitude ${l.lon}` : ""},duree ${reglages.duree * 60}`;
    carte.nouveau = true;
  };
  // Le temps en mots : dans les réglages, et au-dessus de l'île pour qui le demande.
  const el = (nom, classe, ...dedans) => { const e = document.createElement(nom); if (classe) e.className = classe; e.append(...dedans.filter(Boolean)); return e; };
  const COULEURS = { soleil: "#ffd05c", lune: "#ffe9b0", nuage: "#f4f6fc", gris: "#b9c3da", eau: "#8fd0ff" };
  const icone = (nom) => {
    const s = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    s.setAttribute("viewBox", "0 0 24 24"); s.setAttribute("aria-hidden", "true");
    for (const [forme, couleur, ...v] of TEMPS.icones[nom] ?? []) {
      const f = document.createElementNS(s.namespaceURI, forme === "rond" ? "circle" : "polyline");
      const attributs = forme === "rond" ? { fill: COULEURS[couleur], cx: v[0], cy: v[1], r: v[2] } : { fill: "none", stroke: COULEURS[couleur], "stroke-width": v[0], "stroke-linecap": "round", points: v.slice(1).join(" ") };
      for (const [k, x] of Object.entries(attributs)) f.setAttribute(k, x);
      s.append(f);
    }
    return s;
  };
  /** Ce que dit le dernier relevé du lieu choisi. Rien s'il est trop vieux. */
  const annonce = () => { const r = lire(CLES.releve), l = reglages.lieu; return l && r?.dit && r.lieu === `${l.lat},${l.lon}` && Date.now() - r.quand < TROP_VIEUX ? r.dit : null; };
  const chezVous = (nom) => (nom === "Ma position" ? "Chez vous" : nom);
  let muette = false, minute;
  function ecrireTemps() {
    const l = reglages.lieu, a = annonce();
    $("ici").hidden = !l; $("ici").classList.toggle("muet", !a);
    if (l) {
      $("nom").textContent = chezVous(l.nom); $("bulletin").textContent = a?.bulletin ?? "";
      $("phrase").textContent = a?.phrase ?? (muette ? "La météo ne répond pas. Nouvel essai dans quelques minutes." : "Je regarde dehors…");
      $("ici").querySelectorAll("svg,#degres").forEach((e) => e.remove());
      if (a) { const d = el("div", "", el("b", "", `${a.degres}°`), a.etendue && el("small", "", a.etendue)); d.id = "degres"; $("ici").prepend(icone(a.icone)); $("phrase").after(d); }
    }
    clearTimeout(minute);
    $("bandeau").hidden = !reglages.infos;
    if (!reglages.infos || document.hidden) return;
    // L'heure du lieu choisi : celle du jour et de la nuit sur l'île.
    const ici = new Date(), la = a?.decalage == null ? { d: ici } : { d: new Date(ici.getTime() + a.decalage * 1000), timeZone: "UTC" };
    const dire = (o) => new Intl.DateTimeFormat("fr-FR", { ...(la.timeZone && { timeZone: la.timeZone }), ...o }).format(la.d), jour = dire({ weekday: "long", day: "numeric", month: "long" });
    const valeur = a && el("p", "value", a.degres, el("sup", "", "°C"));
    valeur && valeur.setAttribute("aria-label", `Température dehors : ${a.degres} °C`);
    $("bandeau").replaceChildren(el("div", "bar",
      el("header", "head", l && el("h2", "", chezVous(l.nom)), el("p", "", jour[0].toUpperCase() + jour.slice(1))),
      el("p", "time", dire({ hour: "2-digit", minute: "2-digit" })),
      a?.bulletin && el("div", "told", el("p", "kicker", "Bulletin du jour"), el("p", "text", a.bulletin)),
      a && el("div", "now", el("p", "kicker", "En ce moment"), el("p", "words", icone(a.icone), el("span", "", a.mots)), el("div", "degrees", valeur, a.etendue && el("p", "range", a.etendue)))));
    minute = setTimeout(ecrireTemps, 60_050 - ici.getSeconds() * 1000 - ici.getMilliseconds());
  }
  // Un des serveurs reste parfois muet : on n'attend pas longtemps, on recommence.
  async function demander(hote, chemin, parametres, essais = 3) {
    let r;
    try { r = await fetch(`https://${hote}/v1/${chemin}?${new URLSearchParams(parametres)}`, { signal: AbortSignal.timeout(7000), referrerPolicy: "no-referrer" }); }
    catch (e) { if (essais > 1 && navigator.onLine) return demander(hote, chemin, parametres, essais - 1); throw e; }
    if (!r.ok) throw new Error(`${hote} : ${r.status}`);
    return r.json();
  }
  let essai = 0;
  async function releverTemps(force) {
    const l = reglages.lieu;
    if (!l || adresse.has("ambiance") || adresse.has("meteo")) return;
    const dernier = lire(CLES.releve), ici = `${l.lat},${l.lon}`;
    if (!force && dernier?.dit && dernier.lieu === ici && Date.now() - dernier.quand < AGE) { envoyer(dernier); return; }
    // Hors ligne, on ne redemande pas à chaque minute.
    if (!force && Date.now() - essai < 2 * 60e3) return;
    essai = Date.now();
    try {
      const j = await demander("api.open-meteo.com", "forecast", { latitude: l.lat, longitude: l.lon, timezone: "auto", forecast_days: 2, current: "weather_code,cloud_cover,precipitation,wind_speed_10m,wind_gusts_10m,temperature_2m,apparent_temperature,is_day", hourly: "weather_code", daily: "weather_code,temperature_2m_max,temperature_2m_min" }), c = j.current;
      if (reglages.lieu !== l) return;
      // La pluie est celle des dernières minutes : on la ramène à une heure.
      const heure = c.precipitation * 3600 / (c.interval || 900);
      const mots = [["code", c.weather_code], ["couvert", c.cloud_cover], ["mm", heure], ["kmh", c.wind_speed_10m], ["rafales", c.wind_gusts_10m], ["degres", c.temperature_2m]].filter(([, v]) => Number.isFinite(v)).map(([k, v]) => `${k} ${Math.round(v * 100) / 100}`).join(",");
      const r = { lieu: ici, quand: Date.now(), mots, dit: annoncer(j) };
      muette = false; ecrire(CLES.releve, r); envoyer(r); ecrireTemps();
    } catch (e) {
      console.warn(e);
      muette = true; envoyer(dernier); ecrireTemps();
    }
  }

  /** Le champ de la ville : toujours là sans lieu choisi, sinon à la demande. */
  const changer = (oui) => {
    const l = reglages.lieu;
    $("choisir").hidden = Boolean(l) && !oui; $("invite").hidden = Boolean(l); $("changer").setAttribute("aria-expanded", Boolean(oui));
    $("titre-reglages").textContent = l ? "Réglages" : "Quel temps fait‑il chez vous ?";
    if (l && oui) $("ville").focus();
  };
  $("changer").onclick = () => changer($("choisir").hidden);
  const choisir = (nom, lat, lon) => {
    const rond = (x) => Math.round(x * 100) / 100;
    reglages.lieu = { nom, lat: rond(lat), lon: rond(lon) };
    garder(); $("lieux").replaceChildren(); $("ville").value = "";
    dire(""); muette = false; changer(false); ecrireTemps(); $("changer").focus({ focusVisible: false }); releverTemps(true);
  };
  $("cherche").onsubmit = async (e) => {
    e.preventDefault();
    const q = $("ville").value.trim();
    if (q.length < 2) { dire("Écrivez au moins deux lettres."); return; }
    dire("Je cherche…");
    try {
      // Les villes du pays de l'appareil d'abord : il y a un Brest plus grand en Biélorussie.
      const pays = /-([A-Z]{2})\b/.exec(navigator.language)?.[1] ?? "FR", loin = (v) => Number(v.country_code !== pays);
      const results = ((await demander("geocoding-api.open-meteo.com", "search", { name: q, count: 20, language: "fr" })).results ?? []).sort((a, b) => loin(a) - loin(b)).slice(0, 6);
      $("lieux").replaceChildren(...results.map((v) => {
        const li = document.createElement("li"), b = document.createElement("button"), s = document.createElement("small");
        b.type = "button"; s.textContent = [v.admin2 !== v.name ? v.admin2 : "", v.admin1, v.country].filter(Boolean).join(", ");
        b.append(v.name, document.createElement("br"), s); b.onclick = () => { choisir(v.name, v.latitude, v.longitude); };
        li.append(b); return li;
      }));
      dire(results.length ? "" : `Aucune ville trouvée pour « ${q} ». Essayez la plus grande ville à côté.`);
    } catch (err) { console.warn(err); dire("La recherche ne répond pas. Vérifiez la connexion, puis recommencez."); }
  };
  if (!app && navigator.geolocation && isSecureContext) {
    $("position").hidden = false;
    $("position").onclick = () => {
      dire("Je cherche où vous êtes…");
      navigator.geolocation.getCurrentPosition((p) => choisir("Ma position", p.coords.latitude, p.coords.longitude), () => dire("Position refusée ou introuvable. Cherchez votre ville à la place."), { maximumAge: 3600e3, timeout: 15000 });
    };
  }

  const rangee = (id, valeurs, cle, apres) => $(id).replaceChildren(...valeurs.map(([v, texte]) => {
    const l = document.createElement("label"), i = Object.assign(document.createElement("input"), { type: "radio", name: id, value: v, checked: reglages[cle] === v }), s = document.createElement("span");
    s.textContent = texte; i.onchange = () => { reglages[cle] = v; garder(); apres(); };
    l.append(i, s); return l;
  }));
  rangee("duree", [1, 2, 3, 4, 5].map((n) => [n, `${n} min`]), "duree", () => (reglages.lieu ? envoyer(lire(CLES.releve)) : (carte.ambiance = `nuages 0.3,duree ${reglages.duree * 60}`, carte.nouveau = true)));
  rangee("cadence", [[30, "Économe"], [60, "Fluide"]], "cadence", () => {});

  $("infos").checked = reglages.infos;
  $("infos").onchange = () => { reglages.infos = $("infos").checked; garder(); ecrireTemps(); };

  // Le bouton, à côté des autres.
  const bouton = Object.assign(document.createElement("button"), { id: "bouton-reglages", textContent: "Réglages", title: "Touche R" });
  bouton.setAttribute("aria-expanded", "false"); bouton.setAttribute("aria-controls", "reglages");
  $("plein").before(bouton);
  const ouvrir = (oui) => {
    if (oui) fermerMenu();
    $("reglages").hidden = !oui; racine.classList.toggle("reglages", oui); bouton.setAttribute("aria-expanded", oui);
    if (oui) { dire(""); $("lieux").replaceChildren(); $("ville").value = ""; changer(false); if (!tactile) $(reglages.lieu ? "changer" : "ville").focus({ focusVisible: false }); }
    else { reglages.vu = true; garder(); $("glcanvas").focus(); }
  };
  bouton.onclick = () => ouvrir($("reglages").hidden);
  document.querySelector("#reglages .fini").onclick = () => ouvrir(false);
  $("evenements").addEventListener("click", () => { if (!$("reglages").hidden) ouvrir(false); }, true);
  $("glcanvas").addEventListener("pointerdown", (e) => { if (!$("reglages").hidden) { ouvrir(false); e.stopImmediatePropagation(); } }, true);
  // Ce qu'on écrit dans le cadre n'est pas pour le jeu.
  for (const t of ["keydown", "keyup", "keypress"]) $("reglages").addEventListener(t, (e) => { if (t === "keydown" && e.key === "Escape") ouvrir(false); e.stopPropagation(); });
  addEventListener("keydown", (e) => { if (e.key === "r" && !e.ctrlKey && !e.metaKey && !veille) { e.preventDefault(); ouvrir(true); } });

  // L'écran reste allumé tant qu'on regarde l'île. Un onglet caché le perd : on le redemande au retour.
  const eveiller = () => { if (!document.hidden) navigator.wakeLock?.request("screen").catch(() => {}); };
  document.addEventListener("visibilitychange", () => { ecrireTemps(); if (!document.hidden) { eveiller(); releverTemps(false); } });
  addEventListener("pointerdown", eveiller, { once: true });
  eveiller();

  // Poser l'île sur l'écran d'accueil.
  const posee = matchMedia("(display-mode:standalone),(display-mode:fullscreen)").matches || navigator.standalone;
  if (!app && !posee) {
    addEventListener("beforeinstallprompt", (e) => { e.preventDefault(); $("installer").hidden = false; $("installer").onclick = async () => { $("installer").hidden = true; await e.prompt(); }; });
    $("pomme").hidden = !(/Mac|iPhone|iPad/.test(navigator.platform) && /Safari/.test(navigator.userAgent) && !/Chrome|Firefox|FxiOS|CriOS/.test(navigator.userAgent));
  }
  if (!app && document.querySelector("link[rel=manifest]") && isSecureContext) navigator.serviceWorker?.register("sw.js").catch((e) => console.warn(e));

  // Le dernier relevé tout de suite, puis un nouveau tous les quarts d'heure.
  envoyer(lire(CLES.releve)); changer(false); ecrireTemps();
  releverTemps(false);
  setInterval(() => { if (!document.hidden) releverTemps(false); }, 60e3);
  if (!reglages.lieu && !reglages.vu && !veille && !adresse.has("scene") && !adresse.has("ambiance")) ouvrir(true);
}
