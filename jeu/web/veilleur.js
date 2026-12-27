// Le lien entre la page et le programme : heure, sauvegarde, options de l'adresse, boutons.
"use strict";
const CLE = "veilleur.sauvegarde";
let commandes = 0;
let demande = "";

// ?scene=le_poulpe&heure=22 devient --scene le_poulpe --heure 22
function options() {
  const permis = ["scene", "heure", "date", "meteo", "lieu", "ambiance", "recommencer"];
  const l = [];
  for (const [k, v] of new URLSearchParams(location.search)) if (permis.includes(k)) { l.push("--" + k); if (v) l.push(v); }
  return l.join("\n");
}
function sauvegarde() { try { return localStorage.getItem(CLE) || ""; } catch { return ""; } }

// Les rayons du menu, dans l'ordre du document des scripts (Rayon dans src/scenes.rs).
const RAYONS = ["Son travail", "Sa vie quotidienne", "Ses loisirs", "La mouette et lui", "Les petits événements", "L'établi et la radio", "Les grandes histoires", "La vraie météo", "Les fêtes", "Les saisons", "Les scènes rares", "Pannes : les animaux", "Pannes : la mer, le ciel et les visiteurs", "Les réparations", "Les catastrophes de fin", "Les fins heureuses"];
// Le programme envoie la liste de ses saynètes : nom, titre, rayon, numéro, événements.
function remplirMenu(texte) {
  carte.dire("scenes", texte);
  const menu = document.getElementById("menu"), scenes = texte.split("\n").filter(Boolean).map((l) => l.split("\t"));
  const bouton = (titre, action) => {
    const li = document.createElement("li"), b = document.createElement("button");
    b.textContent = titre;
    b.onclick = () => { action(); fermerMenu(); };
    li.append(b); return li;
  };
  menu.replaceChildren(...RAYONS.flatMap((nom, r) => {
    const d = scenes.filter((s) => Number(s[2]) === r);
    if (!d.length) return [];
    const h = document.createElement("h2"), ul = document.createElement("ul");
    h.textContent = nom;
    if (nom === "Pannes : les animaux") ul.append(bouton("Au hasard", () => { commandes |= 2; }));
    ul.append(...d.map(([n, titre]) => bouton(titre, () => { demande = n; })));
    return [h, ul];
  }));
}
function ouvrirMenu(oui) {
  document.getElementById("menu").hidden = !oui;
  document.getElementById("evenements").setAttribute("aria-expanded", oui);
  document.documentElement.classList.toggle("menu", oui);
}
function fermerMenu() { ouvrirMenu(false); document.getElementById("glcanvas").focus(); }

miniquad_add_plugin({
  name: "veilleur", version: 1,
  register_plugin(o) {
    const decalage = () => new Date().getTimezoneOffset();
    o.env.veilleur_heure = () => Date.now() / 1000 - decalage() * 60;
    o.env.veilleur_decalage = () => -decalage() / 60;
    o.env.veilleur_commandes = () => { const c = commandes | (carte.nouveau ? 4 : 0) | (carte.suivi ? 8 : 0) | (carte.fige ? 16 : 0) | (carte.pas.shift() ?? 0); commandes = 0; return c; };
    o.env.veilleur_lire = (quoi, p, max) => {
      const b = new TextEncoder().encode(quoi === 0 ? sauvegarde() : quoi === 1 ? options() : quoi === 2 ? demande : carte.ambiance);
      if (quoi === 2) demande = "";
      if (quoi === 3) carte.nouveau = false;
      if (b.length > max) return 0;
      new Uint8Array(wasm_memory.buffer, p, b.length).set(b);
      return b.length;
    };
    o.env.veilleur_menu = (p, n) => remplirMenu(new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, p, n).slice()));
    o.env.veilleur_maintenant = (p, n) => carte.dire("joue", new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, p, n).slice()));
    o.env.veilleur_ecrire = (p, n) => {
      const t = new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, p, n).slice());
      try { localStorage.setItem(CLE, t); } catch { /* navigation privée : on joue sans sauvegarder */ }
    };
  },
});

// Le programme est dans la page (jeu seul), ou dans un fichier à côté (carte Home Assistant : plus léger).
async function programme() {
  const e = document.getElementById("programme");
  if (e.dataset.fichier) {
    const r = await fetch(new URL(e.dataset.fichier + location.search.replace(/^.*[?&](v=[^&]*).*$|.*/, (_, v) => (v ? "?" + v : "")), location.href));
    if (!r.ok) throw new Error(`${e.dataset.fichier} : ${r.status}`);
    return new Uint8Array(await r.arrayBuffer());
  }
  const s = atob(e.textContent.trim());
  e.textContent = "";
  return Uint8Array.from(s, (c) => c.charCodeAt(0));
}

async function demarrer(octets) {
  register_plugins(plugins);
  const module = await WebAssembly.compile(octets);
  add_missing_functions_stabs(module);
  const o = await WebAssembly.instantiate(module, importObject);
  wasm_memory = o.exports.memory;
  wasm_exports = o.exports;
  init_plugins(plugins);
  o.exports.main();
}

{
  const $ = (i) => document.getElementById(i);
  const racine = document.documentElement;
  let minuterie;
  const montrer = () => { racine.classList.add("actif"); clearTimeout(minuterie); minuterie = setTimeout(() => racine.classList.remove("actif"), 3200); };
  for (const e of ["pointermove", "pointerdown", "keydown"]) addEventListener(e, montrer);
  $("evenements").onclick = () => ($("menu").hidden ? ouvrirMenu(true) : fermerMenu());
  $("glcanvas").addEventListener("pointerdown", (e) => { if (!$("menu").hidden) { fermerMenu(); e.stopImmediatePropagation(); } }, true);
  $("suivante").onclick = () => { commandes |= 1; $("glcanvas").focus(); };
  if (document.fullscreenEnabled) $("plein").onclick = () => (document.fullscreenElement ? document.exitFullscreen() : racine.requestFullscreen()).catch(() => { $("plein").hidden = true; });
  else $("plein").hidden = true;
  addEventListener("keydown", (e) => { if (e.key === "m") $("evenements").click(); if (e.key === "Escape" && !$("menu").hidden) fermerMenu(); });
  addEventListener("keydown", (e) => { if (e.key === "f" && !$("plein").hidden) $("plein").click(); });

  // Si le programme s'arrête en route, on le dit, au lieu de laisser une image figée.
  addEventListener("error", (e) => {
    if (!(e.error instanceof WebAssembly.RuntimeError)) return;
    $("message").textContent = "Le jeu s'est arrêté. Recharge la page pour le relancer.";
    racine.classList.remove("pret"); racine.classList.add("arrete");
    carte.dire("arrete");
  });

  (async () => {
    try {
      await demarrer(await programme());
      $("glcanvas").focus();
      setTimeout(() => { if (!racine.classList.contains("arrete")) racine.classList.add("pret"), carte.dire("pret"); }, 500);
      montrer();
    } catch (e) {
      console.error(e);
      carte.dire("impossible");
      // Ouverte d'un double-clic, une page n'a pas le droit de lire le fichier d'à côté.
      $("message").textContent = location.protocol === "file:" && $("programme").dataset.fichier
        ? "Cette page doit être mise en ligne. Pour l'ouvrir d'un double-clic, prenez Veilleur-page-web.html."
        : "Impossible de démarrer ici. Il faut un navigateur récent avec WebGL et WebAssembly activés.";
    }
  })();
}
