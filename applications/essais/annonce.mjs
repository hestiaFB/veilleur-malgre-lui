// The words of the weather on the web page, against the examples the Linux and Windows applications also pass (jeu/src/annonce.rs).
//   node applications/essais/annonce.mjs            --ecrire : writes the words found in the examples, to be read again before keeping them
import { readFileSync, writeFileSync } from "node:fs";
import assert from "node:assert/strict";
const jeu = new URL("../../jeu/", import.meta.url), lire = (f) => readFileSync(new URL(f, jeu), "utf8");
const annoncer = new Function(`${lire("web/annonce.js").replace("@@TEMPS@@", lire("assets/temps.json"))};return annoncer`)();
const essais = JSON.parse(lire("assets/temps-essais.json"));
if (process.argv.includes("--ecrire")) {
  for (const e of essais) e.dit = annoncer(e.recu);
  writeFileSync(new URL("assets/temps-essais.json", jeu), `[\n${essais.map((e) => JSON.stringify(e)).join(",\n")}\n]\n`);
}
for (const e of essais) assert.deepEqual(annoncer(e.recu), e.dit, e.essai);
console.log(`${essais.length} temps bien dits.`);
