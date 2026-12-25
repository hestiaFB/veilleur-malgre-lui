//! Le sport : il court autour de l'île, en passant derrière le phare. Ou alors quelqu'un court à sa place.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// La hauteur de sa course, de l'autre côté de l'île : l'herbe lui cache les pieds.
pub const DERRIERE: f32 = 201.5;
/// Le relais : la mouette va se cacher derrière le phare, elle court, le crabe court, elle rentre.
const DEPART: f32 = 3.5; const CRABE: f32 = 8.2; const RENTRE: f32 = 8.9;
const V_MOUETTE: f32 = 106.0; const V_CRABE: f32 = 92.0;

/// Il est de l'autre côté de l'île. On le dessine avant elle.
pub fn cache(m: &Monde) -> bool { m.porte(Habit::Sport).is_some() && !m.heros.haut && m.heros.pose != Pose::Cache && m.heros.y < DERRIERE + 1.0 }
/// Il s'est assis juste derrière le phare. Personne ne regarde, sauf nous.
pub fn planque(m: &Monde) -> bool { crate::jeux::derriere_le_phare(m) || m.gag(Gag::Relais).is_some() && matches!(m.heros.pose, Pose::Assis | Pose::Mange(_) | Pose::Louche) && m.heros.x > PHARE_X }
/// À quel point il est rouge, de 0 à 1.
pub fn effort(m: &Monde) -> f32 { m.porte(Habit::Sport).map_or(0.0, |q| lisse((q - 4.0) / 11.0)) }
/// Les gouttes de sueur, autour de la tête.
pub fn sueur(m: &Monde, l: &Lumiere, c: Vec2) {
    let e = effort(m); if e < 0.3 || m.heros.pose == Pose::Dort { return; }
    for i in 0..5 { let q = (m.t * 1.3 + i as f32 / 5.0).fract(); let d = if i % 2 == 0 { -1.0 } else { 1.0 }; ovale(c.x + d * (5.0 + q * 6.0 * e), c.y - 5.0 - q * 5.0 + q * q * 13.0, 0.7, 1.1, alpha(l.c(0x8cd0f4), e * (1.0 - q))); }
}
/// Où l'on est après `s` pas, parti de derrière le phare : la place, vers la gauche, et de l'autre côté.
fn tour(s: f32) -> (f32, f32, bool, bool) {
    let (g, d) = (118.0, 354.0); let a = PHARE_X - g; let b = d - g;
    if s < a { (PHARE_X - s, DERRIERE, true, true) }
    else if s < a + b { let x = g + s - a; (x, sol(x) + 1.0, false, false) }
    else { ((d - (s - a - b)).max(PHARE_X), DERRIERE, true, true) }
}
/// La mouette joue le relais : on ne la dessine pas deux fois.
pub fn mouette_au_relais(m: &Monde) -> bool { m.gag(Gag::Relais).is_some_and(|q| q < RENTRE + 1.1) }

/// La mouette en pleine course, le cou tendu, les pattes qu'on ne voit plus.
fn mouette(l: &Lumiere, x: f32, y: f32, gauche: bool, t: f32) {
    let p = t * 26.0; let s = p.sin();
    avec(en(x, y + 1.0 - s.abs() * 2.2) * ech(if gauche { -1.3 } else { 1.3 }, 1.3) * rot(0.1 + s * 0.05), || {
        for i in 0..2 { let a = p + i as f32 * 3.14; let b = vec2(a.cos() * 4.4, -0.6 - a.sin().max(0.0) * 2.4); let c = l.c(0xf7a03c); courbe(vec2(0.0, -2.8), vec2(b.x * 0.3 + 1.0, -1.6), b, 0.7, 0.6, c); ligne(b.x - 0.6, b.y, b.x + 1.6, b.y - 0.3, 0.7, c); }
        trace("M-7.600 -4C-5 -8.600 0 -10 3 -8.400C5.400 -6.600 4.400 -2.600 1 -1.600C-2 -0.900 -5 -2 -7.600 -4Z", l.c(0xffffff));
        // Les ailes serrées, qui pompent comme des coudes.
        avec(en(0.0, -6.0) * rot(s * 0.3), || { trace("M-8.400 1.800C-6 -1.600 -2 -2.200 1.600 -0.800C0.600 2 -3 3.200 -8.400 1.800Z", l.o(0xc4ccd8)); });
        avec(en(4.6, -8.8) * rot(0.12), || {
            rond(0.6, -2.4, 3.1, l.c(0xffffff)); trait_(vec2(-1.4, 1.4), vec2(0.5, -1.6), 4.2, l.c(0xffffff));
            trace("M3.200 -3L8.600 -1.700L8.200 -0.800L3.200 -0.900Z", l.c(0xf7a03c)); trace("M3.200 -0.900L7.600 0.500L3 0.600Z", l.o(0xe88830));
            rond(1.9, -2.2, 0.65, l.o(0x2a2436)); ligne(0.8, -3.2, 2.9, -2.5, 0.5, l.o(0x2a2436));
            avec(en(0.5, -1.0), || crate::tenue::bandeau(l, t, 0.62));
        });
    });
}
fn crabe(l: &Lumiere, x: f32, y: f32, t: f32) {
    let b = (t * 24.0).sin();
    avec(en(x, y - b.abs() * 1.6) * ech(1.35, 1.35) * rot(b * 0.07), || { crate::visiteurs::crabe(l, t * 2.0, true); avec(en(0.0, -2.6), || crate::tenue::bandeau(l, t, 0.72)); });
}
/// La poussière sous les pattes.
fn poussiere(l: &Lumiere, x: f32, y: f32, d: f32, t: f32) { for i in 0..4 { let q = (t * 3.1 + i as f32 / 4.0).fract(); rond(x - d * (5.0 + q * 11.0), y - q * 4.0, 1.0 + q * 2.0, alpha(l.c(0xf4ead0), 0.6 * (1.0 - q))); } }
fn coureurs(m: &Monde, l: &Lumiere, fond: bool) {
    let Some(q) = m.gag(Gag::Relais) else { return }; let t = m.t;
    if q < 1.2 {
        // Du toit de l'ardoise au dos du phare, l'air de rien.
        if fond { let k = lisse(q / 1.0); avec(en(271.0 + 33.0 * k, 165.0 + 26.0 * k - (k * 3.14).sin() * 10.0), || crate::visiteurs::goeland(l, t)); }
    } else if (DEPART..CRABE).contains(&q) {
        let (x, y, g, f) = tour((q - DEPART) * V_MOUETTE); if f == fond && x != PHARE_X { if !f { poussiere(l, x, y, 1.0, t); } mouette(l, x, y, g, t); }
    }
    if q > CRABE { let (x, y, _, f) = tour((q - CRABE) * V_CRABE); if f == fond && x != PHARE_X { if !f { poussiere(l, x, y, 1.0, t); } crabe(l, x, y, t); } }
    if fond && (RENTRE..RENTRE + 1.1).contains(&q) { let k = lisse((q - RENTRE) / 1.0); avec(en(304.0 - 33.0 * k, 192.0 - 27.0 * k - (k * 3.14).sin() * 6.0) * ech(-1.0, 1.0), || crate::visiteurs::goeland(l, t)); }
}
/// Avant le rocher : tout ce qui court de l'autre côté.
pub fn derriere(m: &Monde, l: &Lumiere) { if cache(m) && !planque(m) { crate::heros::dessiner(m, l); } coureurs(m, l, true); }
/// Son ciré, jeté de la tente, attend sur la toile. Les coureurs passent devant.
pub fn sur_l_ile(m: &Monde, l: &Lumiere) {
    if let Some(q) = m.porte(Habit::Sport) {
        let k = (q / 0.55).min(1.0); let (x, y) = (166.0 + 9.0 * k, 194.0 - 15.0 * k - (k * 3.14).sin() * 20.0);
        avec(en(x, y) * rot((1.0 - k) * 7.0) * ech(1.0, 0.75 + 0.25 * (1.0 - k)), || { trace("M-7 0C-5 -3.600 4 -3.800 7.400 -0.600L8.600 6.400L4.600 7L3.600 3.400L2.600 8.600L-4 8.400L-4.600 3.400L-6 6.800L-9 5.800Z", l.c(0xffcf44)); trace("M2 -3L7.400 -0.600L8.600 6.400L4.600 7L3.600 3.400L2.600 8.600L0.600 8.500Z", l.o(0xf0ac40)); });
    }
    coureurs(m, l, false);
}
