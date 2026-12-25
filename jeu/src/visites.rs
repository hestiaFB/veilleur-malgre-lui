//! Trois visites : la cane et ses huit canetons, la valise d'un touriste, les dauphins.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

const VAGUE: f32 = 228.0;

// ------------------------------------------------------------------ Les canetons

/// À quelle vitesse va la file, et combien il y a entre deux canetons.
const V: f32 = 34.0; const ECART: f32 = 8.6;
/// Là où la cane attend, dans l'eau. Là où il a laissé sa tasse.
const ATTENTE: f32 = 22.0; const TASSE: f32 = 226.0;
/// La hauteur du chemin : la mer, l'herbe, la mer. Et vrai s'il nage.
fn chemin(x: f32) -> (f32, bool) {
    if x < 98.0 { (VAGUE, true) } else if x < 114.0 { let k = (114.0 - x) / 16.0; (sol(114.0) + 2.0 + (VAGUE - sol(114.0) - 2.0) * k * k - (k * 3.14).sin() * 3.0, false) }
    else if x < 362.0 { (sol(x) + 2.6, false) } else if x < 380.0 { let k = (x - 362.0) / 18.0; (sol(362.0) + 2.6 + (VAGUE - sol(362.0)) * k - (k * 3.14).sin() * 5.0, false) } else { (VAGUE + 2.0, true) }
}
/// Vers la gauche, posée sur ses pattes.
fn cane(l: &Lumiere, t: f32, marche: bool, nage: bool) {
    let b = if marche { (t * 13.0).sin() } else { 0.0 };
    if !nage { for (i, d) in [(0.0, 1.0), (3.14, -1.0)] { let q = if marche { (t * 13.0 + i).sin() * 2.2 } else { d }; ligne(q * 0.4 + 0.6, -3.4, q, -0.2, 0.9, l.c(0xf7963c)); ligne(q + 0.6, 0.0, q - 1.8, 0.0, 0.9, l.c(0xf7963c)); } }
    avec(en(0.0, if nage { 2.0 } else { 0.0 }) * rot(b * 0.07), || {
        trace("M-6.400 -6.200C-4 -8.800 3 -9.400 7 -8.200L11.400 -10.400C11.600 -6 7 -2 1 -2C-4 -2 -7 -3.600 -6.400 -6.200Z", l.c(0xb48a64)); trace("M-6.400 -5C-3 -2.800 5 -3 10.600 -7.600C9 -4 5.600 -2 1 -2C-4 -2 -6.800 -3 -6.400 -5Z", l.o(0x8c6444));
        trace("M-2.600 -7.200C1 -9 6 -8.600 8 -7.600C6 -4.600 1 -4 -1.600 -5.200Z", l.o(0x94684a)); trait_(vec2(1.6, -5.0), vec2(5.6, -5.8), 1.1, l.c(0x5078c8)); for (x, y) in [(-3.4, -4.4), (-0.8, -3.6), (3.0, -3.4)] { ovale(x, y, 0.9, 0.5, l.o(0x6c4a34)); }
        trait_(vec2(-4.4, -6.0), vec2(-6.2, -11.4), 3.2, l.c(0xc49a74)); rond(-6.6, -12.2, 2.6, l.c(0xb48a64)); courbe(vec2(-8.8, -12.6), vec2(-6.6, -13.6), vec2(-4.2, -12.4), 0.6, 0.6, l.o(0x6c4a34));
        trace("M-8.800 -12.800L-12.600 -11.600L-12.400 -10.800L-8.600 -11Z", l.c(0xf79a3c)); rond(-7.2, -12.8, 0.55, l.o(0x20202c));
    });
}
fn caneton(l: &Lumiere, t: f32, i: i32, marche: bool, nage: bool) {
    let a = t * 21.0 + i as f32 * 1.7; let b = if marche { a.sin() } else { 0.0 };
    if !nage { for d in [0.0, 3.14] { let q = if marche { (a + d).sin() * 1.1 } else { (d - 1.57) * 0.4 }; ligne(q * 0.5, -1.4, q, 0.0, 0.6, l.c(0xf7863c)); } }
    avec(en(0.0, if nage { 1.4 } else { -b.abs() * 0.5 }) * rot(b * 0.12), || {
        trace("M-2.800 -2.800C-1.600 -4 2 -4.200 3.800 -4.800C3.800 -2 2 -0.800 0 -0.800C-2 -0.800 -3.200 -1.600 -2.800 -2.800Z", l.c(0xffdc5c)); ovale(0.8, -2.7, 1.5, 0.9, l.o(0xe8b03c));
        rond(-2.4, -5.0, 1.9, l.c(0xffe478)); trace("M-3.900 -5.400L-5.900 -4.600L-3.800 -4.200Z", l.c(0xf7863c)); rond(-2.8, -5.4, 0.4, l.o(0x20202c));
    });
}
fn sur_le_chemin(m: &Monde, l: &Lumiere, x: f32, i: i32, marche: bool, droite: bool) {
    let (y, n) = chemin(x); let t = m.t; let houle = if n { (t * 2.6 + x * 0.1).sin() * 0.7 } else { 0.0 };
    let f = if droite { -1.0 } else { 1.0 }; let e = if i < 0 { 1.25 } else { 1.2 };
    if n { coupe(y + 1.4, || avec(en(x, y + houle) * ech(e * f, e), || if i < 0 { cane(l, t, marche, true) } else { caneton(l, t, i, marche, true) })); let w = if i < 0 { 17.0 } else { 6.6 }; ovale(x + if marche { 2.0 } else { 0.0 }, y + 1.6, w * 0.6, 0.8, alpha(l.c(0xffffff), 0.7)); if marche { for d in [-1.0, 1.0] { ligne(x + w * 0.4, y + 1.6, x + w * 1.1, y + 1.6 + d * 1.6, 0.5, alpha(l.c(0xffffff), 0.4)); } } }
    else { ovale(x, y + 0.4, if i < 0 { 8.0 } else { 3.2 }, 0.8, alpha(l.o(0x4c5040), 0.35)); avec(en(x, y) * ech(e * f, e), || if i < 0 { cane(l, t, marche, false) } else { caneton(l, t, i, marche, false) }); }
}
/// La file arrive par la droite, traverse l'île, et attend dans l'eau, à gauche. Le dernier s'arrête dans la tasse.
fn file(m: &Monde, l: &Lumiere, q: f32) {
    for i in (-1..7).rev() { let d = (i + 1) as f32 * ECART + if i >= 0 { 6.0 } else { 0.0 }; let x0 = 398.0 + d - V * q; let but = ATTENTE + d; sur_le_chemin(m, l, x0.max(but), i, x0 > but, false); }
    if m.gag(Gag::CanetonRendu).is_some() || m.porte(Habit::Main(Truc::CasquetteCaneton)).is_some() { return; }
    let x = 398.0 + 6.0 + 8.0 * ECART + 4.0 - V * q; if x > TASSE { sur_le_chemin(m, l, x, 7, true, false); } else {
        // Il ne dort pas : il essaie la tasse. Bon, si, il dort.
        let s = sol(TASSE) + 1.0; let k = ((TASSE - x) / 14.0).min(1.0); avec(en(TASSE, s - 3.6 - (k * 3.14).sin() * 7.0), || { avec(en(0.6, 0.6) * rot(0.2 + 0.05 * (m.t * 2.0).sin()) * ech(1.2, 1.2), || caneton(l, m.t, 7, false, true)); });
        avec(en(TASSE, s), || { arrondi(-2.4, -3.4, 4.8, 3.4, 0.8, l.c(0xea6a5a)); }); if k >= 1.0 { zzz(l, TASSE + 1.0, s - 12.0, m.t); }
    }
}
pub fn zzz(l: &Lumiere, x: f32, y: f32, t: f32) { for i in 0..2 { let q = (t * 0.45 + i as f32 / 2.0).fract(); let (x, y, s) = (x + q * 5.0, y - q * 9.0, 0.5 + q * 0.6); let b = alpha(mix(l.c(0xffffff), WHITE, 0.6), (1.0 - q) * lisse(q / 0.15)); avec(en(x, y) * ech(s, s), || { ligne(-1.6, -1.8, 1.6, -1.8, 0.8, b); ligne(1.6, -1.8, -1.6, 1.8, 0.8, b); ligne(-1.6, 1.8, 1.6, 1.8, 0.8, b); }); } }
/// Le dernier rejoint les autres, et tout le monde s'en va, la mouette en queue de file.
fn depart(m: &Monde, l: &Lumiere, q: f32) {
    let v = 13.0 * (q - 1.0).max(0.0);
    for i in (-1..7).rev() { let d = (i + 1) as f32 * ECART + if i >= 0 { 6.0 } else { 0.0 }; sur_le_chemin(m, l, ATTENTE + d - v, i, v > 0.0, false); }
    let but = ATTENTE + 6.0 + 8.0 * ECART; let k = lisse(q / 0.9); let x = 119.0 + (but - 119.0) * k; let y = 200.0 + (VAGUE - 200.0) * k * k - (k * 3.14).sin() * 9.0;
    if k < 1.0 { avec(en(x, y) * ech(1.2, 1.2) * rot(-k * 6.2), || caneton(l, m.t, 7, true, true)); } else { sur_le_chemin(m, l, but - v, 7, true, false); }
    // Elle nage derrière, très droite, comme si de rien n'était.
    if q > 0.9 { let k = lisse((q - 0.9) / 0.9); let x = 200.0 + (but + 17.0 - 200.0) * k - v; if k < 1.0 { avec(en(x, 170.0 + (VAGUE - 170.0) * k) * ech(-1.0, 1.0), || crate::visiteurs::goeland(l, m.t)); } else {
        let y = VAGUE + (m.t * 2.6).sin() * 0.6; coupe(VAGUE + 1.0, || avec(en(x, y + 2.8) * ech(-1.0, 1.0), || { trace("M-7.600 -4C-5 -8.600 0 -10 3 -8.400C5.400 -6.600 4.400 -2.600 1 -1.600C-2 -0.900 -5 -2 -7.600 -4Z", l.c(0xffffff)); trace("M-8.400 -4.200C-6 -7.600 -2 -8.200 1.600 -6.800C0.600 -4 -3 -2.800 -8.400 -4.200Z", l.o(0xc4ccd8)); trait_(vec2(3.0, -8.0), vec2(3.6, -11.0), 4.0, l.c(0xffffff)); rond(3.6, -11.6, 3.0, l.c(0xffffff)); trace("M6.200 -12.200L11.600 -10.900L11.200 -10L6.200 -10.100Z", l.c(0xf7a03c)); rond(4.7, -12.2, 0.65, l.o(0x2a2436)); }));
        ovale(x, VAGUE + 1.4, 9.0, 0.9, alpha(l.c(0xffffff), 0.7));
    } }
}
pub fn mouette_a_l_eau(m: &Monde) -> bool { m.gag(Gag::CanetonRendu).is_some_and(|q| q > 0.9) }

/// Où il va, quand les canetons l'ont pris pour leur mère : la place après `q` secondes. Le script fait les mêmes pas.
fn fuite(q: f32) -> f32 {
    let mut q = q; let mut x = 244.0; if q < 0.0 { return x; }
    for (but, v, attend) in [(282.0f32, 36.0f32, 1.1f32), (206.0, 60.0, 0.9), (290.0, 80.0, 0.7), (164.0, 96.0, 99.0)] { let d = (but - x).abs() / v; if q < d { return x + (but - x).signum() * v * q; } q -= d; x = but; if q < attend { return x; } q -= attend; }
    x
}
pub const CABANE: f32 = 9.2;
fn couvee(m: &Monde, l: &Lumiere, q: f32) {
    // La cane profite : elle s'est assise près du feu, avec sa tasse à lui.
    let (a, but) = (398.0 - V * 5.4, 219.0); let x = (a - V * q).max(but); let assise = lisse((q - 0.6) / 0.6);
    if x > but { sur_le_chemin(m, l, x, -1, true, false); } else { let y = sol(but) + 2.0; ovale(but, y + 0.4, 9.0, 0.9, alpha(l.o(0x4c5040), 0.35)); avec(en(but, y + 2.6 * assise) * ech(1.25, 1.25) * rot(0.06 * (m.t * 1.4).sin()), || cane(l, m.t, false, assise > 0.5)); avec(en(but - 13.0, y), || crate::trucs::dessin(m, l, Truc::Tasse, 9.0)); if (m.t * 0.3).fract() < 0.5 { let k = (m.t * 0.3).fract() * 2.0; courbe(vec2(but - 12.0, y - 17.0 - k * 6.0), vec2(but - 14.0, y - 20.0 - k * 6.0), vec2(but - 11.0, y - 22.0 - k * 6.0), 0.9, 0.4, alpha(l.c(0xffffff), 0.6 * (1.0 - k))); } }
    for i in (0..8).rev() {
        let r = q - 0.32 - i as f32 * 0.17; let suivi = fuite(r); let vient = 398.0 + 6.0 + (i + 1) as f32 * ECART - V * (5.4 + q); let k = lisse((q - 0.1 * i as f32) / 0.9); let x = vient + (suivi - vient) * k;
        if q > CABANE - 0.4 && (x - 164.0).abs() < 4.0 { continue; }
        let bouge = (fuite(r + 0.05) - fuite(r)).abs() > 0.1 || k < 1.0; let droite = if k < 1.0 { suivi > vient } else if bouge { fuite(r + 0.05) > fuite(r) } else { fuite(q) > x };
        sur_le_chemin(m, l, x, i, bouge, droite);
    }
    // Sous la tente, ils ont trouvé leur place : sur lui.
    if q > CABANE + 0.9 && m.heros.pose == Pose::Dort { for i in 0..8 { let k = lisse((q - CABANE - 0.9 - i as f32 * 0.16) / 0.3); if k > 0.0 { let x = 150.0 + i as f32 * 3.9; avec(en(x, sol(164.0) - 7.6 - 1.4 * (i as f32 * 0.5).sin() + (m.t * 1.3).sin() * 0.5 - (k * 3.14).sin() * 5.0) * ech(if i % 3 == 1 { -1.2 } else { 1.2 }, 1.2), || caneton(l, m.t, i, false, true)); } } }
}
/// Un caneton dans sa casquette.
pub fn casquette_caneton(l: &Lumiere, t: f32) { avec(en(0.6, -3.4) * ech(1.25, 1.25) * rot(0.08 * (t * 5.0).sin()), || caneton(l, t, 3, false, true)); avec(en(0.0, -5.2) * ech(1.0, -1.0), || crate::heros::casquette(l)); }

// ------------------------------------------------------------------ La valise

/// La valise ouverte : le couvercle derrière, ce qui dépasse devant. `e` : sa taille.
fn ouverte(l: &Lumiere, x: f32, y: f32, e: f32, k: f32, dedans: impl FnOnce()) {
    avec(en(x, y) * ech(e, e), || {
        ovale(0.0, 0.6, 9.0, 1.0, alpha(l.o(0x4c5040), 0.35));
        let h = 9.0 * k; rect(-8.0, -6.0 - h, 16.0, h + 0.4, l.o(0x8a5438)); rect(-7.0, -5.2 - h, 14.0, (h - 1.0).max(0.0), l.c(0xf6e6cc)); dedans();
        arrondi(-8.0, -6.4, 16.0, 6.8, 1.0, l.c(0xc07c54)); for x in [-5.4, 3.8] { rect(x, -6.4, 1.6, 6.8, l.c(0xf0c878)); } arrondi(-2.0, -4.6, 4.0, 1.6, 0.7, l.o(0x6a4a42)); avec(en(1.0, -1.8) * rot(0.15), || arrondi(-1.6, -1.0, 3.2, 2.0, 0.3, l.c(0x9cc8e0)));
    });
}
fn valise(m: &Monde, l: &Lumiere, q: f32) {
    let reste = m.porte(Habit::Fleurs).is_none();
    ouverte(l, 222.0, sol(222.0) + 1.6, 1.25, lisse(q / 0.3), || if reste { trace("M-6 -6L-4.800 -9L-1.600 -7.600L1.600 -9.600L4 -7.800L6 -9L6.400 -6Z", l.c(0x48b4bc)); rond(-2.0, -7.4, 0.9, l.c(0xff8a78)); rond(3.0, -7.8, 0.9, l.c(0xffe07a)); });
}
/// Une valise dans la valise dans la valise.
fn gigogne(m: &Monde, l: &Lumiere, q: f32) {
    let mut x = 206.0; for i in 0..5 {
        let e = 1.35 * 0.72f32.powi(i); let t0 = i as f32 * 1.25; if q < t0 { break; } let k = lisse((q - t0) / 0.35); let y = sol(x) + 1.6; let y0 = if i == 0 { y } else { y - 8.0 };
        let suivante = q > t0 + 1.25; let y = y0 + (y - y0) * k; let o = lisse((q - t0 - 0.55) / 0.35);
        ouverte(l, x, y, e, o, || if i == 4 { if o > 0.2 { avec(en(0.0, -5.4) * ech(1.6, 1.4), || crate::visiteurs::crabe(l, 0.0, false)); } } else if !suivante && o > 0.3 { avec(en(0.0, -3.6) * ech(0.8, 0.8), || crate::visiteurs::valise(l)); });
        if i == 4 { if o > 0.2 { for s in [-1.4, 1.4] { rect(x + (s * 1.6 - 1.4) * e, y - 17.0 * e, 2.8 * e, 1.5 * e, l.c(0xea6a5a)); } zzz(l, x + 4.0, y - 11.0, m.t); } }
        x += 10.4 * e;
    }
}
/// Le propriétaire. La valise était tout ce qu'il avait.
pub fn touriste(l: &Lumiere, t: f32, nage: bool, marche: bool, tend: bool) {
    let (peau, o) = (l.c(0xf4ccb0), l.o(0xdca888)); let coup = l.c(0xf09a84);
    let tete = |y: f32| { ovale(0.4, y - 5.6, 4.0, 4.8, peau); rond(4.6, y - 5.0, 1.3, coup); trait_(vec2(-2.8, y - 9.6), vec2(3.0, y - 10.0), 1.4, l.o(0x5a4038)); for x in [-2.0, 0.4, 2.6] { ligne(x, y - 9.6, x + 0.8, y - 7.8, 0.9, l.o(0x5a4038)); } rond(1.4, y - 6.2, 0.55, l.o(0x20202c)); rond(3.4, y - 6.2, 0.55, l.o(0x20202c)); courbe(vec2(1.0, y - 2.9), vec2(2.4, y - 3.5), vec2(3.8, y - 2.8), 0.6, 0.6, l.o(0x8a4c4c)); };
    let goutte = |y: f32| for i in 0..4 { let q = (t * 0.9 + i as f32 / 4.0).fract(); ovale(-4.0 + i as f32 * 2.8, y + q * 14.0, 0.6, 1.0, alpha(l.c(0xa8dcf4), 1.0 - q)); };
    if nage { let b = t * 6.0; courbe(vec2(-3.0, -3.0), vec2(-7.0, -9.0 - 3.0 * b.sin()), vec2(-10.0 + 3.0 * b.cos(), -2.0), 2.6, 2.0, peau); tete(-4.0); ovale(0.0, -1.6, 5.2, 2.4, peau); return; }
    let w = t * 10.0; for i in 0..2 { let q = if marche { (w + i as f32 * 3.14).sin() * 4.0 } else { i as f32 * 3.6 - 1.8 }; trait_(vec2(i as f32 * 1.6 - 0.8, -12.0), vec2(q, -1.0), 2.8, if i == 0 { o } else { peau }); arrondi(q - 1.2, -1.2, 4.0, 1.5, 0.7, if i == 0 { o } else { peau }); }
    trace("M-4.400 -27C-4.400 -29.600 4.400 -29.600 4.600 -27C6.600 -23 6.400 -19 5.200 -16L-4.600 -16C-5.200 -20 -5 -24 -4.400 -27Z", peau); rond(3.4, -18.6, 0.5, o); trace("M-4.600 -28.600C-2 -29.600 3 -29.600 4.600 -28.200L4.200 -26L-4.200 -26Z", coup);
    // Son caleçon à cœurs, trempé.
    trace("M-5 -17L5.600 -17L6 -10.600L1 -10.200L0.400 -12.600L-0.400 -10.200L-5.200 -10.600Z", l.c(0xfffaf0)); for (x, y) in [(-2.8, -14.4), (1.0, -15.4), (4.0, -12.8), (-3.4, -11.6)] { rond(x - 0.5, y, 0.7, l.c(0xe85a68)); rond(x + 0.5, y, 0.7, l.c(0xe85a68)); poly(&[vec2(x - 1.1, y + 0.3), vec2(x + 1.1, y + 0.3), vec2(x, y + 1.6)], l.c(0xe85a68)); }
    if tend { courbe(vec2(2.6, -25.0), vec2(7.0, -21.6), vec2(12.0, -22.6 + (t * 3.0).sin() * 0.5), 2.6, 2.2, peau); rond(12.4, -22.8 + (t * 3.0).sin() * 0.5, 1.5, peau); } else { courbe(vec2(-3.4, -26.0), vec2(-6.4, -21.0), vec2(-4.6, -15.6), 2.6, 2.0, peau); }
    tete(-28.6); goutte(-24.0);
}

// ------------------------------------------------------------------ Les dauphins

/// Un dauphin, la tête à droite, son milieu à l'origine.
fn dauphin(l: &Lumiere, plie: f32, content: bool) {
    let (dos, v, o) = (l.c(0x6c92b8), l.c(0xe4f0f6), l.o(0x4c6c94));
    let d = |x: f32| -plie * (x / 16.0).powi(2) * 5.0 + plie * 2.0;
    let haut: Vec<Vec2> = [(-15.0, 0.4), (-10.0, 2.0), (-4.0, 4.4), (2.0, 5.2), (7.0, 4.6), (10.4, 3.2), (12.4, 1.2), (17.0, 0.7), (17.2, -0.6)].iter().map(|&(x, h)| vec2(x, -h - d(x))).collect();
    let bas: Vec<Vec2> = [(12.4, -1.6), (8.0, -2.6), (2.0, -3.4), (-4.0, -2.6), (-10.0, -1.2), (-15.0, 0.2)].iter().map(|&(x, h)| vec2(x, -h - d(x))).collect();
    let tout: Vec<Vec2> = haut.iter().chain(bas.iter()).copied().collect();
    let y = -d(-15.0); trace_queue(vec2(-14.4, y), dos, o); poly(&[vec2(-3.6, -4.2 - d(-3.6)), vec2(-6.6, -9.6 - d(-5.0)), vec2(1.6, -5.0 - d(1.6))], o); forme(&tout, dos);
    let ventre: Vec<Vec2> = [(15.6, -0.3), (11.0, -0.2), (5.0, -0.6), (-3.0, -1.0), (-9.0, -0.6)].iter().map(|&(x, h)| vec2(x, -h - d(x))).chain(bas.iter().rev().skip(1).copied()).collect(); forme(&ventre, v);
    trace_nageoire(vec2(4.6, 2.2 - d(4.6)), o); let e = vec2(9.4, -1.8 - d(9.4)); rond(e.x, e.y, 0.75, l.o(0x20202c)); rond(e.x + 0.2, e.y - 0.25, 0.25, WHITE);
    if content { courbe(vec2(16.4, 0.2 - d(16.4)), vec2(13.0, 1.4 - d(13.0)), vec2(10.6, -0.2 - d(10.6)), 0.4, 0.4, o); } else { courbe(vec2(16.4, 1.0 - d(16.4)), vec2(13.4, -0.2 - d(13.0)), vec2(11.0, 1.6 - d(10.6)), 0.5, 0.5, o); }
}
fn trace_queue(p: Vec2, c: Color, o: Color) { avec(en(p.x, p.y), || { trace("M1.600 0.600C-1.600 -0.600 -3.400 -3.200 -5.400 -5.400C-5.600 -2.600 -4.600 -0.800 -2.600 0.400C-4.800 1.200 -6 2.800 -6.400 5C-3.600 3.800 -1 2.200 1.800 1.200Z", c); ligne(-4.8, -4.0, -2.4, 0.4, 0.4, o); }); }
fn trace_nageoire(p: Vec2, o: Color) { avec(en(p.x, p.y), || trace("M-1.600 -0.600C-1.800 2.400 -3.400 4.600 -5.600 5.600C-2.200 6 1.400 3.600 2.200 0Z", o)); }
const MER: f32 = 197.0;
/// Un saut, de `a` à `b`, haut de `h`, avec `tours` tours sur lui-même.
fn saut(l: &Lumiere, q: f32, a: f32, b: f32, h: f32, tours: f32, e: f32) {
    let k = q / 1.5; let gouttes = |x: f32, u: f32| if (0.0..0.7).contains(&u) { for i in 0..12 { let d = (hasard(i) - 0.5) * 2.0; let r = u / 0.7; rond(x + d * 15.0 * r * e, MER - (r * 3.14).sin() * (9.0 + 9.0 * hasard(i + 20)) * e, 1.5 * (1.0 - r) + 0.3, alpha(l.c(0xf4fcff), 1.0 - r)); } ovale(x, MER + 0.6, 13.0 * e * (0.4 + u), 1.6, alpha(l.c(0xffffff), 0.6 * (1.0 - u / 0.7))); };
    gouttes(a, q); gouttes(b, q - 1.4); if !(0.0..1.0).contains(&k) { return; }
    let p = vec2(a + (b - a) * k, MER + 6.0 - (k * 3.14159).sin() * h); let u = (b - a).signum(); let pente = (-(k * 3.14159).cos() * h * 3.14 / (b - a).abs()).atan() * 0.8;
    coupe(MER, || avec(en(p.x, p.y) * ech(u * e, e) * rot(pente + tours * 6.2832 * lisse((k - 0.12) / 0.76)), || dauphin(l, 0.8 - 0.5 * (k * 6.28).cos(), true)));
    // L'eau qu'il emporte.
    for i in 0..6 { let r = (q * 1.4 + i as f32 / 6.0).fract(); let y = p.y + 4.0 + r * r * 26.0; if y < MER { rond(p.x - u * (6.0 + i as f32 * 2.0), y, 0.9, alpha(l.c(0xe4f6ff), 1.0 - r)); } }
}
/// La tête hors de l'eau, bien droite. `quoi` est tenu sur le nez.
fn debout(l: &Lumiere, x: f32, y: f32, e: f32, t: f32, f: f32, quoi: impl FnOnce()) {
    if y > MER + 24.0 { return; } let b = (t * 2.6 + x).sin();
    coupe(MER, || avec(en(x, y + b * 0.8) * ech(f * e, e) * rot(-1.1 + b * 0.04), || { dauphin(l, 0.35, true); })); ovale(x, MER + 0.4, 9.0 * e, 1.3, alpha(l.c(0xffffff), 0.7)); quoi();
}
const FAMILLE: [(f32, f32); 4] = [(205.0, 1.0), (218.0, 1.15), (240.0, 1.0), (230.0, 0.66)];
/// Le programme : trois champions, un petit, la famille.
fn spectacle(m: &Monde, l: &Lumiere, q: f32) {
    saut(l, q - 0.4, 162.0, 236.0, 52.0, 0.0, 1.0); saut(l, q - 3.0, 238.0, 160.0, 66.0, 1.0, 1.0); saut(l, q - 5.6, 158.0, 214.0, 78.0, 2.0, 1.0); saut(l, q - 5.75, 186.0, 242.0, 62.0, 1.0, 0.95);
    // Le petit : beaucoup d'élan, un plat.
    let u = q - 8.8; if (0.0..1.1).contains(&u) { let k = u / 1.1; coupe(MER, || avec(en(196.0 + 12.0 * k, MER + 3.0 - (k * 3.14).sin() * 17.0) * ech(0.62, 0.62) * rot(-0.7 * (1.0 - k * 2.4).max(0.0) + (k * 26.0).sin() * 0.14), || dauphin(l, -0.3, false))); } saut(l, if u > 1.0 { u + 0.4 } else { -1.0 }, 209.0, 209.0, 1.0, 0.0, 0.7);
    if (1.3..3.2).contains(&u) { let k = lisse((u - 1.3) / 0.4) * (1.0 - lisse((u - 2.8) / 0.4)); debout(l, 208.0, MER + 16.0 - 14.0 * k, 0.62, m.t, 1.0, || {}); if k > 0.6 { let g = (m.t * 1.2).fract(); ovale(213.0, MER - 9.0 + g * 6.0, 0.8, 1.2, alpha(l.c(0x9cd8f4), 1.0 - g)); } }
    // Il est allé les chercher.
    if q > 12.4 { let sort = lisse((q - 12.4) / 0.6) * (1.0 - lisse((q - 20.4) / 0.6)); for (i, (x, e)) in FAMILLE.into_iter().enumerate() { let y = MER + 26.0 - (29.0 - if i == 3 { 4.0 } else { 0.0 }) * sort; debout(l, x, y, e, m.t, 1.0, || {}); } }
}
/// Les quatre jets, pile sur lui.
fn jets(m: &Monde, l: &Lumiere, q: f32) {
    if !(13.6..15.8).contains(&q) { return; } let f = lisse((q - 13.6) / 0.15) * (1.0 - lisse((q - 15.5) / 0.3)); let but = vec2(m.heros.x, m.heros.y - 30.0);
    for (i, (x, e)) in FAMILLE.into_iter().enumerate() { let o = vec2(x + 7.0 * e, MER - 15.0 * e + if i == 3 { 2.0 } else { 0.0 }); let k = lisse((q - 13.6 - i as f32 * 0.06) / 0.25); let mi = (o + but) * 0.5 - vec2(0.0, 14.0 + 6.0 * i as f32); let v: Vec<(Vec2, f32)> = (0..=14).map(|j| { let u = j as f32 / 14.0 * k; (o * (1.0 - u) * (1.0 - u) + mi * 2.0 * u * (1.0 - u) + but * u * u, (1.6 + u * 2.0) * f * e.sqrt()) }).collect(); ruban(&v, alpha(l.c(0xb8e4f8), 0.92)); ruban(&v.iter().map(|p| (p.0 - vec2(0.0, 0.4), p.1 * 0.4)).collect::<Vec<_>>(), l.c(0xffffff)); }
    for i in 0..22 { let u = (m.t * 2.4 + hasard(i)).fract(); let a = hasard(i + 9) * 6.28; rond(but.x + a.cos() * u * 15.0, but.y + a.sin() * u * 9.0 + u * u * 14.0, 1.6 * (1.0 - u) * f, l.c(0xe4f6ff)); }
}
/// Les notes, à la craie.
pub fn sur_l_ardoise(m: &Monde, l: &Lumiere) {
    let Some(q) = m.gag(Gag::Dauphins) else { return }; let craie = mix(l.c(0xfffdf0), hex(0xfffdf0), 0.4);
    avec(en(271.0, sol(271.0) + 1.0) * rot(-0.02), || {
        arrondi(-9.6, -27.1, 19.2, 17.2, 0.8, l.o(0x3f5a52)); arrondi(-9.6, -27.1, 19.2, 17.2, 0.8, alpha(l.c(0x55776a), 0.8));
        let n = if q < 1.9 { return } else if q < 4.6 { 8 } else if q < 7.3 { 9 } else if q < 10.6 { 10 } else if q < 18.4 { 4 } else { 10 };
        // Ce qui reste du 4, sous le 10.
        if q > 18.4 { arrondi(-7.0, -23.6, 14.0, 10.0, 3.0, alpha(craie, 0.12)); }
        crate::decor::chiffres(n, 0.0, -18.6, 11.0, |p, _| rond(p.x, p.y, 0.95, craie));
    });
}
/// Ils ont trois pancartes, et pas beaucoup d'indulgence.
fn zeros(m: &Monde, l: &Lumiere, q: f32) {
    for (i, x) in [28.0, 52.0, 76.0].into_iter().enumerate() {
        let k = lisse((q - i as f32 * 0.25) / 0.5) * (1.0 - lisse((q - 4.6) / 0.5)); let e = if i == 1 { 1.1 } else { 0.95 };
        debout(l, x, MER + 26.0 - 29.0 * k, e, m.t, 1.0, || if k > 0.5 { let s = lisse((q - 0.7 - i as f32 * 0.25) / 0.25); let p = vec2(x + 7.0 * e, MER - 16.0 * e - 9.0 * s); trait_(vec2(p.x, MER - 14.0 * e), p, 1.0, l.c(0xb8825a)); arrondi(p.x - 6.4, p.y - 12.0 * s, 12.8, 12.6 * s, 1.2, l.o(0xc8b890)); arrondi(p.x - 5.8, p.y - 11.4 * s, 11.6, 11.4 * s, 0.9, l.c(0xfffaec)); if s > 0.8 { crate::decor::chiffres(0, p.x, p.y - 5.7, 7.6, |p, _| rond(p.x, p.y, 0.85, l.o(0xc03c34))); } });
    }
}

// ------------------------------------------------------------------ Où ça se dessine

/// Derrière l'île.
pub fn derriere(m: &Monde, l: &Lumiere) { if let Some(q) = m.gag(Gag::Dauphins) { spectacle(m, l, q); } if let Some(q) = m.gag(Gag::Zeros) { zeros(m, l, q); } }
/// Sous le gardien.
pub fn dessous(m: &Monde, l: &Lumiere) { if let Some(q) = m.gag(Gag::ValiseOuverte) { valise(m, l, q); } }
pub fn sur_l_ile(m: &Monde, l: &Lumiere) {
    if let Some(q) = m.gag(Gag::CanetonRendu) { depart(m, l, q); } else if let Some(q) = m.gag(Gag::Couvee) { couvee(m, l, q); } else if let Some(q) = m.gag(Gag::Canards) { file(m, l, q); }
    if let Some(q) = m.gag(Gag::Dauphins) { jets(m, l, q); }
    if let Some(q) = m.gag(Gag::Gigogne) { gigogne(m, l, q); }
}
