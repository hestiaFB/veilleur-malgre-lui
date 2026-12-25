//! La montgolfière qui ne contrôle plus rien : elle se coince sur le phare, le vent la reprend, et le toit vient avec.
use crate::decor::Vue;
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Accrochée au toit, tant que le toit tient.
fn coincee(m: &Monde) -> Option<f32> { m.gag(Gag::Coincee).filter(|_| m.phare.panne.is_none()) }
/// Le vent la couche peu à peu, et tout tremble.
fn couche(m: &Monde) -> f32 { m.gag(Gag::Rafale).map_or(0.0, |q| lisse(q / 1.5) + 0.07 * (m.t * 37.0).sin() * lisse(q / 0.5)) }
/// Comment elle se tient : sa nacelle est à l'origine.
pub fn tenue(m: &Monde, a: &Acteur) -> f32 {
    let t = m.t;
    if let Some(q) = coincee(m) { return 0.13 + 0.42 * (-q * 1.6).exp() * (q * 7.0).cos() - 0.62 * couche(m); }
    let folle = m.gag(Gag::Folle).map_or(0.0, |q| lisse(q / 0.4)) + if m.gag(Gag::Rafale).is_some() { 0.8 } else { 0.0 };
    (t * 1.1).sin() * 0.03 + folle * ((t * 3.7).sin() * 0.24 + (t * 6.1).sin() * 0.07) + if folle > 0.0 && !a.arrive() { if a.gauche { 0.1 } else { -0.1 } } else { 0.0 }
}
/// Le toit qu'elle tire : il se soulève d'un côté. Dans le repère de la lanterne.
pub fn tire(m: &Monde) -> Affine2 {
    if coincee(m).is_none() { return Affine2::IDENTITY; } let k = couche(m); if k <= 0.0 { return Affine2::IDENTITY; }
    en(-8.6, -16.8 - 1.4 * k) * rot(-0.4 * k) * en(8.6, 16.8)
}
/// Le toit plié par le choc : il le redresse à coups de marteau, trop d'un côté, puis trop de l'autre.
const COUPS: [f32; 5] = [0.55, -0.38, 0.24, -0.12, 0.0];
pub fn toit_tordu(m: &Monde, l: &Lumiere) {
    if m.gag(Gag::ToitTordu).is_none() { return; }
    let a = if m.heros.pose == Pose::Marteau && m.heros.haut { let q = m.depuis / 0.62; let i = (q as usize).min(4); let avant = COUPS[i.saturating_sub(1)]; let k = lisse(q.fract() / 0.2); if i == 0 { COUPS[0] } else if q >= 5.0 { 0.0 } else { avant + (COUPS[i] - avant) * k + 0.1 * (q.fract() * 26.0).sin() * (-q.fract() * 6.0).exp() } }
        else { let q = m.phare.depuis; COUPS[0] * lisse(q / 0.12) + 0.3 * (q * 17.0).sin() * (-q * 3.4).exp() };
    // La pointe plie plus que le bord : trois étages, chacun un peu plus penché.
    avec(en(3.0 * a, -16.5) * rot(a * 0.55) * Affine2::from_mat2(Mat2::from_cols(vec2(1.0, 0.0), vec2(-a * 0.9, 1.0 - 0.16 * a.abs()))) * en(0.0, 16.5), || {
        crate::decor::dome(l, m.phare.toit_perdu);
        if m.phare.toit_perdu == 0 { avec(en(0.0, -31.0) * rot(a * 1.5), || { ligne(0.0, 0.0, 0.0, -5.5, 0.6, l.o(0x59606e)); trace("M-4 -3.400L3 -3.400L3 -4.800L6 -3L3 -1.200L3 -2.600L-4 -2.600L-5.500 -1.400L-5.500 -4.600Z", l.o(0x59606e)); }); }
    });
    for (x, y, r) in [(-5.0, -17.0, 1.4), (4.6, -17.2, 1.1)] { rond(x, y, r * a.abs().min(0.5) * 2.0, l.o(0x3a3448)); }
}
/// Le coup de vent, là-haut : il vient de la droite.
pub fn devant(m: &Monde, l: &Lumiere, v: &Vue) {
    let Some(q) = m.gag(Gag::Rafale) else { return }; let k = lisse(q / 0.4) * (1.0 - lisse((q - 2.3) / 0.7)); let w = v.x1 - v.x0 + 260.0;
    for i in 0..15 {
        let u = (m.t * (0.75 + 0.5 * hasard(i)) + hasard(i + 9)).fract(); let x = v.x1 + 130.0 - u * w; let y = 8.0 + 108.0 * hasard(i + 20); let long = 54.0 + 60.0 * hasard(i + 30);
        let p: Vec<(Vec2, f32)> = (0..=18).map(|j| { let s = j as f32 / 18.0; (vec2(x + s * long, y + (s * 6.0 + i as f32 + m.t * 3.0).sin() * 2.2), 1.7 * (s * 3.1416).sin()) }).collect(); ruban(&p, alpha(l.c(0xffffff), 0.8 * k));
        // De temps en temps, le trait s'enroule sur lui-même.
        if i % 4 == 0 { let c: Vec<(Vec2, f32)> = (0..=20).map(|j| { let s = j as f32 / 20.0; let a = 1.5708 + s * 5.2; let r = 7.0 * (1.0 - 0.6 * s); (p[2].0 + vec2(0.0, -7.0) + vec2(-a.cos() * r, a.sin() * r), 1.3 * (1.0 - s) + 0.2) }).collect(); ruban(&c, alpha(l.c(0xffffff), 0.8 * k)); }
    }
}
/// Le toit du phare, en guise de chapeau. Il lui descend jusqu'au nez, et la girouette tourne encore.
pub fn chapeau(m: &Monde, l: &Lumiere, q: f32) {
    let b = (-q * 5.0).exp() * (q * 19.0).cos().abs() * 5.0; avec(en(0.6, 5.4 - b) * rot(0.07 + 0.16 * (-q * 3.0).exp() * (q * 15.0).sin()) * ech(0.96, 0.96) * en(0.0, 16.5), || {
        crate::decor::dome(l, m.phare.toit_perdu);
        if m.phare.toit_perdu == 0 { ligne(0.0, -31.0, 0.0, -36.5, 0.6, l.o(0x59606e)); let a = m.t * 0.6 + 14.0 * (1.0 - (-q * 1.3).exp()); avec(en(0.0, -34.0) * ech(a.sin(), 1.0), || trace("M-4 -0.400L3 -0.400L3 -1.800L6 0L3 1.800L3 0.400L-4 0.400L-5.500 1.600L-5.500 -1.600Z", l.o(0x59606e))); }
    });
}
