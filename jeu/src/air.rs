//! L'air du moment : ce que la météo fait au décor. Il change toujours en douceur.
use crate::scenes::Ciel;
use crate::temps::Meteo;

/// Chaque valeur va de 0 (rien) à 1 (beaucoup). La pluie et la neige vont jusqu'à 2 : un vrai déluge. La brume va jusqu'à 1,5 : on n'y voit plus rien.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Air { pub nuages: f32, pub pluie: f32, pub neige: f32, pub grele: f32, pub brume: f32, pub vent: f32, pub orage: f32,
    /// 1 dès 30 °C. Il ne change pas le ciel, seulement ce que fait le gardien.
    pub chaleur: f32,
    /// 1 dès 0 °C : le givre sur l'île, et son souffle qui fume.
    pub gel: f32,
    /// Un voile d'altitude sur tout le ciel, et son anneau autour du soleil ou de la lune.
    pub voile: f32,
    /// La brume ne couvre pas tout : elle passe par gros bancs, avec des trous.
    pub bancs: f32,
    /// La pluie est toute fine : des gouttelettes qui flottent plus qu'elles ne tombent.
    pub bruine: f32,
    /// La pluie gèle en touchant l'île : tout brille, et tout glisse.
    pub verglas: f32 }

pub const TEMPETE: Air = Air { nuages: 1.2, pluie: 2.0, neige: 0.0, grele: 0.0, brume: 0.0, vent: 1.0, orage: 0.0, chaleur: 0.0, gel: 0.0, voile: 0.0, bancs: 0.0, bruine: 0.0, verglas: 0.0 };

impl Air {
    /// Sans vraie météo : les trois temps tirés au sort.
    pub fn de(m: Meteo) -> Air {
        match m {
            Meteo::Clair => Air { nuages: 0.16, ..Air::default() },
            Meteo::Nuages => Air { nuages: 0.58, ..Air::default() },
            Meteo::Pluie => Air { nuages: 1.0, pluie: 1.0, ..Air::default() },
        }
    }
    /// Le temps qu'une carte apporte avec elle quand on la choisit au menu.
    pub fn pour(c: Ciel) -> Air {
        match c {
            Ciel::Orage => Air { nuages: 1.0, pluie: 1.0, orage: 1.0, ..Air::default() },
            Ciel::Vent => Air { nuages: 0.3, vent: 0.8, ..Air::default() },
            Ciel::Neige | Ciel::NeigeAuSol => Air { nuages: 0.8, neige: 0.3, ..Air::default() },
            Ciel::Brume => Air { nuages: 0.0, brume: 1.0, ..Air::default() },
            Ciel::PluieEtVent => Air { nuages: 1.0, pluie: 1.0, vent: 0.7, ..Air::default() },
            Ciel::Chaud => Air { nuages: 0.05, chaleur: 1.0, ..Air::default() },
            Ciel::Pluie => Air { nuages: 1.0, pluie: 1.0, ..Air::default() },
            Ciel::Grele => Air { nuages: 1.0, grele: 1.0, ..Air::default() },
            Ciel::Beau => Air { nuages: 0.08, ..Air::default() },
            Ciel::Couvert => Air { nuages: 0.85, ..Air::default() },
            Ciel::Eclaircie => Air { nuages: 0.35, ..Air::default() },
            Ciel::Gel => Air { nuages: 0.12, gel: 1.0, ..Air::default() },
        }
    }
    /// Rejoint `but` en `duree` secondes au plus.
    pub fn vers(&mut self, but: &Air, dt: f32, duree: f32) {
        let k = dt / duree;
        for (a, b) in [(&mut self.nuages, but.nuages), (&mut self.pluie, but.pluie), (&mut self.neige, but.neige), (&mut self.grele, but.grele), (&mut self.brume, but.brume), (&mut self.vent, but.vent), (&mut self.orage, but.orage), (&mut self.chaleur, but.chaleur), (&mut self.gel, but.gel), (&mut self.voile, but.voile), (&mut self.bancs, but.bancs), (&mut self.bruine, but.bruine), (&mut self.verglas, but.verglas)] {
            *a += (b - *a).clamp(-k, k);
        }
    }
    /// Nombre de nuages. Le dernier est à moitié transparent s'il y en a 3,5. Aucun par ciel clair, ni sous un voile : comme dans Hestia Weather.
    pub fn couvert(&self) -> f32 {
        let k = ((self.nuages - 0.1) / 0.1).clamp(0.0, 1.0);
        (1.5 + 9.5 * self.nuages) * k * k * (3.0 - 2.0 * k) * (1.0 - self.voile.clamp(0.0, 1.0))
    }
    /// Le plafond de nuages, de 0 (aucun) à 1 (tout est bouché). Rien par éclaircies. Sous des averses, il est un peu moins serré.
    pub fn plafond(&self) -> f32 {
        let doux = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
        let averse = 0.8 * doux((self.pluie + self.neige + self.grele + self.orage) / 0.3) * doux((self.nuages - 0.45) / 0.15);
        doux((self.nuages - 0.7) / 0.12).max(averse) * (1.0 - self.voile.clamp(0.0, 1.0))
    }
    /// Grisaille du ciel, de 0 à 1.
    pub fn gris(&self) -> f32 {
        let pluie = if self.pluie < 1.0 { 0.86 * self.pluie.max(0.0).sqrt() } else { 0.86 + 0.14 * (self.pluie - 1.0) };
        [pluie, 0.76 * self.bruine, 0.76 * self.verglas, 0.78 * (self.neige * 4.5).min(1.0), 0.9 * self.grele, 0.7 * self.brume.min(1.0), 0.95 * self.orage, (self.nuages - 0.7).clamp(0.0, 0.3) * 1.7]
            .into_iter().fold(0.0, f32::max).min(1.0)
    }
    /// Ce qu'on voit encore du soleil ou de la lune, de 0 à 1.
    pub fn astre(&self) -> f32 {
        let voile = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
        // Dans le brouillard dense, on ne sait même plus où il est.
        (1.0 - voile((self.brume - 1.0) / 0.4)) * voile((0.88 - self.gris()) / 0.4) * (1.0 - voile((self.nuages - 0.7) / 0.25))
    }
    /// Ce que le gardien en comprend, pour choisir ses occupations.
    pub fn meteo(&self) -> Meteo {
        if self.pluie + self.grele > 0.05 { Meteo::Pluie } else if self.nuages > 0.45 { Meteo::Nuages } else { Meteo::Clair }
    }
}

/// Ce que la carte Home Assistant envoie : la vraie météo, le lieu, et la durée voulue.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ambiance {
    pub air: Air,
    /// Vigilance orange ou rouge : on ne plaisante pas avec le danger.
    pub prudence: bool,
    pub lieu: Option<(f32, f32)>,
    /// Durée visée d'une scénette, en secondes. Rien = son rythme naturel, environ trois minutes.
    pub duree: Option<f32>,
    /// Une heure imposée, pour l'aperçu. La carte n'en envoie jamais : elle suit l'heure qu'il est.
    pub heure: Option<f32>,
}

pub const DUREES: std::ops::RangeInclusive<f32> = 60.0..=300.0;

impl Ambiance {
    /// « pluie 0.5,vent 1 ». Une virgule et pas un retour à la ligne : Home Assistant refuse ceux-ci dans une adresse. Ce qu'on ne connaît pas est ignoré.
    pub fn lire(t: &str) -> Ambiance {
        let mut a = Ambiance::default();
        let (mut lat, mut lon) = (None, None);
        let mut releve = crate::dehors::Releve::default();
        for l in t.split([',', '\n']) {
            let Some((cle, v)) = l.split_once(' ') else { continue };
            let Some(v) = v.trim().parse::<f32>().ok().filter(|v| v.is_finite()) else { continue };
            let u = v.clamp(0.0, 1.0);
            if releve.noter(cle, v) { continue; }
            match cle {
                "nuages" => a.air.nuages = u,
                "pluie" => a.air.pluie = v.clamp(0.0, 2.0),
                "neige" => a.air.neige = v.clamp(0.0, 2.0),
                "grele" => a.air.grele = u,
                "brume" => a.air.brume = v.clamp(0.0, 1.5),
                "vent" => a.air.vent = u,
                "orage" => a.air.orage = u,
                "chaleur" => a.air.chaleur = u,
                "gel" => a.air.gel = u,
                "voile" => a.air.voile = u,
                "bancs" => a.air.bancs = u,
                "bruine" => a.air.bruine = u,
                "verglas" => a.air.verglas = u,
                "prudence" => a.prudence = v > 0.0,
                "latitude" => lat = Some(v.clamp(-90.0, 90.0)),
                "longitude" => lon = Some(v.clamp(-180.0, 180.0)),
                "heure" => a.heure = Some(v.clamp(0.0, 23.99)),
                "duree" => a.duree = Some(v.clamp(*DUREES.start(), *DUREES.end())),
                _ => {}
            }
        }
        a.lieu = lat.zip(lon);
        // Hors de Home Assistant, c'est le relevé brut qui arrive.
        if let Some(air) = releve.air() { a.air = air; a.prudence |= releve.danger(); }
        a
    }
}
