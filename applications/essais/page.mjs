// Opens the web page in a browser, looks for a town, waits for the real weather of Open-Meteo, then goes offline.
//   node applications/essais/page.mjs [folder for the pictures]      (after jeu/web/construire.sh)
//   --simule : a made up answer instead of Open-Meteo, for a computer that cannot reach it
import { createServer } from "node:http";
import { readFile, mkdir } from "node:fs/promises";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
const { chromium } = createRequire(new URL("../../card/package.json", import.meta.url))("playwright");
const site = fileURLToPath(new URL("../../jeu/web/site/", import.meta.url));
const args = process.argv.slice(2), simule = args.includes("--simule"), dossier = args.find((a) => !a.startsWith("--")) ?? "essais";
await mkdir(dossier, { recursive: true });
const types = { html: "text/html", js: "text/javascript", wasm: "application/wasm", png: "image/png", webmanifest: "application/manifest+json" };
const serveur = createServer(async (q, r) => {
  const nom = new URL(q.url, "http://x").pathname.slice(1) || "index.html";
  try { const o = await readFile(site + nom); r.writeHead(200, { "content-type": types[nom.split(".").pop()] ?? "text/plain" }).end(o); } catch { r.writeHead(404).end(); }
}).listen(0, "127.0.0.1");
await new Promise((f) => serveur.once("listening", f));
const site_en_ligne = `http://127.0.0.1:${serveur.address().port}/`;
const navigateur = await chromium.launch({ args: ["--use-gl=swiftshader", "--enable-unsafe-swiftshader"] });

async function essai(nom, options, adresse = site_en_ligne) {
  const contexte = await navigateur.newContext({ locale: "fr-FR", ...options }), page = await contexte.newPage(), fautes = [];
  page.on("pageerror", (e) => fautes.push(e.message));
  if (simule) {
    const json = (corps) => (r) => r.fulfill({ json: corps, headers: { "access-control-allow-origin": "*" } });
    await contexte.route("https://geocoding-api.open-meteo.com/**", json({ results: [{ name: "Brest", latitude: 52.09, longitude: 23.68, country: "Biélorussie", country_code: "BY" }, { name: "Brest", latitude: 48.39029, longitude: -4.48628, admin1: "Bretagne", admin2: "Finistère", country: "France", country_code: "FR" }] }));
    const heures = Array.from({ length: 48 }, (_, i) => `2026-12-${27 + Math.floor(i / 24)}T${String(i % 24).padStart(2, "0")}:00`);
    await contexte.route("https://api.open-meteo.com/**", json({ utc_offset_seconds: 3600, current: { time: "2026-12-27T14:15", interval: 900, weather_code: 63, cloud_cover: 100, precipitation: 1.2, wind_speed_10m: 35, wind_gusts_10m: 60, temperature_2m: 7.4, apparent_temperature: 2.1, is_day: 1 },
      hourly: { time: heures, weather_code: heures.map((_, i) => (i < 18 ? 63 : 3)) }, daily: { weather_code: [63, 80], temperature_2m_min: [4.2, 2.6], temperature_2m_max: [11.8, 9.4] } }));
  }
  const photo = (n) => page.screenshot({ path: `${dossier}/page-${nom}-${n}.png` });
  await page.goto(adresse);
  await page.waitForSelector("html.pret", { timeout: 60000 });
  assert(await page.isVisible("#reglages"), "the settings open the first time");
  await photo("accueil");
  await page.fill("#ville", "Brest"); await page.press("#ville", "Enter");
  await page.click("#lieux li:first-child button:has-text('Bretagne')", { timeout: 20000 });
  await page.waitForFunction(() => / et il fait −?\d+\s°C.*\.$/.test(document.getElementById("phrase").textContent), null, { timeout: 20000 });
  assert(!(await page.isVisible("#ville")) && (await page.textContent("#nom")) === "Brest" && /Demain\s: /.test(await page.textContent("#bulletin")), "the weather takes the place of the search");
  await page.click("#duree label:nth-child(5)");
  assert(!(await page.isVisible("#bandeau")), "nothing over the island unless asked for");
  await page.check("#infos");
  assert.match(await page.textContent("#bandeau"), /^Brest.*\d\d:\d\d.*Bulletin du jour.*En ce moment.*°C/);
  await photo("reglages");
  const ambiance = await page.evaluate(() => carte.ambiance);
  console.log(nom, await page.textContent("#phrase"), await page.textContent("#bulletin"), ambiance);
  assert.match(ambiance, /^code \d+,couvert [\d.]+,mm [\d.]+,kmh [\d.]+,rafales [\d.]+,degres -?[\d.]+,latitude 48\.39,longitude -4\.49,duree 300$/);
  await page.click("#reglages .fini"); await page.waitForTimeout(5000); await photo("ile");
  if (adresse !== site_en_ligne) { assert.deepEqual(fautes, []); return contexte.close(); }
  // Everything is on the device: it opens again without the network.
  await page.evaluate(() => navigator.serviceWorker.ready);
  await contexte.setOffline(true); await page.reload(); await page.waitForSelector("html.pret", { timeout: 60000 });
  assert(!(await page.isVisible("#reglages")) && (await page.evaluate(() => carte.ambiance)).startsWith("code "), "the town and the weather are kept");
  assert.match(await page.textContent("#bandeau"), /En ce moment/);
  // As the Android screen saver: the weather stays, without any button.
  await page.goto(`${adresse}?veille`); await page.waitForSelector("html.pret", { timeout: 60000 });
  assert((await page.isVisible("#bandeau")) && !(await page.isVisible("nav")), "the screen saver keeps the weather"); await photo("veille");
  assert.deepEqual(fautes, []);
  await contexte.close();
}
const essais = await Promise.allSettled([essai("ordinateur", { viewport: { width: 1280, height: 720 } }), essai("telephone", { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true }),
  // The page in one file, opened with a double click.
  essai("fichier", { viewport: { width: 1280, height: 720 } }, new URL("../../jeu/web/index.html", import.meta.url).href)]);
await navigateur.close(); serveur.close();
for (const e of essais) if (e.status === "rejected") { console.error(e.reason); process.exitCode = 1; }
