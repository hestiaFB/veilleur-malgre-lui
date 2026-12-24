//! L'iceberg tape l'île. Tout le monde le sent : l'île penche, la glace éclate, la mer monte.
use crate::decor::HORIZON;
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Là où la glace touche la roche.
const O: Vec2 = Vec2::new(111.0, 208.0);
fn film(m: &Monde) -> Option<f32> { m.gag(Gag::Choc) }
/// Fort tout de suite, puis de moins en moins.
fn amorti(q: f32, v: f32, f: f32) -> f32 { (q * v).sin() * (-q * f).exp() }

/// La force du tremblement de l'image.
pub fn secousse(m: &Monde) -> f32 { film(m).map_or(0.0, |q| 5.4 * (1.0 - q / 0.9).max(0.0).powi(2)) }
/// L'île recule sous le coup, se soulève de ce côté-là, et retombe.
pub fn ile(m: &Monde) -> Option<Affine2> { let q = film(m)?; Some(en(7.0 * amorti(q, 8.0, 2.6), 0.0) * en(280.0, 246.0) * rot(0.05 * amorti(q, 7.0, 1.9)) * en(-280.0, -246.0)) }
/// L'iceberg se cabre, puis se dandine. Celui qui est dessus aussi.
pub fn glace(m: &Monde) -> Affine2 { let Some(q) = film(m) else { return Affine2::IDENTITY }; let x = m.objets.get(&Objet::Iceberg).map_or(80.0, |a| a.x); en(x, 212.0 - 3.0 * amorti(q, 7.0, 1.8).max(0.0)) * rot(-0.24 * amorti(q, 6.0, 1.5)) * en(-x, -212.0) }

/// Des éclats de glace, une gerbe d'eau, des cailloux.
pub fn devant(m: &Monde, l: &Lumiere) {
    let Some(q) = film(m) else { return };
    if q < 0.22 { let k = q / 0.22; lueur(O.x, O.y - 8.0, 60.0, 50.0, WHITE, 0.9 * (1.0 - k)); eclat(O.x, O.y - 10.0, 16.0 + 34.0 * k, alpha(WHITE, 1.0 - k * 0.6)); }
    // L'onde court sur la mer.
    for i in 0..3 { let k = (q - i as f32 * 0.16) / 1.3; if (0.0..1.0).contains(&k) { let r = 20.0 + 150.0 * lisse(k.sqrt()); let v: Vec<(Vec2, f32)> = (0..=30).map(|j| { let a = 1.75 + j as f32 / 30.0 * 2.6; (O + vec2(a.cos() * r, 14.0 + a.sin() * r * 0.3), 2.4 * (1.0 - k) * (j as f32 / 30.0 * 3.1416).sin()) }).filter(|p| p.0.y > HORIZON + 4.0).collect(); if v.len() > 2 { ruban(&v, alpha(l.c(0xffffff), 0.7 * (1.0 - k))); } } }
    // La mer gicle, plus haut que lui.
    for i in 0..60 { let k = q / (0.9 + 0.6 * hasard(i)); if k >= 1.0 { continue; } let v = (hasard(i + 60) - 0.55) * 90.0; let h = 34.0 + 78.0 * hasard(i + 120); let r = (1.1 + 2.0 * hasard(i + 180)) * (1.0 - 0.6 * k); ovale(O.x + v * k, O.y + 10.0 - 4.0 * k * (1.0 - k) * h, r, r * 1.3, alpha(l.c(0xf0fbff), 1.0 - k * k)); }
    // La poussière de la roche.
    for i in 0..12 { let k = q / (0.8 + 0.5 * hasard(i + 7)); if k < 1.0 { let a = -0.2 - 1.5 * hasard(i + 21); let d = 8.0 + 26.0 * lisse(k); rond(O.x + 4.0 + a.cos() * d, O.y - 2.0 + a.sin() * d * 0.7, 3.0 + 6.0 * k, alpha(l.c(0xf0e2cc), 0.6 * (1.0 - k))); } }
    // Les morceaux de glace retombent dans l'eau, ou rebondissent sur l'herbe.
    for i in 0..16 {
        let vx = -62.0 + 150.0 * hasard(i + 300); let vy = -70.0 - 95.0 * hasard(i + 320); let g = 210.0; let t = 1.4 + 3.6 * hasard(i + 340);
        let pos = |q: f32| vec2(O.x + vx * q, O.y - 14.0 + vy * q + 0.5 * g * q * q); let mut p = pos(q); let mut a = q * (4.0 + 9.0 * hasard(i + 360)) * vx.signum(); let mut reste = 1.0;
        let bas = |x: f32| if x > 122.0 { sol(x) } else { 226.0 };
        if p.y > bas(p.x) && q > 0.3 {
            let mut fin = 0.3; while fin < q && { let z = pos(fin); z.y <= bas(z.x) } { fin += 0.02; } let ici = pos(fin); let u = q - fin;
            if ici.x > 122.0 { p = vec2(ici.x + vx * 0.25 * u.min(0.4), 0.0); p.y = sol(p.x) - (u / 0.4 * 3.1416).sin().max(0.0) * if u < 0.4 { 5.0 } else { 0.0 }; a = 0.4 * hasard(i); reste = 1.0 - lisse((u - 1.2) / 1.6); }
            else { if u < 0.5 { let k = u / 0.5; ovale(ici.x, 227.0, 6.0 * k + 1.0, 1.6 * k + 0.4, alpha(l.c(0xffffff), 0.6 * (1.0 - k))); } continue; }
        }
        if reste > 0.0 { avec(en(p.x, p.y - t * 0.4) * rot(a) * ech(t * reste, t * reste), || { poly(&[vec2(-1.0, -0.5), vec2(-0.1, -1.1), vec2(1.0, -0.3), vec2(0.6, 0.8), vec2(-0.7, 0.7)], l.c(0xf4fcff)); poly(&[vec2(-0.1, -1.1), vec2(1.0, -0.3), vec2(0.6, 0.8), vec2(0.1, 0.0)], l.o(0xa8d4ec)); }); }
    }
}
