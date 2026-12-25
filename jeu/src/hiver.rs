//! L'hiver sur l'île : le givre, le tas de bois, la luge, l'écharpe du phare, et ses scènes.
use crate::decor::{Vue, HORIZON};
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

pub fn est(m: &Monde) -> bool { m.temps.saison() == Saison::Hiver }

/// Le bout des collines blanchit, quelle que soit la météo d'ici.
pub fn sommets(m: &Monde, l: &Lumiere, x0: f32, x1: f32, haut: impl Fn(f32) -> f32) {
    if !est(m) { return; }
    let c = mix(l.c(0xffffff), l.ciel[4], 0.3);
    // Plus le sommet est haut, plus il est blanc.
    let bas = |x: f32| { let h = HORIZON - haut(x); haut(x) + (h - 7.0).max(0.0) * 0.62 + if h > 8.0 { (x * 0.9).sin() * 0.7 + (x * 0.37).sin() } else { 0.0 } };
    bande(x0, x1, 2.0, &haut, |x| bas(x).max(haut(x)), alpha(c, 0.75));
}

/// Tout ce que l'hiver pose sur l'île.
pub fn decor(m: &Monde, l: &Lumiere) {
    let t = m.t; let neige = m.neige_au_sol();
    if neige < 0.5 {
        // Le givre : l'herbe blanchit par plaques, et brille un peu.
        for i in 0..34 { let x = 126.0 + i as f32 * 7.0 + hasard(i * 3) * 5.0; if hasard(i + 7) < 0.25 { continue; } ovale(x, sol(x) + 0.6 + hasard(i) * 3.4, 3.0 + hasard(i + 9) * 6.0, 0.7 + hasard(i + 5) * 0.8, alpha(l.c(0xf0f8ff), 0.5)); }
        for i in 0..46 { let x = 124.0 + i as f32 * 5.2 + hasard(i + 40) * 3.0; let y = sol(x) + 1.0 + hasard(i + 80) * 4.0; for d in [-0.8, 0.0, 0.8] { ligne(x + d * 0.6, y, x + d * 1.7, y - 1.6 - hasard(i + 20) * 1.8 - (1.0 - d.abs()), 0.35, alpha(l.c(0xf8fcff), 0.85)); } }
        for i in 0..5 { let s = (t * 1.1 + i as f32 * 2.3).sin(); if s > 0.5 { let x = 136.0 + hasard(i * 5 + 1) * 210.0; eclat(x, sol(x) + hasard(i) * 2.0, 2.2 * s, alpha(l.c(0xffffff), 0.8)); } }
    }
    if !m.objets.contains_key(&Objet::Luge) { avec(en(138.0, sol(138.0) + 1.0) * rot(-1.32), || luge(l)); }
    // Un rouge-gorge sur le toit de la maison. En scène, il est ailleurs.
    if !m.objets.contains_key(&Objet::RougeGorge) && !m.phare.panne.is_some_and(|p| p.tombe()) { avec(en(327.0, sol(334.0) - 22.2), || rouge_gorge(l, t, false)); }
}

/// Des bûches bien rangées, une hache, et du houx.
pub fn tas_de_bois(m: &Monde, l: &Lumiere, x: f32, y: f32) {
    let froid = est(m); let n = m.bois as usize;
    avec(en(x, y) * rot(0.14), || {
        ovale(0.0, 0.4, 12.0, 1.6, alpha(l.o(0x4c5040), 0.4));
        const PLACES: [(f32, f32); 9] = [(-7.8, -2.6), (-2.6, -2.6), (2.6, -2.6), (7.8, -2.6), (-5.2, -7.1), (0.0, -7.1), (5.2, -7.1), (-2.6, -11.6), (2.6, -11.6)];
        for (cx, cy) in PLACES.into_iter().take(n) { { rond(cx, cy, 2.7, l.o(0x8a5c40)); rond(cx, cy, 2.1, l.c(0xf0ca90)); rond(cx, cy, 1.2, l.c(0xdcae74)); rond(cx, cy, 0.5, l.c(0xf0ca90)); } }
        // Le givre se pose sur le dessus.
        if froid { for (i, (cx, cy)) in PLACES.into_iter().enumerate().take(n) { let dessus = match i { 0 => 4, 1 => 5, 2 => 6, 3 => 6, 4 => 7, 5 => 8, 6 => 8, _ => 99 }; if dessus < n { continue; } let cy = cy - 2.4; ovale(cx, cy, 2.4, 0.9, l.c(0xf8fcff)); } }
        let h = if n > 7 { 0.0 } else if n > 4 { 4.5 } else { 9.0 }; ligne(1.0, -13.0 + h, 6.6, -22.0 + h, 1.0, l.c(0xb8825a)); avec(en(1.4, -13.6 + h) * rot(0.56), || trace("M-3.400 -1.600L1.200 -1.200L1.200 1.200L-3.400 2.400Z", l.c(0xc8d0dc)));
    });
    if !froid { return; }
    for (dx, dy, a) in [(-13.0, -2.6, -0.5), (-15.6, -1.8, 0.6), (-11.4, -4.6, 0.2)] { avec(en(x + dx, y + dy - 1.0) * rot(a), || trace("M-3.400 0L-2.200 -1.500L-1.200 -0.900L0 -1.900L1.200 -0.900L2.200 -1.500L3.400 0L2.200 1.500L1.200 0.900L0 1.900L-1.200 0.900L-2.200 1.500Z", l.c(0x4c8060))); }
    for (dx, dy) in [(-13.6, -4.6), (-12.2, -5.2), (-13.0, -6.0)] { rond(x + dx, y + dy, 0.8, l.c(0xe8483c)); }
}

/// Une luge en bois, patins vers le bas, posée sur (0, 0).
pub fn luge(l: &Lumiere) {
    for (y, c) in [(-1.4, l.o(0xb03c34)), (0.0, l.c(0xe0584c))] { courbe(vec2(10.0, y - 0.6), vec2(-12.0, y + 0.4), vec2(-13.0, y - 6.0), 1.2, 1.0, c); }
    for x in [-6.0, 0.0, 6.0] { ligne(x, -0.8, x, -4.4, 1.0, l.o(0x8a5c40)); }
    arrondi(-10.0, -5.8, 20.0, 1.9, 0.6, l.c(0xe8bc80)); rect(-9.4, -4.4, 19.0, 0.5, l.o(0xb8825a)); for x in [-5.0, 0.0, 5.0] { ligne(x, -5.8, x, -4.2, 0.35, l.o(0xb8825a)); }
    courbe(vec2(-13.0, -6.0), vec2(-9.0, -2.0), vec2(-8.0, -5.0), 0.4, 0.4, l.o(0x6a5450));
}
fn rouge_gorge(l: &Lumiere, t: f32, vol: bool) {
    // Tout rond, et il sautille.
    let b = if vol { (t * 16.0).sin() } else { 0.0 }; let y = if vol { 0.0 } else { -((t * 0.7).fract() * 9.0).min(1.0).mul_add(3.1416, 0.0).sin().max(0.0) * 1.6 };
    avec(en(0.0, y), || {
        if !vol { for x in [-0.6, 0.8] { ligne(x, -1.4, x, 0.0, 0.35, l.o(0x6a4c40)); } }
        trait_(vec2(-2.6, -2.8), vec2(-5.4, -2.0), 1.2, l.o(0x7c6450)); ovale(0.0, -3.4, 3.1, 2.7, l.c(0xa08468)); ovale(1.0, -2.6, 2.2, 1.9, l.c(0xf8f0e4)); ovale(1.5, -4.2, 2.0, 2.2, l.c(0xf0703c));
        courbe(vec2(-1.6, -4.0), vec2(-2.0, -5.0 - b * 3.0), vec2(-3.8, -2.4 - b * 4.0), 2.0, 0.6, l.o(0x86694f)); rond(1.6, -5.6, 0.45, l.o(0x20202c)); trace("M3.200 -5.200L5 -4.600L3.200 -4.200Z", l.o(0x4a4048));
    });
}

/// Une écharpe tricotée par quelqu'un de très patient. Dans le repère de la tour.
pub fn echarpe(m: &Monde, l: &Lumiere, tour: impl Fn(f32) -> f32) {
    if !est(m) { return; }
    let s = (m.t * 1.4).sin() * (0.5 + 1.6 * m.air.vent); let tient = |y: f32, w: f32| [vec2(-w, y), vec2(-w * 0.4, y + 1.7), vec2(w * 0.4, y + 1.7), vec2(w, y)];
    // Le pan qui pend, à rayures, avec ses franges.
    for i in 0..7 { let k = i as f32; let p = |k: f32| vec2(-5.6 - k * 0.5 - s * k * k * 0.10, 12.0 + k * 3.6); avec(en(p(k).x, p(k).y) * rot(0.1 + s * k * 0.035), || { rect(-2.7, 0.0, 5.4, 3.9, l.c(if i % 2 == 0 { 0x4c8c9c } else { 0xfff3de })); rect(1.4, 0.0, 1.3, 3.9, alpha(l.o(0x2c4c5c), 0.35)); if i == 6 { for x in [-2.0, -0.7, 0.7, 2.0] { ligne(x, 3.8, x + s * 0.3, 6.6, 0.7, l.c(0x4c8c9c)); } } }); }
    // Trois tours autour du cou.
    for (i, y) in [6.2, 9.4, 12.6].into_iter().enumerate() { let w = tour(y) + 1.2; let v: Vec<(Vec2, f32)> = (0..=12).map(|j| { let u = j as f32 / 6.0 - 1.0; (vec2(u * w, y + 2.0 * (1.0 - u * u) + [0.4, -0.3, 0.3][i] * u), 3.9) }).collect(); ruban(&v, l.c(0x4c8c9c)); for j in 0..4 { let u = -0.75 + j as f32 * 0.5 + i as f32 * 0.08; ligne(u * w, y + 2.0 * (1.0 - u * u) - 1.9, u * w + 0.6, y + 2.0 * (1.0 - u * u) + 1.9, 2.4, l.c(0xfff3de)); } let q = tient(y, w); poly(&[q[3], q[2], q[2] + vec2(0.0, 1.6), q[3] + vec2(0.0, 1.6)], alpha(l.o(0x2c4c5c), 0.4)); }
    arrondi(-8.6, 8.6, 6.4, 5.6, 2.4, l.c(0x5c9cac)); ligne(-7.6, 11.4, -3.2, 11.0, 0.5, l.o(0x3c7484));
}

/// Quand il fait froid, on voit son souffle.
pub fn buee(m: &Monde, l: &Lumiere) {
    let h = &m.heros;
    if !(est(m) || m.air.gel > 0.3) || h.haut || matches!(h.pose, Pose::Cache | Pose::Nage | Pose::Vole | Pose::Dort | Pose::Hamac | Pose::Plante | Pose::Pique | Pose::Gele | Pose::Electrise | Pose::Carbonise | Pose::Suspendu | Pose::Transat | Pose::Bronze) { return; }
    let f = if h.gauche { -1.0 } else { 1.0 }; let q = (m.t / 3.4).fract() * 3.4; if q > 1.5 { return; }
    let assis = if matches!(h.pose, Pose::Assis | Pose::Peche | Pose::Boit | Pose::Lit | Pose::Tricote | Pose::Mange(_)) { 9.0 } else { 0.0 };
    for i in 0..5 { let k = ((q - i as f32 * 0.07) / 1.2).clamp(0.0, 1.0); if k > 0.0 && k < 1.0 { rond(h.x + f * (9.0 + k * (9.0 + i as f32)), h.y - 29.0 + assis - k * 4.0 + (i as f32 * 2.1).sin(), 0.8 + k * 2.4, alpha(l.c(0xffffff), 0.5 * (1.0 - k))); } }
}

/// Une aurore : de grands rideaux qui ondulent lentement, derrière les étoiles.
pub fn aurore(m: &Monde, v: &Vue) {
    let Some((_, t, d)) = m.effets.iter().find(|e| e.0 == Effet::Aurore) else { return };
    let f = lisse(t / 2.4) * lisse((d - t) / 1.4);
    for (n, (y, h, c, c2)) in [(96.0, 78.0, 0x5cf0a8, 0x8c78f0), (74.0, 62.0, 0x58d8e0, 0xc070e8), (112.0, 60.0, 0x88f078, 0x58b8f0)].into_iter().enumerate() {
        let n = n as f32; let pied = |x: f32| y + (x * 0.017 + m.t * 0.22 + n * 2.0).sin() * 13.0 + (x * 0.043 - m.t * 0.31 + n).sin() * 6.0;
        // Du haut vers le bas : rien, la teinte du haut, le plein éclat, puis un bord qui s'efface.
        const PLIS: [(f32, f32, f32); 7] = [(1.0, 0.0, 0.0), (0.8, 0.12, 0.2), (0.6, 0.38, 0.5), (0.42, 0.78, 0.85), (0.27, 1.0, 1.0), (0.1, 0.5, 1.0), (-0.06, 0.0, 1.0)];
        let colonnes = ((v.x1 - v.x0) / 3.0).ceil() as usize;
        nappe(colonnes, PLIS.len() - 1, |i, j| {
            let x = v.x0 + i as f32 * 3.0; let (haut, force, teinte) = PLIS[j];
            let k = 0.35 + 0.65 * (0.5 + 0.5 * (x * 0.09 + m.t * 0.5 + n * 1.7).sin()) * (0.5 + 0.5 * (x * 0.023 - m.t * 0.17 + n).sin());
            let g = h * (0.7 + 0.3 * (x * 0.05 + n).sin());
            (vec2(x, pied(x) - g * haut), alpha(mix(hex(c2), hex(c), teinte), 0.5 * f * k * force))
        });
    }
}

/// Son pantalon fume. Il ne s'en rend pas compte tout de suite.
pub fn roussi(m: &Monde, l: &Lumiere) {
    let Some(q) = m.effet(Effet::Roussi) else { return };
    let h = &m.heros; if matches!(h.pose, Pose::Cache | Pose::Gele | Pose::Eternue) || h.y > 212.0 { return; }
    let f = if h.gauche { -1.0 } else { 1.0 }; let (x, y) = (h.x - f * 4.4, h.y - 11.0); let g = lisse(q / 2.6);
    for i in 0..9 { let k = (m.t * 0.7 + i as f32 / 9.0).fract(); rond(x - f * k * 5.0 + (k * 6.0 + i as f32).sin() * 1.6, y - k * 26.0, (1.0 + k * 4.0) * (0.4 + 0.6 * g), alpha(l.o(0x5a5666), 0.6 * g * (1.0 - k))); }
    if q > 2.4 { let g = lisse((q - 2.4) / 0.6); lueur(x, y, 16.0 * g, 16.0 * g, hex(0xffa850), 0.7); for i in 0..3 { let w = (m.t * 9.0 + i as f32 * 2.0).sin(); let x = x + (i as f32 - 1.0) * 2.2; forme(&[vec2(x - 1.8 * g, y + 2.0), vec2(x - f * 3.0 * g + w * 0.8, y - (6.0 + i as f32 * 1.4) * g), vec2(x + 1.8 * g, y + 2.0)], hex(if i == 1 { 0xffd060 } else { 0xf58a3c })); } }
}

pub fn objet(m: &Monde, l: &Lumiere, o: Objet, a: &Acteur) {
    let t = m.t; let f = if a.gauche { -1.0 } else { 1.0 };
    match o {
        Objet::Luge => {
            let vite = !a.arrive() && a.v > 60.0;
            if a.y > 214.0 { coupe(230.0, || avec(en(a.x, a.y + 3.0) * rot(0.3), || luge(l))); crate::visiteurs::ecume(m, l, a.x, 230.0, 24.0); return; }
            // Il a traversé le feu.
            if vite && a.x < 194.0 { for i in 0..9 { let k = (t * 2.2 + i as f32 / 9.0).fract(); rond(a.x + 8.0 + k * 20.0, a.y - 5.0 - k * 12.0 + (i as f32).sin() * 2.0, 1.4 + k * 3.6, alpha(if k < 0.4 { hex(0xffa040) } else { l.o(0x5a5666) }, 0.8 * (1.0 - k))); } lueur(a.x + 8.0, a.y - 5.0, 22.0, 18.0, hex(0xffa850), 0.7); }
            if vite && a.y < 207.0 { for i in 0..5 { let k = (t * 3.0 + i as f32 / 5.0).fract(); rond(a.x + 10.0 + k * 14.0, a.y - k * 5.0, 1.0 + k * 1.6, alpha(l.c(0xf4fbff), 0.7 * (1.0 - k))); } }
            avec(en(a.x, a.y + 1.0) * rot(if a.x < 124.0 { -0.3 } else if vite { (t * 21.0).sin() * 0.03 } else { 0.0 }), || luge(l));
        }
        Objet::RougeGorge => avec(en(a.x, a.y) * ech(f * 1.15, 1.15), || rouge_gorge(l, t, !a.arrive())),
        _ => {}
    }
}
