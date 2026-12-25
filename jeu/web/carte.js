// Le mode carte : la page est affichée dans une carte Home Assistant (?carte dans l'adresse).
// Ce fichier passe avant gl.js, pour régler la cadence, la finesse et les gestes.
"use strict";
const CARTE = new URLSearchParams(location.search).has("carte") && window.parent !== window;
/** Ce que la carte envoie, lu par veilleur.js. */
const carte = { ambiance: "", nouveau: false, suivi: false, fige: false, pas: [], dire() {} };

if (CARTE) {
  document.documentElement.classList.add("carte");
  carte.dire = (etat, texte) => window.parent.postMessage({ veilleur: etat, texte }, location.origin);

  // La cadence et la pause. En pause, plus rien n'est dessiné : l'image reste là.
  const image = window.requestAnimationFrame.bind(window);
  // Figée par la page qui montre ce qui se joue, elle ne dessine que les quelques images qu'il faut après chaque changement.
  let cadence = 0, pause = false, images = 0, attente = null, prochaine = 0;
  const tourner = (f) => image((t) => {
    if (pause || (carte.fige && images <= 0)) { attente = f; return; }
    if (cadence) {
      if (t < prochaine - 2) { tourner(f); return; }
      // On garde le rythme, sans rattraper le retard d'un onglet resté caché.
      prochaine = Math.max(prochaine + 1000 / cadence, t);
    }
    images--;
    f(t);
  });
  window.requestAnimationFrame = (f) => { if (pause) attente = f; else tourner(f); return 0; };
  const reprendre = () => { const f = attente; attente = null; if (f) tourner(f); };
  const redessiner = () => { images = 3 + carte.pas.length; if (!pause) reprendre(); };
  window.addEventListener("resize", () => { if (carte.fige) redessiner(); });
  // Un appui sur l'image figée ne doit pas attendre la reprise pour agir.
  window.addEventListener("mousedown", (x) => { if (carte.fige) x.stopImmediatePropagation(); }, { capture: true });

  // La finesse de l'image : c'est elle qui coûte le plus cher sur une tablette. Une petite carte a peu de points à dessiner :
  // elle a droit à toute la finesse de l'écran, tant que l'image reste sous « budget » points.
  let finesse = 2, budget = 0;
  const vraie = Object.getOwnPropertyDescriptor(window, "devicePixelRatio");
  Object.defineProperty(window, "devicePixelRatio", { configurable: true, get: () => Math.min(vraie.get ? vraie.get.call(window) : vraie.value, 3, Math.max(finesse, Math.sqrt(budget / Math.max(1, innerWidth * innerHeight)))) });

  // Le doigt et la molette font défiler le tableau de bord ; un simple appui fait réagir le gardien.
  for (const e of ["touchstart", "touchmove", "touchend", "touchcancel", "wheel"]) window.addEventListener(e, (x) => x.stopImmediatePropagation(), { capture: true, passive: true });
  // Pas de fenêtre d'alerte par-dessus la maison : la carte dit elle-même ce qui ne va pas.
  window.alert = (m) => { console.error(m); carte.dire("impossible"); };
  // Le jeu ne prend jamais le clavier du tableau de bord.
  document.getElementById("glcanvas").focus = () => {};
  document.getElementById("glcanvas").removeAttribute("tabindex");

  const regler = (d) => {
    if (typeof d.ambiance === "string" && d.ambiance !== carte.ambiance) { carte.ambiance = d.ambiance; carte.nouveau = true; }
    if (typeof d.cadence === "number") cadence = Math.min(60, Math.max(0, d.cadence));
    if (typeof d.finesse === "number" && d.finesse !== finesse) { finesse = Math.min(3, Math.max(0.5, d.finesse)); window.onresize?.(); }
    if (typeof d.budget === "number" && d.budget !== budget) { budget = Math.min(4e6, Math.max(0, d.budget)); window.onresize?.(); }
    // Le panneau Hestia-FB lance une saynète précise (« le_bois », ou « le_bois 1 » avec son premier événement), ou la suivante. Ces deux-là appartiennent à veilleur.js.
    if (typeof d.scene === "string") demande = d.scene;
    if (d.suivante === true) commandes |= 1;
    // Une étape (1) ou une scène (2) en arrière ou en avant, une par image : aucun appui ne se perd.
    const pas = { "-1": 32, 1: 64, "-2": 128, 2: 256 }[d.pas];
    if (pas) carte.pas.push(pas);
    if (typeof d.fige === "boolean") carte.fige = d.fige;
    // Une page qui montre ce qui se joue le demande : sans elle, rien n'est envoyé.
    if (typeof d.suivi === "boolean") carte.suivi = d.suivi;
    if (typeof d.pause === "boolean" && d.pause !== pause) { pause = d.pause; if (!pause) reprendre(); }
    if (!pause) carte.fige ? redessiner() : reprendre();
  };
  window.addEventListener("message", (e) => {
    if (e.source === window.parent && e.origin === location.origin && e.data && typeof e.data.veilleur === "object" && e.data.veilleur) regler(e.data.veilleur);
  });
  const p = new URLSearchParams(location.search);
  regler({ cadence: Number(p.get("cadence")) || 0, finesse: Number(p.get("finesse")) || 2, budget: Number(p.get("budget")) || 0 });
  // En plein écran, la carte montre son bouton quand on touche l'image ou qu'on bouge la souris.
  let dit = 0;
  for (const e of ["pointerdown", "pointermove"]) window.addEventListener(e, (x) => { if (x.timeStamp - dit > 500) { dit = x.timeStamp; carte.dire("touche"); } }, { capture: true, passive: true });
  // Une tablette peut reprendre sa carte graphique au bout de quelques heures : la carte relance alors la page.
  document.getElementById("glcanvas").addEventListener("webglcontextlost", () => carte.dire("perdu"));
}
