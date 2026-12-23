//! Heure, lever et coucher du soleil, lune et météo.
use crate::scenes::Moment;
use chrono::{DateTime, Datelike, Timelike};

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
    /// Vrai si --meteo l'impose.
    pub meteo_fixe: bool,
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
    let midi = 12.0 + utc - longitude / 15.0;
    (midi - demi, midi + demi)
}

impl Temps {
    pub fn maintenant(r: &Reglages) -> Temps {
        let (secondes, utc) = crate::plateforme::horloge();
        let mut n = DateTime::from_timestamp(secondes, 0).unwrap_or_default().naive_utc();
        if let Some((m, j)) = r.date {
            if let Some(d) = n.with_day(1).and_then(|d| d.with_month(m)).and_then(|d| d.with_day(j)) { n = d; }
        }
        let heure = r.heure.unwrap_or(n.hour() as f32 + n.minute() as f32 / 60.0 + n.second() as f32 / 3600.0);
        let (lever, coucher) = soleil(n.ordinal() as f32, utc, r.lieu.unwrap_or(LIEU));
        let num = n.num_days_from_ce();
        // La météo change toutes les heures.
        let meteo = r.meteo.unwrap_or(match melange(num as u32 * 24 + heure as u32) % 100 {
            0..=14 => Meteo::Pluie,
            15..=48 => Meteo::Nuages,
            _ => Meteo::Clair,
        });
        Temps { heure, mois: n.month(), jour: n.day(), num, lever, coucher, meteo, meteo_fixe: r.meteo.is_some() }
    }
    pub fn moment(&self) -> Moment {
        let h = self.heure;
        if h < self.lever - 0.7 || h > self.coucher + 0.7 { Moment::Nuit }
        else if h < self.lever + 1.5 { Moment::Matin }
        else if h > self.coucher - 1.3 { Moment::Soir }
        else { Moment::Jour }
    }
    /// 0 = nouvelle lune, 0.5 = pleine lune.
    pub fn lune(&self) -> f32 { ((self.num as f64 - 730_125.76) / 29.530_588).rem_euclid(1.0) as f32 }
    /// Part éclairée de la lune, de 0 à 1.
    pub fn eclairee(&self) -> f32 { (1.0 - (self.lune() * std::f32::consts::TAU).cos()) / 2.0 }
    pub fn md(&self) -> (u32, u32) { (self.mois, self.jour) }
    pub fn noel(&self) -> bool { self.mois == 12 && self.jour >= 10 || self.mois == 1 && self.jour <= 6 }
    /// Le Nouvel An : la veille et le jour même.
    pub fn fete(&self) -> bool { matches!(self.md(), (12, 31) | (1, 1)) }
    /// L'année qu'on fête : celle qui arrive, ou celle qui vient de commencer.
    pub fn annee(&self) -> i32 { chrono::NaiveDate::from_num_days_from_ce_opt(self.num).map_or(2027, |d| d.year()) + (self.mois == 12) as i32 }
    /// Sans vraie météo, il neige toujours à Noël.
    pub fn neige(&self) -> bool { self.mois == 12 && (24..=25).contains(&self.jour) }
}
