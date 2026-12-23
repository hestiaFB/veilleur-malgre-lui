//! Ce qu'on a déjà vu, gardé d'une fois sur l'autre.
use crate::plateforme;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sauvegarde {
    /// Nombre de sketchs joués. Le tout premier est toujours l'arrivée du gardien.
    pub sketchs: u32,
    /// Ce qui est déjà sorti de chaque pioche, dans la tournée en cours.
    pub vus: Vec<String>,
    /// Où en est sa radio, de 0 (rien) à 4 (elle marche).
    pub radio: u8,
}

impl Sauvegarde {
    pub fn charger() -> Self {
        plateforme::lire_sauvegarde().and_then(|t| ron::from_str::<Self>(&t).ok()).unwrap_or_default()
    }
    pub fn ecrire(&self) { if let Ok(t) = ron::to_string(self) { plateforme::ecrire_sauvegarde(&t); } }
}
