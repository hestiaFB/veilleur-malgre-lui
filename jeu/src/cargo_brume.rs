//! « Le mauvais bateau » : dans la purée de pois, il s'installe chez quelqu'un d'autre.
use crate::decor::Vue;
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Le pont, la chaise, la table.
const PONT: f32 = 205.0; const CHAISE: f32 = 236.0;
/// L'épaisseur du brouillard, de 0 à 1, et vrai tant qu'on est sur le cargo.
fn puree(m: &Monde) -> Option<(f32, bool)> {
    let p = m.gag(Gag::Puree)?; let pont = m.gag(Gag::Pont); let mut a = lisse(p / 1.9); if let Some(q) = pont { a *= 1.0 - lisse((q - 0.3) / 1.5); }
    let mut bord = pont.is_some(); if let Some(r) = m.gag(Gag::Eclaircie) { if r < 0.9 { a = a.max(lisse(r / 0.8)); } else { a = 1.0 - lisse((r - 0.9) / 1.6); bord = false; } }
    Some((a, bord))
}
fn chaise(l: &Lumiere, a: f32) {
    let (c, o) = (alpha(l.c(0x7a94a8), a), alpha(l.o(0x54687c), a)); for (x, b) in [(-6.0, o), (6.6, o), (-7.4, c), (5.0, c)] { ligne(x, -11.0, x, 0.0, 1.3, b); }
    arrondi(-8.4, -12.6, 16.0, 2.4, 0.6, c); ligne(7.0, -12.0, 8.4, -30.0, 1.5, c); arrondi(6.4, -30.6, 3.0, 11.0, 0.8, c);
    // La table, la cafetière.
    for x in [-32.0, -17.0] { ligne(x, -15.0, x, 0.0, 1.3, o); } arrondi(-35.0, -17.0, 21.0, 2.4, 0.6, c); avec(en(-29.0, -17.0), || { trace("M-3.600 0L-3 -8L3 -8L3.600 0Z", alpha(l.c(0xe8604c), a)); poly(&[vec2(-3.0, -7.0), vec2(-6.6, -7.6), vec2(-3.2, -4.0)], alpha(l.o(0xc84838), a)); rond(0.0, -8.6, 1.0, alpha(l.o(0x4a4458), a)); courbe(vec2(3.0, -7.0), vec2(7.0, -5.0), vec2(3.4, -1.6), 1.0, 1.0, alpha(l.o(0x4a4458), a)); });
}
/// Un marin. Il en a vu, des choses. Pas ça.
fn marin(l: &Lumiere, i: usize, t: f32, sens: f32) {
    let (peau, pull, bonnet, barbe) = [(0xf0c4a4, 0x34507c, 0xf09038, 0x8a4c30), (0xb87c5c, 0xe07038, 0x34507c, 0), (0xf4ccb0, 0x4c8c74, 0xd84c44, 0xd8a850), (0x8c5c44, 0x34507c, 0xf4d050, 0x3a2c2c), (0xf0c4a4, 0xb04840, 0x4c8c74, 0), (0xe8b494, 0x2c3c64, 0xffffff, 0xe8e4dc)][i % 6]; let gros = [1.0, 0.94, 1.12, 1.0, 0.9, 1.06][i % 6];
    let c = |c: u32| l.c(c); avec(ech(gros, gros), || {
        ovale(0.0, 0.4, 8.0, 1.2, alpha(l.o(0x3c2c34), 0.4)); for x in [-2.4, 2.4] { ligne(x, -14.0, x, -1.0, 3.4, l.o(0x3c4660)); arrondi(x - 2.2, -2.4, 5.0, 2.6, 1.0, l.o(0x2c2c38)); }
        trace("M-6.400 -30C-4 -32.400 4 -32.400 6.400 -30L6 -13L-6 -13Z", c(pull)); trace("M1.600 -31.800C4 -31.800 5.400 -31 6.400 -30L6 -13L2 -13Z", alpha(l.o(pull), 0.6));
        // Les bras ballants. L'un d'eux tenait sa tasse.
        for s in [-1.0, 1.0] { courbe(vec2(s * 5.6, -29.0), vec2(s * 8.6, -22.0), vec2(s * 7.4, -14.6), 3.2, 2.6, l.o(pull)); rond(s * 7.4, -13.8, 1.6, c(peau)); }
        ovale(0.0, -37.0, 5.0, 5.6, c(peau)); if barbe != 0 { trace("M-5 -37.400C-5.400 -30 -3 -28.400 0 -28.200C3 -28.400 5.400 -30 5 -37.400C3 -35 -3 -35 -5 -37.400Z", c(barbe)); }
        if i % 6 == 5 { arrondi(-5.8, -44.6, 11.6, 4.4, 1.8, c(0xffffff)); rect(-5.4, -41.2, 10.8, 1.8, l.o(0x2c3c64)); ovale(sens * 3.0, -39.4, 4.6, 1.0, l.o(0x20283c)); rond(0.0, -40.6, 0.9, c(0xf0c050)); } else { trace("M-5.400 -39.600C-5.600 -46.400 5.600 -46.400 5.400 -39.600Z", c(bonnet)); arrondi(-5.8, -40.8, 11.6, 2.2, 0.9, l.o(bonnet)); }
        // Tous les yeux sur lui. Ils clignent, chacun à son heure.
        let ferme = (t * 0.4 + i as f32 * 0.23).fract() < 0.05; for d in [-2.0, 2.0] { if ferme { ligne(d - 1.2, -37.4, d + 1.2, -37.4, 0.5, l.o(0x2a2436)); } else { rond(d, -37.6, 1.5, WHITE); rond(d + 0.7 * sens, -37.3, 0.75, l.o(0x2a2436)); } } rond(sens * 0.8, -35.2, 1.1, l.o(0xd89478)); ovale(0.0, -32.2, 0.9, 0.9, l.o(0x5c2c30));
    });
}
const EQUIPAGE: [(f32, f32, usize); 6] = [(150.0, -1.0, 0), (172.0, 1.0, 1), (268.0, 1.0, 2), (290.0, -1.0, 3), (311.0, 1.5, 5), (334.0, -1.0, 4)];
/// Le blanc du brouillard. La nuit, il est gris comme le reste.
fn laiteux(l: &Lumiere) -> Color { mix(WHITE, l.c(0xffffff), l.nuit) }
fn cargo(m: &Monde, l: &Lumiere, v: &Vue) {
    let t = m.t; let b = (t * 0.9).sin() * 0.8; let ciel = mix(l.ciel[3], l.ciel[4], 0.5); let ciel = mix(ciel, laiteux(l), 0.25);
    rect(v.x0, v.y0, v.x1 - v.x0, v.y1 - v.y0, ciel); rect(v.x0, 222.0, v.x1 - v.x0, v.y1 - 222.0, l.mer[2]); for i in 0..16 { let x = v.x0 + (v.x1 - v.x0) * hasard(i); let y = 226.0 + 40.0 * hasard(i + 20); ligne(x, y, x + 12.0, y, 0.6, alpha(l.c(0xffffff), 0.35)); }
    avec(en(0.0, b), || {
        // Les conteneurs, au fond, dans le gris.
        let gris = |c: u32, k: f32| mix(l.c(c), ciel, k); for (i, (x, y, w)) in [(108.0, 171.0, 62.0), (172.0, 171.0, 62.0), (236.0, 171.0, 62.0), (108.0, 139.0, 62.0), (172.0, 139.0, 62.0), (172.0, 107.0, 62.0), (236.0, 139.0, 62.0)].into_iter().enumerate() { let c = [0xd8644c, 0x4c88a8, 0xe8a848, 0x5c9c7c, 0xc85c74, 0x7c8ca0, 0x4c88a8][i]; rect(x, y, w, 31.0, gris(c, 0.35)); for j in 0..11 { rect(x + 3.0 + j as f32 * 5.4, y + 2.0, 2.0, 27.0, gris(c, 0.5)); } rect(x, y, w, 1.4, gris(0x4a4458, 0.5)); }
        // Le château, à droite, et sa cheminée.
        rect(312.0, 74.0, 110.0, 131.0, gris(0xf4f0e8, 0.15)); rect(384.0, 74.0, 38.0, 131.0, gris(0xd0ccc8, 0.2)); rect(304.0, 70.0, 126.0, 5.0, gris(0xd8644c, 0.15)); for y in [84.0, 116.0, 148.0] { for i in 0..5 { let allume = l.nuit * if (i * 3 + y as i32 / 32) % 4 == 0 { 0.0 } else { 0.85 }; if allume > 0.1 { lueur(324.5 + i as f32 * 13.0, y + 5.5, 11.0, 11.0, hex(0xffd07c), 0.35 * allume); } arrondi(320.0 + i as f32 * 13.0, y, 9.0, 11.0, 1.4, mix(gris(0x5c88a8, 0.25), hex(0xffdc90), allume)); } } rect(340.0, 40.0, 26.0, 30.0, gris(0xd8644c, 0.2)); rect(340.0, 46.0, 26.0, 6.0, gris(0xffffff, 0.2)); for i in 0..4 { let q = (t * 0.16 + i as f32 / 4.0).fract(); rond(353.0 - q * 40.0, 38.0 - q * 34.0, 5.0 + q * 13.0, alpha(gris(0x9c9cac, 0.5), 0.5 * (1.0 - q))); }
        // La coque et le pont.
        let coque: Vec<Vec2> = vec![vec2(82.0, 203.0), vec2(v.x1 + 4.0, 203.0), vec2(v.x1 + 4.0, 254.0), vec2(104.0, 254.0)]; forme(&coque, l.o(0x34405c)); rect(98.0, 246.0, v.x1 - 94.0, 9.0, l.o(0xb04c40)); poly(&[vec2(82.0, 202.0), vec2(v.x1 + 4.0, 202.0), vec2(v.x1 + 4.0, 211.0), vec2(85.0, 211.0)], l.c(0xb8604c)); ligne(82.0, 211.0, v.x1 + 4.0, 211.0, 1.0, l.o(0xf0e8d8)); for i in 0..9 { let x = 118.0 + i as f32 * 42.0; ligne(x, 203.0, x - 3.0, 210.6, 0.5, alpha(l.o(0x7c3830), 0.7)); rond(x + 12.0, 224.0, 3.4, l.o(0x202840)); rond(x + 12.0, 224.0, 2.4, l.c(0xf8e0a0)); }
        // Le bastingage, ouvert à gauche.
        for y in [186.0, 193.0] { ligne(108.0, y, 142.0, y, 0.9, l.c(0xf4f0e8)); } for i in 0..5 { let x = 108.0 + i as f32 * 8.5; ligne(x, 185.0, x, 203.0, 1.0, l.c(0xf4f0e8)); }
        for (x, dy, i) in EQUIPAGE { avec(en(x, PONT + dy), || marin(l, i, t, if m.heros.x < x { -1.0 } else { 1.0 })); }
        avec(en(CHAISE, PONT + 1.0), || chaise(l, 1.0));
    });
    for i in 0..9 { let x = 96.0 + i as f32 * 48.0 + (t * 0.7 + i as f32).sin() * 3.0; ovale(x, 255.0, 27.0, 2.4, alpha(l.c(0xffffff), 0.75)); }
}
/// La main tendue, dans le gris. On dirait bien une main.
fn main_tendue(m: &Monde, l: &Lumiere, q: f32, a: f32, fond: Color) {
    let k = lisse(q / 0.9); let (x, y) = (m.heros.x + 12.6 + 30.0 * (1.0 - k), m.heros.y - 28.6); let c0 = mix(l.o(0x6c6078), fond, 0.45); let c = alpha(c0, a * k); for i in 0..14 { let p = |u: f32| vec2(x + 5.0 + 150.0 * u, y + 34.0 * u * u - (u * 9.0).sin()); let u = i as f32 / 14.0; trait_(p(u), p(u + 1.0 / 14.0), 4.4 + 8.0 * u, alpha(mix(c0, fond, u), a * k)); }; ovale(x + 3.0, y, 4.0, 3.0, c); ovale(x + 0.6, y - 2.6, 1.2, 2.4, c); for d in [-0.8, 0.8] { ovale(x - 1.6, y + d, 2.2, 0.9, c); }
}
/// Devant tout. Puis lui, par-dessus le gris : on ne voit que lui.
pub fn devant(m: &Monde, l: &Lumiere, v: &Vue) {
    let Some((a, bord)) = puree(m) else { return }; let fond = mix(mix(l.ciel[3], l.ciel[4], 0.5), laiteux(l), 0.35); let h = &m.heros;
    if bord { cargo(m, l, v); }
    if a > 0.0 {
        let mur = |k: f32| rect(v.x0, v.y0, v.x1 - v.x0, v.y1 - v.y0, alpha(fond, k)); if bord && a < 1.0 { crate::heros::dessiner(m, l); if m.gag(Gag::Pont).is_some() && matches!(h.pose, Pose::Nage) { crate::visiteurs::ecume(m, l, h.x, h.y + 1.0, 24.0); } } mur(a);
        for i in 0..7 { let u = (m.t * 0.03 + i as f32 / 7.0).fract(); let x = v.x0 - 120.0 + (v.x1 - v.x0 + 240.0) * u; lueur(x, 60.0 + 160.0 * hasard(i), 120.0, 34.0, laiteux(l), 0.28 * a); }
        // La chaise n'apparaît que quand il est dessus, ou presque.
        if m.gag(Gag::Eclaircie).is_none() && m.gag(Gag::Poignee).is_none() { let pres = 1.0 - ((h.x - CHAISE).abs() / 46.0).clamp(0.0, 1.0); if pres > 0.0 && m.gag(Gag::Tatonne).is_some() { avec(en(CHAISE, PONT + 1.0), || chaise(l, a * lisse(pres * 1.6))); } }
        if let Some(q) = m.gag(Gag::Poignee) { main_tendue(m, l, q, a, fond); }
        if a > 0.35 && !matches!(h.pose, Pose::Cache) { crate::heros::dessiner(m, l); lueur(h.x, h.y - 10.0, 44.0, 40.0, fond, 0.4 * a); }
    } else if bord { crate::heros::dessiner(m, l); if h.pose == Pose::Nage { crate::visiteurs::ecume(m, l, h.x, h.y + 1.0, 24.0); } }
}
