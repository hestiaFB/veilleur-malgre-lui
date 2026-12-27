//! Les applications Linux et Windows : l'endroit choisi, la durée, et la vraie météo demandée à Open-Meteo.
//! La page web fait le même travail dans web/dehors.js. Rien n'est envoyé d'autre que la ville cherchée et l'endroit, arrondi à un kilomètre.
use crate::annonce::{annoncer, Annonce};
use crate::plateforme::{ecrire, fichier_config, fichier_donnees};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lieu { pub nom: String, #[serde(default)] pub detail: String, pub lat: f64, pub lon: f64 }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Choix { pub lieu: Option<Lieu>, /** Durée d'une histoire, en minutes. */ pub duree: u8, /** La météo au-dessus de l'île. */ pub infos: bool }
impl Default for Choix { fn default() -> Self { Choix { lieu: None, duree: 3, infos: false } } }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Releve { ici: String, quand: u64, mots: String, #[serde(default)] dit: Option<Annonce> }

const AGE: u64 = 15 * 60;
const TROP_VIEUX: u64 = 3 * 3600;

fn maintenant() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) }
fn ici(l: &Lieu) -> String { format!("{:.2},{:.2}", l.lat, l.lon) }

impl Choix {
    /// Rien si le Veilleur n'a encore jamais été réglé.
    pub fn charger() -> Option<Choix> { ron::from_str(&std::fs::read_to_string(fichier_config("reglages.ron")?).ok()?).ok() }
    pub fn garder(&self) {
        let Some(f) = fichier_config("reglages.ron") else { return };
        if let Ok(t) = ron::ser::to_string_pretty(self, Default::default()) { ecrire(&f, &t); }
    }
    /// Ce que le jeu reçoit, dans le même langage que la page web. Rien : il choisit lui-même un temps et son rythme.
    fn ambiance(&self, r: Option<&Releve>, t: u64) -> Option<String> {
        if self.lieu.is_none() && self.duree == 3 { return None; }
        let duree = self.duree as u32 * 60;
        Some(match &self.lieu {
            Some(l) => {
                let mots = r.filter(|r| r.ici == ici(l) && t.saturating_sub(r.quand) < TROP_VIEUX).map_or("nuages 0.3", |r| &r.mots);
                format!("{mots},latitude {:.2},longitude {:.2},duree {duree}", l.lat, l.lon)
            }
            None => format!("nuages 0.3,duree {duree}"),
        })
    }
}

/// Le temps relevé, en mots pour le jeu (voir dehors.rs).
fn mots(j: &Value) -> Option<String> {
    let c = j.get("current")?;
    let v = |k: &str| c.get(k).and_then(Value::as_f64);
    v("weather_code")?;
    // La pluie est celle des dernières minutes : on la ramène à une heure.
    let heure = v("precipitation").map(|p| p * 3600.0 / v("interval").filter(|i| *i > 0.0).unwrap_or(900.0));
    let l = [("code", v("weather_code")), ("couvert", v("cloud_cover")), ("mm", heure), ("kmh", v("wind_speed_10m")), ("rafales", v("wind_gusts_10m")), ("degres", v("temperature_2m"))];
    Some(l.iter().filter_map(|(k, v)| v.map(|v| format!("{k} {}", (v * 100.0).round() / 100.0))).collect::<Vec<_>>().join(","))
}

/// Le pays de l'ordinateur (LANG=fr_BE.UTF-8), sinon la France.
fn pays() -> String { std::env::var("LANG").ok().and_then(|l| l.split(['_', '.']).nth(1).filter(|p| p.len() == 2).map(String::from)).unwrap_or("FR".into()) }

/// Les villes trouvées, cinq au plus, celles de `pays` d'abord : il y a un Brest plus grand en Biélorussie.
fn villes(j: &Value, pays: &str) -> Vec<Lieu> {
    let mut l: Vec<&Value> = j.get("results").and_then(Value::as_array).into_iter().flatten().collect();
    l.sort_by_key(|v| v.get("country_code").and_then(Value::as_str) != Some(pays));
    l.into_iter().filter_map(|v| {
        let t = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("");
        let nom = t("name").to_string();
        let detail = [t("admin2"), t("admin1"), t("country")].into_iter().filter(|x| !x.is_empty() && *x != nom).collect::<Vec<_>>().join(", ");
        let rond = |k: &str| v.get(k).and_then(Value::as_f64).map(|x| (x * 100.0).round() / 100.0);
        Some(Lieu { nom, detail, lat: rond("latitude")?, lon: rond("longitude")? })
    }).take(5).collect()
}

/// Un des serveurs reste parfois muet une fois la connexion ouverte : on n'attend pas longtemps, on recommence.
fn demander(hote: &str, chemin: &str, parametres: &[(&str, &str)]) -> Result<Value, String> {
    for _ in 0..3 {
        match une_fois(hote, chemin, parametres) { Ok(j) => return Ok(j), Err(e) => eprintln!("{hote} : {e}, nouvel essai") }
        std::thread::sleep(Duration::from_secs(1));
    }
    une_fois(hote, chemin, parametres)
}
fn une_fois(hote: &str, chemin: &str, parametres: &[(&str, &str)]) -> Result<Value, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(6))).user_agent("veilleur").build().into();
    // Pour les essais seulement : un faux service, sur cette machine.
    #[cfg(debug_assertions)]
    let base = std::env::var("VEILLEUR_ESSAI").unwrap_or(format!("https://{hote}"));
    #[cfg(not(debug_assertions))]
    let base = format!("https://{hote}");
    let t = agent.get(format!("{base}/v1/{chemin}")).query_pairs(parametres.iter().copied()).call().and_then(|mut r| r.body_mut().read_to_string()).map_err(|e| e.to_string())?;
    serde_json::from_str(&t).map_err(|e| e.to_string())
}

pub fn chercher(ville: &str) -> Result<Vec<Lieu>, String> {
    demander("geocoding-api.open-meteo.com", "search", &[("name", ville), ("count", "20"), ("language", "fr")]).map(|j| villes(&j, &pays()))
}
fn relever(l: &Lieu) -> Result<(String, Option<Annonce>), String> {
    let j = demander("api.open-meteo.com", "forecast", &[("latitude", &format!("{:.2}", l.lat)), ("longitude", &format!("{:.2}", l.lon)),
        ("timezone", "auto"), ("forecast_days", "2"), ("hourly", "weather_code"), ("daily", "weather_code,temperature_2m_max,temperature_2m_min"),
        ("current", "weather_code,cloud_cover,precipitation,wind_speed_10m,wind_gusts_10m,temperature_2m,apparent_temperature,is_day")])?;
    Ok((mots(&j).ok_or("réponse incomplète")?, annoncer(&j)))
}

static NOUVEAU: Mutex<Option<String>> = Mutex::new(None);
static CIEL: Mutex<Option<(String, u64, Result<Annonce, ()>)>> = Mutex::new(None);
static FIL: Mutex<Option<Sender<Choix>>> = Mutex::new(None);

/// Une nouvelle météo attend-elle d'être lue ?
pub fn attend() -> bool { NOUVEAU.lock().is_ok_and(|n| n.is_some()) }
pub fn prendre() -> Option<String> { NOUVEAU.lock().ok()?.take() }
/// Ce que dit le dernier relevé de ce lieu, ou un échec. Rien tant qu'il n'est pas revenu, ou s'il est trop vieux.
pub fn dernier(l: &Lieu) -> Option<Result<Annonce, ()>> { CIEL.lock().ok()?.as_ref().filter(|(i, quand, _)| *i == ici(l) && maintenant().saturating_sub(*quand) < TROP_VIEUX).map(|(_, _, r)| r.clone()) }

/// Lance la veille du temps, ou lui donne un nouveau réglage.
pub fn suivre(c: &Choix) {
    let Ok(mut fil) = FIL.lock() else { return };
    let tx = fil.get_or_insert_with(|| { let (tx, rx) = channel(); std::thread::spawn(move || veiller(rx)); tx });
    tx.send(c.clone()).ok();
}

fn veiller(rx: Receiver<Choix>) {
    let cache = fichier_donnees("releve.ron");
    let mut releve: Option<Releve> = cache.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| ron::from_str(&t).ok());
    let Ok(mut choix) = rx.recv() else { return };
    let mut essai = 0;
    let publier = |c: &Choix, r: Option<&Releve>| if let (Some(t), Ok(mut n)) = (c.ambiance(r, maintenant()), NOUVEAU.lock()) { *n = Some(t); };
    let noter = |l: &Lieu, r: Option<&Releve>| if let Ok(mut c) = CIEL.lock() {
        *c = Some(match r.filter(|r| r.ici == ici(l) && maintenant().saturating_sub(r.quand) < TROP_VIEUX).and_then(|r| Some((r.quand, r.dit.clone()?))) { Some((quand, dit)) => (ici(l), quand, Ok(dit)), None => (ici(l), maintenant(), Err(())) });
    };
    publier(&choix, releve.as_ref());
    loop {
        if let Some(l) = choix.lieu.clone() {
            let frais = releve.as_ref().filter(|r| r.dit.is_some() && r.ici == ici(&l) && maintenant().saturating_sub(r.quand) < AGE);
            if let Some(r) = frais { noter(&l, Some(r)); }
            // Hors ligne, on ne redemande pas à chaque minute.
            else if maintenant().saturating_sub(essai) >= 2 * 60 {
                essai = maintenant();
                match relever(&l) {
                    Ok((mots, dit)) => {
                        let r = Releve { ici: ici(&l), quand: maintenant(), mots, dit };
                        if let (Some(f), Ok(t)) = (&cache, ron::to_string(&r)) { ecrire(f, &t); }
                        noter(&l, Some(&r)); releve = Some(r);
                    }
                    Err(e) => { eprintln!("Météo : {e}"); noter(&l, releve.as_ref()); }
                }
                publier(&choix, releve.as_ref());
            }
        }
        match rx.recv_timeout(Duration::from_secs(60)) {
            Ok(c) => { if c.lieu != choix.lieu { essai = 0; } choix = c; publier(&choix, releve.as_ref()); }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn la_reponse_devient_un_ciel() {
        let j = json!({"current": {"interval": 900, "weather_code": 63, "cloud_cover": 100, "precipitation": 1.2, "wind_speed_10m": 35.0, "wind_gusts_10m": 60, "temperature_2m": 7.4}});
        assert_eq!(mots(&j).unwrap(), "code 63,couvert 100,mm 4.8,kmh 35,rafales 60,degres 7.4");
        assert_eq!(mots(&json!({"current": {}})), None);
        assert_eq!(mots(&json!({"error": true})), None);
    }
    #[test]
    fn les_villes_trouvees() {
        let j = json!({"results": [{"name": "Brest", "latitude": 48.39029, "longitude": -4.48628, "admin1": "Bretagne", "admin2": "Finistère", "country": "France", "country_code": "FR"}, {"name": "Sans lieu"}, {"name": "Brest", "latitude": 52.09, "longitude": 23.68, "country": "Biélorussie", "country_code": "BY"}]});
        assert_eq!(villes(&j, "BY")[0].lat, 52.09);
        assert_eq!(villes(&j, "FR")[..1], [Lieu { nom: "Brest".into(), detail: "Finistère, Bretagne, France".into(), lat: 48.39, lon: -4.49 }]);
        assert!(villes(&json!({"generationtime_ms": 0.5}), "FR").is_empty());
    }
    /// La vraie réponse d'Open-Meteo, à la demande : cargo test en_ligne -- --ignored
    #[test]
    #[ignore = "demande Internet"]
    fn en_ligne() {
        let l = chercher("Brest").unwrap();
        assert!(l.iter().any(|l| l.nom == "Brest" && l.detail.contains("France")), "{l:?}");
        let (m, dit) = relever(&l[0]).unwrap();
        println!("{m}\n{dit:?}");
        let dit = dit.unwrap();
        assert!(!dit.bulletin.is_empty() && !dit.etendue.is_empty() && dit.decalage.is_some());
        for k in ["code ", "couvert ", "mm ", "kmh ", "rafales ", "degres "] { assert!(m.contains(k), "{k} manque : {m}"); }
    }
    /// Un vieux relevé, ou celui d'une autre ville, ne fait plus le temps de l'île.
    #[test]
    fn ce_que_le_jeu_recoit() {
        let l = Lieu { nom: "Brest".into(), detail: String::new(), lat: 48.39, lon: -4.49 };
        let mut c = Choix::default();
        assert_eq!(c.ambiance(None, 0), None);
        c.duree = 5;
        assert_eq!(c.ambiance(None, 0).unwrap(), "nuages 0.3,duree 300");
        c.lieu = Some(l);
        let r = Releve { ici: "48.39,-4.49".into(), quand: 1000, mots: "code 3".into(), dit: None };
        assert_eq!(c.ambiance(Some(&r), 2000).unwrap(), "code 3,latitude 48.39,longitude -4.49,duree 300");
        assert!(c.ambiance(Some(&r), 1000 + TROP_VIEUX).unwrap().starts_with("nuages 0.3,"));
        assert!(c.ambiance(Some(&Releve { ici: "0.00,0.00".into(), ..r }), 2000).unwrap().starts_with("nuages 0.3,"));
        assert_eq!(ron::from_str::<Choix>(&ron::to_string(&c).unwrap()).unwrap(), c);
    }
}
