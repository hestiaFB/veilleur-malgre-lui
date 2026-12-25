//! Le périscope sous la tente. Il sort de terre avec la toile sur la tête, il s'approche dans son dos. Dès qu'il se retourne, ce n'est plus qu'une tente.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Il se lève, il avance ; il se retourne une fois (une tente), puis une autre (trop tard). Il tire la toile. L'œil replonge.
const LEVE: f32 = 0.3; const HALTE: f32 = 2.7; const BAISSE: f32 = 3.5; const RELEVE: f32 = 6.0; const LA: f32 = 7.6; const TIRE: f32 = 10.4; const PLONGE: f32 = 14.6;
const X1: f32 = 229.0; const X2: f32 = 250.0; const TOMBE: Vec2 = Vec2::new(228.0, 205.0);

fn film(m: &Monde) -> Option<f32> { m.gag(Gag::Guet) }
fn x(q: f32) -> f32 { TENTE_X + (X1 - TENTE_X) * lisse((q - LEVE - 0.7) / (HALTE - LEVE - 0.7)) + (X2 - X1) * lisse((q - RELEVE - 0.5) / (LA - RELEVE - 0.5)) }
/// 0 : sous la terre. 1 : dressé.
fn sorti(q: f32) -> f32 { lisse((q - LEVE) / 0.7) * (1.0 - lisse((q - BAISSE) / 0.14)) + lisse((q - RELEVE) / 0.6) * (1.0 - lisse((q - PLONGE) / 0.9)) }

/// La toile : tendue comme au camp quand `k` vaut 0, drapée sur l'œil comme un chapeau quand il vaut 1.
fn toile(m: &Monde, l: &Lumiere, k: f32) {
    let t = m.t; let w = 52.0 - 14.0 * k;
    let haut = |u: f32| { let camp = -28.0 + u * 7.0 + (u * 3.14).sin() * 3.4; let d = (u - 0.5).abs(); let coiffe = -36.0 + 62.0 * d * d + 5.0 * d + (t * 6.0 + u * 8.0).sin() * 0.7; camp + (coiffe - camp) * k };
    for i in 0..8 {
        let (a, c) = (i as f32 / 8.0, (i + 1) as f32 / 8.0); let xs = |u: f32| (u - 0.5) * w; let e = 5.0 + 1.5 * k;
        let mut v: Vec<Vec2> = (0..=4).map(|j| { let u = a + (c - a) * j as f32 / 4.0; vec2(xs(u), haut(u) - 1.0) }).collect(); v.extend((0..=6).map(|j| { let u = j as f32 / 6.0; let g = c - (c - a) * u; vec2(xs(g), haut(g) + e + (u * 3.14).sin() * 2.2) }));
        forme(&v, P::V(-37.0, l.c(if i % 2 == 0 { 0xf79a4c } else { 0xffe6c4 }), -12.0, l.o(if i % 2 == 0 { 0xe88640 } else { 0xf0d0ac })));
    }
}
/// La toile en tas, par terre.
pub fn tas(l: &Lumiere) {
    ovale(0.0, 0.6, 19.0, 2.2, alpha(l.o(0x4c5040), 0.4));
    trace("M-18 0.500C-17 -4 -12 -5 -9 -4C-7 -9 -1 -9 1 -6C4 -9 9 -8 10 -4C14 -5 18 -2 18 0.500Z", l.c(0xf79a4c));
    for d in ["M-13 0.500C-13 -3 -11 -4.600 -9 -4C-8 -7 -6 -8 -4 -8C-6 -5 -7 -2 -7 0.500Z", "M-1 0.500C-1 -3 0 -5.500 1 -6C3 -8 5 -8.200 6 -8C4 -5 4 -2 5 0.500Z", "M10.500 0.500C10 -2 10 -3.500 10 -4C12 -4.600 14 -4.200 15 -3.600C14 -2 14.500 -0.500 15 0.500Z"] { trace(d, l.c(0xffe6c4)); }
    trace("M-18 0.500C-17.500 -1.500 -16 -2 -14 -1.400C-8 -0.400 6 -0.600 13 -1.400C16 -1.800 18 -1 18 0.500Z", alpha(l.o(0x8c5648), 0.35));
}
/// L'œil sur son tube, coupé au ras de la terre.
fn oeil(m: &Monde, l: &Lumiere, x: f32, y: f32, k: f32, plus: f32, vers: f32) {
    let t = m.t; let (c, o) = (l.c(0x7c9c8c), l.o(0x5c7c74)); let non = m.gag(Gag::Non).map_or(0.0, |q| (q * 7.0).sin() * 3.0 * (1.0 - lisse((q - 2.0) / 0.4)));
    coupe(y + 1.0, || avec(en(x, y + 34.0 * (1.0 - k) - plus), || {
        rect(-2.0, -24.0, 4.0, 60.0, o); rect(-2.0, -24.0, 1.8, 60.0, c);
        arrondi(-4.2 + non * 0.3, -31.0, 8.4, 8.0, 2.4, c); let r = vers + non; let cx = r * 0.5; rond(cx, -27.0, 3.8, l.o(0x34505c)); rond(cx, -27.0, 3.0, l.c(0xffffff));
        if (t * 0.4).fract() > 0.94 { rond(cx, -27.0, 3.1, c); } else { rond(cx + r * 0.4, -27.0, 1.5, l.o(0x2a2436)); rond(cx + r * 0.4 - 0.5, -27.6, 0.5, WHITE); }
    }));
}
/// La terre remuée autour du tube, et les mottes qui volent quand il avance.
fn terre(m: &Monde, l: &Lumiere, x: f32, y: f32, k: f32, avance: bool) {
    if k < 0.02 { return; } ovale(x, y + 1.0, 8.0 * k, 2.0 * k, l.o(0x6a5040)); for (i, d) in [-6.0, -2.4, 2.0, 5.6].into_iter().enumerate() { rond(x + d * k, y + 0.7 - (i % 2) as f32 * 0.8, 1.7 * k, l.o(if i % 2 == 0 { 0x8a6a50 } else { 0x7a5a44 })); }
    if avance { for i in 0..5 { let u = (m.t * 2.6 + i as f32 * 0.2).fract(); rond(x + 4.0 - (8.0 + 12.0 * hasard(i)) * u, y - 22.0 * u * (1.0 - u), 1.2 * (1.0 - u) + 0.3, l.o(0x8a6a50)); } }
}

/// À la place de l'objet « Périscope », tant que le film tourne. `faux` : dessine l'abri du camp, à l'identique.
pub fn objet(m: &Monde, l: &Lumiere) {
    let Some(q) = film(m) else { return }; let (x, k) = (x(q), sorti(q)); let y = sol(x) + 1.0; let avance = (LEVE + 0.8..HALTE - 0.1).contains(&q) || (RELEVE + 0.6..LA - 0.1).contains(&q);
    // Par-dessus le feu, il se met sur la pointe des pieds.
    let plus = 15.0 * lisse((x - 172.0) / 10.0) * (1.0 - lisse((x - 207.0) / 10.0));
    let trou = lisse((q - LEVE) / 0.3) * (1.0 - lisse((q - PLONGE - 1.4) / 0.8)) * if k < 0.05 && q < RELEVE && q > BAISSE { 0.0 } else { 1.0 }; terre(m, l, x, y, trou, avance);
    if q < TIRE {
        // Rien à voir ici : une tente, avec ses deux piquets.
        if k < 0.12 { crate::decor::abri(m, l, x - TENTE_X, y); return; }
        // Il ne regarde que lui.
        oeil(m, l, x, y, k, plus, 2.6); avec(en(x, y - plus + if avance { (m.t * 13.0).sin() * 0.6 } else { 0.0 }) * rot(if avance { -0.06 + (m.t * 6.0).sin() * 0.03 } else { 0.0 }), || toile(m, l, k)); return;
    }
    oeil(m, l, x, y, k, 0.0, 2.6);
    // La toile s'envole et retombe en tas.
    let u = ((q - TIRE) / 0.7).min(1.0);
    if u < 1.0 { let p = vec2(x, y).lerp(TOMBE, u) + vec2(0.0, -34.0 * u * (1.0 - u) + 14.0 * u); avec(en(p.x, p.y) * rot(-0.5 * u) * ech(1.0 - 0.2 * u, 1.0 - 0.7 * u), || toile(m, l, 1.0)); } else if m.porte(Habit::Main(Truc::TenteRoulee)).is_none() && m.enleves.contains(&Decor::Tente) { avec(en(TOMBE.x, TOMBE.y), || tas(l)); }
}
/// La toile roulée, sous son bras.
pub fn roulee(l: &Lumiere) { avec(rot(-0.12), || { arrondi(-13.0, -3.6, 26.0, 7.2, 3.4, l.c(0xf79a4c)); for x in [-9.0, -2.0, 5.0] { rect(x, -3.6, 3.4, 7.2, l.c(0xffe6c4)); } arrondi(-13.0, 1.0, 26.0, 2.6, 1.3, alpha(l.o(0x8c5648), 0.35)); ovale(12.4, 0.0, 1.6, 3.4, l.o(0xe88640)); ovale(12.6, 0.0, 0.8, 1.8, l.o(0xffe6c4)); for x in [-5.4, 8.6] { ligne(x, -3.8, x, 3.8, 0.7, l.o(0x8a5c40)); } }); }
