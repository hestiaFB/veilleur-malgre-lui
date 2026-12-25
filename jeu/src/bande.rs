//! Pour chercher un défaut : revenir à l'étape d'avant, ou sauter à la suivante. La page qui montre ce qui se joue s'en sert.
//! Le monde est recopié au début de chaque étape. Reculer remet la copie ; avancer joue la suite sans la dessiner.
use crate::monde::Monde;
use std::collections::VecDeque;

/// Combien d'étapes on peut remonter.
const LONGUEUR: usize = 120;
const PAS: f32 = 1.0 / 30.0;

#[derive(Default)]
pub struct Bande { copies: VecDeque<Monde>, ici: Option<Repere>, change: bool }
type Repere = (Option<usize>, usize, usize, bool);
fn repere(m: &Monde) -> Repere { let r = m.repere(); (r.0, r.1, r.2, r.3) }

impl Bande {
    /// À chaque image. Une étape qui ne dure qu'une image (un objet qui apparaît) ne compte pas : la suivante prend sa place.
    pub fn suivre(&mut self, m: &Monde) {
        let r = Some(repere(m));
        let change = r != self.ici;
        if change {
            if self.change { self.copies.pop_back(); }
            if self.copies.len() == LONGUEUR { self.copies.pop_front(); }
            self.copies.push_back(m.clone());
        }
        (self.ici, self.change) = (r, change);
    }
    /// Joue d'un trait jusqu'au début de la prochaine étape qui dure.
    pub fn avancer(&mut self, m: &mut Monde) {
        let mut parti = false;
        for _ in 0..(90.0 / PAS) as u32 {
            m.avancer(PAS);
            self.suivre(m);
            if self.change { parti = true; } else if parti { break; }
        }
    }
    /// Au début de l'étape en cours, ou de celle d'avant si elle vient de commencer.
    pub fn reculer(&mut self, m: &mut Monde) {
        if self.copies.len() > 1 && self.copies.back().is_some_and(|c| m.cap - c.cap < 0.5) { self.copies.pop_back(); }
        let Some(c) = self.copies.back() else { return };
        let mut avant = c.clone();
        // La vraie météo et le compte des appuis ne reviennent pas en arrière. Les scènes déjà vues, si : la suite sera la même.
        (avant.ambiance, avant.appuis) = (m.ambiance, m.appuis);
        self.ici = Some(repere(&avant));
        self.change = false;
        *m = avant;
        // Une image, pour qu'il prenne la pose de cette étape.
        m.avancer(PAS);
        self.suivre(m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{air, scenes, sauvegarde::Sauvegarde, temps::Temps};

    /// En reculant, on repasse par les mêmes étapes, et la suite se rejoue à l'identique.
    #[test]
    fn aller_et_retour() {
        let reglages = crate::temps::Reglages::default();
        for nom in ["le_bois", "la_moustache", "l_autre_phare", "la_lessive", "pecher"] {
            let mut m = Monde::new(scenes::lire(scenes::INTEGREES).unwrap(), Sauvegarde::default(), Temps::maintenant(&reglages), None::<air::Ambiance>, 7);
            m.persistant = false;
            assert!(m.montrer(nom));
            let mut b = Bande::default();
            b.suivre(&m);
            let mut vues = vec![];
            for _ in 0..12 { b.avancer(&mut m); vues.push(m.maintenant()); }
            assert!(vues.windows(2).all(|w| w[0] != w[1]), "{nom} : {vues:#?}");
            for v in vues.iter().rev().skip(1) { b.reculer(&mut m); assert_eq!(&m.maintenant(), v, "{nom}"); }
            for v in &vues[1..] { b.avancer(&mut m); assert_eq!(&m.maintenant(), v, "{nom}, au retour"); }
            // Bien entamée, une étape reprend d'abord à son début.
            let ici = m.maintenant();
            for _ in 0..120 { m.avancer(0.01); b.suivre(&m); }
            let la = m.maintenant();
            b.reculer(&mut m);
            if la == ici { assert_eq!(m.maintenant(), ici); }
            // Jamais plus loin que le début de la bande.
            for _ in 0..200 { b.reculer(&mut m); }
        }
    }
}
