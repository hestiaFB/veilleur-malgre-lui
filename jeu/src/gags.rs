//! Les effets d'une seule scène : ce qui se gonfle, déborde, coule, s'envole. Un gag par fonction, ou par ligne.
use crate::decor::Vue;
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use crate::sieste::Bete;
use macroquad::prelude::*;

/// Ce qui apparaît et s'en va en douceur, sur une durée de `d` secondes.
pub fn passage(q: f32, d: f32) -> f32 { lisse(q / 0.3) * (1.0 - lisse((q - d + 0.3) / 0.3)) }
/// La toile se gonfle et se vide avec ses ronflements.
pub fn gonfle(m: &Monde) -> f32 { m.gag(Gag::TenteGonfle).map_or(0.0, |q| { let k = (q * 2.6).sin(); (1.0 + 0.4 * lisse(q / 8.0)) * if k > 0.0 { 11.0 * k } else { 5.0 * k } }) }
/// Une rafale couche le vrai phare, le temps d'un instant.
pub fn penche(m: &Monde) -> f32 { m.gag(Gag::Penche).map_or(0.0, |q| 0.17 * lisse(q / 0.9) * (1.0 - lisse((q - 2.6) / 0.9)) + 0.02 * (m.t * 9.0).sin() * passage(q, 3.4)) }

/// Ce que fait la mouette pendant ce temps-là.
pub fn mouette(m: &Monde) -> Option<Bete> {
    let coup = |q: f32| Bete { sens: -1.0, corps: 0.7 * q, tete: 0.9 * q, tasse: 0.0 };
    if let Some(q) = m.gag(Gag::Gobe) { if q < 1.6 { return Some(coup((q * 13.0).sin().abs() * 0.5 + 0.5)); } }
    if let Some(q) = m.gag(Gag::Partie) { let k = |a: f32| lisse((q - a) / 0.2) * (1.0 - lisse((q - a - 0.3) / 0.2)); return Some(coup(0.6 * (k(3.8) + k(4.4) + k(8.4)).min(1.0))); }
    None
}

// ------------------------------------------------------------------ Le damier

/// Une case du damier, vue de côté : `u` de 0 à 4 en largeur, `v` de 0 à 2 en profondeur.
fn case(u: f32, v: f32) -> Vec2 { let y = -9.4 - v * 1.4; let k = 7.2 - (-9.2 - y) * 0.46; vec2(-k + 2.0 * k * u / 4.0, y) }
fn pion(l: &Lumiere, p: Vec2, blanc: bool, dame: bool) { let c = if blanc { 0xfffdf4 } else { 0xe04838 }; ovale(p.x, p.y, 1.5, 0.7, l.o(if blanc { 0xc8c0b0 } else { 0x9c3028 })); ovale(p.x, p.y - 0.7, 1.5, 0.7, l.c(c)); if dame { ovale(p.x, p.y - 1.6, 1.5, 0.7, l.o(0xc8c0b0)); ovale(p.x, p.y - 2.3, 1.5, 0.7, l.c(c)); for d in [-1.0, 0.0, 1.0] { poly(&[vec2(p.x + d - 0.5, p.y - 2.6), vec2(p.x + d + 0.5, p.y - 2.6), vec2(p.x + d, p.y - 4.4)], l.c(0xffd050)); } } }
/// Un saut d'une case à l'autre, entre `t0` et `t0 + d`.
fn saut(q: f32, a: Vec2, b: Vec2, t0: f32, h: f32) -> Vec2 { let k = lisse((q - t0) / 0.42); a.lerp(b, k) - vec2(0.0, (k * 3.1416).sin() * h) }
/// Les pions : la vraie partie, ou ce qu'il en reste.
pub fn pions(m: &Monde, l: &Lumiere) {
    let neige = m.gag(Gag::PionsNeige).map_or(0.0, |q| lisse(q / 5.0));
    let depart = [(case(0.5, 0.4), false), (case(1.5, 1.4), false), (case(0.5, 1.6), false), (case(3.5, 0.4), true), (case(2.5, 1.4), true), (case(3.5, 1.6), true)];
    if let Some(q) = m.gag(Gag::Gobe) { for (i, (p, b)) in depart.iter().enumerate() { if q < 0.25 + i as f32 * 0.2 { pion(l, *p, *b, false); } } return; }
    if let Some(q) = m.gag(Gag::PionsVent) {
        // Ils partent tous, elle les rattrape un par un, et les repose là où ça l'arrange.
        let fin = [case(0.4, 0.4), case(1.0, 1.6), case(0.2, 1.4), case(1.5, 0.5), case(2.5, 1.4), case(3.5, 0.5)];
        for (i, (p, b)) in depart.iter().enumerate() {
            let part = 0.2 + i as f32 * 0.07; let rend = 3.4 + i as f32 * 0.45; let loin = vec2(34.0 + i as f32 * 5.0 + (m.t * 5.0 + i as f32).sin() * 3.0, -34.0 - i as f32 * 5.0 + (m.t * 7.0 + i as f32 * 2.0).cos() * 3.0);
            let r = p.lerp(loin, lisse((q - part) / 0.9)).lerp(if *b { fin[i] } else { vec2(-8.6, 0.0 - i as f32 * 1.3) }, lisse((q - rend) / 0.4)); pion(l, r, *b, *b && q > rend + 0.5);
        }
        return;
    }
    let Some(q) = m.gag(Gag::Partie) else { for (p, b) in depart { pion(l, p, b, false); } if neige > 0.0 { trace_neige(l, neige); } return };
    // Il avance un pion. Elle lui en prend deux. Il en avance un autre. Elle prend le dernier.
    let tas = |i: f32| vec2(9.6, 0.4 - i * 1.4);
    let r1 = saut(q, saut(q, depart[0].0, case(1.5, 0.5), 3.0, 1.5), tas(1.0), 4.7, 7.0); let r2 = saut(q, depart[1].0, tas(0.0), 4.1, 8.0); let r3 = saut(q, saut(q, depart[2].0, case(1.5, 1.4), 7.6, 1.5), tas(2.0), 8.7, 8.0);
    let w = saut(q, saut(q, saut(q, depart[4].0, case(0.5, 1.4), 3.9, 4.0), case(2.5, 0.5), 4.5, 4.0), case(0.5, 1.0), 8.5, 4.0);
    for p in [r1, r2, r3] { pion(l, p, false, false); } for p in [depart[3].0, depart[5].0] { pion(l, p, true, false); } pion(l, w, true, q > 9.0); if q > 9.0 { eclat(w.x, w.y - 5.0, 3.0 * passage(q - 9.0, 1.4), WHITE); }
}
fn trace_neige(l: &Lumiere, k: f32) { let v: Vec<Vec2> = (0..=10).map(|i| { let u = i as f32 / 10.0; vec2(-7.4 + 14.8 * u, -9.2 - k * (2.4 + 2.6 * (u * 3.1416).sin() + (i as f32 * 1.9).sin() * 0.5)) }).chain([vec2(7.4, -9.0), vec2(-7.4, -9.0)]).collect(); poly(&v, l.c(0xfbfdff)); }

// ------------------------------------------------------------------ Derrière l'île, sur le phare

/// Combien de temps la lampe reste à fond, dans les deux scènes où elle le fait.
const PLEIN_FEU: f32 = 9.0;
/// Devant la mer, derrière l'île.
pub fn derriere(m: &Monde, _l: &Lumiere, v: &Vue) {
    if let Some(q) = m.gag(Gag::PleinFeu) {
        let k = passage(q, PLEIN_FEU) * (0.95 + 0.05 * (m.t * 30.0).sin()); let o = crate::decor::pivot(m).transform_point2(vec2(PHARE_X, GALERIE_Y - 8.0));
        lueur(o.x, o.y, 190.0 * k, 150.0 * k, hex(0xffe890), 0.9);
        for i in 0..16 { let u = Vec2::from_angle(i as f32 * 0.3927 + m.t * 0.12); let n = vec2(-u.y, u.x); let e = 1.0 + 0.16 * (m.t * 5.0 + i as f32 * 2.0).sin(); poly(&[o + u * 12.0 + n * 4.6, o + u * 100.0 * e * k, o + u * 12.0 - n * 4.6], alpha(hex(0xfffbe0), 0.42 * k)); }
    }
    if let Some(q) = m.gag(Gag::Geant) {
        // Une ombre énorme dans la brume : une tête, deux yeux, un bras qui fait coucou.
        let k = passage(q, 7.0); let x = 112.0 - 170.0 * (1.0 - lisse(q / 1.8)) - 190.0 * lisse((q - 5.4) / 1.6); let y = 116.0 + (m.t * 1.2).sin() * 2.0; let c = alpha(hex(0x4c5a70), 0.55 * k); let b = 0.4 * (m.t * 6.0).sin() * passage(q - 2.2, 3.0);
let bas = v.y1.min(236.0); let mut tete: Vec<Vec2> = (0..=24).map(|i| { let a = 3.1416 + i as f32 / 24.0 * 3.1416; vec2(x + a.cos() * 46.0, y + 4.0 + a.sin() * 56.0) }).collect(); tete.extend([vec2(x + 43.0, y + 40.0), vec2(x + 50.0, bas), vec2(x - 50.0, bas), vec2(x - 43.0, y + 40.0)]); poly(&tete, c);
        let e = vec2(x + 52.0, y + 46.0); let u = Vec2::from_angle(-1.2 + b); let v: Vec<(Vec2, f32)> = (0..=14).map(|i| { let s = i as f32 / 14.0; (e + u * 92.0 * s + vec2(-u.y, u.x) * (s * 3.0).sin() * 12.0, 17.0 - 10.0 * s) }).collect(); ruban(&v, c);
        for d in [-14.0, 14.0] { ovale(x + d, y - 14.0, 6.4, 8.0 * if (m.t * 0.5).fract() > 0.95 { 0.1 } else { 1.0 }, alpha(hex(0xf4f8ff), 0.8 * k)); rond(x + d + 3.0, y - 13.0, 3.0, alpha(hex(0x3a4660), k)); }
    }
}
/// Dans le repère du phare : la galerie à l'origine.
pub fn sur_le_phare(m: &Monde, l: &Lumiere) {
    let t = m.t; let tour = crate::decor::tour;
    if let Some(q) = m.gag(Gag::VitreFendue) { let k = lisse(q / 0.25); for v in [[(-6.0, -15.0), (-2.6, -11.0), (-4.4, -8.0), (0.4, -3.4)], [(-2.6, -11.0), (1.6, -12.4), (3.0, -9.0), (6.2, -7.4)]] { for w in v.windows(2) { let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1])); ligne(a.x, a.y, a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k, 0.6, l.o(0x2c3850)); } } if q < 0.6 { for i in 0..6 { let u = Vec2::from_angle(i as f32 * 1.05); trait_(u * 6.0 + vec2(-1.0, -10.0), u * (8.0 + q * 14.0) + vec2(-1.0, -10.0), 0.7, alpha(WHITE, 1.0 - q / 0.6)); } } }
    if let Some(q) = m.gag(Gag::Brille) { let k = passage(q, 9.0); for i in 0..9 { let u = (t * 0.7 + hasard(i)).fract(); let y = -14.0 + (i as f32 * 0.618).fract() * 118.0; eclat(((i as f32 * 0.38).fract() - 0.5) * 1.7 * tour(y.max(0.0)), y, 7.0 * (u * 3.1416).sin() * k, WHITE); } lueur(0.0, -8.0, 90.0 * k, 90.0 * k, hex(0xfff2c0), 0.5 * k); }
    // La lampe à fond : l'essentiel de la lumière est derrière lui, pour qu'on voie qui est là-haut.
    if let Some(q) = m.gag(Gag::PleinFeu) { let k = passage(q, PLEIN_FEU); lueur(0.0, -8.0, 34.0 * k, 26.0 * k, hex(0xfff8d8), 0.8); }
    // Il prend l'eau de partout, par jets.
    if let Some(q) = m.gag(Gag::PrendLEau) { let k = passage(q, 8.0); for (i, (y, s)) in [(20.0, -1.0), (38.0, 1.0), (55.0, -1.0), (72.0, 1.0), (88.0, -1.0), (6.0, 1.0)].into_iter().enumerate() { let e = k * lisse((q - i as f32 * 0.35) / 0.3); if e <= 0.0 { continue; } let a = vec2(s * tour(y), y); let b = a + vec2(s * 26.0, 40.0) * e; courbe(a, a + vec2(s * 17.0 * e, 2.0), b, 2.2, 3.6, alpha(l.c(0x9cd4f0), 0.9)); courbe(a, a + vec2(s * 17.0 * e, 2.0), b, 0.8, 1.4, l.c(0xf0faff)); rond(a.x, a.y, 1.8, l.o(0x3c4c60)); for j in 0..4 { let u = (t * 2.0 + j as f32 / 4.0).fract(); rond(b.x + s * u * 5.0, b.y - (u * 3.1416).sin() * 4.0, 1.2 * (1.0 - u), l.c(0xe4f6ff)); } } }
}

// ------------------------------------------------------------------ Sur l'île

/// Une goutte ou un éclat qui part de `o` et retombe.
fn gerbe_d_eau(l: &Lumiere, o: Vec2, q: f32, n: i32, w: f32, h: f32) { if !(0.0..1.1).contains(&q) { return; } for i in 0..n { let d = (hasard(i) - 0.5) * 2.0; let u = q / (0.7 + hasard(i + 7) * 0.4); if u < 1.0 { ovale(o.x + d * w * u, o.y - (u * 3.1416).sin() * h * (0.5 + hasard(i + 13) * 0.5), 1.4 * (1.2 - u), 1.9 * (1.2 - u), l.c(0xe4f6ff)); } } }

pub fn sur_l_ile(m: &Monde, l: &Lumiere) {
    let t = m.t; let h = &m.heros; let f = if h.gauche { -1.0 } else { 1.0 };
    let place = |o: Objet| m.objets.get(&o).map(|a| vec2(a.x, a.y));
    if let Some(q) = m.gag(Gag::SeauDeborde) {
        let (x, y) = (m.seau.x, sol(m.seau.x) + 1.4); let k = passage(q, 6.0);
        ovale(x, y - 9.4, 5.2, 1.5, l.c(0xb4e6f4)); for d in [-1.0, 1.0] { let b = (t * 9.0 + d).sin() * 0.5; courbe(vec2(x + d * 4.6, y - 9.6), vec2(x + d * (7.4 + b), y - 9.0), vec2(x + d * 7.4, y + 0.6), 1.6 * k, 2.4 * k, alpha(l.c(0xa8dcf4), 0.95)); } ovale(x - 4.0, y + 1.0, 8.0 + 9.0 * lisse(q / 3.0), 1.9 * k, alpha(l.c(0xa8dcf4), 0.85)); ovale(x - 6.0, y + 0.7, 5.0, 0.7 * k, alpha(l.c(0xffffff), 0.7));
    }
    if let Some(q) = m.gag(Gag::Brise) { let k = passage(q, 2.4); for i in 0..5 { let u = (t * 0.8 + hasard(i)).fract(); let x = h.x - 70.0 + u * 150.0; let y = h.y - 52.0 + i as f32 * 11.0; let v: Vec<(Vec2, f32)> = (0..=12).map(|j| { let s = j as f32 / 12.0; (vec2(x + s * 34.0, y + (s * 5.0 + i as f32).sin() * 2.6), 1.2 * (s * 3.1416).sin()) }).collect(); ruban(&v, alpha(l.c(0xffffff), 0.85 * k * (u * 3.1416).sin())); } }
    if let Some(q) = m.gag(Gag::PoissonsFuient) { for i in 0..7 { let u = (q - i as f32 * 0.28) / 1.1; if !(0.0..1.0).contains(&u) { continue; } let g = i % 2 == 0; let (x0, s) = if g { (96.0, -1.0) } else { (384.0, 1.0) }; let p = |u: f32| vec2(x0 + s * (12.0 * i as f32 + 74.0 * u), 234.0 - (u * 3.1416).sin() * (38.0 + 6.0 * (i % 3) as f32)); let d = p(u + 0.02) - p(u); avec(en(p(u).x, p(u).y) * rot(d.y.atan2(d.x)) * ech(-1.1, if s < 0.0 { 1.1 } else { -1.1 }), || crate::visiteurs::poisson(l)); for w in [0.0, 1.0] { gerbe_d_eau(l, p(w), u - w * 0.9, 5, 7.0, 9.0); } } }
    // Elle est partie comme une fusée.
    if let Some(q) = m.gag(Gag::Trainee) { for i in 0..16 { let s = i as f32 / 16.0; let a = q - s * 0.5; if a < 0.0 { continue; } let k = (a / 1.6).min(1.0); let p = vec2(250.0 + s * 34.0 + (hasard(i) - 0.5) * 6.0, 186.0 - s * 230.0); rond(p.x, p.y, 3.0 + 6.0 * k, alpha(l.c(0xf4f0ec), 0.8 * (1.0 - k))); if a < 0.14 { rond(p.x, p.y, 4.6, hex(0xffa83c)); rond(p.x, p.y, 2.4, hex(0xfff0a0)); } } }
    if let Some(q) = m.gag(Gag::CoupQueue) {
        // La queue se lève, elle tape, et toute la vague est pour lui.
        let leve = lisse(q / 0.7) * (1.0 - lisse((q - 1.05) / 0.12)); let o = vec2(424.0, 232.0); if q < 1.25 { let b = o - vec2(0.0, 58.0 * leve); ruban(&[(o + vec2(5.0, 6.0), 15.0), (o.lerp(b, 0.5) + vec2(4.0, 0.0), 10.0), (b, 5.0)], l.c(0x5c84b4)); for s in [-1.0, 1.0] { forme(&[b + vec2(0.0, 3.0), b + vec2(s * 10.0, -4.0), b + vec2(s * 24.0, -9.0), b + vec2(s * 17.0, 1.0), b + vec2(s * 7.0, 5.0)], l.c(if s < 0.0 { 0x6c94c4 } else { 0x4c74a4 })); } crate::visiteurs::ecume(m, l, o.x + 4.0, 236.0, 30.0); }
        let k = (q - 1.12) / 1.0; if (0.0..1.0).contains(&k) { let x = 424.0 - 92.0 * lisse(k * 1.25); let haut = 74.0 * (lisse(k * 2.6) - 0.96 * lisse((k - 0.55) / 0.45)); let bas = 240.0 - 24.0 * lisse(k * 1.4);
            const V: [(f32, f32); 12] = [(74.0, 0.04), (56.0, 0.16), (40.0, 0.46), (24.0, 0.8), (6.0, 0.99), (-14.0, 0.97), (-30.0, 0.78), (-34.0, 0.56), (-22.0, 0.68), (-12.0, 0.52), (-12.0, 0.24), (-24.0, 0.0)];
            let p: Vec<Vec2> = V.iter().map(|(a, b)| vec2(x + a, bas - haut * b)).collect(); forme(&p, P::V(bas - haut, l.c(0xb4e0f0), bas, l.c(0x5ca4c8)));
            courbe(p[1], vec2(x + 20.0, bas - haut * 0.5), p[4] + vec2(-2.0, 6.0), 1.0, 2.0, alpha(l.c(0xffffff), 0.6)); courbe(p[0] - vec2(8.0, 0.0), vec2(x + 14.0, bas - haut * 0.2), p[9] + vec2(8.0, 4.0), 1.0, 1.6, alpha(l.c(0xffffff), 0.45));
            for i in 3..9 { for d in 0..3 { let q = p[i].lerp(p[(i + 1).min(8)], d as f32 / 3.0); rond(q.x + (t * 9.0 + (i * 3 + d) as f32).sin() * 0.8, q.y, 2.4 + 2.0 * hasard((i * 3 + d) as i32), l.c(0xffffff)); } } for i in 0..12 { let u = hasard(i); rond(x - 30.0 - u * 16.0, bas - haut * (0.9 - 0.6 * hasard(i + 9)) + (t * 6.0 + i as f32).sin() * 2.0, 1.0 + 1.4 * u, l.c(0xf4fcff)); }
        } gerbe_d_eau(l, vec2(h.x, h.y - 6.0), q - 1.8, 22, 30.0, 34.0);
    }
    // Il pleut, et seulement là-dessous.
    if let Some(q) = m.gag(Gag::PluieDessous) { let k = lisse(q / 0.4); for i in 0..34 { let u = (t * 2.3 + hasard(i)).fract(); let x = h.x - 13.0 + hasard(i + 50) * 27.0; let y = h.y - 44.0 + u * 44.0; ligne(x, y, x - 0.5, y + 6.0, 1.1, alpha(l.c(0xc4e8fa), 0.95 * k)); } for i in 0..9 { let u = (t * 3.0 + hasard(i + 80)).fract(); ovale(h.x - 13.0 + hasard(i + 90) * 27.0, h.y + 1.0, 3.4 * u, 0.9 * u, alpha(l.c(0xf0faff), 1.0 - u)); } }
    if let Some(q) = m.gag(Gag::HamacPlein) { if let Some(p) = place(Objet::Hamac) { let k = lisse(q / 1.6); let y = p.y - 17.0; forme(&[vec2(p.x - 17.0, y), vec2(p.x + 17.0, y), vec2(p.x + 12.0, y + 7.0 * k), vec2(p.x, y + 10.0 * k), vec2(p.x - 12.0, y + 7.0 * k)], alpha(l.c(0x8cccec), 0.72)); let v: Vec<(Vec2, f32)> = (0..=14).map(|i| { let u = i as f32 / 14.0; (vec2(p.x - 17.0 + 34.0 * u, y + (t * 4.0 + u * 9.0).sin() * 0.7), 1.1) }).collect(); ruban(&v, l.c(0xf0faff)); for d in [-15.0, 14.0] { let u = (t * 1.3 + d).fract(); courbe(vec2(p.x + d, y + 2.0), vec2(p.x + d * 1.15, y + 4.0), vec2(p.x + d * 1.12, p.y), 0.8 * k, 1.2 * k, alpha(l.c(0xa8dcf4), 0.8)); rond(p.x + d * 1.12, p.y - 2.0 * u, 1.0, l.c(0xe4f6ff)); } } }
    // On ne voit plus que sa moustache, et elle respire.
    if let Some(q) = m.gag(Gag::HamacNeige) { if let Some(p) = place(Objet::Hamac) { let k = lisse(q / 4.0); let s = (t * 1.6).sin(); let v: Vec<Vec2> = (0..=16).map(|i| { let u = i as f32 / 8.0 - 1.0; vec2(p.x + u * 24.0, p.y - 17.0 - 13.0 * k * (1.0 - u * u).max(0.0).sqrt() - (i as f32 * 1.7).sin() * 0.6) }).chain([vec2(p.x + 17.0, p.y - 11.0), vec2(p.x, p.y - 6.0), vec2(p.x - 17.0, p.y - 11.0)]).collect(); poly(&v, alpha(l.c(0xfbfdff), (k * 3.0).min(1.0))); if k > 0.7 { avec(en(p.x - 14.0, p.y - 29.0 - 1.6 * s) * ech(1.5, 1.5 + 0.3 * s) * en(-2.9, -3.0), || trace("M-0.700 4.500C0 1.600 1.800 1.200 2.900 1.800C4 1.200 5.700 1.600 6.300 4.300C5 4 3.900 3.300 2.900 2.700C2 3.400 0.700 4.300 -0.700 4.500Z", l.c(0x8a6656))); for i in 0..2 { let u = (t * 0.25 + i as f32 * 0.5).fract(); rond(p.x - 12.0 + u * 8.0, p.y - 33.0 - u * 12.0, 1.0 + u * 2.0, alpha(l.c(0xffffff), 0.6 * (1.0 - u))); } } } }
    // Tout ce que la longue-vue avait bu.
    if let Some(q) = m.gag(Gag::VideLunette) { let k = 1.0 - lisse((q - 2.0) / 0.4); let o = vec2(h.x + f * 21.0, h.y - 24.0); if q < 2.4 { let b = vec2(o.x + f * 6.0, h.y); courbe(o, o + vec2(f * 5.0, 2.0), b, 3.0 * k, 4.4 * k, alpha(l.c(0xa8dcf4), 0.92)); courbe(o, o + vec2(f * 5.0, 2.0), b, 1.0 * k, 1.8 * k, l.c(0xffffff)); for i in 0..8 { let u = (t * 2.4 + hasard(i)).fract(); rond(b.x + (hasard(i + 4) - 0.5) * 18.0 * u, b.y - (u * 3.1416).sin() * 6.0, 1.2 * (1.0 - u), l.c(0xe4f6ff)); } } }
    // La corde fait le tour de l'île : la mouette, la guirlande, le phare, et lui.
    if let Some(q) = m.gag(Gag::Cordage) {
        let g = place(Objet::Goeland).unwrap_or(vec2(PERCHOIR.0, PERCHOIR.1)); let v = [vec2(h.x + 3.0, h.y - 24.0), g - vec2(0.0, 3.0), vec2(PHARE_X - 11.0, 134.0), vec2(PHARE_X + 11.0, 139.0), vec2(PHARE_X + 13.0, 146.0), vec2(PHARE_X - 12.0, 143.0), vec2(188.0, 178.0), vec2(h.x - 3.0, h.y - 18.0)]; let long = q / 1.6 * (v.len() - 1) as f32;
        for (i, w) in v.windows(2).enumerate() { let k = (long - i as f32).clamp(0.0, 1.0); if k <= 0.0 { break; } if i == 3 { continue; } let b = w[0].lerp(w[1], k); let c = (w[0] + b) * 0.5 + vec2(0.0, 3.0 + (t * 24.0 + i as f32).sin() * 1.2 * (1.0 - lisse(q - 1.6))); courbe(w[0], c, b, 1.0, 1.0, l.c(0xe8604c)); }
    }
    // Les pages, et la lessive faite sur la corde.
    if let Some(q) = m.gag(Gag::LessiveSurPlace) { if let Some(p) = place(Objet::Linge) { let k = lisse(q / 1.0); for i in 0..26 { let (a, b) = (hasard(i), hasard(i + 40)); let s = 1.6 + 2.0 * hasard(i + 9) + 0.4 * (t * 3.0 + i as f32).sin(); rond(p.x - 14.0 + a * 28.0, p.y - 26.0 + b * 16.0, s * k, alpha(l.c(0xffffff), 0.94)); } for i in 0..9 { let u = (t * 0.4 + hasard(i + 70)).fract(); let c = vec2(p.x - 16.0 + hasard(i + 60) * 32.0 + (u * 6.0).sin() * 3.0, p.y - 22.0 - u * 26.0); rond(c.x, c.y, 1.9, alpha(l.c(0xe0f4ff), 0.55 * (1.0 - u) * k)); rond(c.x - 0.6, c.y - 0.6, 0.6, alpha(WHITE, 0.9 * (1.0 - u) * k)); } } }
}

/// La toile se délave : le poulet fond, et ce qui reste ressemble enfin à la mouette. Dans le repère du tableau.
pub fn portrait(m: &Monde, l: &Lumiere, poulet: impl Fn()) {
    let Some(q) = m.gag(Gag::Coule) else { return poulet() };
    let k = lisse(q / 3.4); let bas = -12.6;
    if k < 1.0 { avec(en(0.0, 6.0 * k) * ech(1.0 + 0.3 * k, 1.0 - 0.75 * k), poulet); }
    for i in 0..9 { let x = -6.6 + i as f32 * 1.65; let y = -21.0 + (i as f32 * 2.1).sin() * 3.0; let long = (9.0 + 5.0 * hasard(i)) * lisse(q / (1.4 + hasard(i + 3) * 1.6)); let c = l.c([0xe8a860, 0xd8584c, 0xf4cc78][i as usize % 3]); let e = (y + long).min(0.0); trait_(vec2(x, y + (e - y) * k), vec2(x, e.max(bas - 1.0)), 1.3, c); }
    ovale(0.0, 0.4, 9.0 * k, 1.4 * k, alpha(l.c(0xd87850), 0.8));
    let g = lisse((q - 2.6) / 1.2); if g > 0.0 { avec(en(0.0, 5.2) * ech(1.05 * g, 1.05 * g), || { trace("M-7.600 -4C-5 -8.600 0 -10 3 -8.400C5.400 -6.600 4.400 -2.600 1 -1.600C-2 -0.900 -5 -2 -7.600 -4Z", l.c(0xffffff)); trace("M-8.400 -4.200C-6 -7.600 -2 -8.200 1.600 -6.800C0.600 -4 -3 -2.800 -8.400 -4.200Z", l.o(0xc4ccd8)); rond(3.6, -10.6, 2.9, l.c(0xffffff)); trace("M6 -11.200L11 -9.900L6 -9.200Z", l.c(0xf7a03c)); rond(4.6, -11.2, 0.6, l.o(0x2a2436)); }); }
}
