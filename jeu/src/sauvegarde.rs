//! Ce qu'on a déjà vu, gardé d'une fois sur l'autre.
use crate::plateforme;
use crate::scenes::Trace;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sauvegarde {
    /// Nombre de sketchs joués. Le tout premier est toujours l'arrivée du gardien.
    pub sketchs: u32,
    /// Ce qui est déjà sorti de chaque pioche, dans la tournée en cours.
    pub vus: Vec<String>,
    /// Ce que l'île garde, et pour combien de scénettes encore.
    pub traces: Vec<(Trace, u8)>,
    /// L'histoire en cours, son prochain épisode, et le premier jour où il peut se jouer.
    pub histoire: (u8, u8), pub des: i32,
    /// L'humeur de la mouette, de -5 à 5.
    pub humeur: i8,
}

impl Sauvegarde {
    pub fn charger() -> Self {
        plateforme::lire_sauvegarde().and_then(|t| ron::from_str::<Self>(&t).ok()).unwrap_or_default()
    }
    pub fn ecrire(&self) { if let Ok(t) = ron::to_string(self) { plateforme::ecrire_sauvegarde(&t); } }
}
