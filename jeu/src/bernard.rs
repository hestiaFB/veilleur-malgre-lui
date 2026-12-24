//! Le bernard-l'ermite. Il cherche une maison : tout nu, sous le seau, puis sous la coiffure du gardien.
//! Il tire sa maison derrière lui, s'arrête souvent, goûte l'air de ses antennes, et rentre au premier danger.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

const ROUX: u32 = 0xe8764c; const CLAIR: u32 = 0xffb68c; const SOMBRE: u32 = 0xb04a38; const CREME: u32 = 0xffe8d0; const POINTE: u32 = 0x6a2c30;

/// Dans une saynète.
pub fn bernard(m: &Monde, l: &Lumiere, a: &Acteur, n: u8) {
    // Il tient bon, et le gardien aussi.
    let lutte = n == 1 && m.heros.pose == Pose::Tiraille;
    let marche = lutte || !a.arrive();
    dessiner(m, l, vec2(a.x - if lutte { (m.t * 7.0).sin() * 1.6 } else { 0.0 }, a.y), a.gauche && !lutte, marche, if lutte { m.t * 2.4 } else { a.x / 9.0 }, 0.0, n);
}
/// Il a gardé le chapeau, et il fait le tour du propriétaire : dix pas, une pause, dix pas. Au bout, il rentre, et ressort de l'autre côté.
pub fn chez_lui(m: &Monde, l: &Lumiere) {
    const BLOC: f32 = 5.6; const PAS: f32 = 7.5;
    let (n, q) = ((m.t / BLOC) as i32, m.t % BLOC); let k = n.rem_euclid(8); let va = k < 4;
    let u = lisse((q - 0.5) / 2.0); let d = ((k % 4) as f32 + u) * PAS; let x = 312.0 + if va { d } else { 4.0 * PAS - d };
    let mut r: f32 = 0.0;
    if k % 4 == 3 { r = lisse((q - 4.4) / 0.25); } else if k % 4 == 0 { r = 1.0 - lisse((q - 0.1) / 0.5); }
    // De temps en temps, un bruit l'inquiète. Et quand le gardien passe, il ne bouge plus.
    if k % 4 == 1 && hasard(n) > 0.4 { r = r.max(lisse((q - 3.4) / 0.16) * (1.0 - lisse((q - 4.7) / 0.6))); }
    if m.heros.pose != Pose::Cache && !m.heros.haut { r = r.max(lisse((27.0 - (m.heros.x - x).abs()) / 6.0)); }
    dessiner(m, l, vec2(x, sol(x)), !va, (0.02..0.98).contains(&u) && r < 0.5, x / 7.0, r, 3);
}

/// Une patte : la hanche, le genou bien haut, puis le bout pointu posé par terre. Des anneaux clairs aux articulations.
fn patte(l: &Lumiere, h: Vec2, p: Vec2, loin: bool) {
    let c = if loin { l.o(SOMBRE) } else { l.c(ROUX) }; let k = h.lerp(p, 0.42) + vec2(0.3, -3.5); let c2 = k.lerp(p, 0.55) + vec2(0.7, -0.5);
    ruban(&[(h, 1.7), (h.lerp(k, 0.6) + vec2(-0.2, -0.3), 1.6), (k, 1.25)], c); ruban(&[(k, 1.25), (k.lerp(c2, 0.5) + vec2(0.35, -0.1), 1.2), (c2, 0.85)], c); ruban(&[(c2, 0.8), (p, 0.25)], if loin { l.o(POINTE) } else { l.c(SOMBRE) });
    let b = if loin { l.o(CLAIR) } else { l.c(CREME) }; rond(k.x, k.y, 0.72, b); rond(c2.x, c2.y, 0.5, b);
    if !loin { ligne(h.x + 0.3, h.y - 0.7, k.x - 0.6, k.y + 0.2, 0.4, alpha(l.c(CLAIR), 0.8)); }
}
/// Une pince, posée au poignet : la paume bombée, le doigt fixe, et celui qui s'ouvre. Avec des dents.
fn pince(l: &Lumiere, ouvre: f32) {
    avec(en(2.3, -1.0) * rot(-ouvre), || { trace("M-0.600 0.500C-0.300 -1.500 2.600 -2 4.800 0.500C3.200 -0.100 1.400 0.200 0.400 1Z", l.c(ROUX)); trace("M2.800 -0.900C3.800 -0.600 4.400 0 4.800 0.500C3.900 0.200 3.300 0.100 2.600 0.200Z", l.o(POINTE)); });
    trace("M-0.800 0.200C-0.600 -2.400 2 -2.700 3.200 -1.100C3.700 -0.400 3.600 0.200 4.200 0.500C5.200 0.900 6.200 0.700 6.900 -0.100C6.800 1.700 5.200 2.700 3 2.500C0.900 2.500 -0.900 1.800 -0.800 0.200Z", P::V(-2.4, l.c(0xf48a5c), 2.6, l.c(0xcc5a40)));
    trace("M5.200 0.700C5.900 0.600 6.500 0.300 6.900 -0.100C6.800 0.900 6.300 1.600 5.500 2Z", l.o(POINTE));
    for (x, y, r) in [(0.6, -1.1, 0.42), (1.7, -1.3, 0.34), (1.2, -0.2, 0.3), (2.6, -0.4, 0.34)] { rond(x, y, r, alpha(l.c(CREME), 0.9)); }
    for x in [3.7, 4.5] { rond(x, 0.5, 0.32, l.c(CREME)); }
    courbe(vec2(-0.1, 1.5), vec2(1.6, 2.4), vec2(3.6, 1.9), 0.4, 0.3, alpha(l.o(SOMBRE), 0.7));
}
/// Tout ce qui sort de la maison. `pas` : où il en est de sa marche, une unité par foulée.
fn corps(m: &Monde, l: &Lumiere, marche: bool, pas: f32, r: f32, nu: bool) {
    let t = m.t; let tau = 6.2832;
    // Deux groupes de pattes, l'un porte pendant que l'autre avance.
    let pied = |i: f32, loin: bool, x: f32| { let q = (pas + i * 0.5 + if loin { 0.5 } else { 0.0 }).rem_euclid(1.0); let (dx, dy) = if !marche { (0.0, 0.0) } else if q < 0.55 { (1.7 - 3.4 * q / 0.55, 0.0) } else { let v = (q - 0.55) / 0.45; (-1.7 + 3.4 * lisse(v), -(v * 3.1416).sin() * 1.9) }; vec2(x + dx, dy) };
    let b = if marche { (pas * tau * 2.0).sin() * 0.25 } else { (t * 1.7).sin() * 0.12 };
    for (i, h, x) in [(0.0, 4.6, 9.6), (1.0, 3.2, 6.6), (2.0, 1.4, 1.0)] { patte(l, vec2(h, -3.2 + b), pied(i, true, x) + vec2(0.0, -0.5), true); }
    // Les longues antennes balaient l'air, chacune à son rythme.
    for (i, c) in [(0.0, SOMBRE), (1.0, ROUX)] {
        let w = (t * (1.3 + 0.4 * i) + i * 2.0).sin(); let f = (t * 5.0 + i).sin() * 0.5; let o = vec2(7.4, -4.0 + b);
        let p: Vec<(Vec2, f32)> = (0..=8).map(|j| { let k = j as f32 / 8.0; (o + vec2(k * (8.0 + i * 1.5), -7.4 * k * (1.5 - k) - w * 2.6 * k * k + f * k * k * k + i * 1.2 * k), 0.6 * (1.0 - k) + 0.2) }).collect(); ruban(&p, if i == 0.0 { l.o(c) } else { l.c(c) });
    }
    // La petite pince, de l'autre côté : elle porte sans arrêt quelque chose à sa bouche.
    let mange = if marche { 0.0 } else { (t * 2.6).sin().max(0.0) * (((t * 0.35).sin() > 0.1) as i32 as f32) };
    avec(en(7.6 - mange * 0.6, -1.6 + b - mange * 1.1) * rot(0.25 - mange * 0.9) * ech(0.55, 0.55), || pince(&l.teinte(SOMBRE, 0.25), 0.25));
    // Le dos : une carapace allongée, deux plaques, des points clairs.
    avec(en(0.0, b), || {
        trace("M-1 -4.600C1.500 -6.200 5 -6 7.200 -4.700C8.300 -4 8.400 -3 7.600 -2.300C5.600 -1.200 1.400 -1.100 -1 -1.800Z", P::V(-6.0, l.c(0xf49468), -1.2, l.c(0xc4543c)));
        courbe(vec2(3.0, -5.7), vec2(4.4, -3.8), vec2(3.2, -1.5), 0.45, 0.35, alpha(l.o(SOMBRE), 0.8)); courbe(vec2(0.8, -5.4), vec2(1.8, -3.6), vec2(0.9, -1.4), 0.4, 0.3, alpha(l.o(SOMBRE), 0.6));
        courbe(vec2(3.6, -5.4), vec2(5.4, -5.6), vec2(6.8, -4.6), 0.55, 0.3, alpha(l.c(CREME), 0.75)); for (x, y, r) in [(4.6, -3.9, 0.32), (5.8, -3.6, 0.3), (5.2, -2.6, 0.26), (2.0, -4.2, 0.3)] { rond(x, y, r, alpha(l.c(CREME), 0.85)); }
        // Les petites pattes de la bouche.
        for i in 0..3 { let s = (t * 9.0 + i as f32 * 2.0).sin() * 0.3; ligne(7.3 - i as f32 * 0.5, -2.6, 7.7 - i as f32 * 0.5 + s, -1.3, 0.35, l.o(SOMBRE)); }
        // Les yeux au bout de leurs tiges, qui regardent chacun un peu ailleurs.
        let clin = (t * 0.43).fract() > 0.975; let bas = r * 1.6;
        for (i, x) in [(0.0, 5.7), (1.0, 7.2)] {
            let v = (t * 0.9 + i * 1.7).sin() * 0.35; let e = vec2(x + 0.9 + v, -8.0 + i * 0.5 + bas + (t * 1.3 + i).sin() * 0.25);
            ruban(&[(vec2(x, -4.6), 1.05), (vec2(x + 0.35, -6.2 + bas * 0.5), 0.85), (e, 0.95)], if i == 0.0 { l.o(ROUX) } else { l.c(ROUX) }); ligne(x + 0.25, -5.8 + bas * 0.4, x + 0.75, -5.9 + bas * 0.4, 0.55, l.c(CREME));
            if clin { ovale(e.x, e.y, 1.15, 1.3, l.c(CLAIR)); ligne(e.x - 0.9, e.y + 0.1, e.x + 0.9, e.y + 0.1, 0.35, l.o(SOMBRE)); }
            else { ovale(e.x, e.y, 1.15, 1.35, l.c(0xfffaf0)); ovale(e.x + 0.28, e.y + 0.05, 0.75, 0.98, l.o(0x20202c)); rond(e.x + 0.05, e.y - 0.4, 0.3, WHITE); }
        }
        for i in 0..2 { let s = (t * 11.0 + i as f32 * 1.4).sin() * 0.4; ligne(7.6, -4.2, 9.4 + s * 0.5, -5.4 - i as f32 * 0.7 + s, 0.3, l.c(CLAIR)); }
    });
    for (i, h, x) in [(1.0, 4.8, 8.4), (2.0, 3.0, 4.4), (0.0, 0.8, if nu { -1.6 } else { -0.6 })] { patte(l, vec2(h, -2.3 + b), pied(i, false, x), false); }
    // La grosse pince, devant, presque au sol. C'est aussi sa porte.
    let clac = if ((t * 0.31).fract()) > 0.9 { (t * 24.0).sin().abs() * 0.5 } else { 0.18 + (t * 1.1).sin() * 0.06 };
    let q = vec2(9.6, -1.9 + b * 0.6 - if marche { (pas * tau).sin().max(0.0) * 0.6 } else { 0.0 });
    ruban(&[(vec2(6.2, -2.6 + b), 1.9), (vec2(8.0, -3.0 + b), 2.1), (q + vec2(-0.2, 0.0), 1.7)], l.c(0xdc6a48)); rond(q.x - 0.4, q.y, 0.9, l.c(CLAIR)); avec(en(q.x, q.y) * rot(0.1 + b * 0.1), || pince(l, clac));
}
/// Sans coquille, il a le ventre mou et enroulé. Il n'aime pas qu'on le voie.
fn ventre(l: &Lumiere, t: f32) {
    let w = (t * 6.0).sin() * 0.25; let v = |x: f32, y: f32| vec2(x, y + w * (-x / 8.0));
    let p = [(v(0.6, -3.4), 5.0), (v(-2.4, -3.3), 5.2), (v(-5.2, -3.8), 4.7), (v(-7.4, -5.4), 3.9), (v(-8.0, -7.8), 3.0), (v(-6.4, -9.4), 2.1), (v(-4.8, -8.8), 1.2)];
    let gros: Vec<(Vec2, f32)> = p.iter().map(|&(a, e)| (a, e + 0.5)).collect(); ruban(&gros, l.o(0xd88c80)); ruban(&p, l.c(0xf8c8b8));
    let clair: Vec<(Vec2, f32)> = p.iter().map(|&(a, e)| (a + vec2(0.3, -e * 0.22), e * 0.3)).collect(); ruban(&clair[..5], alpha(l.c(0xffeee4), 0.75));
    for (a, b) in [(v(-1.2, -5.7), v(-1.6, -1.0)), (v(-3.6, -5.8), v(-4.4, -1.4)), (v(-5.4, -6.0), v(-7.2, -2.8)), (v(-6.2, -6.8), v(-9.2, -5.8))] { courbe(a, a.lerp(b, 0.5) + vec2(-0.8, 0.2), b, 0.4, 0.4, alpha(l.o(0xc87870), 0.75)); }
}
/// `r` : de 0, dehors, à 1, rentré.
fn dessiner(m: &Monde, l: &Lumiere, p: Vec2, gauche: bool, marche: bool, pas: f32, r: f32, n: u8) {
    let f = if gauche { -1.0 } else { 1.0 }; let t = m.t;
    avec(en(p.x, p.y + 1.0) * ech(f * 1.2, 1.2), || {
        ovale(-0.4 - 1.6 * r, 0.0, 10.0 - 3.0 * r, 1.3, alpha(l.o(0x4c5040), 0.38));
        if n == 0 { ventre(l, t); corps(m, l, marche, pas, 0.0, true); return; }
        // La maison pèse : l'arrière traîne par terre, l'avant se soulève à chaque pas. Quand il rentre, elle retombe.
        let ouvre = (1.0 - r) * (0.3 + if marche { (pas * 12.566).sin() * 0.045 } else { (t * 1.7).sin() * 0.012 }) + 0.05 * r * (1.0 + (t * 1.9).sin());
        let coin = vec2(-7.4, 0.0); let maison = en(coin.x, coin.y) * rot(-ouvre) * en(-coin.x, -coin.y);
        // L'ombre dessous, puis lui.
        if r < 0.98 { avec(maison, || ovale(-0.6, -0.4, 5.4, 1.8, l.o(0x3a2c34))); }
        if r < 0.9 { avec(en(-2.6 - 6.0 * r, 0.6 * r) * ech(0.92 - 0.22 * r, 0.92 - 0.22 * r), || corps(m, l, marche, pas, r, false)); }
        avec(maison, || if n == 1 { avec(en(-1.6, 0.0) * ech(1.0 / 1.2, 1.0 / 1.2), || crate::seau::retourne(l)) } else { avec(en(-2.0, 2.4), || crate::heros::coiffe_du_jour(m, l)); });
        // Rentré, il reste deux yeux dans le noir, et le bout d'une pince.
        if r > 0.6 { let k = lisse((r - 0.6) / 0.3); let y = 0.1; for x in [2.0, 3.9] { ovale(x, -1.0 + y, 0.95 * k, 0.95 * k, l.c(0xfffaf0)); rond(x + 0.2 + (t * 1.1).sin() * 0.25, -1.0 + y, 0.5 * k, l.o(0x20202c)); } avec(en(4.6, -0.6) * ech(0.5 * k, 0.5 * k), || pince(l, 0.1)); }
    });
}
