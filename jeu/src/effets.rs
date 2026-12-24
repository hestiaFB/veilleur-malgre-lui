//! Les grands effets : décollage du phare, baignoire, vague, disco, pluie, éclairs...
use crate::decor::chiffres;
use crate::decor::{Vue, HORIZON};
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use crate::visiteurs::{ecume, voile_parachute};
use macroquad::prelude::*;

/// Où en est le vol du phare, sur une échelle de 22 s jouée 2,6 fois plus vite.
fn vol(m: &Monde) -> Option<f32> { m.effet(Effet::Decollage).map(|t| t * 2.6) }
pub fn phare_dy(m: &Monde) -> f32 {
    let Some(t) = vol(m) else { return crate::degats::souleve(m) };
    if t < 3.5 { -0.6 - (m.t * 47.0).sin() * 0.6 * (t / 3.0).min(1.0) }
    else if t < 7.5 { -((t - 3.5) / 4.0).powi(2) * 260.0 }
    else if t < 12.0 { -260.0 }
    else if t < 20.0 { -260.0 * (1.0 - (t - 12.0) / 8.0) }
    else { 0.0 }
}
pub fn sous_le_phare(m: &Monde, l: &Lumiere, dy: f32) {
    let Some(t) = vol(m) else { return };
    let (x, s) = (PHARE_X, sol(PHARE_X));
    if dy < -2.0 { ovale(x, s + 2.0, 17.0, 3.2, l.o(0x5c4c50)); ovale(x + 1.0, s + 2.5, 14.0, 2.2, l.o(0x2c2a38)); }
    if t < 7.5 {
        let f = (t / 3.0).min(1.0);
        lueur(x, s + dy + 6.0, 60.0, 50.0, hex(0xffa850), 0.6 * f);
        for (w, h, c0, c1, p) in [(12.0, 44.0, 0xf07a40, 0xf5953c, 0.0), (7.5, 31.0, 0xffc04c, 0xffd868, 2.0), (3.8, 18.0, 0xfff6d0, 0xffffff, 4.0)] {
            let h = h * f * if t > 3.5 { 1.0 } else { 0.3 } * (0.9 + 0.12 * (m.t * 19.0 + p).sin());
            let v: Vec<Vec2> = (0..=16).map(|i| { let u = i as f32 / 8.0 - 1.0; let k = 1.0 - u.abs(); vec2(x + u * w * (1.0 - k * 0.2) + (m.t * 23.0 + k * 6.0 + p).sin() * k * 1.4, s + dy + h * k.powf(0.7)) }).collect();
            forme(&v, P::V(s + dy, hex(c1), s + dy + h, hex(c0)));
        }
        for i in 0..34 {
            let k = (m.t * 0.42 + i as f32 / 34.0).fract();
            let c = if i % 2 == 0 { 1.0 } else { -1.0 };
            let r = 4.0 + k * 10.0;
            rond(x + c * lisse(k * 0.8 + 0.1) * (50.0 + hasard(i) * 60.0), s - r * 0.4 - hasard(i + 40) * 14.0 * k, r, alpha(mix(l.c(0xffffff), l.o(0xc8c0cc), hasard(i + 7)), 0.85 * f * (1.0 - k)));
        }
    }
    if (12.0..22.0).contains(&t) {
        // Une fois posé, il se dégonfle.
        let g = (1.0 - (t - 20.3).max(0.0) / 1.7).max(0.04);
        avec(en(x + (m.t * 1.5).sin() * 1.6, GALERIE_Y + dy - 36.0) * ech(1.45, 0.92), || {
            for d in [-24.0, -12.0, 12.0, 24.0] { ligne(d, -34.0 * g, 0.0, 0.0, 0.45, l.o(0x6a5870)); }
            avec(en(0.0, 34.0 * (1.0 - g)), || voile_parachute(l, 0xf79a4c, 0xfff3de, g));
        });
    }
}

// ------------------------------------------------------------------- Chocs
/// Le décalage de l'image et son zoom pendant un choc : fort d'abord, puis il s'éteint.
pub fn tremblement(m: &Monde) -> (Vec2, f32) {
    let f = m.effets.iter().map(|(e, t, d)| match e { Effet::Echouage => 4.6 * (1.0 - t / 1.3).max(0.0).powi(2), Effet::Secousse => 2.2 * (1.0 - t / d).max(0.0).powi(2),
        Effet::Tampon => coup(2.4, 0.4, *t, 0.35), Effet::Zap => 1.1 * (1.0 - lisse((t - d + 0.4) / 0.4)), Effet::Extinction => coup(4.4, 3.1, *t, 0.8).max(coup(2.4, 4.15, *t, 0.5)), Effet::Canon => coup(1.8, 1.3, *t, 0.35), Effet::Decollage => if t * 2.6 < 7.5 { 0.9 * (t / 1.2).min(1.0) } else { 0.0 },
        Effet::Fusees => if m.phare.panne.is_none() { 0.8 * lisse(t / 1.5) } else { 0.0 }, Effet::Bouchon => coup(2.6, 3.2, *t, 0.7), Effet::PinTombe => coup(2.6, 0.75, *t, 0.5), Effet::Boulet => coup(4.0, crate::fins::CHOC, *t, 0.5),
        Effet::Depart => m.promenade().map_or(0.0, |(x, _, _, pas)| if *t < 1.7 { 0.8 } else if pas > 0.0 && x > -200.0 { 1.9 * (1.0 - pas.fract() * 1.6).max(0.0).powi(2) } else { 0.0 }), _ => 0.0 }).fold(0.0, f32::max);
    // Le phare qui touche le sol, c'est la fin de l'histoire : ça doit s'entendre avec les yeux.
    let p = m.phare.depuis;
    let f = f.max(match m.phare.panne { Some(Panne::Ecroule) => if p < 1.05 { 1.0 } else { coup(3.6, 1.05, p, 0.8) }, Some(Panne::Casse) => coup(3.2, 0.75, p, 0.6), Some(Panne::TombeG | Panne::TombeD) => if p < 1.0 { 0.5 } else { coup(5.0, 1.0, p, 1.0) }, Some(Panne::Explose) => coup(6.4, 0.0, p, 1.3).max(coup(2.0, 2.3, p, 0.35)), _ => 0.0 });
    (vec2((m.t * 43.0).sin(), (m.t * 57.0 + 1.0).sin() * 0.8) * f, 1.0 + 0.009 * f)
}
/// Un coup de force `f` à l'instant `a`, qui dure `d`.
fn coup(f: f32, a: f32, t: f32, d: f32) -> f32 { if t < a { 0.0 } else { f * (1.0 - (t - a) / d).max(0.0).powi(2) } }
/// Un conteneur du cargo, centré.
pub fn conteneur(l: &Lumiere, c: u32) { arrondi(-6.0, -5.5, 12.0, 11.0, 0.4, l.c(c)); rect(2.0, -5.5, 4.0, 11.0, l.o(c)); for x in [-4.2, -2.2, -0.2, 3.6] { ligne(x, -4.2, x, 4.2, 0.5, alpha(l.o(0x3a3448), 0.35)); } }
/// Quand le cargo touche : la roche éclate, la mer gicle, et ses conteneurs continuent sans lui.
fn echouage(l: &Lumiere, q: f32) {
    let (x, y) = (124.0, 216.0);
    if q < 1.6 {
        let f = 1.0 - q / 1.6;
        for i in 0..30 { let k = (q / (0.9 + hasard(i) * 0.7)).min(1.0); let a = -0.5 - hasard(i + 9) * 2.2; let d = lisse(k * 0.7 + 0.15) * (16.0 + hasard(i + 3) * 44.0); let r = 4.0 + 10.0 * k; rond(x + a.cos() * d, y - 2.0 + a.sin() * d * 0.6, r, alpha(mix(l.c(0xf6ead6), l.o(0xcdb8a4), hasard(i + 5)), 0.85 * f * (1.0 - k * 0.6))); }
        for i in 0..40 { let k = q / (0.8 + hasard(i + 50) * 0.7); if k > 1.0 { continue; } let v = (hasard(i + 60) - 0.7) * 110.0; let h = 40.0 + hasard(i + 70) * 56.0; ovale(x - 14.0 + v * k, 228.0 - 4.0 * k * (1.0 - k) * h, 1.8 - k, 2.6 - k, alpha(l.c(0xf0fbff), 1.0 - k * k)); }
        for i in 0..16 { let k = q / (0.8 + hasard(i + 80) * 0.6); if k > 1.0 { continue; } let v = 10.0 + hasard(i + 90) * 95.0; let h = 22.0 + hasard(i + 100) * 50.0; let e = 1.6 + hasard(i + 110) * 3.0; avec(en(x + v * k, 208.0 - 4.0 * k * (1.0 - k) * h) * rot(k * 9.0 + i as f32), || { poly(&[vec2(-e, -e * 0.6), vec2(e * 0.4, -e), vec2(e, e * 0.3), vec2(-e * 0.3, e)], if i % 2 == 0 { l.c(0xe3cba4) } else { l.o(0xae9288) }); }); }
    }
    // (départ, arrivée, durée, hauteur, angle final, couleur). Le dernier va jusqu'au pied du phare.
    for (i, (a, b, d, h, r, c)) in [(vec2(76.0, 188.0), vec2(148.0, 200.0), 0.85, 30.0, 6.4, 0xf0c05c), (vec2(50.0, 188.0), vec2(178.0, 200.0), 1.0, 46.0, -6.1, 0x7fae82), (vec2(108.0, 199.0), vec2(279.0, 199.0), 1.15, 52.0, 12.9, 0xe0705c)].into_iter().enumerate() {
        let k = (q / d).min(1.0);
        let p = a.lerp(b, k) - vec2(0.0, 4.0 * k * (1.0 - k) * h);
        // Un petit rebond avant de rester là.
        let s = ((q - d) / 0.3).clamp(0.0, 1.0);
        if k >= 1.0 { ovale(p.x, 205.0, 8.0, 1.4, alpha(l.o(0x4c5040), 0.4)); }
        avec(en(p.x - if i == 2 { 5.0 * s } else { 0.0 }, p.y - (s * 3.1416).sin() * 4.0) * rot(r * k), || conteneur(l, c));
        if k >= 1.0 && q - d < 0.6 { let k = (q - d) / 0.6; for j in 0..9 { let e = hasard(j + i as i32 * 11) - 0.5; rond(p.x + e * 40.0 * k, 205.0 - 8.0 * k * hasard(j + 40), 2.0 + 4.0 * k, alpha(l.c(0xf0e4cc), 0.75 * (1.0 - k))); } }
    }
}
/// Le toit du phare se vide d'un coup sur le gardien.
fn avalanche(l: &Lumiere, t: f32) {
    for i in 0..60 {
        let k = (t - hasard(i) * 0.3) / 0.5;
        if !(0.0..1.0).contains(&k) { continue; }
        let x = PHARE_X - 4.0 + (hasard(i + 20) - 0.5) * 16.0;
        rond(x + (284.0 - x + (hasard(i + 40) - 0.5) * 20.0) * k, 66.0 + 134.0 * k * k, 2.0 + hasard(i + 60) * 3.4, l.c(if i % 3 == 0 { 0xe4edf8 } else { 0xfbfdff }));
    }
    let k = (t - 0.45) / 1.0;
    if (0.0..1.0).contains(&k) { for i in 0..44 { let d = (hasard(i) - 0.62) * 2.0; let r = (4.0 + hasard(i + 7) * 7.0) * (0.5 + k); rond(280.0 + d * 62.0 * lisse(k * 0.8 + 0.2), 203.0 - r * 0.4 - hasard(i + 14) * 26.0 * (k * 3.1416).sin(), r, alpha(l.c(0xfbfdff), 0.92 * (1.0 - k * k))); } }
}

/// La poussière, les briques et les éclats, sur toute la longueur du phare tombé.
fn fracas(m: &Monde, l: &Lumiere) {
    let t = m.phare.depuis;
    let s = if m.phare.panne == Some(Panne::TombeG) { -1.0 } else { 1.0 };
    // Au départ, les briques sautent là où ça casse.
    if t < 0.9 { let k = t / 0.9; for i in 0..18 { let v = (hasard(i) - 0.5) * 90.0; avec(en(PHARE_X + v * k, 168.0 - hasard(i + 9) * 60.0 * k + 90.0 * k * k) * rot(k * 9.0 + i as f32), || arrondi(-1.8, -1.2, 3.6, 2.4, 0.4, alpha(if i % 3 == 0 { l.c(0xe0705c) } else { l.c(0xf0e4cc) }, 1.0 - k * k))); } }
    let k = (t - 1.0) / 1.7;
    if !(0.0..1.0).contains(&k) { return; }
    for i in 0..56 { let u = hasard(i); let x = PHARE_X + s * (6.0 + u * 116.0) + (hasard(i + 60) - 0.5) * 40.0 * k; let r = (5.0 + hasard(i + 20) * 9.0) * (0.55 + 0.7 * lisse(k)); rond(x, 206.0 - r * 0.5 - (hasard(i + 40) * 44.0 + 6.0) * lisse(k * 0.9 + 0.1), r, alpha(mix(l.c(0xf6ead6), l.o(0xcdb8a4), hasard(i + 5)), 0.88 * (1.0 - k).powf(0.8))); }
    let q = (t - 1.0) / 0.9;
    if q < 1.0 { for i in 0..26 { let x = PHARE_X + s * (10.0 + hasard(i + 70) * 110.0) + (hasard(i + 80) - 0.5) * 70.0 * q; let h = 24.0 + hasard(i + 90) * 60.0; avec(en(x, 200.0 - 4.0 * q * (1.0 - q) * h) * rot(q * 10.0 + i as f32), || arrondi(-2.4, -1.5, 4.8, 3.0, 0.5, [l.c(0xe0705c), l.c(0xf0e4cc), l.c(0xe1907a), l.o(0xb8825a)][i as usize % 4])); } }
}
/// La corde entre le phare et la barque : molle, puis tendue à craquer.
fn corde(m: &Monde, l: &Lumiere, x: f32) {
    if m.phare.panne.is_some() { return; }
    let a = crate::decor::pivot(m).transform_point2(vec2(PHARE_X - 9.0, GALERIE_Y + 25.0));
    let b = vec2(x + 19.0, 223.0);
    let mou = lisse((x - 90.0) / 10.0);
    let vibre = (m.t * 60.0).sin() * 0.9 * (1.0 - mou);
    let c = (a + b) * 0.5 + vec2(6.0 * mou, 84.0 * mou + vibre);
    courbe(a, c, b, 1.5, 1.5, l.o(0x8a6a48)); courbe(a, c, b, 0.8, 0.8, l.c(0xf0dcb0));
}
/// Quand l'astre se décroche, et comment il se balance avant.
pub const LACHE: f32 = 2.3;
pub fn balancier(t: f32) -> f32 { let k = ((t - 1.3) / 1.0).clamp(0.0, 1.0); (k * 15.0).sin() * 5.0 * k }
/// Il a éteint un peu trop de choses.
pub fn extinction(m: &Monde, l: &Lumiere, v: &Vue) {
    let Some(t) = m.effet(Effet::Extinction) else { return };
    let noir = 0.76 * lisse((t - 0.4) / 0.1) * (1.0 - 0.72 * lisse((t - LACHE) / 0.8));
    rect(v.x0 - 8.0, v.y0 - 8.0, v.x1 - v.x0 + 16.0, v.y1 - v.y0 + 16.0, alpha(hex(0x0e0e1c), noir));
    let (hx, hy) = (m.heros.x, m.heros.y);
    // Dans le noir, il ne reste que ses yeux.
    if (0.45..LACHE + 0.3).contains(&t) && !(1.15..1.27).contains(&t) { let f = if m.heros.gauche { -1.0 } else { 1.0 }; for d in [2.4, 5.8] { rond(hx + f * d, hy - 32.4, 1.7, WHITE); rond(hx + f * (d + 0.5), hy - 32.6, 0.7, BLACK); } }
    if t < LACHE { return; }
    let (x0, y0, soleil) = crate::decor::astre(m);
    let (x0, mer) = (x0 + balancier(LACHE), vec2(90.0, 229.0));
    let sommet = GALERIE_Y - 42.0;
    // Il tombe, écrase le phare, et rebondit par-dessus le camp.
    let p = if t < 3.1 { let k = (t - LACHE) / (3.1 - LACHE); vec2(x0 + (PHARE_X - x0) * k, y0 + (sommet - y0) * k - (k * 3.1416).sin() * ((y0 - sommet).max(0.0) * 0.5 + 24.0)) }
        else if t < 4.15 { let k = (t - 3.1) / 1.15; vec2(PHARE_X, sommet + k * k * 162.0) }
        else if t < 5.1 { let k = (t - 4.15) / 0.95; vec2(PHARE_X, 184.0).lerp(mer, k) - vec2(0.0, 4.0 * k * (1.0 - k) * 74.0) }
        else { mer + vec2(0.0, (m.t * 1.8).sin() * 1.2) };
    let feu = lisse((t - LACHE) / 0.5);
    let (a, b, h) = if soleil { (hex(0xfff6c0), hex(0xf7a13e), hex(0xffc060)) } else { (hex(0xfffcf0), hex(0xd8d0b8), hex(0xc8ccff)) };
    lueur(p.x, p.y, 96.0, 84.0, h, 0.75 * feu); lueur(p.x, p.y, 38.0, 38.0, h, 0.8 * feu);
    // Sa traînée.
    if t < 5.1 && !(3.1..4.15).contains(&t) { for i in 1..7 { let q = i as f32 / 7.0; let r = 15.0 * (1.0 - q); let d = if t < 3.1 { vec2((x0 - PHARE_X) * 0.12, -13.0) } else { vec2(13.0, if t < 4.6 { 11.0 } else { -11.0 }) }; rond(p.x + d.x * i as f32, p.y + d.y * i as f32, r, alpha(b, 0.4 * (1.0 - q) * feu)); } }
    let r = 17.0;
    coupe(if t > 5.0 { 233.0 } else { 1e4 }, || {
        rond(p.x, p.y, r + 2.5, alpha(h, 0.5));
        if soleil { rond(p.x, p.y, r, P::V(p.y - r, a, p.y + r, b)); } else { crate::decor::lune(m, l, p.x, p.y, 1.0); }
    });
    if (3.1..3.5).contains(&t) { let k = (t - 3.1) / 0.4; for i in 0..14 { let a = i as f32 * 0.4488 + 0.2; let u = vec2(a.cos(), a.sin()); trait_(p + u * (20.0 + 30.0 * k), p + u * (30.0 + 52.0 * k), 3.4 * (1.0 - k), alpha(hex(0xfff0b0), 1.0 - k)); } }
    if t > 5.1 {
        // Pschhh.
        crate::visiteurs::ecume(m, l, mer.x, 233.0, 44.0);
        let f = (1.0 - (t - 5.1) / 7.0).max(0.25);
        for i in 0..26 { let k = (t * (0.5 + hasard(i) * 0.3) + hasard(i + 30)).fract(); if k > (t - 5.1) * 1.4 { continue; } rond(mer.x + (hasard(i + 9) - 0.5) * 40.0 + (k * 5.0 + i as f32).sin() * 5.0, 226.0 - k * (70.0 + hasard(i + 12) * 50.0), 3.0 + k * 10.0, alpha(l.c(0xffffff), 0.62 * f * (1.0 - k))); }
    }
}
/// La bouche du canon de l'île neuve.
const CANON: Vec2 = Vec2::new(355.0, 165.0);
/// Le boulet monte très haut, et grossit en venant vers nous.
fn boulet(m: &Monde, l: &Lumiere, t: f32) {
    if t < 1.3 { return; }
    // La fumée du départ.
    let k = (t - 1.3) / 1.4;
    if k < 1.0 { for i in 0..16 { let d = lisse(k * 0.8 + 0.2) * (6.0 + hasard(i) * 22.0); let a = -2.4 + (hasard(i + 20) - 0.5) * 2.0; rond(CANON.x + a.cos() * d, CANON.y + a.sin() * d - k * 8.0, 2.0 + 5.0 * k, alpha(l.c(0xffffff), 0.8 * (1.0 - k))); } }
    if t < 1.45 { eclat(CANON.x, CANON.y, 16.0 * (1.0 - (t - 1.3) / 0.15), hex(0xffe08a)); }
    let q = (t - 1.3) / 1.1;
    if q >= 1.0 { return; }
    let but = if m.phare.panne == Some(Panne::Explose) && m.phare.depuis > 1.2 { vec2(m.heros.x, m.heros.y - 20.0) } else { vec2(PHARE_X, 150.0) };
    let p = |q: f32| CANON.lerp(but, q) - vec2(26.0 * (q * 3.1416).sin(), (q * 3.1416).sin() * 128.0);
    let r = |q: f32| 2.4 + 9.0 * q * q;
    for i in 1..12 { let k = q - i as f32 * 0.035; if k < 0.0 { break; } let c = p(k); rond(c.x, c.y, r(k) * (0.9 - i as f32 * 0.04), alpha(l.c(0xf4f0ec), 0.42 * (1.0 - i as f32 / 12.0))); }
    let (c, r) = (p(q), r(q));
    rond(c.x, c.y, r, P::V(c.y - r, l.o(0x5a5c70), c.y + r, l.o(0x20202c))); ovale(c.x - r * 0.35, c.y - r * 0.4, r * 0.28, r * 0.2, alpha(WHITE, 0.6));
}
/// La boule de feu, la fumée noire, les briques jusque dans le ciel.
fn explosion(l: &Lumiere, v: &Vue, t: f32) {
    let c = vec2(PHARE_X, 156.0);
    if t < 0.3 { rect(v.x0 - 8.0, v.y0 - 8.0, v.x1 - v.x0 + 16.0, v.y1 - v.y0 + 16.0, alpha(hex(0xfff2cc), 0.55 * (1.0 - t / 0.3))); }
    let k = t / 2.4;
    if k < 1.0 { for i in 0..46 { let a = hasard(i) * 6.2832; let d = lisse(k * 0.6 + 0.4 * (t / 0.35).min(1.0)) * (12.0 + hasard(i + 50) * 62.0); let r = (6.0 + hasard(i + 70) * 12.0) * (0.5 + 0.9 * lisse(t / 0.6)); rond(c.x + a.cos() * d, c.y + a.sin() * d * 0.8 - 46.0 * k * k, r, alpha(mix(l.o(0x4a4654), l.c(0xb8a89c), hasard(i + 5)), 0.85 * (1.0 - k))); } }
    if t < 0.8 { let k = t / 0.8; for (n, (h, e)) in [(0xf0642c, 1.0), (0xffa83c, 0.74), (0xffe48a, 0.48), (0xffffff, 0.26)].into_iter().enumerate() { for i in 0..12 { let a = i as f32 * 0.5236 + n as f32; let d = 34.0 * e * lisse(t / 0.25); rond(c.x + a.cos() * d, c.y + a.sin() * d * 1.15 - 10.0 * k, 20.0 * e * lisse(t / 0.12) * (1.0 - k * k), alpha(hex(h), 1.0 - k * k)); } } lueur(c.x, c.y, 170.0, 130.0, hex(0xffb050), 0.8 * (1.0 - k)); }
    if t < 0.55 { let k = t / 0.55; for i in 0..18 { let a = i as f32 * 0.349 + 0.1; let u = vec2(a.cos(), a.sin()); trait_(c + u * (30.0 + 60.0 * k), c + u * (46.0 + 120.0 * k), 4.0 * (1.0 - k), alpha(hex(0xffe9a0), 1.0 - k)); } }
    if t < 1.8 { for i in 0..44 { let (vx, vy) = ((hasard(i + 100) - 0.5) * 330.0, -40.0 - hasard(i + 150) * 190.0); let p = c + vec2(vx * t, vy * t + 120.0 * t * t); if p.y > 226.0 { continue; } let e = 1.0 + hasard(i + 200) * 1.2; avec(en(p.x, p.y) * rot(t * 11.0 + i as f32), || arrondi(-2.2 * e, -1.4 * e, 4.4 * e, 2.8 * e, 0.4, [l.c(0xe0705c), l.c(0xf0e4cc), l.o(0xb87c62)][i as usize % 3])); } }
}

/// Quelqu'un, là-bas, en ciré et chapeau. Ou presque.
pub fn silhouette(m: &Monde, l: &Lumiere) {
    let Some((_, t, d)) = m.effets.iter().find(|e| e.0 == Effet::Silhouette) else { return };
    let f = lisse(t / 1.2) * lisse((d - t) / 0.7);
    let b = mix(l.ciel[4], l.c(0xdfe2e6), 0.5);
    for i in 0..26 { let a = i as f32 * 0.8 + m.t * 0.12; let r = 12.0 + hasard(i) * 9.0; let p = vec2(271.0 + (a.cos()) * 17.0 * hasard(i + 20), 180.0 + (hasard(i + 40) - 0.5) * 42.0 + a.sin() * 2.0); ovale(p.x, p.y, r, r * 0.8, alpha(b, 0.34 * f)); }
    let c = alpha(mix(b, l.o(0x4c5468), 0.62), f);
    avec(en(271.0, 205.0) * rot((m.t * 0.7).sin() * 0.01), || {
        for x in [-3.4, 3.4] { ligne(x, -14.0, x, 0.0, 4.6, c); }
        trace("M-8 -10L-7.500 -26C-7 -30 -3 -31.500 0 -31.500C3 -31.500 7 -30 7.500 -26L8 -10Z", c);
        // Elle a bougé, là, non ?
        let b = lisse((t - 4.6) / 0.4) * (1.0 - lisse((t - 6.2) / 0.5)); let u = Vec2::from_angle(1.3 - 2.5 * b + 0.3 * b * (m.t * 8.0).sin()); trait_(vec2(-6.4, -25.0), vec2(-6.4, -25.0) + vec2(-u.x.abs(), u.y) * 15.0, 4.2, c);
        rond(0.0, -36.0, 5.0, c); trace("M-9.500 -38.500L-5 -39.500L-4 -45L4 -45L5 -39.500L9.500 -38.500L9.500 -37L-9.500 -37Z", c);
    });
    for i in 0..5 { let x = 271.0 + (m.t * 0.3 + i as f32 * 1.7).sin() * 14.0; ovale(x, 172.0 + i as f32 * 8.0, 20.0, 4.0, alpha(b, 0.3 * f)); }
}

// ------------------------------------------------------------------- Baignoire
/// 0 = mer pleine, 1 = mer vide.
pub fn vidange(m: &Monde) -> f32 {
    if let Some(t) = m.effet(Effet::Bouchon) { return lisse(t / 5.0); }
    let Some(t) = m.effet(Effet::Vidange) else { return 0.0 };
    (if t < 9.0 { t / 9.0 } else if t < 14.0 { 1.0 } else { 1.0 - (t - 14.0) / 9.5 }).clamp(0.0, 1.0)
}
pub fn baignoire(m: &Monde, l: &Lumiere, v: &Vue, vide: f32) {
    // Quand il a enlevé le bouchon lui-même, personne ne vient la remplir.
    let t = m.effet(Effet::Vidange).unwrap_or(0.0); let lui = m.effet(Effet::Bouchon).is_some();
    let (w, bas) = (v.x1 - v.x0, v.y1.max(270.0));
    // L'émail apparaît sous la mer.
    rect(v.x0, HORIZON, w, bas - HORIZON, P::V(HORIZON, l.c(0xf4f8fa), bas, l.o(0xe0e8f0)));
    ovale(240.0, 262.0, 330.0, 66.0, alpha(l.c(0xffffff), 0.6)); ovale(250.0, 244.0, 158.0, 13.0, alpha(l.o(0x8898b0), 0.35));
    for x in [30.0, 96.0, 400.0] { courbe(vec2(x, HORIZON + 6.0), vec2(x - 4.0, HORIZON + 30.0), vec2(x - 2.0, HORIZON + 52.0), 2.6, 0.6, alpha(WHITE, 0.7)); }
    rect(v.x0, HORIZON - 7.0, w, 9.0, P::V(HORIZON - 7.0, l.c(0xffffff), HORIZON + 2.0, l.c(0xe8eef4))); rect(v.x0, HORIZON + 2.0, w, 2.4, alpha(l.o(0x8898b0), 0.5));
    // La bonde, son bouchon et sa chaînette.
    ovale(56.0, 248.0, 19.0, 5.6, l.c(0xc8d2de)); ovale(56.0, 248.4, 14.5, 4.0, l.o(0x59606e)); ovale(56.0, 249.0, 12.0, 3.0, l.o(0x20202c));
    for i in -1..=1 { ligne(56.0 + i as f32 * 5.0, 246.0, 56.0 + i as f32 * 5.0, 251.6, 0.9, l.o(0x8a94a4)); }
    if t < 14.0 && !lui {
        for i in 0..15 { let x = 76.0 + i as f32 * 2.9; rond(x, 250.0 + (i as f32 * 0.6).sin() * 3.0, 1.0, l.o(0xa8b4c4)); }
        ovale(124.0, 253.0, 11.0, 4.6, l.o(0x34384a)); ovale(124.0, 251.0, 11.0, 4.2, l.o(0x59606e)); ovale(124.0, 250.4, 3.0, 1.4, l.c(0xc8d2de));
    }
    let y0 = HORIZON + vide * (bas - HORIZON + 4.0).max(122.0);
    if y0 < bas {
        let q = |x: f32| y0 + (x * 0.05 + m.t * 2.0).sin() * 0.9;
        bande(v.x0, v.x1, 4.0, q, |_| bas, P::V(y0, mix(l.mer[0], l.mer[1], vide), bas + 10.0, l.mer[2]));
        let e: Vec<(Vec2, f32)> = (0..=60).map(|i| { let x = v.x0 + w * i as f32 / 60.0; (vec2(x, q(x)), 1.7) }).collect(); ruban(&e, alpha(WHITE, 0.85));
        // Tourbillon pendant la vidange.
        if t < 9.0 && vide < 0.72 {
            for b in 0..3 { let s: Vec<(Vec2, f32)> = (0..=40).map(|i| { let k = i as f32 / 40.0; let a = k * 7.5 + b as f32 * 2.09 + m.t * 4.6; let r = 4.0 + k * 32.0; (vec2(56.0 + a.cos() * r, 247.0 + a.sin() * r * 0.3), 1.8 * (1.0 - k) + 0.2) }).collect(); ruban(&s, alpha(WHITE, 0.65)); }
            ovale(56.0, 247.0, 6.0, 1.9, l.mer[2]);
        }
    }
    // Un robinet géant pour tout remplir.
    if t > 12.0 {
        let d = lisse((13.2 - t).max(0.0) + (t - 22.6).max(0.0)) * 150.0;
        if t > 14.0 && t < 22.6 { rect(409.0, 74.0, 13.0, y0 - 73.0, P::H(409.0, alpha(l.c(0xc8ecf8), 0.95), 422.0, alpha(l.o(0x86c0dc), 0.95))); for i in 0..5 { let k = (m.t * 2.2 + i as f32 / 5.0).fract(); ligne(412.0 + i as f32 * 1.7, 74.0 + k * (y0 - 96.0), 412.0 + i as f32 * 1.7, 86.0 + k * (y0 - 96.0), 0.8, alpha(WHITE, 0.8)); } ecume(m, l, 415.5, y0, 54.0); ecume(m, l, 415.5, y0 + 5.0, 78.0); }
        avec(en(0.0, -d), || {
            let (a, b) = (l.c(0xe8eef4), l.o(0x9aa8bc));
            trace("M520 34L428 34C412 34 404 44 404 58L404 74L427 74L427 62C427 58 430 56 434 56L520 56Z", P::V(34.0, a, 74.0, b)); ligne(426.0, 38.5, 520.0, 38.5, 2.0, alpha(WHITE, 0.8)); arrondi(402.0, 71.0, 27.0, 5.0, 2.0, b);
            rect(451.0, 20.0, 10.0, 15.0, b); arrondi(434.0, 11.0, 44.0, 10.0, 5.0, l.c(0xea6a5a)); arrondi(438.0, 12.6, 22.0, 2.4, 1.2, alpha(WHITE, 0.5));
        });
    }
}

// --------------------------------------------------------------------- Effets
pub fn devant_scene(m: &Monde, l: &Lumiere, v: &Vue) {
    let (hx, hy, t) = (m.heros.x, m.heros.y, m.t);
    if m.effet(Effet::Rayon).is_some() {
        if let Some(s) = m.objets.get(&Objet::Soucoupe) {
            let (y0, y1) = (s.y + 7.0, sol(s.x) + 2.0);
            let c = hex(0xc8ffc0);
            poly(&[vec2(s.x - 11.0, y0), vec2(s.x + 11.0, y0), vec2(s.x + 34.0, y1), vec2(s.x - 34.0, y1)], P::V(y0, alpha(c, 0.62), y1, alpha(c, 0.2)));
            poly(&[vec2(s.x - 5.0, y0), vec2(s.x + 5.0, y0), vec2(s.x + 18.0, y1), vec2(s.x - 18.0, y1)], P::V(y0, alpha(c, 0.4), y1, alpha(c, 0.12)));
            for i in 0..6 { let k = 1.0 - (t * 0.5 + i as f32 / 6.0).fract(); let y = y0 + (y1 - y0) * k; ovale(s.x, y, 11.0 + 23.0 * k, 2.0 + 2.0 * k, alpha(c, 0.22)); }
            ovale(s.x, y1, 34.0, 4.6, alpha(c, 0.4));
        }
    }
    if m.effet(Effet::Poussiere).is_some() {
        for i in 0..26 {
            let a = hasard(i) * 6.28 + t * (1.6 + hasard(i + 30) * 1.8);
            let r = 7.0 + hasard(i + 60) * 14.0;
            rond(hx + a.cos() * r, hy - 14.0 + a.sin() * r * 0.75, 7.0 + hasard(i + 9) * 5.0, mix(l.c(0xfff3e0), l.o(0xd8c0ac), hasard(i + 3)));
        }
        for i in 0..5 {
            let a = t * 4.4 + i as f32 * 1.256;
            avec(en(hx + a.cos() * 27.0, hy - 15.0 + a.sin() * 19.0) * rot(t * 7.0 + i as f32), || if i % 2 == 0 { ligne(0.0, -3.0, 0.0, 4.0, 1.3, l.c(0xb8825a)); arrondi(-3.0, -5.0, 6.0, 3.0, 0.8, l.c(0xb4bcc8)); } else { arrondi(-5.0, -1.2, 10.0, 2.4, 0.5, l.c(0xf0ca90)); });
        }
        for i in 0..3 { let k = (t * 1.3 + i as f32 / 3.0).fract(); eclat(hx + (hasard(i + (t * 1.3) as i32 * 3) - 0.5) * 52.0, hy - 16.0 - k * 20.0, 4.5 * (1.0 - k), hex(0xffe07a)); }
    }
    if let Some(k) = m.effet(Effet::Vague) {
        let cx = v.x0 - 110.0 + k * (v.x1 - v.x0 + 230.0) / 4.0;
        // Une grande lame qui déferle, crête en volute.
        avec(en(cx, 238.0) * ech(1.1, 1.0), || {
            trace("M-120 14C-70 10 -44 -20 -28 -52C-16 -78 10 -92 34 -82C52 -74 56 -54 44 -46C46 -56 38 -62 28 -58C14 -52 16 -26 38 -6C52 6 72 10 96 14Z", P::V(-88.0, mix(l.mer[0], WHITE, 0.15), 14.0, l.mer[2]));
            trace("M-58 0C-34 -22 -22 -58 0 -72C-10 -40 -4 -14 26 6L-40 8Z", alpha(mix(l.mer[0], WHITE, 0.45), 0.55)); trace("M-86 8C-50 0 -34 -30 -22 -54C-26 -24 -26 -4 -8 10Z", alpha(l.mer[2], 0.4));
            for (x, y, r) in [(-30.0, -48.0, 4.0), (-26.0, -57.0, 5.5), (-20.0, -66.0, 6.5), (-12.0, -74.0, 7.5), (-3.0, -81.0, 8.5), (8.0, -85.0, 8.5), (19.0, -86.0, 9.0), (30.0, -83.0, 9.0), (40.0, -76.0, 8.5), (47.0, -67.0, 7.5), (49.0, -58.0, 6.5), (45.0, -50.0, 5.0)] { rond(x + (t * 5.0 + y).sin(), y, r, l.c(0xffffff)); }
            for i in 0..16 { let q = (t * 1.4 + i as f32 / 16.0).fract(); rond(30.0 + hasard(i) * 40.0 + q * 16.0, -76.0 + q * q * 74.0 - hasard(i + 5) * 16.0, 1.9 * (1.0 - q * 0.6), alpha(l.c(0xffffff), 1.0 - q)); }
            for i in 0..34 { let k = i as f32 / 33.0; rond(-112.0 + k * 216.0, 13.0 + (i as f32 * 2.0 + t * 4.0).sin() * 1.6, 2.0 + (k * 3.14).sin() * 4.6, l.c(0xffffff)); }
        });
    }
    crate::ennuis::devant(m, l, v);
    crate::fins::devant(m, l, v);
    if let Some(k) = m.effet(Effet::Echouage) { echouage(l, k); }
    if let Some(k) = m.effet(Effet::Canon) { boulet(m, l, k); }
    if let Some(x) = m.barque() { corde(m, l, x); }
    if m.phare.panne.is_some_and(|p| p.tombe()) { fracas(m, l); }
    if m.phare.panne == Some(Panne::Explose) { explosion(l, v, m.phare.depuis); }
    if let Some(k) = m.effet(Effet::Avalanche) { avalanche(l, k); }
    if let Some(k) = m.effet(Effet::Disco) { disco(m, l, k); }
    if m.phare.panne == Some(Panne::Ecroule) && m.phare.depuis < 2.6 {
        // La poussière monte du pied et avale tout, puis retombe.
        let k = m.phare.depuis;
        let f = (1.0 - (k - 1.2).max(0.0) / 1.4).clamp(0.0, 1.0);
        for i in 0..46 { let q = (k * 0.5 + i as f32 / 46.0).fract(); let d = if i % 2 == 0 { 1.0 } else { -1.0 }; let r = 6.0 + q * 12.0; rond(PHARE_X + d * (4.0 + q * (30.0 + hasard(i) * 34.0)), 207.0 - r * 0.5 - hasard(i + 8) * 46.0 * q, r, alpha(mix(l.c(0xf4e8d4), l.o(0xd8c8b4), hasard(i + 4)), 0.9 * f * (1.0 - q * q))); }
        if k < 1.3 { for i in 0..26 { let q = (k * (0.7 + hasard(i) * 0.4) + hasard(i + 60)).fract(); let x = PHARE_X + (hasard(i + 20) - 0.5) * 40.0; let y = GALERIE_Y - 10.0 + hasard(i + 40) * 60.0 + q * q * 110.0; if y < 206.0 { avec(en(x + (hasard(i + 5) - 0.5) * q * 40.0, y) * rot(q * 9.0 + i as f32), || arrondi(-3.0, -1.8, 6.0, 3.6, 0.5, if i % 3 == 0 { l.c(0xe0705c) } else { l.c(0xf0e4cc) })); } } }
    }
    if let Some(k) = m.effet(Effet::Chantier) {
        // On ne voit pas comment il fait, et c'est sans doute mieux.
        let f = lisse(k / 0.25);
        for i in 0..44 { let a = hasard(i) * 6.28 + t * (1.3 + hasard(i + 30) * 1.6); let r = 8.0 + hasard(i + 60) * 16.0; rond(PHARE_X + a.cos() * r, 196.0 - hasard(i + 80) * 126.0 * f + a.sin() * r * 0.6, (8.0 + hasard(i + 9) * 8.0) * f, mix(l.c(0xfff3e0), l.o(0xd8c0ac), hasard(i + 3))); }
        for i in 0..7 { let a = t * 4.4 + i as f32 * 0.9; avec(en(PHARE_X + a.cos() * 34.0, 190.0 - i as f32 * 17.0 + a.sin() * 13.0) * rot(t * 7.0 + i as f32), || match i % 3 { 0 => { ligne(0.0, -3.0, 0.0, 4.0, 1.4, l.c(0xb8825a)); arrondi(-3.4, -5.4, 6.8, 3.4, 0.8, l.c(0xb4bcc8)); } 1 => arrondi(-5.0, -1.2, 10.0, 2.4, 0.5, l.c(0xf0ca90)), _ => arrondi(-3.0, -1.8, 6.0, 3.6, 0.5, l.c(0xe0705c)) }); }
    }
    if m.effet(Effet::Foudre).is_some() {
        let c = hex(0xfff6b0); let (x, y) = (PHARE_X, GALERIE_Y - 30.0); let s = if (t * 40.0).sin() > 0.0 { 3.0 } else { -3.0 };
        lueur(x, y + 10.0, 90.0, 90.0, c, 0.8);
        ruban(&[(vec2(x - 2.0, y - 26.0), 3.4), (vec2(x + 5.0 + s, y - 17.0), 3.0), (vec2(x - 5.0 + s, y - 10.0), 2.6), (vec2(x + 3.0, y), 2.0)], WHITE);
    }
    if let Some(k) = m.effet(Effet::Zap) { decharge(m, k); }
}

/// Tout s'assombrit derrière lui : on ne voit plus que la décharge.
pub fn penombre(m: &Monde, v: &Vue) {
    let Some((k, d)) = m.effets.iter().find(|e| e.0 == Effet::Zap).map(|e| (e.1, e.2)) else { return };
    let f = lisse(k / 0.1) * (1.0 - lisse((k - d + 0.3) / 0.3));
    rect(v.x0 - 8.0, v.y0 - 8.0, v.x1 - v.x0 + 16.0, v.y1 - v.y0 + 16.0, alpha(hex(0x0c1030), 0.58 * f));
    let (x, y) = (m.heros.x, m.heros.y - 20.0);
    lueur(x, y, 100.0, 84.0, hex(0x8cd8ff), 0.6 * f); lueur(x, y, 46.0, 46.0, hex(0xfff4b0), 0.75 * f);
    // Un éclat de bande dessinée, qui tourne par à-coups.
    let a0 = (k * 8.0).floor() * 0.21; let p: Vec<Vec2> = (0..28).map(|i| { let a = a0 + i as f32 * 0.2244; let r = if i % 2 == 0 { 40.0 + hasard(i + (k * 8.0) as i32) * 12.0 } else { 25.0 }; vec2(x + a.cos() * r, y + a.sin() * r) }).collect();
    for i in 0..p.len() { let q = p[(i + 1) % p.len()]; poly(&[vec2(x, y), p[i], q], alpha(hex(0xffe66a), 0.9 * f)); }
}
/// Les arcs partent de lui dans tous les sens, montent au phare, et la lampe s'allume par erreur.
fn decharge(m: &Monde, k: f32) {
    if m.heros.pose != Pose::Electrise { return; }
    let t = m.t; let c = vec2(m.heros.x, m.heros.y - 20.0);
    for i in 0..7 { let a = i as f32 * 0.9 + (t * 5.0).floor() * 0.7; let u = vec2(a.cos(), a.sin() * 0.9); crate::heros::arc(c + u * 21.0, c + u * (38.0 + hasard(i + (t * 5.0) as i32) * 22.0), 1.3, t, i, 1.0); }
    if k > 0.35 {
        let l = vec2(PHARE_X, GALERIE_Y - 9.0);
        if m.heros.haut { crate::heros::arc(c + vec2(2.0, -40.0), c + vec2(14.0, -62.0), 1.6, t, 20, 1.0); } else { for g in 0..2 { crate::heros::arc(c + vec2(2.0, -38.0), l, 1.6, t, 20 + g, 1.0); } }
        lueur(l.x, l.y, 70.0, 60.0, hex(0xfff0a0), 0.9);
    }
    for i in 0..16 { let q = (k * 1.9 + hasard(i)).fract(); let (vx, vy) = ((hasard(i + 30) - 0.5) * 100.0, -30.0 - hasard(i + 60) * 50.0); let p = c + vec2(vx * q, vy * q + 90.0 * q * q); rond(p.x, p.y, 1.3 * (1.0 - q), hex(0xfff2a0)); }
}

fn disco(m: &Monde, l: &Lumiere, k: f32) {
    let (f, t) = (lisse(k / 1.5), m.t);
    // Les couleurs glissent lentement : aucun clignotement.
    let teinte = |i: f32| { let a = t * 0.9 + i * 1.57; Color::new(0.68 + 0.32 * a.sin(), 0.62 + 0.32 * (a + 2.1).sin(), 0.72 + 0.28 * (a + 4.2).sin(), 1.0) };
    let (bx, by) = (PHARE_X, GALERIE_Y - 8.5);
    for i in 0..5 {
        let c = teinte(i as f32);
        let x = 238.0 + (t * (0.5 + i as f32 * 0.11) + i as f32 * 1.7).sin() * 108.0;
        poly(&[vec2(bx - 1.5, by), vec2(bx + 1.5, by), vec2(x + 17.0, 206.0), vec2(x - 17.0, 206.0)], P::V(by, alpha(c, 0.5 * f), 206.0, alpha(c, 0.12 * f)));
        ovale(x, 206.0, 19.0, 4.6, alpha(c, 0.55 * f)); lueur(x, 204.0, 34.0, 18.0, c, 0.3 * f);
    }
    lueur(bx, by, 40.0, 40.0, teinte(2.0), 0.5 * f);
    rond(bx, by, 9.0, P::V(by - 9.0, l.pres(0.6).c(0xe8eef8), by + 9.0, l.pres(0.6).o(0x9aa8c8)));
    for j in -3..=3i32 { let y = j as f32 * 2.4; let r = (80.0 - y * y).max(0.0).sqrt(); for i in 0..6 { let a = (i as f32 + (t * 0.6).fract()) / 6.0 * 3.1416; let x = -a.cos() * (r - 0.6); arrondi(bx + x - a.sin() * 1.3, by + y - 0.9, a.sin() * 2.6, 1.8, 0.2, alpha(teinte(i as f32 * 0.8 + j as f32), 0.85)); } }
    eclat(bx - 4.0, by - 4.5, 3.0 + (t * 3.0).sin(), WHITE);
}

pub fn intemperies(m: &Monde, l: &Lumiere, v: &Vue) {
    let (w, h, t) = (v.x1 - v.x0, v.y1 - v.y0, m.t);
    let tempete = m.effet(Effet::Tempete);
    let vent = 0.16 + 0.39 * m.air.vent;
    // La bruine : des centaines de gouttelettes, si légères que le moindre souffle les emporte.
    let fine = if m.gouttes() > 0.0 { m.air.bruine } else { 0.0 };
    if fine > 0.0 {
        let c = mix(l.ciel[4], l.nuage[0], 0.4);
        rect(v.x0, 90.0, w, HORIZON - 90.0, P::V(90.0, alpha(c, 0.0), HORIZON, alpha(c, 0.4 * fine))); rect(v.x0, HORIZON, w, 60.0, P::V(HORIZON, alpha(c, 0.4 * fine), HORIZON + 60.0, alpha(c, 0.0)));
        for i in 0..(330.0 * fine) as i32 {
            let p = hasard(i + 700); let vit = 26.0 + p * 30.0;
            let y = v.y0 + (hasard(i * 2 + 9) * h + t * vit).rem_euclid(h + 6.0) - 3.0;
            let x = v.x0 + (hasard(i * 3 + 4) * w + (t * 0.8 + i as f32).sin() * 3.0 - (m.souffle * 1.4 + t * 0.1) * vit).rem_euclid(w);
            ligne(x, y, x - 0.7 - 1.2 * vent, y + 1.5 + p * 1.4, 0.28 + p * 0.22, alpha(mix(l.ciel[4], WHITE, 0.65), 0.4 + p * 0.35));
        }
    }
    if m.gouttes() > 0.0 {
        let fort = m.gouttes().min(1.0) * (1.0 - 0.8 * fine);
        for i in 0..(150.0 * m.gouttes() * (1.0 - fine)) as i32 {
            let pres = hasard(i + 500);
            let vit = 170.0 + pres * 170.0;
            let y = v.y0 + (hasard(i * 2 + 1) * h + t * vit).rem_euclid(h + 12.0) - 6.0;
            let x = v.x0 + (hasard(i * 3) * w - m.souffle * vit).rem_euclid(w);
            let lg = 5.0 + pres * 7.0;
            ligne(x, y, x - lg * vent, y + lg, 0.25 + pres * 0.35, alpha(mix(l.ciel[4], WHITE, 0.45), 0.22 + pres * 0.3));
        }
        for i in 0..(34.0 * fort) as i32 { let k = (t * 1.1 + hasard(i + 70)).fract(); let g = ((t * 1.1 + hasard(i + 70)) as i32) * 41 + i; let (x, y) = (v.x0 + hasard(g) * w, HORIZON + 6.0 + hasard(g + 9).powf(0.8) * 100.0); if (108.0..372.0).contains(&x) && y > 196.0 && y < 240.0 { continue; } let r = 1.0 + k * 4.5 * (0.4 + (y - HORIZON) / 100.0); ovale(x, y, r, r * 0.3, alpha(l.c(0xffffff), 0.3 * (1.0 - k))); }
    }
    if m.air.grele > 0.0 {
        // Des grêlons : ils tombent vite et droit, et rebondissent sur l'île.
        for i in 0..(130.0 * m.air.grele) as i32 {
            let p = hasard(i + 500);
            let y = v.y0 + (hasard(i * 2 + 7) * h + t * (230.0 + p * 150.0)).rem_euclid(h + 8.0) - 4.0;
            let x = v.x0 + (hasard(i * 3 + 2) * w - m.souffle * (230.0 + p * 150.0) * 0.5).rem_euclid(w);
            rond(x, y, 0.55 + p * 0.75, alpha(mix(l.ciel[4], WHITE, 0.8), 0.6 + p * 0.35));
        }
        for i in 0..(26.0 * m.air.grele) as i32 {
            let q = t * 1.9 + hasard(i + 70); let (k, g) = (q.fract(), q as i32 * 41 + i);
            let x = 126.0 + hasard(g) * 228.0;
            rond(x + (hasard(g + 3) - 0.5) * 12.0 * k, sol(x) + 2.0 - (k * 3.1416).sin() * (4.0 + hasard(g + 5) * 6.0), 0.8, alpha(l.c(0xffffff), 1.0 - k * k));
        }
    }
    if m.air.vent > 0.3 {
        // Le vent se voit : de longs traits qui s'enroulent, et des feuilles.
        let f = lisse((m.air.vent - 0.3) / 0.4);
        for i in 0..5 {
            let q = m.souffle * 0.75 + i as f32 / 5.0; let (k, g) = (q.fract(), q as i32 * 17 + i * 5);
            let (x0, y0) = (v.x1 + 60.0 - k * (w + 200.0), 34.0 + hasard(g) * 150.0);
            let pts: Vec<(Vec2, f32)> = (0..=22).map(|j| {
                let u = j as f32 / 22.0;
                // La tête s'enroule sur elle-même.
                let a = ((0.28 - u) / 0.28).max(0.0) * 4.6;
                (vec2(x0 + u * 74.0 + a.sin() * 5.0, y0 + (u * 5.0 + g as f32).sin() * 2.2 - (1.0 - a.cos()) * 4.0), 0.9 * (u * 3.1416).sin().max(0.12))
            }).collect();
            ruban(&pts, alpha(mix(l.ciel[4], WHITE, 0.7), 0.5 * f * (k * 3.1416).sin()));
        }
        for i in 0..9 {
            let q = m.souffle * (0.9 + hasard(i + 4) * 0.7) + hasard(i + 60); let (k, g) = (q.fract(), q as i32 * 23 + i);
            avec(en(v.x1 + 10.0 - k * (w + 20.0), 90.0 + hasard(g) * 118.0 + (k * 14.0 + i as f32).sin() * 7.0) * rot(k * 22.0 + i as f32), || ovale(0.0, 0.0, 1.9, 0.8, alpha(l.c([0x8fae72, 0xc8a052, 0xb87a4a][i as usize % 3]), f)));
        }
    }
    if m.flocons() > 0.0 {
        let pousse = m.souffle - 0.16 * t;
        // Au-delà de 1, de gros flocons serrés, et le fond qui disparaît dans le blanc.
        let dru = (m.flocons() - 1.0).clamp(0.0, 1.0);
        if dru > 0.0 { rect(v.x0, v.y0, w, h, alpha(mix(l.ciel[4], WHITE, 0.4 * (1.0 - l.nuit)), 0.2 * dru)); }
        for i in 0..(150.0 * if m.flocons() < 0.25 { m.flocons() * 1.2 } else { m.flocons().min(1.0).sqrt() } + 190.0 * dru) as i32 {
            let p = hasard(i + 40) * (1.0 + 0.55 * dru);
            let y = v.y0 + (hasard(i * 2 + 1) * h + t * (8.0 + p * 14.0)).rem_euclid(h + 6.0) - 3.0;
            let x = v.x0 + (hasard(i * 3) * w + (t * 0.6 + i as f32).sin() * 7.0 - pousse * (90.0 + p * 60.0)).rem_euclid(w);
            rond(x, y, 0.5 + p * 1.1, alpha(mix(l.ciel[4], WHITE, 0.7), 0.55 + p * 0.4));
        }
    }
    // Un seul éclair à la fois, étalé dans le temps : pas de clignotement rapide.
    let foudre = tempete.map(|q| ((q + 2.0) % 6.0, (q / 6.0) as i32 * 20)).filter(|f| f.0 < 0.7).or(Some(m.eclair));
    if let Some((k, g)) = foudre {
        if k < 0.7 {
            let f = 1.0 - k / 0.7;
            rect(v.x0, v.y0, w, h, alpha(hex(0xe0e4ff), 0.22 * f));
            let mut p = vec2(60.0 + hasard(g + 11) * 200.0, v.y0);
            let mut pts = vec![(p, 2.6)];
            for i in 0..9 { p += vec2((hasard(i + g) - 0.5) * 24.0, (HORIZON - v.y0) / 9.0); pts.push((p, 2.4 - i as f32 * 0.22)); }
            lueur(pts[4].0.x, pts[4].0.y, 60.0, 90.0, hex(0xd8dcff), 0.5 * f); ruban(&pts, alpha(hex(0xfffbe8), f.sqrt()));
            let b = pts[4].0; ruban(&[(b, 1.4), (b + vec2(12.0, 14.0), 1.0), (b + vec2(9.0, 28.0), 0.4)], alpha(hex(0xfffbe8), f.sqrt()));
        }
    }
}

const ARC: [u32; 6] = [0xf0605c, 0xf79a4c, 0xffdc60, 0x78d08c, 0x64a8f0, 0x9c7ce0];
fn force_arc(t: f32) -> f32 { 0.55 * lisse(t / 2.5) }
/// Son pied touche l'île juste avant le phare. L'autre bout est loin, comme toujours.
pub fn arc_en_ciel(m: &Monde, v: &Vue) {
    let Some(t) = m.effet(Effet::ArcEnCiel) else { return };
    let c = vec2(48.0, 212.0);
    for (i, h) in ARC.into_iter().enumerate() {
        let r = 190.0 - i as f32 * 3.4;
        let p: Vec<(Vec2, f32)> = (0..=60).map(|j| { let a = -(j as f32) / 60.0 * 3.1416; (c + vec2(a.cos() * r, a.sin() * r), 3.7) }).filter(|(p, _)| p.x > v.x0 - 12.0).collect();
        ruban(&p, alpha(hex(h), force_arc(t)));
    }
}
pub fn pied_arc_en_ciel(m: &Monde) {
    let Some(t) = m.effet(Effet::ArcEnCiel) else { return };
    // Devant la mer, jusqu'à l'herbe : la suite exacte de celui du ciel.
    for (i, h) in ARC.into_iter().enumerate() {
        let r = 190.0 - i as f32 * 3.4; let a = |y: f32| ((212.0 - y) / r).asin();
        ruban(&(0..=8).map(|j| { let q = -(a(HORIZON) + (a(205.0) - a(HORIZON)) * j as f32 / 8.0); (vec2(48.0, 212.0) + vec2(q.cos(), q.sin()) * r, 3.7) }).collect::<Vec<_>>(), alpha(hex(h), force_arc(t)));
    }
    lueur(229.0, 205.0, 24.0, 9.0, hex(0xfff0b0), 0.7 * force_arc(t));
}
/// Des étoiles filantes. La première est énorme, pour qu'il la voie.
pub fn etoiles(m: &Monde, v: &Vue) {
    let Some(t) = m.effet(Effet::Etoiles) else { return };
    for i in 0..18 {
        let k = (t - 0.4 - i as f32 * 0.75) / if i == 0 { 1.1 } else { 0.7 };
        if !(0.0..1.0).contains(&k) { continue; }
        let (x, y) = if i == 0 { (330.0, 14.0) } else { (v.x0 + 90.0 + hasard(i * 7) * (v.x1 - v.x0 - 60.0), 6.0 + hasard(i * 7 + 1) * 56.0) };
        let (g, n) = if i == 0 { (2.6, 190.0) } else { (1.2, 90.0) };
        let u = vec2(-0.93, 0.36); let p = vec2(x, y) + u * n * k; let f = (k * 3.1416).sin();
        ruban(&[(p - u * n * 0.42 * f, 0.1), (p, g)], alpha(hex(0xfffbe0), f)); eclat(p.x, p.y, g * 2.6, alpha(WHITE, f)); lueur(p.x, p.y, g * 8.0, g * 8.0, hex(0xfff0b0), 0.6 * f);
    }
}
/// Le compte à rebours, puis l'année, en lumières au-dessus de la mer.
pub fn compte(m: &Monde) {
    let lumiere = |c: u32, a: f32| move |p: Vec2, e: f32| { lueur(p.x, p.y, e * 1.9, e * 1.9, hex(c), 0.55 * a); rond(p.x, p.y, e * 0.5, alpha(mix(hex(c), WHITE, 0.6), a)); };
    if let Some(t) = m.effet(Effet::Rebours) {
        let n = 5 - t as i32; let k = t.fract();
        if n > 0 { chiffres(n, 150.0, 74.0, 50.0 * (0.7 + 0.3 * lisse(k / 0.18)), lumiere(0xffd860, lisse(k / 0.1) * (1.0 - lisse((k - 0.75) / 0.25)))); }
    }
    if let Some(t) = m.effet(Effet::Annee) { chiffres(m.temps.annee(), 150.0, 66.0, 35.0, |p, e| { let k = lisse((t - (p.x - 90.0) * 0.004) / 0.3); if k > 0.0 { lumiere([0xff9a88, 0xffe070, 0x98f0b0, 0x98ccff][((p.x + p.y) / 9.0 + t * 3.0) as usize % 4], k)(p, e) } }); }
}
pub fn artifice(m: &Monde) {
    // À minuit pile, le Nouvel An, il y en a pour de vrai pendant un quart d'heure.
    let minuit = m.temps.md() == (1, 1) && m.temps.heure < 0.25;
    let Some(t) = m.effet(Effet::FeuArtifice).or(minuit.then(|| m.t.rem_euclid(17.0))) else { return };
    for i in 0..15 {
        let k = t - i as f32 * 1.0;
        if !(0.0..3.0).contains(&k) { continue; }
        let (x, y) = (36.0 + hasard(i * 9) * 240.0, 30.0 + hasard(i * 9 + 1) * 56.0);
        let c = hex([0xff8a78, 0xffdc70, 0x90e8a8, 0x90c8ff, 0xf0a8f0][i as usize % 5]);
        if k < 0.8 { let q = 1.0 - (1.0 - k / 0.8).powi(2); let py = HORIZON - (HORIZON - y) * q; ligne(x, py, x, py + 14.0 * (1.0 - q) + 2.0, 0.9, hex(0xffe8b8)); continue; }
        let q = (k - 0.8) / 2.2;
        crate::fins::gerbe(x, y, c, q, 1.0);
    }
}

/// Le rideau entre deux sketchs : un iris qui se referme sur le gardien, ou un fondu au noir.
pub fn rideau(m: &Monde, v: &Vue) {
    let k = m.rideau();
    if k >= 1.0 { return; }
    let (w, h) = (v.x1 - v.x0, v.y1 - v.y0);
    let noir = hex(0x14131f);
    if !m.iris || k <= 0.0 { rect(v.x0 - 1.0, v.y0 - 1.0, w + 2.0, h + 2.0, alpha(noir, 1.0 - k)); return; }
    let vu = m.heros.pose != Pose::Cache && (v.x0..v.x1).contains(&m.heros.x) && (v.y0..v.y1).contains(&(m.heros.y - 20.0));
    let h = crate::fins::ile(m).transform_point2(vec2(m.heros.x, m.heros.y - 24.0));
    let c = if vu { vec2(h.x.max(v.x0 + 14.0), h.y) } else { vec2((v.x0 + v.x1) / 2.0, (v.y0 + v.y1) / 2.0) };
    // Assez grand pour dégager les quatre coins quand il est ouvert.
    let grand = [vec2(v.x0, v.y0), vec2(v.x1, v.y0), vec2(v.x0, v.y1), vec2(v.x1, v.y1)].into_iter().map(|p| p.distance(c)).fold(0.0, f32::max) + 6.0;
    let r = if k < 0.18 { 34.0 * k / 0.18 } else { 34.0 + (grand - 34.0) * (k - 0.18) / 0.82 };
    const N: usize = 96;
    let p = |i: usize, r: f32| { let a = i as f32 / N as f32 * std::f32::consts::TAU; c + vec2(a.cos(), a.sin()) * r };
    let loin = grand + w;
    for i in 0..N { poly(&[p(i, r), p(i, loin), p(i + 1, loin), p(i + 1, r)], noir); }
    let bord: Vec<(Vec2, f32)> = (0..=N).map(|i| (p(i, r), 1.4)).collect();
    ruban(&bord, hex(0xf79a4c));
}
