// Garde l'île sur l'appareil : elle s'ouvre même sans connexion. Une nouvelle version remplace tout d'un coup.
const NOM = "veilleur-@@EMPREINTE@@", FICHIERS = ["./", "veilleur.wasm?v=@@EMPREINTE@@", "manifest.webmanifest", "icone-192.png", "icone-512.png"];
addEventListener("install", (e) => e.waitUntil(caches.open(NOM).then((c) => c.addAll(FICHIERS.map((f) => new Request(f, { cache: "reload" })))).then(() => skipWaiting())));
addEventListener("activate", (e) => e.waitUntil(caches.keys().then((l) => Promise.all(l.filter((n) => n.startsWith("veilleur-") && n !== NOM).map((n) => caches.delete(n)))).then(() => clients.claim())));
addEventListener("fetch", (e) => {
  const u = new URL(e.request.url);
  if (e.request.method !== "GET" || u.origin !== location.origin) return;
  e.respondWith(caches.open(NOM).then((c) => c.match(e.request, { ignoreSearch: e.request.mode === "navigate" })).then((r) => r ?? fetch(e.request)));
});
