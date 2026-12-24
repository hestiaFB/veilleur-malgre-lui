//! Les catastrophes de la fin : le bouchon, le phare gonflable, l'huissier, le tournage, la grue.
use crate::decor::{fut, lanterne, porte, tour, Vue};
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use crate::visiteurs::ecume;
use macroquad::prelude::*;

/// Toute l'île bouge : elle s'affaisse quand la mer s'en va, ou elle part à la nage.
pub fn ile(m: &Monde) -> Affine2 {
    if m.gag(Gag::Impact).is_some() { return crate::chutes::ile(m); }
    if let Some(t) = m.effet(Effet::Bouchon) { return en(160.0, 244.0) * rot(-0.035 * lisse((t - 3.2) / 0.5) * (1.0 - lisse(m.gag(Gag::Robinet).unwrap_or(0.0) / 3.0))) * en(-160.0, -244.0); }
    Affine2::IDENTITY
}

// --------------------------------------------------------------- Le bouchon
/// Un bouchon de baignoire, et son anneau.
pub fn bouchon(l: &Lumiere) {
    trace("M-9 -2.400L-7 3.400C-4 5.200 4 5.200 7 3.400L9 -2.400Z", l.o(0x34384a)); ovale(0.0, -2.4, 9.0, 3.0, l.o(0x59606e)); ovale(0.0, -2.8, 6.4, 1.8, l.o(0x747c8c));
    ligne(0.0, -3.0, 0.0, -5.6, 1.6, l.c(0xc8d2de)); for i in 0..12 { let (a, b) = (i as f32 * 0.5236, (i + 1) as f32 * 0.5236); trait_(vec2(a.cos() * 2.2, -7.4 + a.sin() * 2.2), vec2(b.cos() * 2.2, -7.4 + b.sin() * 2.2), 0.8, l.c(0xc8d2de)); }
}
/// Ce qui dépasse de la chaînette, au-dessus du bouchon.
pub const CHAINE: f32 = 11.0;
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

/// Celui qui pousse, qui porte et qui roule.
pub fn machiniste(l: &Lumiere, t: f32, bras: Vec2) { figurant(l, Metier::Machino, true, t, bras); }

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

// ------------------------------------------------------------- Le concours
/// La médaille du plus beau phare.
pub fn medaille(l: &Lumiere) { trace("M-3.600 -11L-0.600 -11L1.600 -3L-1.600 -3Z", l.c(0x5c84c8)); trace("M3.600 -11L0.600 -11L-1.600 -3L1.600 -3Z", l.c(0xe8604c)); rond(0.0, 0.6, 4.6, l.o(0xd89a2c)); rond(-0.2, 0.3, 3.9, l.pres(0.5).c(0xffd23c)); avec(ech(0.4, 0.4), || eclat(-0.4, 0.6, 7.0, l.pres(0.5).c(0xfff6c8))); }

pub fn objet(m: &Monde, l: &Lumiere, o: Objet, a: &Acteur) {
    match o {
        Objet::Bouchon => {
            // Le bout de sa chaînette. C'est elle qui a mordu à l'hameçon.
            if m.heros.pose == Pose::Tire { chainette(l, vec2(a.x, a.y - 8.0 - CHAINE), vec2(a.x, a.y - 8.0), 0.0); }
            if a.y < 236.0 { avec(en(a.x, a.y) * ech(0.85, 0.85), || bouchon(l)); } else { ecume(m, l, a.x, 238.0, 22.0 + (m.t * 9.0).sin() * 4.0); }
        }
        Objet::CaisseFusees => avec(en(a.x, a.y - 4.6), || caisse_de_fusees(l)),
        Objet::Dominos => crate::dominos::rangee(m, l, a), Objet::Huissier => huissier(m, l, a), Objet::Machino => machino(m, l, a), Objet::Grue => grue(m, l, a),
        Objet::AmpouleNeuve => avec(en(a.x, a.y) * rot(m.t * 7.0), || ampoule(l)), Objet::Medaille => avec(en(a.x, a.y), || medaille(l)),
        _ => {}
    }
}
/// Sur l'île, avant le premier plan.
pub fn sur_l_ile(m: &Monde, l: &Lumiere) { saisie_mouette(m, l); }
/// Devant tout le monde.
pub fn devant(m: &Monde, l: &Lumiere, v: &Vue) {
    if let Some(t) = m.effet(Effet::Fusees) { fusees(m, t); }
    crate::chutes::ballon(m, l); plateau(m, l, v);
}
