//! Le temps du moment en mots : une phrase, un petit bulletin et une icône. Les mots sont dans assets/temps.json.
//! web/annonce.js fait la même chose pour la page web ; les deux passent les essais d'assets/temps-essais.json.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Mots { codes: Vec<i64>, icone: String, mots: String, dit: String, icone_nuit: Option<String>, mots_nuit: Option<String>, dit_nuit: Option<String> }
#[derive(Deserialize)]
struct Temps { codes: Vec<Mots>, icones: Value }

/// Ce qui s'écrit dans les réglages et au-dessus de l'île.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Annonce {
    pub phrase: String, pub mots: String, pub icone: String, pub degres: String, pub etendue: String, pub bulletin: String,
    /// Décalage du lieu avec l'heure universelle, en secondes.
    pub decalage: Option<i64>,
}

fn temps() -> &'static Temps {
    static T: OnceLock<Temps> = OnceLock::new();
    T.get_or_init(|| serde_json::from_str(include_str!("../assets/temps.json")).expect("assets/temps.json"))
}
/// Les traits d'une icône, dans un carré de 24 : ["rond", couleur, x, y, rayon] ou ["trait", couleur, épaisseur, x, y, x, y…].
pub fn icone(nom: &str) -> &'static [Value] { temps().icones[nom].as_array().map_or(&[], |l| l) }

fn trouver(code: i64) -> Option<&'static Mots> { temps().codes.iter().find(|t| t.codes.contains(&code)) }
fn chiffre(n: i64) -> String { n.to_string().replace('-', "−") }
/// Comme Math.round en JavaScript : 0,5 monte toujours.
fn rond(v: &Value) -> Option<i64> { v.as_f64().map(|v| (v + 0.5).floor() as i64) }
fn famille(code: i64) -> &'static str {
    match code { 95.. => "l'orage", 56 | 57 | 66 | 67 => "la pluie verglaçante", 71..=77 | 85 | 86 => "la neige", 51..=82 => "la pluie", _ => "" }
}

/// De la réponse d'Open-Meteo à ce qui s'écrit. Rien sans temps relevé.
pub fn annoncer(j: &Value) -> Option<Annonce> {
    let c = &j["current"];
    let code = c["weather_code"].as_i64()?;
    let (t, degres) = (trouver(code)?, rond(&c["temperature_2m"])?);
    let nuit = c["is_day"].as_i64() == Some(0);
    let choisir = |n: &Option<String>, j: &String| if nuit { n.as_ref().unwrap_or(j).clone() } else { j.clone() };
    let ressenti = rond(&c["apparent_temperature"]).filter(|r| (r - degres).abs() >= 3).map_or(String::new(), |r| format!(" (ressenti {}\u{a0}°C)", chiffre(r)));
    let rafales = rond(&c["wind_gusts_10m"]).unwrap_or(0);
    let vent = if rafales >= 50 { format!(", avec des rafales à {rafales}\u{a0}km/h") } else if c["wind_speed_10m"].as_f64().is_some_and(|v| v >= 25.0) { ", avec du vent".into() } else { String::new() };
    let phrase = format!("{} et il fait {}\u{a0}°C{ressenti}{vent}.", choisir(&t.dit_nuit, &t.dit), chiffre(degres));

    // Ce qui change dans les douze heures qui viennent, à l'heure du lieu.
    let maintenant = c["time"].as_str().unwrap_or("");
    let suite: Vec<(&str, i64)> = j["hourly"]["time"].as_array().into_iter().flatten().enumerate()
        .filter_map(|(i, h)| Some((h.as_str()?, j["hourly"]["weather_code"][i].as_i64()?))).filter(|(h, _)| *h > maintenant).take(12).collect();
    let quand = |h: &str| {
        let n: u32 = h.get(11..13).and_then(|n| n.parse().ok()).unwrap_or(0);
        let demain = h.get(..10) != maintenant.get(..10);
        let heure = match n { 0 => "minuit".into(), 12 => "midi".into(), n => format!("{n}\u{a0}h") };
        format!("{}vers {heure}{}", if demain && n >= 6 { "demain " } else { "" }, if demain && (1..6).contains(&n) { " cette nuit" } else { "" })
    };
    let mut dits = vec![];
    if !suite.is_empty() {
        let ici = famille(code);
        dits.push(if !ici.is_empty() {
            let sujet = format!("{}{}", ici[..1].to_uppercase(), &ici[1..]);
            match (0..suite.len()).find(|&i| famille(suite[i].1).is_empty() && suite.get(i + 1).is_none_or(|s| famille(s.1).is_empty())) {
                Some(i) => format!("{sujet} devrait s'arrêter {}.", quand(suite[i].0)),
                None => format!("{sujet} devrait durer."),
            }
        } else {
            match suite.iter().find(|s| !famille(s.1).is_empty()) {
                Some((h, k)) => format!("{} {}.", match famille(*k) { "l'orage" => "Orage prévu", "la neige" => "Neige prévue", "la pluie" => "Pluie prévue", _ => "Pluie verglaçante prévue" }, quand(h)),
                None => "Temps sec pour les douze heures qui viennent.".into(),
            }
        });
    }
    let jour = |i: usize| Some((rond(&j["daily"]["temperature_2m_min"][i])?, rond(&j["daily"]["temperature_2m_max"][i])?));
    if let (Some(d), Some((m, x))) = (j["daily"]["weather_code"][1].as_i64().and_then(trouver), jour(1)) {
        let mut l = d.mots.chars();
        let premiere = l.next().map_or(String::new(), |p| p.to_lowercase().collect());
        dits.push(format!("Demain\u{a0}: {premiere}{}, de\u{a0}{}\u{a0}à\u{a0}{}\u{a0}°C.", l.as_str(), chiffre(m), chiffre(x)));
    }
    Some(Annonce {
        phrase, mots: choisir(&t.mots_nuit, &t.mots), icone: choisir(&t.icone_nuit, &t.icone), degres: chiffre(degres),
        etendue: jour(0).map_or(String::new(), |(m, x)| format!("{} – {}°", chiffre(m), chiffre(x))), bulletin: dits.join(" "), decalage: j["utc_offset_seconds"].as_i64(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les mêmes essais que la page web (applications/essais/annonce.mjs).
    #[test]
    fn les_memes_mots_que_la_page() {
        let l: Vec<Value> = serde_json::from_str(include_str!("../assets/temps-essais.json")).unwrap();
        for e in &l { assert_eq!(serde_json::to_value(annoncer(&e["recu"])).unwrap(), e["dit"], "{}", e["essai"]); }
        assert!(l.len() > 5);
    }
    /// Chaque code que le jeu connaît (dehors.rs) a ses mots, une seule fois, et une icône qui existe.
    #[test]
    fn chaque_code_a_ses_mots() {
        for code in [0, 1, 2, 3, 45, 48, 51, 53, 55, 56, 57, 61, 63, 65, 66, 67, 71, 73, 75, 77, 80, 81, 82, 85, 86, 95, 96, 97, 99] {
            assert_eq!(temps().codes.iter().filter(|t| t.codes.contains(&code)).count(), 1, "{code}");
        }
        for t in &temps().codes { for i in [Some(&t.icone), t.icone_nuit.as_ref()].into_iter().flatten() { assert!(!icone(i).is_empty(), "{i}"); } }
    }
}
