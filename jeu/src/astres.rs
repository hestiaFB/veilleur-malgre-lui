//! Où sont vraiment le soleil et la lune, d'après le lieu, le jour et l'heure. Aucun appel à Internet.
//! Formules courtes de Jean Meeus : à un dixième de degré près pour le soleil, un demi-degré pour la lune.
use crate::temps::Temps;
use std::f64::consts::{PI, TAU};

/// Un astre vu de l'île.
#[derive(Clone, Copy, Debug)]
pub struct Astre {
    /// Sa hauteur au-dessus de l'horizon, en degrés. Négative : il est couché.
    pub haut: f32,
    /// Où il en est de sa course : -1 à son lever, 0 au plus haut, 1 à son coucher.
    pub course: f32,
    /// Sa direction, en radians.
    azimut: f64,
}

const DEG: f64 = PI / 180.0;
fn s(x: f64) -> f64 { (x * DEG).sin() }

/// Les jours depuis le 1er janvier 2000 à midi, temps universel.
fn jours(t: &Temps) -> f64 { t.num as f64 - 730_120.5 + (t.heure - t.utc) as f64 / 24.0 }
/// Longitude du soleil sur l'écliptique, en degrés.
fn longitude_soleil(n: f64) -> f64 { let g = 357.529 + 0.985_600_28 * n; 280.466 + 0.985_647_36 * n + 1.915 * s(g) + 0.02 * s(2.0 * g) }
/// Longitude et latitude de la lune, en degrés.
fn ecliptique_lune(n: f64) -> (f64, f64) {
    let (l, d, ms) = (218.3165 + 13.176_396_5 * n, 297.8502 + 12.190_749_1 * n, 357.529 + 0.985_600_28 * n);
    let (ml, f) = (134.9634 + 13.064_992_9 * n, 93.2721 + 13.229_350_2 * n);
    let lon = l + 6.289 * s(ml) + 1.274 * s(2.0 * d - ml) + 0.658 * s(2.0 * d) + 0.214 * s(2.0 * ml) - 0.186 * s(ms) - 0.114 * s(2.0 * f);
    (lon, 5.128 * s(f) + 0.281 * s(ml + f) + 0.278 * s(ml - f) + 0.173 * s(2.0 * d - f))
}
fn vu(t: &Temps, n: f64, (lon, lat): (f64, f64)) -> Astre {
    let (l, b, e) = (lon * DEG, lat * DEG, 23.436 * DEG);
    let ascension = (l.sin() * e.cos() - b.tan() * e.sin()).atan2(l.cos());
    let decl = (b.sin() * e.cos() + b.cos() * e.sin() * l.sin()).asin();
    let phi = t.lieu.0.clamp(-89.0, 89.0) as f64 * DEG;
    let h = ((280.460_62 + 360.985_647_37 * n + t.lieu.1 as f64) * DEG - ascension + PI).rem_euclid(TAU) - PI;
    let haut = (phi.sin() * decl.sin() + phi.cos() * decl.cos() * h.cos()).asin();
    let azimut = h.sin().atan2(h.cos() * phi.sin() - decl.tan() * phi.cos());
    // La moitié de sa course. Près des pôles, il peut ne jamais se lever, ou ne jamais se coucher.
    let demi = (-phi.tan() * decl.tan()).clamp(-1.0, 1.0).acos().max(0.35);
    Astre { haut: (haut / DEG) as f32, course: (h / demi) as f32, azimut }
}
pub fn soleil(t: &Temps) -> Astre { let n = jours(t); vu(t, n, (longitude_soleil(n), 0.0)) }
pub fn lune(t: &Temps) -> Astre { let n = jours(t); vu(t, n, ecliptique_lune(n)) }
/// L'âge de la lune : 0 = nouvelle, 0.25 = premier quartier, 0.5 = pleine, 0.75 = dernier quartier.
pub fn phase(t: &Temps) -> f32 { let n = jours(t); ((ecliptique_lune(n).0 - longitude_soleil(n)) / 360.0).rem_euclid(1.0) as f32 }
/// Vers où regarde le côté éclairé de la lune, à l'écran : 0 = vers la droite, un quart de tour = vers le bas. Il regarde toujours le soleil.
pub fn penche(t: &Temps) -> f32 {
    let (so, lu) = (soleil(t), lune(t)); let (hs, hl, da) = (so.haut as f64 * DEG, lu.haut as f64 * DEG, so.azimut - lu.azimut);
    let (x, y) = (hs.cos() * da.sin(), hs.sin() * hl.cos() - hs.cos() * hl.sin() * da.cos());
    (-y).atan2(x) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Datelike, NaiveDate};
    /// Une ville au sud de la France, à l'heure d'hiver ou d'été.
    fn ici(an: i32, mois: u32, jour: u32, heure: f32, utc: f32) -> Temps {
        let mut t = Temps::maintenant(&crate::temps::Reglages { heure: Some(heure), date: Some((mois, 1)), meteo: None, lieu: Some((43.5, 5.5)) });
        let d = NaiveDate::from_ymd_opt(an, mois, jour).unwrap(); let (lever, coucher) = crate::temps::soleil(d.ordinal() as f32, utc, t.lieu);
        (t.num, t.mois, t.jour, t.utc, t.lever, t.coucher) = (d.num_days_from_ce(), mois, jour, utc, lever, coucher); t
    }
    fn pres(a: f32, b: f32, e: f32) -> bool { (a - b).abs() < e }

    #[test]
    fn le_soleil_est_a_sa_place() {
        for (mois, jour, utc, haut) in [(12, 21, 1.0, 23.1), (6, 21, 2.0, 69.9), (3, 20, 1.0, 46.5)] {
            let plus = (0..240).map(|i| soleil(&ici(2026, mois, jour, i as f32 / 10.0, utc)).haut).fold(-90.0, f32::max);
            assert!(pres(plus, haut, 0.4), "{jour}/{mois} : {plus}");
        }
        // Le ciel et le soleil sont d'accord : il touche l'horizon à l'heure du lever et du coucher.
        for (m, j) in [(1, 15), (2, 11), (4, 5), (5, 14), (7, 26), (9, 20), (11, 3), (12, 28)] {
            let t = ici(2026, m, j, 12.0, 1.0);
            for h in [t.lever, t.coucher] { let a = soleil(&Temps { heure: h, ..t }); assert!(pres(a.haut, -0.8, 0.9), "{j}/{m} {h} : {a:?}"); assert!(pres(a.course.abs(), 1.0, 0.04), "{a:?}"); }
        }
    }
    #[test]
    fn la_lune_est_a_sa_place() {
        // Le 28 décembre 2026 au matin : encore levée à l'ouest, plus haute que le soleil, éclairée aux trois quarts du côté gauche.
        let t = ici(2026, 12, 28, 9.67, 1.0); let (so, lu) = (soleil(&t), lune(&t));
        assert!(pres(so.haut, 11.6, 0.6) && pres(lu.haut, 16.5, 1.0), "{so:?} {lu:?}");
        assert!(so.course < -0.4 && lu.course > 0.6, "{so:?} {lu:?}");
        assert!(pres(t.eclairee(), 0.75, 0.04) && t.lune() > 0.5, "{}", t.eclairee());
        assert!(penche(&t).cos() < -0.7, "{}", penche(&t));
        assert!(lune(&Temps { heure: 13.0, ..t }).haut < 0.0 && lune(&Temps { heure: 20.0, ..t }).haut < 0.0);
        // Les pleines lunes et les nouvelles lunes connues.
        for (an, m, j, h, p) in [(2026, 8, 12, 17.6, 0.0), (2026, 8, 28, 4.3, 0.5), (2026, 12, 24, 1.5, 0.5), (2025, 3, 14, 6.9, 0.5), (2024, 4, 8, 18.35, 0.0)] {
            let q = phase(&ici(an, m, j, h, 0.0)); let e = (q - p + 0.5).rem_euclid(1.0) - 0.5; assert!(e.abs() < 0.004, "{j}/{m}/{an} : {q}");
        }
    }
}
