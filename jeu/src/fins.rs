//! Les catastrophes de la fin : le bouchon, la tortue, les dominos, le phare gonflable, l'huissier, le tournage, la grue, le chat.
use crate::decor::{fut, lanterne, porte, tour, Vue};
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use crate::visiteurs::ecume;
use macroquad::prelude::*;

/// Toute l'île bouge : elle s'affaisse quand la mer s'en va, ou elle part à la nage.
pub fn ile(m: &Monde) -> Affine2 {
    if let Some(t) = m.effet(Effet::Nage) { let k = (t - 0.4).max(0.0); return en(-(k * k * 9.0).min(20.0 * k), (m.t * 2.6).sin() * 1.4 * lisse(k / 1.5)) * en(240.0, 240.0) * rot((m.t * 2.6 + 0.8).sin() * 0.008 * lisse(k)) * en(-240.0, -240.0); }
    if let Some(t) = m.effet(Effet::Bouchon) { return en(160.0, 244.0) * rot(-0.035 * lisse((t - 3.2) / 0.5)) * en(-160.0, -244.0); }
    Affine2::IDENTITY
}

// --------------------------------------------------------------- Le bouchon
/// Un bouchon de baignoire, et son anneau.
pub fn bouchon(l: &Lumiere) {
    trace("M-9 -2.400L-7 3.400C-4 5.200 4 5.200 7 3.400L9 -2.400Z", l.o(0x34384a)); ovale(0.0, -2.4, 9.0, 3.0, l.o(0x59606e)); ovale(0.0, -2.8, 6.4, 1.8, l.o(0x747c8c));
    ligne(0.0, -3.0, 0.0, -5.6, 1.6, l.c(0xc8d2de)); for i in 0..12 { let (a, b) = (i as f32 * 0.5236, (i + 1) as f32 * 0.5236); trait_(vec2(a.cos() * 2.2, -7.4 + a.sin() * 2.2), vec2(b.cos() * 2.2, -7.4 + b.sin() * 2.2), 0.8, l.c(0xc8d2de)); }
}
/// La chaînette, d'un point à l'autre.
fn chainette(l: &Lumiere, a: Vec2, b: Vec2, mou: f32) { let n = ((a.distance(b) + mou) / 3.0).max(2.0) as i32; let c = (a + b) * 0.5 + vec2(0.0, mou); for i in 0..=n { let k = i as f32 / n as f32; let p = a * (1.0 - k) * (1.0 - k) + c * 2.0 * k * (1.0 - k) + b * k * k; rond(p.x, p.y, 1.0, if i % 2 == 0 { l.c(0xc8d2de) } else { l.o(0x9aa4b4) }); } }

// ---------------------------------------------------------- Le mauvais bouton
/// Une caisse, et des fusées qui dépassent.
pub fn caisse_de_fusees(l: &Lumiere) {
    for (i, (x, a)) in [(-4.4, -0.16), (-1.4, -0.04), (1.6, 0.08), (4.4, 0.2)].into_iter().enumerate() { avec(en(x, -4.0) * rot(a), || { let c = [0xe8604c, 0x5c9ccc, 0xf0b840, 0x8cc070][i]; ligne(0.0, 4.0, 0.0, -2.0, 0.7, l.o(0xb8825a)); rect(-1.4, -8.0, 2.8, 7.0, l.c(c)); rect(0.3, -8.0, 1.1, 7.0, l.o(c)); poly(&[vec2(-2.0, -8.0), vec2(0.0, -11.6), vec2(2.0, -8.0)], l.c(0xfff3de)); rect(-1.4, -5.4, 2.8, 1.2, l.c(0xfff3de)); }); }
    rect(-7.0, -4.0, 14.0, 9.6, l.c(0xdcb27a)); rect(3.0, -4.0, 4.0, 9.6, l.o(0xcfa26c)); for y in [-4.4, 4.2] { rect(-7.4, y, 14.8, 1.7, l.c(0xf0ca90)); }
    avec(en(-1.0, 0.8) * ech(0.42, 0.42), || eclat(0.0, 0.0, 9.0, l.c(0xe8483c)));
}
/// Une fleur de feu, de q = 0 à 1.
pub fn gerbe(x: f32, y: f32, c: Color, q: f32, g: f32) {
    let e = 1.0 - (1.0 - q).powi(3);
    lueur(x, y, 60.0 * g, 60.0 * g, c, 0.45 * (1.0 - q).powi(2));
    for j in 0..42 {
        let a = j as f32 / 42.0 * std::f32::consts::TAU + (x * 0.37).fract() * 3.0;
        let r = e * (20.0 + (j % 3) as f32 * 9.0) * g;
        let p = |r: f32| vec2(x + a.cos() * r, y + a.sin() * r + q * q * 16.0 * r / 38.0);
        ruban(&[(p(r * 0.72), 0.2), (p(r), 1.2 * g * g.max(1.0) * (1.0 - q * 0.6))], alpha(mix(c, WHITE, 0.2 * (1.0 - q)), 1.0 - q * q));
    }
}
const FEUX: [u32; 5] = [0xff4c38, 0xffc020, 0x3cd070, 0x3c98ff, 0xe858e0];
/// Elles sortent par toutes les ouvertures, puis d'un seul coup.
fn fusees(m: &Monde, t: f32) {
    let boum = (m.phare.panne == Some(Panne::Explose)).then_some(m.phare.depuis);
    if boum.is_none() { for (i, y) in [84.0, 122.0, 158.0].into_iter().enumerate() { let f = 0.5 + 0.5 * (t * 7.0 + i as f32 * 2.1).sin(); lueur(PHARE_X, y, 26.0, 22.0, hex(FEUX[(i + (t * 1.1) as usize) % 5]), f * lisse(t / 0.4)); } }
    let fin = boum.map_or(f32::MAX, |b| t - b);
    for i in 0..30 {
        let d = 0.2 + i as f32 * 0.115; if t < d || d > fin { continue; }
        let k = (t - d) / 0.75; let c = hex(FEUX[i as usize % 5]);
        let a = vec2(PHARE_X, [122.0, 84.0, 158.0][i as usize % 3]); let b = vec2(70.0 + hasard(i * 5) * 340.0, 22.0 + hasard(i * 5 + 1) * 70.0);
        let s = if b.x < a.x { -1.0 } else { 1.0 }; let q = vec2(a.x + s * 44.0, a.y - 6.0);
        let p = |k: f32| { let k = k.clamp(0.0, 1.0); a * (1.0 - k) * (1.0 - k) + q * 2.0 * k * (1.0 - k) + b * k * k };
        if k < 1.0 { let v: Vec<(Vec2, f32)> = (0..=8).map(|j| { let u = j as f32 / 8.0; (p(k - 0.34 * (1.0 - u)), 0.3 + 2.2 * u) }).collect(); ruban(&v, alpha(mix(c, WHITE, 0.35), 0.9)); let o = p(k); eclat(o.x, o.y, 6.0, hex(0xfff6d0)); for j in 0..5 { let u = hasard(j + i * 7 + (t * 12.0) as i32) * 0.3; let z = p(k - u); rond(z.x + (hasard(j + i) - 0.5) * 6.0, z.y + u * 14.0, 0.8, c); } }
        else { let q = (t - d - 0.75) / 1.5; if q < 1.0 { gerbe(b.x, b.y, c, q, 1.1); } }
    }
    // Le bouquet, au ras du sol. Il y en a pour toute la côte.
    if let Some(b) = boum { for i in 0..16 { let q = (b - i as f32 * 0.16) / 1.7; if (0.0..1.0).contains(&q) { let a = i as f32 * 2.4; let r = 16.0 + i as f32 * 9.0; gerbe((PHARE_X + a.cos() * r * 1.4).clamp(60.0, 430.0), (118.0 + a.sin() * r * 0.62).max(20.0), hex(FEUX[i % 5]), q, 1.9 - i as f32 * 0.04); } } }
}

// ------------------------------------------------------------- L'île-tortue
const PEAU: [u32; 3] = [0x86b088, 0x628e74, 0xa8cc98];
/// Son cou et sa tête. Ce n'était pas un rocher.
fn tete_de_tortue(m: &Monde, l: &Lumiere, a: &Acteur) {
    let nage = m.effet(Effet::Nage).is_some(); let (x, y) = (a.x, a.y + (m.t * 1.3).sin() * 1.2);
    let tourne = !nage && a.arrive() && a.age > 2.2; let f = if tourne { 1.0 } else { -1.0 };
    coupe(237.0, || {
        courbe(vec2(120.0, 246.0), vec2(x + 2.0, 246.0), vec2(x + 1.0, y + 8.0), 27.0, 17.0, l.o(PEAU[1])); courbe(vec2(120.0, 243.0), vec2(x - 1.0, 243.0), vec2(x - 1.6, y + 7.0), 18.0, 11.0, l.c(PEAU[0]));
        for i in 0..5 { let q = i as f32 / 5.0; ligne(x - 5.0 + q * 3.0, y + 14.0 + q * 16.0, x + 6.0 + q * 3.0, y + 13.0 + q * 16.0, 0.7, alpha(l.o(0x3c5c4c), 0.5)); }
        avec(en(x, y) * rot(if tourne { -0.06 } else { 0.05 }) * ech(f * 1.25, 1.25), || {
            trace("M-11 6C-15 -4 -9 -15 3 -15C14 -15 21 -9 21 -2C21 4 15 8 6 9C0 10 -8 10 -11 6Z", l.c(PEAU[0])); trace("M-11 6C-4 7 12 6 21 -2C21 4 15 8 6 9C0 10 -8 10 -11 6Z", l.o(PEAU[1]));
            for (x, y, r) in [(-4.0, -9.0, 2.6), (1.6, -12.0, 2.0), (-7.4, -3.0, 2.2), (-1.4, -4.6, 1.8)] { ovale(x, y, r, r * 0.8, l.o(PEAU[1])); }
            courbe(vec2(20.4, 0.6), vec2(14.0, 3.6), vec2(6.0, 2.4 + if nage { -1.0 } else { 0.0 }), 1.1, 0.8, l.o(0x3c5c4c)); rond(18.6, -5.0, 0.7, l.o(0x3c5c4c));
            // Elle dormait depuis très longtemps.
            let ouvre = lisse((a.age - 1.5) / 0.7) * if (m.t * 0.31).fract() < 0.05 { 0.1 } else { 1.0 };
            ovale(9.4, -7.6, 4.0, 4.2, l.o(PEAU[1])); if ouvre > 0.15 { ovale(9.6, -7.2, 3.3, 3.5 * ouvre, l.pres(0.4).c(0xfff8e4)); ovale(10.4, -6.8, 1.6, 2.2 * ouvre, l.o(0x20202c)); rond(10.9, -7.8, 0.6, WHITE); } else { courbe(vec2(6.2, -6.8), vec2(9.6, -4.6), vec2(13.0, -6.8), 0.9, 0.9, l.o(0x3c5c4c)); }
            trace("M4.600 -11.800C7 -14.600 12 -14.400 14.400 -11C11 -12.400 8 -12.400 4.600 -11.800Z", l.c(PEAU[2]));
            // De l'herbe lui a poussé dessus.
            for i in 0..5 { let x = -5.0 + i as f32 * 2.0; courbe(vec2(x, -13.4), vec2(x - 0.4, -16.4), vec2(x + (m.t * 1.6 + i as f32).sin(), -19.0 - hasard(i) * 2.0), 1.1, 0.2, l.c(0x9fae69)); }
        });
        if a.age < 3.0 { for i in 0..12 { let k = (a.age * 0.9 + hasard(i)).fract(); rond(x - 14.0 + hasard(i + 20) * 30.0, y - 6.0 + k * k * 40.0, 1.4 - k * 0.6, alpha(l.c(0xe4f6fc), 0.8 * (1.0 - k) * (1.0 - a.age / 3.0))); } }
    });
    ecume(m, l, x + 6.0, 236.0, 40.0);
}
/// Ses nageoires, sous l'île.
fn nageoires(m: &Monde, l: &Lumiere) {
    let Some(t) = m.effet(Effet::Nage) else { return }; let k = lisse(t / 0.8);
    for (i, (x, y, e)) in [(142.0, 240.0, 1.25), (330.0, 243.0, 0.95)].into_iter().enumerate() {
        let q = (m.t * 2.6 + i as f32 * 1.7).sin();
        avec(en(x, y) * rot(0.5 + q * 0.42) * ech(e * k, e * k), || { trace("M-6 -7C6 -10 30 -6 44 8C34 12 10 12 -6 7Z", P::V(-8.0, l.c(PEAU[0]), 10.0, l.o(PEAU[1]))); for (x, y) in [(8.0, -1.0), (18.0, 1.0), (28.0, 4.0), (12.0, 5.0), (22.0, 7.0)] { ovale(x, y, 3.0, 2.0, alpha(l.o(PEAU[1]), 0.8)); } });
        ecume(m, l, x + 22.0, y + 6.0 + q * 5.0, 44.0 * k);
    }
    // Le sillage.
    for i in 0..4 { let u = (m.t * 0.6 + i as f32 / 4.0).fract(); ecume(m, l, 384.0 + u * 70.0, 236.0 + i as f32 * 3.0, 30.0 * (1.0 - u) * k); }
}

// -------------------------------------------------------------- Les dominos
/// (x du coin gauche, hauteur) du domino i : chacun est un peu plus grand que le précédent.
fn domino_de(i: usize) -> (f32, f32) { let mut x = 226.0; let mut h = 6.4; for _ in 0..i { x += h * 0.47; h *= 1.27; } (x, h) }
const DOMINOS: usize = 8;
fn dominos(m: &Monde, l: &Lumiere, a: &Acteur) {
    for i in 0..DOMINOS {
        let (x, h) = domino_de(i); let w = h * 0.24;
        // Le dernier, il le pousse encore.
        let x = if i == DOMINOS - 1 { x + a.x - 300.0 } else { x };
        let k = m.effet(Effet::Domino).map_or(0.0, |t| ((t - i as f32 * 0.17) / 0.34).clamp(0.0, 1.0));
        let r = if i == DOMINOS - 1 { 0.42 } else { 1.12 } * k * k;
        let s = sol(x) + 1.0;
        avec(en(x + w, s) * rot(r) * en(-w, 0.0), || {
            arrondi(0.0, -h, w, h, w * 0.18, l.c(0xfffaf0)); rect(w * 0.7, -h + w * 0.1, w * 0.26, h - w * 0.2, l.o(0xe0d4c0)); ligne(w * 0.12, -h * 0.5, w * 0.84, -h * 0.5, h * 0.02 + 0.2, l.o(0x59606e));
            for (dx, dy) in [(0.3, 0.14), (0.62, 0.36), (0.46, 0.25), (0.3, 0.64), (0.62, 0.64), (0.3, 0.86), (0.62, 0.86)] { rond(w * dx, -h * (1.0 - dy), h * 0.026 + 0.2, l.o(0x20202c)); }
        });
    }
}
/// Le choc couche le pin.
pub fn pin_couche(m: &Monde) -> f32 { m.effet(Effet::PinTombe).map_or(0.0, |t| 1.22 * (t / 0.75).min(1.0).powi(3) + if t > 0.75 { (t * 24.0).sin() * 0.05 * (-(t - 0.75) * 5.0).exp() } else { 0.0 }) }

// ------------------------------------------------------ Le phare qui n'y est plus
/// Les pannes où le phare s'en va en entier, sans rien casser.
pub fn phare(m: &Monde, l: &Lumiere, p: Panne) {
    let (x, s, t) = (PHARE_X, sol(PHARE_X), m.phare.depuis);
    match p {
        Panne::Degonfle => {
            // Il ne reste que les piquets et les ficelles.
            ovale(x, s + 1.6, 16.0, 2.8, alpha(l.o(0x4c5040), 0.4)); for d in [-15.0, -6.0, 7.0, 15.0] { ligne(x + d, s - 4.0, x + d * 0.9, s + 2.0, 1.3, l.o(0x8a5c40)); courbe(vec2(x + d, s - 3.4), vec2(x + d * 1.3, s + 1.0), vec2(x + d * 1.5, s + 1.6), 0.5, 0.4, l.c(0xf0dcb0)); }
        }
        Panne::Carton => {
            // Une croix de ruban adhésif, pour savoir où le reposer.
            for a in [0.5, -0.5] { avec(en(x, s + 1.4) * ech(1.0, 0.35) * rot(a * 1.57), || arrondi(-11.0, -1.5, 22.0, 3.0, 0.4, l.c(0xf4f0e4))); }
            if t < 0.9 { ovale(x + 2.0, s + 1.5, 23.0 * (1.0 - t / 0.9).max(0.1), 3.0, alpha(l.o(0x4c5040), 0.4)); avec(en(x, GALERIE_Y), || panneau(m, l, t / 0.9)); }
        }
        _ => { ovale(x, s + 1.4, 17.0, 3.2, l.o(0xa89c6c)); ovale(x, s + 1.8, 14.0, 2.3, l.o(0x8a7c5c)); }
    }
}
/// Le décor tourne sur lui-même : d'abord un phare, puis une tranche, puis des planches. `k` va de 0 à 1.
fn panneau(m: &Monde, l: &Lumiere, k: f32) {
    let c = (lisse(k) * std::f32::consts::PI).cos();
    avec(ech(c.abs().max(0.05), 1.0), || if c > 0.0 { fut(m, l, 0, 6); porte(l); lanterne(m, l, 0.0); } else { dos(l); });
}
/// L'envers du décor : du carton brun, un cadre, « HAUT » avec une flèche.
fn dos(l: &Lumiere) {
    let v: Vec<Vec2> = (0..=12).map(|i| { let y = i as f32 / 12.0 * 113.0; vec2(-tour(y), y) }).chain((0..=12).rev().map(|i| { let y = i as f32 / 12.0 * 113.0; vec2(tour(y), y) })).collect(); forme(&v, l.c(0xc89c68));
    trace("M-9.500 -16.500C-8.500 -21.500 -4.500 -23 -1.500 -28.500L1.500 -28.500C4.500 -23 8.500 -21.500 9.500 -16.500Z", l.c(0xc89c68)); rect(-7.0, -17.0, 14.0, 17.0, l.c(0xc89c68)); arrondi(-14.5, -0.6, 29.0, 2.8, 1.2, l.c(0xc89c68));
    let b = l.o(0x8a6040); for s in [-1.0, 1.0] { ligne(s * 5.6, -14.0, s * 12.6, 112.0, 2.0, b); } for i in 0..5 { let y = 6.0 + i as f32 * 22.0; let (w, w2) = (tour(y) - 2.6, tour(y + 22.0) - 2.6); ligne(-w, y, w, y, 1.6, b); if i < 4 { ligne(if i % 2 == 0 { -w } else { w }, y, if i % 2 == 0 { w2 } else { -w2 }, y + 22.0, 1.2, b); } }
    ligne(0.0, 40.0, 0.0, 22.0, 2.2, l.c(0xd8483c)); poly(&[vec2(-4.4, 24.0), vec2(0.0, 15.0), vec2(4.4, 24.0)], l.c(0xd8483c));
}
/// Où il vole, à l'instant t : il part, il siffle, il fait des boucles.
fn vol_du_ballon(m: &Monde, t: f32) -> Vec2 {
    let fin = vec2(m.heros.x, m.heros.y - 34.0);
    let p = vec2(236.0 + (t * 2.9 + 0.5).sin() * 128.0 * lisse(t / 0.8) + 34.0 * (t * 6.1).sin(), 78.0 + (t * 4.3 + 1.2).cos() * 42.0 - 16.0 * (t * 7.3).sin());
    let d = vec2(PHARE_X, 148.0); let q = d.lerp(p, lisse(t / 0.7)); q.lerp(fin, lisse((t - 3.5) / 0.7))
}
fn ballon(m: &Monde, l: &Lumiere) {
    let t = m.phare.depuis; if m.phare.panne != Some(Panne::Degonfle) { return; }
    if t > 4.2 { chiffon(m, l); return; }
    let p = vol_du_ballon(m, t); let u = (vol_du_ballon(m, t + 0.03) - p).normalize_or_zero(); let g = 1.0 - 0.62 * lisse(t / 4.2);
    // Le souffle, derrière lui.
    for i in 1..14 { let d = i as f32 * 0.035; if t < d { break; } let q = vol_du_ballon(m, t - d - 0.1); let k = i as f32 / 14.0; rond(q.x + (hasard(i + (t * 9.0) as i32) - 0.5) * 9.0, q.y + (hasard(i + 40) - 0.5) * 9.0, 2.0 + 6.0 * k, alpha(l.c(0xffffff), 0.6 * (1.0 - k))); }
    let a = u.y.atan2(u.x) + 1.5708; let a = a * lisse(t / 0.25);
    avec(en(p.x, p.y) * rot(a + (t * 34.0).sin() * 0.07) * ech(g * (1.0 + (t * 41.0).sin() * 0.08), g * (0.92 + (t * 37.0).cos() * 0.06)) * en(0.0, -56.0), || { fut(m, l, 0, 6); porte(l); lanterne(m, l, 0.0); trace("M-5 113L5 113L3 119L6 124L-6 124L-3 119Z", l.o(0xe0705c)); });
}
/// Ce qu'il en reste lui retombe sur la tête.
fn chiffon(m: &Monde, l: &Lumiere) {
    let (h, t) = (&m.heros, m.phare.depuis - 4.2); let q = (t * 9.0).sin() * 0.1 * (-t * 4.0).exp();
    avec(en(h.x + if h.gauche { -2.0 } else { 2.0 }, h.y - 43.0) * rot(q), || {
        trace("M-11 26C-13 14 -11 3 0 0C11 3 13 14 12 28C10 25 8 29 5 26C2 30 -1 26 -4 29C-7 25 -9 29 -11 26Z", l.c(0xfff3de));
        for (y, w, c) in [(4.0, 8.6, 0xe0705c), (15.0, 12.0, 0xe0705c)] { let v: Vec<Vec2> = (0..=8).map(|i| { let u = i as f32 / 4.0 - 1.0; vec2(u * w, y + 2.4 * (1.0 - u * u)) }).chain((0..=8).rev().map(|i| { let u = i as f32 / 4.0 - 1.0; vec2(u * (w + 1.4), y + 6.0 + 2.4 * (1.0 - u * u)) })).collect(); forme(&v, l.c(c)); }
        for (x, y0, y1) in [(-6.0, 7.0, 24.0), (1.4, 5.0, 26.0), (7.4, 9.0, 24.0)] { courbe(vec2(x * 0.6, y0), vec2(x * 1.1, (y0 + y1) * 0.5), vec2(x, y1), 0.4, 0.9, alpha(l.o(0x9c7468), 0.45)); }
        // La lanterne, toute molle, pend sur le côté.
        avec(en(-3.0, 1.0) * rot(-1.9 + (m.t * 1.4).sin() * 0.05) * ech(0.6, 0.6), || { rect(-6.0, -12.0, 12.0, 12.0, l.o(0x4c5c74)); trace("M-9.500 -11.500C-8.500 -16.500 -4.500 -18 -1.500 -23.500L1.500 -23.500C4.500 -18 8.500 -16.500 9.500 -11.500Z", l.c(0xd8604e)); });
    });
}

// ------------------------------------------------------------- Les figurants
#[derive(Clone, Copy, PartialEq)]
enum Metier { Huissier, Machino, Grutier }
/// Un monsieur debout, tourné vers la droite, les pieds en (0, 0).
fn figurant(l: &Lumiere, qui: Metier, marche: bool, t: f32, bras: Vec2) {
    let (veste, pantalon) = match qui { Metier::Huissier => (0x3c3a50, 0x34303c), Metier::Machino => (0x5c84b0, 0x4a6c94), Metier::Grutier => (0xf08c3c, 0x59606e) }; let w = t * 10.0;
    ovale(1.0, 0.6, 6.0, 1.2, alpha(l.o(0x4c5040), 0.4));
    for (i, c) in [l.o(pantalon), l.c(pantalon)].into_iter().enumerate() { let q = if marche { (w + i as f32 * 3.1416).sin() * 5.0 } else { i as f32 * 3.0 - 1.5 }; trait_(vec2(0.0, -15.0), vec2(q, -1.0), 3.0, c); arrondi(q - 1.4, -1.8, 4.8, 2.2, 0.9, l.o(0x2a2436)); }
    trace("M-4.400 -30C-4.400 -32.400 4 -32.400 4.200 -30L5 -13C2 -12 -2 -12 -5.200 -13Z", l.c(veste)); trace("M1.600 -32C3.400 -31.600 4.200 -31 4.200 -30L5 -13C4 -12.600 2.800 -12.400 1.800 -12.300C2.600 -19 2.400 -26 1.600 -32Z", l.o(veste));
    if qui == Metier::Huissier { trace("M-0.600 -32L3 -32L1.600 -24Z", l.c(0xffffff)); trace("M0.600 -31.400L2 -31.400L1.500 -25Z", l.o(0x20202c)); }
    if qui == Metier::Grutier { for y in [-26.0, -20.0] { ligne(-4.8, y, 4.6, y, 1.4, l.c(0xfff3a0)); } }
    if qui == Metier::Machino { for x in [-2.6, 2.4] { ligne(x, -31.6, x, -24.0, 1.2, l.c(0xfff3de)); } }
    trait_(vec2(0.0, -33.0), vec2(0.4, -31.0), 2.6, l.o(0xf0c0a0)); ovale(0.6, -37.4, 3.8, 5.0, l.c(0xf4ccb0)); trace("M3.400 -38C6 -37.600 7.600 -36.200 7.200 -35.200C6 -34.800 4.400 -34.800 3.200 -35.200Z", l.c(0xf0b498)); for x in [1.0, 3.2] { rond(x, -38.4, 0.5, l.o(0x2a2436)); }
    match qui {
        Metier::Huissier => { rect(-3.6, -53.0, 8.4, 12.0, l.o(0x2c2838)); arrondi(-6.4, -41.8, 14.0, 1.8, 0.8, l.o(0x20202c)); rect(-3.6, -44.0, 8.4, 1.6, l.c(0x8a5cb0)); courbe(vec2(1.6, -34.2), vec2(3.2, -35.2), vec2(6.4, -33.4), 0.7, 0.3, l.o(0x20202c)); ligne(1.6, -40.2, 4.0, -39.6, 0.5, l.o(0x20202c)); }
        Metier::Machino => { trace("M-4 -40C-4 -45 5 -45 5 -40Z", l.c(0xd8584c)); arrondi(2.0, -41.0, 6.6, 1.5, 0.7, l.o(0xb84840)); trace("M-2.600 -36C-1 -31 4 -30.400 5 -34.400C3 -33 0 -33.600 -2.600 -36Z", l.o(0x6a4438)); }
        Metier::Grutier => { trace("M-4.600 -40C-4.600 -46 5.600 -46 5.600 -40Z", l.c(0xffd23c)); arrondi(-5.4, -40.8, 13.4, 1.6, 0.7, l.o(0xd8a828)); ligne(0.6, -44.6, 0.6, -40.8, 1.4, l.c(0xffe48a)); courbe(vec2(1.6, -34.2), vec2(3.4, -33.0), vec2(5.4, -34.4), 0.5, 0.4, l.o(0x8a4c4c)); }
    }
    let e = vec2(1.0, -29.0); courbe(e, (e + bras) * 0.5 + vec2(-1.0, 3.0), bras, 2.8, 2.2, l.c(veste)); rond(bras.x, bras.y, 1.5, l.c(0xf4ccb0));
}

// --------------------------------------------------------------- L'huissier
/// L'étiquette : « saisi ».
pub fn etiquette(l: &Lumiere, x: f32, y: f32, a: f32, k: f32) {
    if k <= 0.0 { return; } let e = 1.0 + 0.7 * (1.0 - lisse(k / 0.18));
    avec(en(x, y) * rot(a) * ech(e, e), || { arrondi(-5.6, -3.8, 11.2, 7.6, 0.8, l.pres(0.5).c(0xffe048)); arrondi(-4.8, -3.0, 9.6, 6.0, 0.4, l.pres(0.5).c(0xfff6b0)); rond(-2.2, 0.0, 2.0, l.pres(0.4).c(0xd83a34)); ligne(-3.4, 0.9, -1.0, -0.9, 0.7, l.c(0xfff6e4)); for (y, w) in [(-1.6, 3.4), (0.0, 3.4), (1.6, 2.2)] { ligne(0.8, y, 0.8 + w, y, 0.6, l.o(0x59606e)); } });
}
/// Ce qu'il colle sur le décor : tout le monde passe devant.
pub fn saisie(m: &Monde, l: &Lumiere) {
    let Some(t) = m.effet(Effet::Saisie) else { return }; let parti = m.phare.panne == Some(Panne::Saisi);
    for (x, y, a, d, reste) in [(124.0, 186.0, 0.1, 0.1, true), (164.0, 186.0, -0.08, 0.7, false), (271.0, 189.0, 0.06, 1.7, true), (302.0, 150.0, -0.1, 2.15, false), (334.0, 196.0, 0.12, 2.5, false)] { if reste || !parti { etiquette(l, x, y, a, t - d); } }
}
/// Et sur la mouette.
fn saisie_mouette(m: &Monde, l: &Lumiere) { if let (Some(t), Some(g)) = (m.effet(Effet::Saisie), m.objets.get(&Objet::Goeland)) { etiquette(l, g.x + 1.0, g.y - 1.0, 0.1, t - 3.1); } }
fn huissier(m: &Monde, l: &Lumiere, a: &Acteur) {
    let marche = !a.arrive() && a.y < 216.0; let f = if a.gauche || m.phare.panne == Some(Panne::Saisi) { -1.0 } else { 1.0 }; let charge = m.phare.panne == Some(Panne::Saisi);
    let b = if charge { vec2(1.0, -46.0) } else if m.effet(Effet::Saisie).is_some_and(|t| t < 3.4) { vec2(9.0, -30.0 + (m.t * 9.0).sin() * 3.0) } else { vec2(5.0, -18.0) };
    let k = if charge { lisse(m.phare.depuis / 0.45) } else { 0.0 }; let w = if marche { (m.t * 20.0).sin().abs() * 0.8 } else { 0.0 };
    avec(en(a.x, a.y - w) * ech(f, 1.0), || figurant(l, Metier::Huissier, marche, m.t, b));
    if !charge { avec(en(a.x - f * 6.0, a.y - 9.0) * ech(0.9, 0.9), || crate::visiteurs::valise(l)); return; }
    // Le phare sur l'épaule, la maison sur le phare, et la tente par-dessus. Il a l'habitude.
    let tangue = (m.t * 10.0).sin() * if marche { 0.018 } else { 0.0 };
    avec(en(a.x, a.y - w - 49.0) * rot(tangue + (1.0 - k) * 1.5708), || {
        avec(rot(-1.5708) * en(0.0, -52.0), || { fut(m, l, 0, 6); porte(l); lanterne(m, l, 0.0); });
        avec(en(26.0, -12.0) * en(-334.0, -sol(334.0) - 1.5), || crate::decor::maison_seule(m, l));
        avec(en(-18.0, -14.0), || { for (i, c) in [0xf79a4c, 0xffe6c4, 0xf79a4c, 0xffe6c4, 0xf79a4c].into_iter().enumerate() { rect(-17.0 + i as f32 * 7.0, -5.0, 7.0, 10.0, P::V(-5.0, l.c(c), 5.0, l.o(c))); } ovale(18.0, 0.0, 2.4, 5.0, l.o(0xb8623c)); rond(18.0, 0.0, 1.6, l.c(0xffe6c4)); for x in [-9.0, 9.0] { ligne(x, -5.2, x, 5.2, 1.0, l.o(0x8a5c40)); } });
        etiquette(l, 2.0, 0.0, 0.05, 1.0); etiquette(l, 24.0, -20.0, -0.1, 1.0);
    });
}

// -------------------------------------------------------------- Le tournage
/// L'équipe était là depuis le début, juste devant l'image.
fn plateau(m: &Monde, l: &Lumiere, v: &Vue) {
    let Some(t) = m.effet(Effet::Tournage) else { return }; let k = lisse(t / 0.5);
    let n = |c: u32| mix(l.o(c), l.devant, 0.45);
    let bas = v.y1 + 74.0 * (1.0 - k);
    // La caméra, de dos, sur son pied.
    avec(en(196.0, bas), || {
        for x in [-15.0, 0.0, 15.0] { ligne(0.0, -30.0, x, 2.0, 2.2, n(0x3a3448)); }
        arrondi(-15.0, -52.0, 30.0, 20.0, 2.4, n(0x4a4860)); arrondi(-12.0, -49.0, 12.0, 9.0, 1.0, mix(l.c(0x9cd0e8), WHITE, 0.2)); avec(en(-6.0, -40.0) * ech(0.07, 0.07), || { trace("M-9 0L-6 -86L6 -86L9 0Z", l.c(0xe0705c)); }); rond(7.0, -45.0, 1.4, if (m.t * 1.4).fract() < 0.6 && m.phare.panne.is_none() { hex(0xff5a4c) } else { n(0x6a4048) });
        for x in [-8.0, 8.0] { rond(x, -59.0, 8.0, n(0x34384a)); rond(x, -59.0, 5.4, n(0x59606e)); for i in 0..3 { let a = m.t * 2.0 + i as f32 * 2.09; rond(x + a.cos() * 3.2, -59.0 + a.sin() * 3.2, 1.3, n(0x2c2838)); } }
    });
    // Le réalisateur, son fauteuil et son mégaphone.
    avec(en(126.0, bas), || {
        for (a, b) in [(-15.0, 12.0), (12.0, -15.0)] { ligne(a, -22.0, b, 2.0, 2.4, n(0xb8825a)); } arrondi(-16.0, -46.0, 30.0, 17.0, 1.4, n(0xd8584c)); for x in [-15.0, 12.0] { ligne(x, -50.0, x, -20.0, 2.2, n(0xb8825a)); } avec(en(-1.0, -37.6) * ech(0.7, 0.7), || eclat(0.0, 0.0, 8.0, n(0xffe08a)));
        ovale(-1.0, -56.0, 8.4, 9.4, n(0xf0c0a0)); trace("M-11.500 -57C-13.500 -68 9 -71 9.500 -58C4 -61 -6 -61 -11.500 -57Z", n(0x4a3a58)); arrondi(-9.6, -51.0, 17.4, 5.0, 2.4, n(0xf0c060));
        let crie = matches!(m.bulle, Some((Some(Objet::Realisateur), _))); let a = if crie { -0.35 + (m.t * 13.0).sin() * 0.03 } else { 0.5 };
        courbe(vec2(9.0, -42.0), vec2(20.0, -40.0), vec2(17.0, -54.0 + if crie { 0.0 } else { 14.0 }), 6.0, 4.6, n(0x4a3a58));
        avec(en(15.0, -55.0 + if crie { 0.0 } else { 14.0 }) * rot(a), || { trace("M-4 -2.600L14 -9.500L14 9.500L-4 2.600Z", n(0xf4f0e8)); ovale(14.0, 0.0, 2.6, 9.6, n(0xd8d0c8)); ovale(14.4, 0.0, 1.4, 7.0, n(0x59606e)); });
    });
    // La perche, au-dessus de lui.
    let (px, py) = (m.heros.x + 12.0, m.heros.y - 74.0 + (m.t * 1.7).sin() * 1.4); let y0 = v.y0 - 30.0 * (1.0 - k);
    ligne(v.x1 + 4.0, y0 + 24.0, px, py - 6.0 - 60.0 * (1.0 - k), 1.5, n(0x59606e)); avec(en(px, py - 60.0 * (1.0 - k)), || { ovale(0.0, 0.0, 4.6, 8.0, n(0x74788e)); for i in 0..9 { let x = -4.0 + i as f32; ligne(x, 5.0 - (x * 0.4).powi(2), x * 1.2, 9.6 - (x * 0.4).powi(2), 0.7, n(0x8c90a4)); } });
}
/// Le machiniste, et le phare sous le bras.
fn machino(m: &Monde, l: &Lumiere, a: &Acteur) {
    let marche = !a.arrive(); let porte = m.phare.panne == Some(Panne::Carton) && m.phare.depuis > 0.9; let f = if a.gauche && !porte { -1.0 } else { 1.0 };
    avec(en(a.x, a.y - if marche { (m.t * 20.0).sin().abs() * 0.6 } else { 0.0 }) * ech(f, 1.0), || figurant(l, Metier::Machino, marche, m.t, if porte { vec2(-4.0, -22.0) } else { vec2(8.0, -26.0) }));
    if porte { avec(en(a.x - 4.0, a.y - 24.0) * rot(-1.2 + (m.t * 10.0).sin() * if marche { 0.02 } else { 0.0 }) * ech(0.9, 0.9) * en(0.0, -46.0), || dos(l)); }
}

// ----------------------------------------------------------------- La grue
/// Le point d'attache de la chaîne, et sa longueur.
fn fleche(a: &Acteur) -> Vec2 { vec2(a.x - 62.0, 38.0) }
/// La boule se balance un peu, recule beaucoup trop, et arrive.
pub const CHOC: f32 = 2.9;
fn balance(m: &Monde) -> f32 {
    let Some(t) = m.effet(Effet::Boulet) else { return (m.t * 1.6).sin() * 0.06 };
    if t < 1.9 { 1.25 * lisse(t / 1.6) } else if t < 2.3 { 1.25 } else if t < CHOC { let k = (t - 2.3) / (CHOC - 2.3); 1.25 - 1.6 * k * k } else { let q = t - CHOC; -0.35 - 0.35 * (q * 2.4).sin() * (-q * 0.5).exp() + 0.35 * (1.0 - (-q * 0.8).exp()) }
}
fn grue(m: &Monde, l: &Lumiere, a: &Acteur) {
    let y = 224.0 + (m.t * 1.7).sin() * 1.0; let j = l.c(0xf0b030); let o = l.o(0xc88a24); let p = fleche(a); let x = a.x;
    let f = p + vec2(balance(m).sin(), balance(m).cos()) * 74.0;
    // Le mât et la flèche, en treillis.
    let treillis = |a: Vec2, b: Vec2, w: f32, n: i32| { let d = (b - a).normalize(); let u = vec2(-d.y, d.x) * w; ligne(a.x + u.x, a.y + u.y, b.x + u.x, b.y + u.y, 1.7, j); ligne(a.x - u.x, a.y - u.y, b.x - u.x, b.y - u.y, 1.7, o); for i in 0..n { let (p, q) = (a.lerp(b, i as f32 / n as f32), a.lerp(b, (i + 1) as f32 / n as f32)); let s = if i % 2 == 0 { 1.0 } else { -1.0 }; ligne(p.x + u.x * s, p.y + u.y * s, q.x - u.x * s, q.y - u.y * s, 0.9, o); } };
    let tete = vec2(x + 14.0, 58.0); ligne(tete.x, tete.y - 16.0, p.x + 12.0, p.y + 1.0, 0.7, l.o(0x59606e)); ligne(tete.x, tete.y - 16.0, x + 42.0, 66.0, 0.7, l.o(0x59606e));
    treillis(vec2(x + 14.0, y - 14.0), vec2(x + 14.0, tete.y - 16.0), 4.0, 11); treillis(vec2(x + 18.0, tete.y), p, 2.8, 9); treillis(vec2(x + 14.0, tete.y), vec2(x + 42.0, 68.0), 2.6, 3); arrondi(x + 34.0, 66.0, 14.0, 13.0, 1.0, l.o(0x6a6478));
    chainette(l, p, f - (f - p).normalize() * 10.0, 0.0);
    rond(f.x, f.y, 12.0, P::V(f.y - 12.0, l.o(0x6a6c80), f.y + 12.0, l.o(0x20202c))); ovale(f.x - 4.0, f.y - 5.0, 3.6, 2.4, alpha(WHITE, 0.5));
    // La cabine, et lui dedans.
    avec(en(x - 8.0, y - 8.0) * ech(-0.84, 0.84), || figurant(l, Metier::Grutier, false, m.t, if m.effet(Effet::Boulet).is_some_and(|t| t < 4.0) { vec2(8.0, -30.0 + (m.t * 8.0).sin() * 3.0) } else { vec2(9.0, -34.0) }));
    avec(en(x, y - 6.0), || { trace("M-46 -3L48 -3L42 14L-40 14Z", P::V(-3.0, l.c(0x5c84a4), 14.0, l.o(0x40607c))); rect(-46.0, -5.0, 94.0, 3.4, l.c(0xe8e0d0)); for i in 0..5 { let x = -36.0 + i as f32 * 18.0; rond(x, 5.0, 4.0, l.o(0x34303c)); rond(x, 5.0, 2.0, l.o(0x59606e)); } });
    ecume(m, l, x, y + 7.0, 104.0);
}
/// Une ampoule toute neuve.
pub fn ampoule(l: &Lumiere) { trace("M-2.400 3C-2.600 1 -5 0 -5 -3C-5 -9 5 -9 5 -3C5 0 2.600 1 2.400 3Z", l.pres(0.5).c(0xfff4c0)); ovale(-1.8, -4.6, 1.1, 1.8, WHITE); rect(-2.2, 3.0, 4.4, 3.2, l.o(0x8a94a4)); for y in [3.8, 5.2] { ligne(-2.4, y, 2.4, y, 0.5, l.o(0x59606e)); } }

// ----------------------------------------------------------- Le chat géant
/// De combien il a déjà poussé : trois petites poussées, de plus en plus franches.
pub fn poussee(t: f32) -> f32 { 0.055 * lisse((t - 0.7) / 0.7) + 0.075 * lisse((t - 3.0) / 0.8) + 0.13 * lisse((t - 5.5) / 1.1) }
/// Il pousse, ou il fait semblant de rien.
fn pousse(t: f32) -> f32 { let f = |a: f32, b: f32| lisse((t - a) / 0.4) * (1.0 - lisse((t - b) / 0.4)); f(0.2, 1.6).max(f(2.5, 4.0)).max(f(5.0, 7.0)) }
fn chat(m: &Monde, l: &Lumiere, a: &Acteur) {
    let t = m.effet(Effet::Chat); let (r, s, b) = (l.c(0xf0a458), l.o(0xd07c3c), l.c(0xfff3de)); let fourbe = t.map_or(1.0, |t| if t > 6.8 { 1.0 } else { pousse(t) });
    let y = a.y + (m.t * 1.2).sin() * 0.8;
    coupe(216.0, || avec(en(a.x, y), || {
        // La queue, le corps, le poitrail.
        let q = (m.t * 1.5).sin(); let v: Vec<(Vec2, f32)> = (0..=14).map(|i| { let k = i as f32 / 14.0; (vec2(46.0 + k * 20.0 + (k * 4.0 + q).sin() * 7.0, 96.0 - k * 92.0), 13.0 - 4.0 * k) }).collect(); ruban(&v, s); for i in [4, 7, 10, 13] { let (p, e) = v[i]; ligne(p.x - e * 0.4, p.y, p.x + e * 0.4, p.y + 0.8, 3.0, l.o(0xa85c2c)); }
        trace("M-34 110C-44 60 -30 18 0 16C34 18 52 60 46 110Z", P::H(-40.0, r, 48.0, s)); trace("M-20 110C-26 70 -16 34 -2 32C12 34 18 70 12 110Z", b);
        for (y, w) in [(50.0f32, 12.0), (66.0, 14.0), (82.0, 14.0)] { courbe(vec2(44.0 - (66.0 - y).abs() * 0.1, y), vec2(36.0, y + 3.0), vec2(40.0 - w, y + 1.0), 4.0, 0.6, l.o(0xa85c2c)); }
        // Les oreilles et la tête.
        for (d, c) in [(-1.0, r), (1.0, s)] { avec(ech(d, 1.0), || { trace("M34 -8L36 -42L8 -26Z", c); trace("M30 -14L32 -34L15 -25Z", l.c(0xf4b0a4)); }); }
        ovale(0.0, 0.0, 38.0, 29.0, P::H(-38.0, r, 38.0, mix(r, s, 0.8)));
        for (x, h) in [(-9.0, 9.0), (0.0, 12.0), (9.0, 9.0)] { trace_rayure(x, -28.0 + x.abs() * 0.14, h, l.o(0xa85c2c)); }
        for d in [-1.0, 1.0] { for y in [2.0, 9.0] { courbe(vec2(d * 37.0, y - 2.0), vec2(d * 30.0, y), vec2(d * 25.0, y - 1.0), 3.0, 0.4, l.o(0xa85c2c)); } }
        // Les yeux ne quittent pas le gardien. Sauf quand il crie.
        let ferme = (m.t * 0.23).fract() < 0.03; let p = if fourbe > 0.5 { vec2(-2.6, 2.4) } else { vec2(3.0, -3.6) };
        for x in [-15.0, 15.0] {
            if ferme { courbe(vec2(x - 8.0, -3.0), vec2(x, 2.0), vec2(x + 8.0, -3.0), 1.4, 1.4, l.o(0x59303c)); continue; }
            ovale(x, -3.0, 9.6, 9.0, l.o(0x59303c)); ovale(x, -3.0, 8.4, 7.8, l.pres(0.7).c(0xd4e884)); ovale(x + p.x, -3.0 + p.y, 3.4 + 1.6 * fourbe, 5.6, l.o(0x20202c)); rond(x + p.x - 1.2, -5.6 + p.y, 1.5, WHITE);
            // La paupière, à moitié baissée.
            if fourbe > 0.5 { avec(en(x, -3.0), || forme(&(0..=10).map(|i| { let a = 3.1416 + i as f32 / 10.0 * 3.1416; vec2(a.cos() * 9.8, a.sin() * 9.2) }).chain([vec2(9.8, -1.6), vec2(-9.8, -1.6)]).collect::<Vec<_>>(), r)); ligne(x - 9.6, -4.6, x + 9.6, -4.6, 1.0, l.o(0x59303c)); }
        }
        for d in [-1.0, 1.0] { ovale(d * 6.4, 13.0, 8.4, 6.0, b); } trace("M-4 6.400C-2 5.400 2 5.400 4 6.400L0 10.800Z", l.c(0xf08c8c)); for d in [-1.0, 1.0] { courbe(vec2(0.0, 10.6), vec2(d * 1.6, 15.4), vec2(d * 7.0, 13.6), 1.0, 0.7, l.o(0x59303c)); for y in [10.0, 14.0, 18.0] { courbe(vec2(d * 13.0, y), vec2(d * 28.0, y - 3.0), vec2(d * 46.0, y - 4.0 + (y - 14.0) * 1.2 + (m.t * 2.0).sin()), 0.6, 0.3, alpha(l.c(0xffffff), 0.9)); } }
    }));
    ecume(m, l, a.x + 4.0, 216.0, 100.0);
}
/// Une rayure du front, large en haut.
fn trace_rayure(x: f32, y: f32, h: f32, c: Color) { ruban(&[(vec2(x, y), 5.0), (vec2(x * 0.9, y + h * 0.6), 3.4), (vec2(x * 0.8, y + h), 0.4)], c); }
/// La patte passe devant le phare.
fn patte(m: &Monde, l: &Lumiere) {
    let (Some(t), Some(a)) = (m.effet(Effet::Chat), m.objets.get(&Objet::ChatGeant)) else { return };
    let e = vec2(a.x - 22.0, a.y + 38.0); let tombe = m.phare.panne.is_some();
    // Après, il se lèche la patte. C'était très bien.
    let h = if tombe && t > 7.6 { vec2(a.x - 12.0, a.y + 20.0 + (m.t * 5.0).sin() * 3.0) } else { let c = if tombe { vec2(300.0, 140.0) } else { crate::decor::pivot(m).transform_point2(vec2(PHARE_X + tour(44.0) + 5.0, GALERIE_Y + 44.0)) }; vec2(338.0, 178.0).lerp(c, pousse(t)) };
    let k = if tombe && t > 7.6 { 1.0 } else { pousse(t).max(0.25) }; if k < 0.05 { return; }
    courbe(e, (e + h) * 0.5 + vec2(6.0, 9.0), h, 19.0, 15.0, l.o(0xd07c3c)); courbe(e + vec2(0.0, -1.6), (e + h) * 0.5 + vec2(6.0, 6.4), h + vec2(0.0, -1.0), 14.0, 11.0, l.c(0xf0a458));
    for q in [0.4, 0.62] { let p = e.lerp(h, q) + vec2(3.0, 4.0 * (1.0 - (q - 0.5).abs())); ligne(p.x - 1.0, p.y - 8.0, p.x + 2.0, p.y + 6.0, 3.0, l.o(0xa85c2c)); }
    ovale(h.x, h.y, 9.6, 8.6, l.c(0xfff3de)); for y in [-3.4, 0.6, 4.4] { courbe(vec2(h.x - 9.4, h.y + y), vec2(h.x - 6.0, h.y + y + 0.6), vec2(h.x - 3.6, h.y + y), 0.8, 0.5, l.o(0xc8a890)); }
}

// ------------------------------------------------------------- Le concours
/// La médaille du plus beau phare.
pub fn medaille(l: &Lumiere) { trace("M-3.600 -11L-0.600 -11L1.600 -3L-1.600 -3Z", l.c(0x5c84c8)); trace("M3.600 -11L0.600 -11L-1.600 -3L1.600 -3Z", l.c(0xe8604c)); rond(0.0, 0.6, 4.6, l.o(0xd89a2c)); rond(-0.2, 0.3, 3.9, l.pres(0.5).c(0xffd23c)); avec(ech(0.4, 0.4), || eclat(-0.4, 0.6, 7.0, l.pres(0.5).c(0xfff6c8))); }

pub fn objet(m: &Monde, l: &Lumiere, o: Objet, a: &Acteur) {
    match o {
        Objet::Bouchon => {
            let (hx, hy) = (m.heros.x + if m.heros.gauche { -11.0 } else { 11.0 }, m.heros.y - 21.0);
            if m.heros.pose == Pose::Tire || !a.arrive() { chainette(l, vec2(hx, hy), vec2(a.x, a.y - 8.0), if a.arrive() { 0.0 } else { 8.0 }); }
            if a.y < 236.0 { avec(en(a.x, a.y) * ech(0.85, 0.85), || bouchon(l)); } else { ecume(m, l, a.x, 238.0, 22.0 + (m.t * 9.0).sin() * 4.0); }
        }
        Objet::CaisseFusees => avec(en(a.x, a.y - 4.6), || caisse_de_fusees(l)),
        Objet::TeteTortue => tete_de_tortue(m, l, a), Objet::Dominos => dominos(m, l, a), Objet::Huissier => huissier(m, l, a), Objet::Machino => machino(m, l, a), Objet::Grue => grue(m, l, a), Objet::ChatGeant => chat(m, l, a),
        Objet::AmpouleNeuve => avec(en(a.x, a.y) * rot(m.t * 7.0), || ampoule(l)), Objet::Medaille => avec(en(a.x, a.y), || medaille(l)),
        _ => {}
    }
}
/// Sur l'île, avant le premier plan.
pub fn sur_l_ile(m: &Monde, l: &Lumiere) { nageoires(m, l); saisie_mouette(m, l); }
/// Devant tout le monde.
pub fn devant(m: &Monde, l: &Lumiere, v: &Vue) {
    if let Some(t) = m.effet(Effet::Fusees) { fusees(m, t); }
    ballon(m, l); patte(m, l); plateau(m, l, v);
}
