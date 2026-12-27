// Le temps du moment en mots : une phrase, un petit bulletin et une icône. Les mots sont dans assets/temps.json.
// src/annonce.rs fait la même chose pour Linux et Windows ; les deux passent les essais d'assets/temps-essais.json.
"use strict";
const TEMPS = @@TEMPS@@;
/** De la réponse d'Open-Meteo à ce qui s'écrit. Rien sans temps relevé. */
function annoncer(j) {
  const c = j?.current ?? {}, nombre = (v) => (Number.isFinite(v) ? Math.round(v) || 0 : null), chiffre = (v) => String(v).replace("-", "−");
  const trouver = (code) => TEMPS.codes.find((t) => t.codes.includes(code));
  const temps = trouver(c.weather_code), degres = nombre(c.temperature_2m);
  if (!temps || degres === null) return null;
  const nuit = c.is_day === 0, ressenti = nombre(c.apparent_temperature), rafales = nombre(c.wind_gusts_10m) ?? 0;
  const vent = rafales >= 50 ? `, avec des rafales à ${rafales}\u00a0km/h` : c.wind_speed_10m >= 25 ? ", avec du vent" : "";
  const phrase = `${(nuit && temps.dit_nuit) || temps.dit} et il fait ${chiffre(degres)}\u00a0°C${ressenti !== null && Math.abs(ressenti - degres) >= 3 ? ` (ressenti ${chiffre(ressenti)}\u00a0°C)` : ""}${vent}.`;

  // Ce qui change dans les douze heures qui viennent, à l'heure du lieu.
  const famille = (code) => (code >= 95 ? "l'orage" : [56, 57, 66, 67].includes(code) ? "la pluie verglaçante" : (code >= 71 && code <= 77) || code === 85 || code === 86 ? "la neige" : code >= 51 && code <= 82 ? "la pluie" : "");
  const PREVU = { "l'orage": "Orage prévu", "la pluie verglaçante": "Pluie verglaçante prévue", "la neige": "Neige prévue", "la pluie": "Pluie prévue" };
  const suite = (j.hourly?.time ?? []).map((h, i) => [h, j.hourly.weather_code?.[i]]).filter(([h, code]) => h > (c.time ?? "") && Number.isFinite(code)).slice(0, 12);
  const quand = (h) => { const n = Number(h.slice(11, 13)), demain = h.slice(0, 10) !== c.time.slice(0, 10); return `${demain && n >= 6 ? "demain " : ""}vers ${n === 0 ? "minuit" : n === 12 ? "midi" : `${n}\u00a0h`}${demain && n > 0 && n < 6 ? " cette nuit" : ""}`; };
  const ici = famille(c.weather_code), dits = [];
  if (suite.length) {
    if (ici) {
      const fin = suite.findIndex(([, code], i) => !famille(code) && !famille(suite[i + 1]?.[1] ?? 0)), sujet = ici[0].toUpperCase() + ici.slice(1);
      dits.push(fin < 0 ? `${sujet} devrait durer.` : `${sujet} devrait s'arrêter ${quand(suite[fin][0])}.`);
    } else {
      const debut = suite.find(([, code]) => famille(code));
      dits.push(debut ? `${PREVU[famille(debut[1])]} ${quand(debut[0])}.` : "Temps sec pour les douze heures qui viennent.");
    }
  }
  const jour = (i) => [nombre(j.daily?.temperature_2m_min?.[i]), nombre(j.daily?.temperature_2m_max?.[i])];
  const [mini, maxi] = jour(0), [m, x] = jour(1), demain = trouver(j.daily?.weather_code?.[1]);
  if (demain && m !== null && x !== null) dits.push(`Demain\u00a0: ${demain.mots[0].toLowerCase()}${demain.mots.slice(1)}, de\u00a0${chiffre(m)}\u00a0à\u00a0${chiffre(x)}\u00a0°C.`);
  return { phrase, mots: (nuit && temps.mots_nuit) || temps.mots, icone: (nuit && temps.icone_nuit) || temps.icone, degres: chiffre(degres), etendue: mini !== null && maxi !== null ? `${chiffre(mini)} – ${chiffre(maxi)}°` : "", bulletin: dits.join(" "), decalage: Number.isFinite(j.utc_offset_seconds) ? j.utc_offset_seconds : null };
}
