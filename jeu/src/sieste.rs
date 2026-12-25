//! La sieste vue par la mouette : elle lui picote le nez, elle lui tire la moustache, ou elle lui laisse un cadeau.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Les coups de bec : deux pour voir, puis quatre pour de bon.
const COUPS: [f32; 6] = [0.7, 0.98, 2.7, 2.94, 3.18, 3.42];
/// Elle prend la moustache, elle tire, elle lâche.
const PREND: f32 = 3.85; const TIRE: f32 = 4.2; const LACHE: f32 = 5.2;
/// Le cadeau quitte la mouette, puis arrive.
const PART: f32 = 2.0; const TOMBE: f32 = 0.34;
/// Son nez et sa moustache, quand il est couché dans la tente.
const NEZ: Vec2 = vec2(153.8, 191.2); const MOUSTACHE: Vec2 = vec2(157.0, 195.0);

/// Un coup sec : il part vite, il revient un peu moins vite.
fn coup(q: f32, a: f32) -> f32 { lisse((q - a) / 0.07) * (1.0 - lisse((q - a - 0.08) / 0.13)) }
fn tire(q: f32) -> f32 { if q < LACHE { lisse((q - TIRE) / 0.75) } else { 0.0 } }
fn couche(m: &Monde) -> bool { m.heros.pose == Pose::Dort }
/// Le cadeau en cours : depuis quand, où il arrive, et le temps qu'il met. Dans la tente, ou du haut du toit, sur la lampe ou sur lui.
fn cadeau(m: &Monde) -> Option<(f32, Vec2, f32)> {
    if let Some(q) = m.gag(Gag::Besoin) { return Some((q, vec2(PHARE_X - 5.4, GALERIE_Y - 13.0), TOMBE)); }
    if let Some(q) = m.gag(Gag::BesoinLui) { return Some((q, vec2(m.heros.x + 1.0, m.heros.y - 45.0), 0.6)); }
    m.effet(Effet::Cadeau).filter(|_| couche(m)).map(|q| (q, NEZ, TOMBE))
}

/// Comment la mouette se tient pendant ce temps-là.
pub struct Bete { pub sens: f32, pub corps: f32, pub tete: f32, pub tasse: f32 }
pub fn mouette(m: &Monde) -> Option<Bete> {
    if let Some(q) = m.effet(Effet::Picote).filter(|_| couche(m)) {
        let c: f32 = COUPS.iter().map(|&a| coup(q, a)).sum();
        // Elle recule la tête quand il se gratte.
        let recule = lisse((q - 1.3) / 0.2) * (1.0 - lisse((q - 2.4) / 0.2));
        let prise = lisse((q - PREND) / 0.2) * (1.0 - lisse((q - LACHE) / 0.05)); let k = tire(q);
        let effort = k * (m.t * 34.0).sin() * 0.03; let retour = coup(q, LACHE);
        return Some(Bete { sens: -1.0, corps: 0.24 * c + 0.3 * prise * (1.0 - k) - 0.3 * k - 0.25 * recule - 0.45 * retour + effort, tete: 0.12 + 0.5 * c + 0.62 * prise * (1.0 - k) - 0.1 * k - 0.4 * recule - 0.5 * retour, tasse: 0.0 });
    }
    let (q, ..) = cadeau(m)?;
    // Elle regarde, elle se retourne, elle se concentre.
    let effort = lisse((q - 0.95) / 0.3) * (1.0 - lisse((q - PART - 0.05) / 0.15)); let fier = lisse((q - PART - 0.5) / 0.3);
    let regarde = 1.0 - lisse((q - 0.5) / 0.15);
    Some(Bete { sens: if q < 0.6 { -1.0 } else { 1.0 }, corps: 0.3 * effort + effort * (m.t * 38.0).sin() * 0.035 + 0.18 * regarde + coup(q, PART) * 0.2 + fier * (m.t * 9.0).sin() * 0.06, tete: 0.55 * regarde + 0.25 * effort - 0.45 * fier, tasse: 0.14 * effort })
}

/// Ce que ressent le dormeur.
#[derive(Default)]
pub struct Dormeur { pub rouge: f32, pub serre: bool, pub reveil: bool, pub leve: f32, pub secoue: f32, pub bras: f32, pub main: f32 }
pub fn dormeur(m: &Monde) -> Dormeur {
    let mut d = Dormeur::default();
    if let Some((serre, reveil, rouge)) = crate::crabe::dormeur(m) { (d.serre, d.reveil, d.rouge) = (serre, reveil, rouge); if reveil { d.leve = 1.6; } }
    if let Some(q) = m.effet(Effet::Picote) {
        let c: f32 = COUPS.iter().map(|&a| coup(q, a + 0.05)).sum();
        d.rouge = 0.2 * COUPS.iter().filter(|&&a| q > a + 0.06).count() as f32;
        d.secoue = -0.1 * c + tire(q) * (m.t * 30.0).sin() * 0.03; d.leve = 2.2 * tire(q) - 0.5 * c;
        d.serre = c > 0.2 || (PREND..LACHE).contains(&q); d.reveil = q > LACHE;
        d.bras = lisse((q - 1.25) / 0.2) * (1.0 - lisse((q - 2.3) / 0.25)); d.main = (m.t * 16.0).sin() * 1.8;
    } else if let Some(q) = m.effet(Effet::Cadeau) {
        let touche = PART + TOMBE;
        d.secoue = -0.12 * coup(q, touche); d.serre = (touche..touche + 0.5).contains(&q);
        d.bras = lisse((q - 3.5) / 0.3); d.main = if q < 4.5 { (m.t * 9.0).sin() * 1.2 } else { 0.0 }; d.reveil = q > 4.5;
    }
    d
}

/// Il en garde la trace, tant qu'il ne s'est pas lavé.
pub fn tache_sur_lui(m: &Monde) -> bool { m.porte(Habit::Fiente).is_some() || m.effet(Effet::Cadeau).is_some_and(|q| q > PART + TOMBE) && !couche(m) && m.heros.pose != Pose::Trempe }
/// Le cadeau, étalé. `k` va de 0 à 1 pendant qu'il coule.
pub fn tache(l: &Lumiere, k: f32) {
    let (o, c) = (l.o(0xd4d8c8), l.c(0xffffff));
    for (d, c) in [(0.5, o), (0.0, c)] {
        for (x, y, r) in [(0.0, 0.0, 2.6), (-2.4, 0.5, 1.6), (2.3, 0.3, 1.7), (-0.6, -1.5, 1.5), (3.9, -0.8, 0.7), (-3.9, -0.6, 0.6)] { rond(x + d * 0.4, y + d, r, c); }
        for (x, h) in [(-2.2, 2.6), (0.4, 4.2), (2.4, 1.8)] { trait_(vec2(x, 0.0), vec2(x, 0.6 + h * k + d), 1.3, c); }
    }
    ovale(-0.4, -0.5, 1.2, 0.6, l.o(0xc4c8a4)); rond(1.5, 0.4, 0.35, l.o(0xb0b48c));
}

/// Entre la mouette et lui : les étincelles des coups, la moustache tendue, le cadeau qui tombe. `place` est le repère de la mouette.
pub fn dessous(m: &Monde, l: &Lumiere, place: Affine2) {
    let t = m.t;
    if let Some(q) = m.effet(Effet::Picote).filter(|_| couche(m)) {
        for a in COUPS { let k = (q - a - 0.06) / 0.24; if (0.0..1.0).contains(&k) { for i in 0..5 { let u = Vec2::from_angle(-2.9 + i as f32 * 0.5); trait_(NEZ + u * (2.6 + 3.0 * k), NEZ + u * (4.4 + 4.6 * k), 0.8 * (1.0 - k) + 0.2, l.c(0xffe48a)); } } }
        if (PREND + 0.2..LACHE).contains(&q) {
            let g = mouette(m).map_or(0.0, |g| g.tete); let bec = (place * en(3.0, -8.4) * rot(g)).transform_point2(vec2(8.0, -1.2));
            // Quelques poils, tendus comme des cordes de guitare.
            let pied = MOUSTACHE - vec2(0.0, 2.4 * tire(q));
            for i in 0..5 { let d = i as f32 - 2.0; let b = pied + vec2(d * 1.1, d.abs() * 0.4); let mi = b.lerp(bec, 0.5) + vec2(d * 0.5 + (t * 40.0 + d).sin() * 0.3 * tire(q), 0.0); courbe(b, mi, bec, 1.5, 0.6, if i % 2 == 0 { l.c(0x8c5c40) } else { l.o(0x9c6c4c) }); }
        }
        let k = (q - LACHE) / 0.4; if (0.0..1.0).contains(&k) { for i in 0..7 { let u = Vec2::from_angle(i as f32 * 0.9); trait_(MOUSTACHE + u * (3.0 + 5.0 * k), MOUSTACHE + u * (5.0 + 8.0 * k), 1.0 * (1.0 - k) + 0.2, l.c(0xffe48a)); } }
        return;
    }
    let Some((q, but, tombe)) = cadeau(m) else { return };
    let queue = place.transform_point2(vec2(-7.4, -2.8));
    // Elle se concentre.
    if (1.1..PART).contains(&q) { let e = 0.5 + 0.5 * (t * 14.0).sin(); for (i, a) in [-2.5, -1.9, -1.3_f32].into_iter().enumerate() { let c = place.transform_point2(vec2(4.0, -12.0)); let u = Vec2::from_angle(a + 0.6); trait_(c + u * (2.6 + i as f32 * 0.2), c + u * (4.6 + e), 0.6, l.c(0xffffff)); } }
    for (depart, r) in [(PART, 1.7), (PART + 0.32, 1.1)] {
        let k = (q - depart) / tombe;
        if (0.0..1.0).contains(&k) { let p = vec2(queue.x + (but.x - queue.x) * k, queue.y + (but.y - queue.y) * k * k); trait_(p - vec2(0.0, 1.6 + 3.0 * k), p, r * 1.1, l.c(0xffffff)); rond(p.x, p.y, r, l.c(0xffffff)); rond(p.x + 0.2, p.y, r * 0.4, l.o(0x9aa07c)); }
        let k = (q - depart - tombe) / 0.35;
        if (0.0..1.0).contains(&k) { for i in 0..7 { let a = -2.8 + i as f32 * 0.42; let p = but + Vec2::from_angle(a) * (9.0 * k) + vec2(0.0, 9.0 * k * k); rond(p.x, p.y, r * 0.6 * (1.0 - k), l.c(0xffffff)); } }
    }
    // Sur la lampe, ce sont les vitres qui le montrent, et sur lui, sa casquette.
    if couche(m) && q > PART + TOMBE { let k = (q - PART - TOMBE) / 1.4; avec(en(NEZ.x + 0.6, NEZ.y + 0.4) * ech(lisse(k * 9.0), lisse(k * 9.0)), || tache(l, lisse(k))); }
}
