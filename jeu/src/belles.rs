//! Trois fins heureuses : le bateau sauvé, un jour sans accident, tous autour du feu.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

// ------------------------------------------------------------------ Le bateau sauvé

/// Le faisceau trouve le bateau, puis le bateau vire.
const VIRE: f32 = 1.7;
/// Le navire en plein virage : son élan (1 vers la droite, -1 vers la gauche) et sa gîte.
pub fn virage(m: &Monde) -> Option<(f32, f32)> {
    let q = m.gag(Gag::Naufrage)?; let k = lisse((q - VIRE) / 1.3);
    Some((1.0 - 2.0 * k, 0.2 * (k * 3.1416).sin()))
}
/// Le vrai faisceau tourne ailleurs : celui-ci cherche, puis il tient.
fn projecteur(m: &Monde, q: f32) {
    let Some(b) = m.objets.get(&Objet::Navire) else { return };
    let f = lisse(q / 0.4) * (1.0 - lisse((q - 4.6) / 0.8)); let k = lisse(q / 1.1);
    let o = vec2(PHARE_X, GALERIE_Y - 8.0); let but = vec2(-40.0, 96.0).lerp(vec2(b.x + 4.0, b.y - 12.0), k);
    let u = (but - o).normalize_or_zero(); let n = vec2(-u.y, u.x); let bout = but + u * 70.0; let c = hex(0xfff2c0);
    for (w, a) in [(1.0, 0.34), (0.55, 0.36)] { poly(&[o - n * 2.0, bout - n * 27.0 * w, bout + n * 27.0 * w, o + n * 2.0], P::H(o.x, alpha(c, a * f), bout.x, alpha(c, 0.12 * a * f))); }
    lueur(but.x, but.y, 74.0, 34.0, c, 0.75 * f * k);
}
fn gerbes(m: &Monde, l: &Lumiere, q: f32) {
    let Some(b) = m.objets.get(&Objet::Navire) else { return }; let u = (q - VIRE) / 1.5; if !(0.0..1.0).contains(&u) { return; }
    // Il dérape sur l'eau, et tout part vers les rochers.
    for i in 0..26 { let r = (u * (1.0 + hasard(i) * 0.6) - hasard(i + 9) * 0.25).clamp(0.0, 1.0); if r <= 0.0 || r >= 1.0 { continue; } let d = 0.3 + hasard(i + 30); rond(b.x + 14.0 + d * 34.0 * r, b.y - 2.0 - (r * 3.14).sin() * (8.0 + 20.0 * hasard(i + 50)), 1.0 + 2.4 * hasard(i + 70) * (1.0 - r), alpha(l.c(0xf4fcff), 0.9 * (1.0 - r))); }
    let e = (u * 3.14).sin(); forme(&(0..=14).map(|i| { let k = i as f32 / 14.0; vec2(b.x - 24.0 + k * 62.0, b.y + 1.6 - e * 9.0 * (k * 3.14).sin() * k) }).collect::<Vec<_>>(), alpha(l.c(0xf4fcff), 0.8 * e));
}

// ------------------------------------------------------------------ Un jour sans accident

/// Sur l'ardoise : un phare debout, une explosion barrée, et le nombre de jours. Un.
fn jour_sans(l: &Lumiere, q: f32) {
    let craie = mix(l.c(0xfffdf0), hex(0xfffdf0), 0.4); let rouge = mix(l.c(0xf0705c), hex(0xf0705c), 0.4);
    avec(en(271.0, sol(271.0) + 1.0) * rot(-0.02), || {
        arrondi(-9.6, -27.1, 19.2, 17.2, 0.8, l.o(0x3f5a52)); arrondi(-9.6, -27.1, 19.2, 17.2, 0.8, alpha(l.c(0x55776a), 0.8));
        let k = |a: f32| lisse((q - a) / 0.35);
        // Le phare, tout droit.
        let a = k(0.0); if a > 0.0 { ligne(-6.8, -11.4, -6.0, -11.4 - 9.6 * a, 0.8, craie); ligne(-3.2, -11.4, -4.0, -11.4 - 9.6 * a, 0.8, craie); }
        if k(0.3) > 0.0 { ligne(-6.6, -21.0, -3.4, -21.0, 0.8, craie); ruban(&[(vec2(-6.4, -22.4), 0.8), (vec2(-5.0, -24.8), 0.8), (vec2(-3.6, -22.4), 0.8)], craie); ligne(-6.6, -11.4, -3.2, -11.4, 0.8, craie); }
        // Le grand « 1 ».
        let b = k(0.7); if b > 0.0 { let v = [vec2(2.6, -21.8), vec2(5.2, -24.6), vec2(5.2, -24.6 + 12.6 * b)]; ruban(&v.map(|p| (p, 1.7)), craie); if b > 0.9 { ligne(2.6, -12.0, 7.8, -12.0, 1.5, craie); } }
        let c = k(1.1); if c > 0.0 { courbe(vec2(-0.8, -10.9), vec2(3.6, -9.9), vec2(-0.8 + 9.4 * c, -11.0), 0.7, 0.7, rouge); }
    });
}
/// Une pomme de pin. Elle tombe à côté, elle roule un peu. C'est tout.
fn pomme_de_pin(l: &Lumiere, q: f32) {
    let y0 = sol(157.0) + 0.6; let (x, y, r) = if q < 0.62 { (156.0, 160.0 + (y0 - 163.0) * (q / 0.62).powi(2), q * 3.0) } else { let u = ((q - 0.62) / 0.7).min(1.0); (156.0 + 8.0 * lisse(u), y0 - 3.0 - (u * 3.14).sin() * 6.0, 1.9 + u * 3.6) };
    avec(en(x, y) * rot(r), || { trace("M-3 -1.400C-2.600 -4.400 2.600 -4.400 3 -1.400C3 1.800 1.400 4 0 4.600C-1.400 4 -3 1.800 -3 -1.400Z", l.c(0xa8703c)); for (i, w) in [(0, 2.6), (1, 2.5), (2, 1.6)] { let h = -2.0 + i as f32 * 2.1; for d in [-0.5, 0.5] { courbe(vec2(d * w * 2.0, h), vec2(d * w, h + 1.6), vec2(0.0, h + 0.4), 0.6, 0.6, l.o(0x6a4028)); } } });
}

// ------------------------------------------------------------------ Tous autour du feu

/// La musique les tient tous : le crabe et la tortue dodelinent.
pub fn rythme(m: &Monde) -> f32 { if m.gag(Gag::Grillades).is_some() && m.heros.pose == Pose::Harmonica { (m.t * 7.0).sin().abs() } else { 0.0 } }
fn brochette(l: &Lumiere, a: Vec2, b: Vec2) { trait_(a, b, 0.8, l.c(0xb8825a)); }
fn grillades(m: &Monde, l: &Lumiere, q: f32) {
    let t = m.t; let feu = vec2(FEU_X, sol(FEU_X) - 11.0); let fumet = |p: Vec2, i: f32| for j in 0..2 { let k = (t * 0.5 + i * 0.3 + j as f32 * 0.5).fract(); rond(p.x + (k * 7.0 + i).sin() * 1.6, p.y - 3.0 - k * 12.0, 0.8 + k * 1.6, alpha(l.c(0xffffff), 0.3 * (1.0 - k))); };
    let l = &l.pres(0.5);
    // Lui : une saucisse. Il a horreur de partager.
    let h = &m.heros; if h.pose == Pose::Assis { let a = vec2(h.x - 8.0, h.y - 11.0); let b = feu + vec2(4.4, -1.0); brochette(l, a, b); avec(en(b.x, b.y) * rot(-0.5), || { arrondi(-3.4, -1.3, 6.8, 2.6, 1.3, l.c(0xc8604c)); ligne(-1.6, -0.6, 1.6, -0.6, 0.5, l.c(0xf09a80)); }); fumet(b, 0.0); }
    // Le crabe tient la sienne en l'air : une crevette, on ne pose pas de questions.
    if let Some(a) = m.objets.get(&Objet::Crabe).filter(|a| a.arrive()) { let p = vec2(a.x - 6.0, a.y - 6.4 - rythme(m)); let b = p + vec2(-9.0, -5.0); brochette(l, p, b); courbe(b + vec2(-2.0, 1.6), b + vec2(-3.6, -2.6), b + vec2(1.6, -1.8), 2.2, 1.0, l.c(0xffa890)); ligne(b.x + 1.6, b.y - 1.8, b.x + 3.0, b.y - 3.4, 0.4, l.o(0xd86a50)); fumet(b, 1.0); }
    if let Some(a) = m.objets.get(&Objet::Truc(Truc::PetiteTortue)).filter(|a| a.arrive()) { let p = vec2(a.x + 9.4, a.y - 3.4); let b = feu + vec2(-6.0, 3.0); brochette(l, p, b); avec(en(b.x, b.y) * rot(-0.5), || { trace("M-3 0C-1.400 -2.600 2 -2.400 3.200 0C2 2 -1.400 2.200 -3 0Z", l.c(0x8cbc70)); ligne(-2.0, 0.0, 2.4, 0.0, 0.4, l.o(0x5c8c4c)); }); fumet(b, 2.0); }
    // Le tentacule, lui, a apporté tout un banc de sardines.
    if let Some(a) = m.objets.get(&Objet::PetitTentacule).filter(|a| a.y < 206.0) { let o = vec2(a.x, a.y); brochette(l, o + vec2(-5.0, 3.0), o + vec2(17.0, -10.0)); for i in 0..3 { let b = o + vec2(3.0, -1.6).lerp(vec2(15.0, -8.6), i as f32 / 2.0); avec(en(b.x, b.y) * rot(1.1) * ech(0.5, 0.5), || crate::visiteurs::poisson(l)); fumet(b, 3.0 + i as f32); } }
    // Le crabe marque le rythme.
    if rythme(m) > 0.6 { if let Some(a) = m.objets.get(&Objet::Crabe) { for d in [-1.0, 1.0] { for i in 0..3 { let u = Vec2::from_angle(-1.57 + d * 0.5 + (i as f32 - 1.0) * 0.5); let p = vec2(a.x + d * 7.0, a.y - 10.0); trait_(p + u * 2.0, p + u * 4.4, 0.6, l.c(0xfff0b0)); } } } }
    let _ = q;
}

// ------------------------------------------------------------------ Où ça se dessine

pub fn sur_l_ile(m: &Monde, l: &Lumiere) {
    if let Some(q) = m.gag(Gag::PommeDePin) { pomme_de_pin(l, q); }
    if let Some(q) = m.gag(Gag::Grillades) { grillades(m, l, q); }
}
/// Avec l'ardoise, sous le gardien.
pub fn sur_l_ardoise(m: &Monde, l: &Lumiere) { if let Some(q) = m.gag(Gag::JourSans) { jour_sans(l, q); } }
pub fn devant(m: &Monde, l: &Lumiere) { if let Some(q) = m.gag(Gag::Naufrage) { gerbes(m, l, q); projecteur(m, q); } }
