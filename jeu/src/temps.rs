//! Heure, lever et coucher du soleil, lune et météo.
use crate::scenes::{Fete, Moment, Saison};
use chrono::{DateTime, Datelike, NaiveDate, Timelike};

/// Le lieu du soleil quand personne n'en donne : le milieu de la France. Voir --lieu, et la carte Home Assistant.
pub const LIEU: (f32, f32) = (46.6, 2.5);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meteo { Clair, Nuages, Pluie }

#[derive(Clone, Copy, Debug)]
pub struct Temps {
    pub heure: f32,
    pub mois: u32,
    pub jour: u32,
    /// Numéro de jour absolu, pour l'histoire et la météo.
    pub num: i32,
    pub lever: f32,
    pub coucher: f32,
    pub meteo: Meteo,
    /// Au sud de l'équateur, les saisons sont à l'envers.
    pub sud: bool,
    /// Vrai si --meteo l'impose.
    pub meteo_fixe: bool,
    /// De quoi refaire le lever et le coucher un autre jour : le lieu, et le décalage avec l'heure universelle.
    pub lieu: (f32, f32), pub utc: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Reglages {
    pub heure: Option<f32>,
    pub date: Option<(u32, u32)>,
    pub meteo: Option<Meteo>,
    /// Latitude et longitude, pour le lever et le coucher du soleil.
    pub lieu: Option<(f32, f32)>,
}

fn melange(n: u32) -> u32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x85eb_ca6b);
    x ^ (x >> 13)
}

pub fn soleil(jour_annee: f32, utc: f32, (latitude, longitude): (f32, f32)) -> (f32, f32) {
    let decl = (23.44f32.to_radians()) * ((jour_annee - 81.0) / 365.0 * std::f32::consts::TAU).sin();
    let c = (-latitude.to_radians().tan() * decl.tan()).clamp(-1.0, 1.0);
    let demi = c.acos().to_degrees() / 15.0 + 0.07;
    // Le soleil n'est pas une horloge : il avance ou retarde jusqu'à un quart d'heure selon la saison.
    let b = (jour_annee - 81.0) / 364.0 * std::f32::consts::TAU;
    let avance = (9.87 * (2.0 * b).sin() - 7.53 * b.cos() - 1.5 * b.sin()) / 60.0;
    let midi = 12.0 + utc - longitude / 15.0 - avance;
    (midi - demi, midi + demi)
}

/// Le dimanche de Pâques, par le calcul de Butcher et Meeus.
fn paques(an: i32) -> NaiveDate {
    let (a, b, c) = (an % 19, an / 100, an % 100);
    let h = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30;
    let l = (32 + 2 * (b % 4) + 2 * (c / 4) - h - c % 4) % 7;
    let n = h + l - 7 * ((a + 11 * h + 22 * l) / 451) + 114;
    NaiveDate::from_ymd_opt(an, (n / 31) as u32, (n % 31 + 1) as u32).unwrap_or_default()
}
/// Mars et octobre ont tous deux 31 jours.
fn dernier_dimanche(an: i32, mois: u32) -> NaiveDate {
    let d = NaiveDate::from_ymd_opt(an, mois, 31).unwrap_or_default();
    d - chrono::Days::new(d.weekday().num_days_from_sunday() as u64)
}

impl Temps {
    pub fn maintenant(r: &Reglages) -> Temps {
        let (secondes, utc) = crate::plateforme::horloge();
        let mut n = DateTime::from_timestamp(secondes, 0).unwrap_or_default().naive_utc();
        if let Some((m, j)) = r.date {
            if let Some(d) = n.with_day(1).and_then(|d| d.with_month(m)).and_then(|d| d.with_day(j)) { n = d; }
        }
        let heure = r.heure.unwrap_or(n.hour() as f32 + n.minute() as f32 / 60.0 + n.second() as f32 / 3600.0);
        let lieu = r.lieu.unwrap_or(LIEU);
        let (lever, coucher) = soleil(n.ordinal() as f32, utc, lieu);
        let num = n.num_days_from_ce();
        // La météo change toutes les heures.
        let meteo = r.meteo.unwrap_or(match melange(num as u32 * 24 + heure as u32) % 100 {
            0..=14 => Meteo::Pluie,
            15..=48 => Meteo::Nuages,
            _ => Meteo::Clair,
        });
        Temps { heure, mois: n.month(), jour: n.day(), num, lever, coucher, meteo, sud: r.lieu.is_some_and(|l| l.0 < 0.0), meteo_fixe: r.meteo.is_some(), lieu, utc }
    }
    /// La même heure, un autre jour de l'année.
    pub fn au(&self, (mois, jour): (u32, u32)) -> Temps {
        let Some(d) = NaiveDate::from_ymd_opt(self.an(), mois, jour) else { return *self };
        let (lever, coucher) = soleil(d.ordinal() as f32, self.utc, self.lieu);
        Temps { mois, jour, num: d.num_days_from_ce(), lever, coucher, ..*self }
    }
    pub fn moment(&self) -> Moment {
        let h = self.heure;
        if h < self.lever - 0.7 || h > self.coucher + 0.7 { Moment::Nuit }
        else if h < self.lever + 1.5 { Moment::Matin }
        else if h > self.coucher - 1.3 { Moment::Soir }
        else { Moment::Jour }
    }
    /// 0 = nouvelle lune, 0.5 = pleine lune.
    pub fn lune(&self) -> f32 { crate::astres::phase(self) }
    /// Part éclairée de la lune, de 0 à 1.
    pub fn eclairee(&self) -> f32 { (1.0 - (self.lune() * std::f32::consts::TAU).cos()) / 2.0 }
    pub fn md(&self) -> (u32, u32) { (self.mois, self.jour) }
    pub fn noel(&self) -> bool { self.est(Fete::Noel) }
    fn an(&self) -> i32 { NaiveDate::from_num_days_from_ce_opt(self.num).map_or(2027, |d| d.year()) }
    /// L'année qu'on fête : celle qui arrive, ou celle qui vient de commencer.
    pub fn annee(&self) -> i32 { self.an() + (self.mois == 12) as i32 }
    /// Est-ce le moment de cette fête, avec son décor ?
    pub fn est(&self, f: Fete) -> bool {
        let entre = |a: (u32, u32), b: (u32, u32)| if a <= b { a <= self.md() && self.md() <= b } else { self.md() >= a || self.md() <= b };
        // Les fêtes mobiles, en jours avant et après.
        let autour = |j: NaiveDate, a: i32, b: i32| (-a..=b).contains(&(self.num - j.num_days_from_ce()));
        match f {
            Fete::NouvelAn => entre((12, 31), (1, 1)), Fete::Chandeleur => entre((2, 1), (2, 2)), Fete::SaintValentin => entre((2, 12), (2, 14)), Fete::PremierAvril => entre((4, 1), (4, 1)),
            Fete::Musique => entre((6, 20), (6, 21)), Fete::QuatorzeJuillet => entre((7, 12), (7, 14)), Fete::Halloween => entre((10, 24), (11, 1)), Fete::Noel => entre((12, 10), (1, 6)),
            Fete::Paques => autour(paques(self.an()), 7, 1),
            Fete::ChangementHeure => autour(dernier_dimanche(self.an(), 3), 1, 1) || autour(dernier_dimanche(self.an(), 10), 1, 1),
        }
    }
    /// Un jour de cette fête, cette année : pour la jouer quand on la choisit au menu.
    pub fn date(&self, f: Fete) -> (u32, u32) {
        let md = |d: NaiveDate| (d.month(), d.day());
        match f { Fete::NouvelAn => (12, 31), Fete::Chandeleur => (2, 2), Fete::SaintValentin => (2, 14), Fete::PremierAvril => (4, 1), Fete::Musique => (6, 21), Fete::QuatorzeJuillet => (7, 14), Fete::Halloween => (10, 31), Fete::Noel => (12, 23), Fete::Paques => md(paques(self.an())), Fete::ChangementHeure => md(dernier_dimanche(self.an(), 3)) }
    }
    pub fn saison(&self) -> Saison { [Saison::Hiver, Saison::Printemps, Saison::Ete, Saison::Automne][((self.mois + if self.sud { 6 } else { 0 }) % 12 / 3) as usize] }
    /// Un jour de cette saison, loin des fêtes.
    pub fn jour_de(&self, s: Saison) -> (u32, u32) { let m = match s { Saison::Printemps => 5, Saison::Ete => 8, Saison::Automne => 10, Saison::Hiver => 1 }; ((m + if self.sud { 5 } else { 11 }) % 12 + 1, 12) }
    /// Sans vraie météo, il neige toujours à Noël.
    pub fn neige(&self) -> bool { self.mois == 12 && (24..=25).contains(&self.jour) }
}
