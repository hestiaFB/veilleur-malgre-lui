//! Le temps qu'il fait dehors, sans Home Assistant : ce qu'Open-Meteo relève en ce moment (codes de l'OMM), traduit en air de l'île.
//! Les mêmes valeurs que `sky.py`, qui fait ce travail pour Home Assistant. La page web et les applications passent toutes par ici.
use crate::air::Air;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Releve {
    /// Le code du temps, de 0 (ciel clair) à 99 (orage et grêle).
    pub code: Option<u8>,
    /// Couverture nuageuse, en %.
    pub couvert: Option<f32>,
    /// Pluie, en mm par heure.
    pub pluie: f32,
    /// Vent et rafales, en km/h.
    pub vent: f32, pub rafales: f32,
    pub degres: Option<f32>,
}

const CHAUD: f32 = 30.0;
const GEL: f32 = 0.0;

impl Releve {
    /// Une valeur de « code 61,couvert 90,mm 0.4,kmh 12,rafales 30,degres 3 ». Répond faux si le nom n'est pas à lui.
    pub fn noter(&mut self, cle: &str, v: f32) -> bool {
        match cle {
            "code" => self.code = Some(v.clamp(0.0, 99.0) as u8),
            "couvert" => self.couvert = Some(v.clamp(0.0, 100.0)),
            "mm" => self.pluie = v.max(0.0),
            "kmh" => self.vent = v.max(0.0),
            "rafales" => self.rafales = v.max(0.0),
            "degres" => self.degres = Some(v),
            _ => return false,
        }
        true
    }
    /// L'air de l'île. Rien si aucun temps n'a été relevé.
    pub fn air(&self) -> Option<Air> {
        let z = Air::default();
        let mut a = match self.code? {
            0 => Air { nuages: 0.08, ..z },
            1 => Air { nuages: 0.2, ..z },
            2 => Air { nuages: 0.4, ..z },
            3 => Air { nuages: 1.0, ..z },
            45 => Air { brume: 1.0, ..z },
            48 => Air { brume: 0.85, gel: 1.0, ..z },
            51..=55 => Air { nuages: 0.9, pluie: 0.3, bruine: 1.0, ..z },
            56 | 57 | 66 | 67 => Air { nuages: 1.0, pluie: 0.6, verglas: 1.0, gel: 1.0, ..z },
            61 => Air { nuages: 1.0, pluie: 0.6, ..z },
            63 => Air { nuages: 1.0, pluie: 0.9, ..z },
            65 => Air { nuages: 1.0, pluie: 1.8, ..z },
            71 => Air { nuages: 0.9, neige: 0.5, ..z },
            73 => Air { nuages: 0.9, neige: 1.0, ..z },
            75 => Air { nuages: 1.0, neige: 2.0, ..z },
            77 => Air { nuages: 0.8, neige: 0.15, ..z },
            80 => Air { nuages: 0.6, pluie: 0.4, ..z },
            81 => Air { nuages: 0.75, pluie: 0.9, ..z },
            82 => Air { nuages: 0.85, pluie: 1.8, ..z },
            85 => Air { nuages: 0.7, neige: 0.8, ..z },
            86 => Air { nuages: 0.8, neige: 2.0, ..z },
            95 => Air { nuages: 1.0, pluie: 1.2, orage: 1.0, ..z },
            96 => Air { nuages: 1.0, pluie: 0.8, orage: 1.0, grele: 0.9, ..z },
            97 => Air { nuages: 1.0, pluie: 1.8, orage: 1.0, ..z },
            99 => Air { nuages: 1.0, pluie: 1.0, orage: 1.0, grele: 1.0, ..z },
            // Un code inconnu : un ciel ordinaire.
            _ => Air { nuages: 0.4, ..z },
        };
        // La couverture mesurée n'affine que le temps sec : sous la pluie, le ciel reste couvert.
        if let (Some(1..=3), Some(c)) = (self.code, self.couvert) { a.nuages = (c / 100.0).max(if self.code == Some(3) { 0.95 } else { 0.2 }); }
        a.vent = ((self.vent.max(self.rafales * 0.7) - 10.0) / 60.0).clamp(0.0, 1.0);
        if a.pluie > 0.0 && self.pluie > 0.0 && a.bruine == 0.0 { a.pluie = a.pluie.max((0.4 + self.pluie / 6.0).min(1.8)); }
        if self.degres.is_some_and(|d| d >= CHAUD) { a.chaleur = 1.0; }
        if self.degres.is_some_and(|d| d <= GEL) { a.gel = 1.0; }
        Some(a)
    }
    /// Sans vigilance officielle, le relevé seul dit quand le temps devient dangereux : pas de gag avec lui.
    pub fn danger(&self) -> bool { matches!(self.code, Some(97 | 99)) || self.rafales >= 90.0 || self.degres.is_some_and(|d| d >= 38.0) }
}

#[cfg(test)]
mod tests {
    use crate::air::Ambiance;

    #[test]
    fn un_releve_devient_un_ciel() {
        let a = Ambiance::lire("code 61,couvert 100,mm 0.2,kmh 10,rafales 20,degres 8,latitude 44.84,longitude -0.58,duree 180");
        assert_eq!((a.air.nuages, a.air.pluie, a.air.gel, a.air.orage), (1.0, 0.6, 0.0, 0.0));
        assert_eq!((a.lieu, a.duree, a.prudence), (Some((44.84, -0.58)), Some(180.0), false));
        // Une averse forte se voit, et la couverture ne dégage pas un ciel de pluie.
        assert!(Ambiance::lire("code 61,couvert 10,mm 6").air.pluie > 1.3);
        assert_eq!(Ambiance::lire("code 63,couvert 10").air.nuages, 1.0);
        assert_eq!(Ambiance::lire("code 2,couvert 70").air.nuages, 0.7);
        assert_eq!(Ambiance::lire("code 0,couvert 30").air.nuages, 0.08);
    }
    #[test]
    fn froid_chaud_vent_et_danger() {
        let a = Ambiance::lire("code 0,degres -2,kmh 70,rafales 95");
        assert!(a.air.gel == 1.0 && a.air.vent == 1.0 && a.prudence);
        assert_eq!(Ambiance::lire("code 0,degres 31").air.chaleur, 1.0);
        assert!(!Ambiance::lire("code 95").prudence && Ambiance::lire("code 99").prudence);
    }
    /// Tous les codes de l'OMM donnent un air permis, et la carte Home Assistant n'est pas touchée.
    #[test]
    fn tous_les_codes() {
        for c in 0..=99 { let a = Ambiance::lire(&format!("code {c},mm 50,kmh 300")).air; assert!(a.nuages <= 1.0 && a.pluie <= 2.0 && a.neige <= 2.0 && a.vent <= 1.0, "{c}"); }
        assert_eq!(Ambiance::lire("nuages 0.4,vent 0.5").air.vent, 0.5);
    }
}
