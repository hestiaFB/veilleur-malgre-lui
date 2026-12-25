//! Trois réparations de fortune : l'essuie-glace, la cale en carton, le vélo.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

// ------------------------------------------------------------------ L'essuie-glace

/// L'angle du balai. Au repos il est couché ; au premier appui il va et vient ; au second il s'emballe.
fn balai(m: &Monde) -> f32 {
    let repos = -1.12;
    if let Some(q) = m.gag(Gag::Emballe) { let f = 1.0 - lisse((q - 3.2) / 0.8); return repos * (1.0 - f) + f * -1.12 * (q * 23.0).cos(); }
    if let Some(q) = m.gag(Gag::Balade) { let f = 1.0 - lisse((q - 6.6) / 0.6); let v = q * 2.2 + q * q * 0.32; return repos * (1.0 - f) + f * -1.12 * v.cos(); }
    if let Some(q) = m.gag(Gag::Balaie) { return -1.12 * (q * 3.4).cos(); }
    repos
}
const PIED: Vec2 = vec2(0.0, -1.4); const LONG: f32 = 15.5;
/// Dans le repère de la galerie.
pub fn sur_le_phare(m: &Monde, l: &Lumiere) {
    let Some(q) = m.gag(Gag::EssuiePose) else { return }; if q < 0.7 { return; }
    let a = balai(m); let u = vec2(a.sin(), -a.cos()); let n = vec2(-u.y, u.x); let b = PIED + u * LONG;
    // Un peu d'eau suit le balai.
    if m.gag(Gag::Balaie).is_some() || m.gag(Gag::Emballe).is_some() { for i in 0..5 { let k = (m.t * 2.0 + i as f32 / 5.0).fract(); let p = PIED + u * (4.0 + 11.0 * hasard(i)); rond(p.x + n.x * k * 5.0, p.y + k * k * 9.0, 0.7, alpha(l.c(0xdaf2fc), 1.0 - k)); } }
    trait_(PIED, PIED + u * 9.0, 1.5, l.o(0x2c2838)); trait_(PIED + u * 5.0, b, 1.0, l.o(0x2c2838)); trait_(PIED + u * 4.6 + n * 0.9, b + n * 0.9, 0.8, l.o(0x59606e));
    rond(PIED.x, PIED.y, 2.0, l.o(0x59606e)); rond(PIED.x - 0.5, PIED.y - 0.5, 0.7, l.c(0xc8d0dc));
}
/// La mouette, assise au bout du balai : son décalage.
pub fn ballade(m: &Monde) -> Vec2 { if m.gag(Gag::Balade).is_none() { return Vec2::ZERO; } let a = balai(m); let r = 1.12f32; vec2(a.sin() + r.sin(), -a.cos() + r.cos()) * LONG }
/// Tout ce que la vitre avait sur elle, sur lui. Dans le repère de la tête.
pub fn crasse(m: &Monde, l: &Lumiere) {
    let Some(q) = m.gag(Gag::Crasse).filter(|q| *q > 0.45) else { return }; let k = lisse((q - 0.45) / 0.1); let c = teinte(m, l);
    for (x, y, r) in [(2.0, -1.4, 4.2), (-1.6, -3.4, 3.4), (3.6, 2.0, 3.0), (-2.0, 1.4, 3.0)] { rond(x, y, r * k, c); }
    for (i, (x, h)) in [(-3.0, 5.0), (0.6, 7.0), (4.2, 4.4)].into_iter().enumerate() { let g = h * lisse((q - 0.6 - i as f32 * 0.3) / 1.6); trait_(vec2(x, 1.0), vec2(x, 2.0 + g), 1.7, c); rond(x, 2.0 + g, 1.1, c); }
    // Deux yeux, au milieu.
    let p = if (m.t * 0.9).fract() < 0.1 { 0.15 } else { 1.0 }; for x in [0.6, 3.8] { ovale(x, -1.0, 1.4, 1.4 * p, WHITE); if p > 0.5 { rond(x + 0.4, -0.9, 0.6, l.o(0x2a2436)); } }
}
fn teinte(m: &Monde, l: &Lumiere) -> Color { l.c(match m.phare.salete { Salete::Fiente => 0xf4f0dc, Salete::Pizza => 0xf4b440, Salete::Encre => 0x4a3470, Salete::Poisson => 0x9cc8dc, Salete::Algues => 0x5c8850, Salete::Insectes => 0x6a6048 }) }
/// Le paquet quitte la vitre et lui arrive dessus.
fn paquet(m: &Monde, l: &Lumiere) {
    let Some(q) = m.gag(Gag::Crasse).filter(|q| *q < 0.45) else { return }; let k = q / 0.45; let h = &m.heros;
    let (a, b) = (vec2(PHARE_X + 4.0, GALERIE_Y - 9.0), vec2(h.x + 2.0, h.y - 28.0)); let p = a.lerp(b, k) - vec2(0.0, (k * 3.14).sin() * 5.0); let c = teinte(m, l);
    for i in 0..7 { let d = Vec2::from_angle(i as f32 * 0.9 + q * 9.0) * (1.6 + hasard(i) * 2.2); rond(p.x + d.x, p.y + d.y, 2.2 - i as f32 * 0.15, c); }
}

// ------------------------------------------------------------------ La cale en carton

/// Ce que les cales font à sa pente. Trop épais : il penche de l'autre côté.
pub fn pente(m: &Monde) -> f32 {
    let Some(q) = m.gag(Gag::CaleTrop) else { return 0.0 };
    // Une cale de l'autre côté, puis encore une ici, puis encore une là-bas.
    let v = |t0: f32, a: f32, b: f32| a + (b - a) * { let k = ((q - t0) / 0.55).clamp(0.0, 1.0); lisse(k) + (k * 3.14).sin() * 0.16 };
    if q < 3.2 { v(0.0, 0.0, 0.13) } else if q < 6.6 { v(3.2, 0.13, -0.11) } else { v(6.6, -0.11, 0.0) }
}
/// Le phare se remet droit d'un coup.
pub fn redresse(m: &Monde) -> Option<f32> { let q = m.gag(Gag::Cale).or(m.gag(Gag::CaleTrop)).filter(|q| *q < 1.0)?; let k = (q / 0.3).min(1.0); Some(-0.24 * (1.0 - lisse(k)) + 0.03 * (q * 16.0).sin() * (-q * 5.0).exp() * lisse(k)) }
/// De combien il est perché.
pub fn hauteur(m: &Monde) -> f32 { m.gag(Gag::CaleTrop).map_or(0.0, |q| { let v = |t: f32| lisse((q - t) / 0.4); -(2.0 * v(0.0) + 5.0 * v(3.2) + 8.0 * v(6.6)) * (1.0 - lisse((q - 24.0) / 3.0)) }) }
fn carton(l: &Lumiere, x: f32, y: f32, w: f32, h: f32, i: i32) { rect(x, y, w, h, l.c([0xd8a870, 0xcc9a62, 0xe0b47c][i.rem_euclid(3) as usize])); rect(x, y + h - 0.5, w, 0.5, l.o(0x94683c)); for j in 0..(w / 2.4) as i32 { ligne(x + 1.2 + j as f32 * 2.4, y + 0.5, x + 2.0 + j as f32 * 2.4, y + h - 0.6, 0.35, l.o(0xa87c4c)); } }
/// Sous le pied du phare : un carton plié, ou deux piles.
fn cales(m: &Monde, l: &Lumiere) {
    let bas = GALERIE_Y + 113.0;
    if let Some(q) = m.gag(Gag::Cale) { let k = lisse(q / 0.35); let f = 1.0 - lisse((q - 40.0) / 3.0); if f > 0.0 { for i in 0..2 { carton(l, PHARE_X - 27.0 + 7.0 * k + i as f32, bas + 1.0 - (i + 1) as f32 * 1.7 * f, 11.0, 1.7 * f, i); } } }
    if let Some(q) = m.gag(Gag::CaleTrop) {
        let h = -hauteur(m); let n = (h / 2.2).ceil() as i32; let e = if n > 0 { h / n as f32 } else { 0.0 };
        for d in [-1.0, 1.0] { for i in 0..n { let r = (hasard(i * 7 + if d > 0.0 { 3 } else { 0 }) - 0.5) * 3.0; carton(l, PHARE_X + d * 12.0 - 6.5 + r, bas + 1.4 - (i + 1) as f32 * e, 13.0, e + 0.2, i + if d > 0.0 { 1 } else { 0 }); } }
        let _ = q;
    }
}
/// Il plie le carton en deux, en quatre. Dans le repère de ses mains.
pub fn pliage(m: &Monde, l: &Lumiere, mains: [Vec2; 2]) {
    let Some(q) = m.gag(Gag::Pliage) else { return }; if q > 2.6 { return; }
    let o = (mains[0] + mains[1]) * 0.5 + vec2(1.0, -1.0); let k = (q / 0.65) as i32; let u = (q / 0.65).fract();
    let (w, h, e) = match k { 0 => (15.0, 12.0, 0.8), 1 => (15.0 - 7.5 * lisse(u * 2.0), 12.0, 1.4), 2 => (7.5, 12.0 - 6.0 * lisse(u * 2.0), 2.2), _ => (7.5, 6.0, 3.0) };
    avec(en(o.x, o.y) * rot(0.08), || { rect(-w / 2.0 + e * 0.5, -h + e * 0.5, w, h, l.o(0x94683c)); rect(-w / 2.0, -h, w, h, l.c(0xd8a870)); if k == 0 { ligne(0.0, -h, 0.0, 0.0, 0.5, l.o(0xa87c4c)); } ligne(-w / 2.0, -h * 0.5, w / 2.0, -h * 0.5, 0.4, l.o(0xa87c4c)); arrondi(-w / 2.0 + 1.2, -h + 1.4, 3.0, 2.0, 0.4, l.c(0xe8604c)); });
}

// ------------------------------------------------------------------ Le vélo

/// La selle, le pédalier, le guidon : dans son repère quand il pédale, autour de ses pieds.
pub const SELLE: Vec2 = vec2(-3.0, -15.6); pub const PEDALIER: Vec2 = vec2(2.4, -5.4); pub const GUIDON: Vec2 = vec2(9.4, -19.4);
pub const VELO: Vec2 = vec2(331.0, 205.0); const E: f32 = 1.14;
/// À quel tour en est le pédalier, et à quelle vitesse il va (0 à 1).
pub fn pedale(m: &Monde) -> (f32, f32) {
    if let Some(q) = m.gag(Gag::VeloMouette) { let v = lisse(q / 1.5) * (1.0 - lisse((q - 8.6) / 0.8)); return (q * 26.0 * (0.4 + 0.6 * lisse(q / 1.5)), v); }
    let Some(q) = m.gag(Gag::Pedale) else { return (0.0, 0.0) };
    // Il part fort, il faiblit, il repart quand la mouette donne la cadence.
    let v = |q: f32| lisse(q / 0.9) * (1.0 - 0.72 * lisse((q - 2.2) / 1.2)) + 0.9 * lisse((q - 5.0) / 0.8);
    let mut a = 0.0; let n = 24; for i in 0..n { a += v(q * (i as f32 + 0.5) / n as f32) * q / n as f32; } (a * 11.0, v(q).min(1.0))
}
/// La lampe vit de ses jambes.
pub fn ma_lampe(m: &Monde) -> Option<f32> { if m.gag(Gag::Pedale).is_none() && m.gag(Gag::VeloMouette).is_none() { return None; } let v = pedale(m).1; Some((v * 1.15 + 0.1 * (m.t * 19.0).sin() * (1.0 - v)).clamp(0.0, 1.0)) }
/// Elle pédale si vite que le faisceau tourne comme une toupie.
pub fn toupie(m: &Monde) -> f32 { m.gag(Gag::VeloMouette).map_or(0.0, |q| { let q = q.min(9.4); 5.2 * (q - 1.0).max(0.0) }) }
fn velo(m: &Monde, l: &Lumiere) {
    let Some(q) = m.gag(Gag::Velo) else { return }; let k = lisse(q / 0.5); let (a, v) = pedale(m); let c = l.c(0x3f8f86); let o = l.o(0x2c2838); let t = m.t;
    // Le fil : de la roue arrière, enfin de ce qu'il en reste, jusqu'à la prise du phare.
    if q > 1.4 { let p = vec2(VELO.x - 12.0, VELO.y - 7.0); courbe(vec2(314.6, 199.0), vec2(316.0, 210.0), p, 1.3, 1.3, l.o(0x34304a)); if v > 0.1 { for i in 0..2 { let u = (t * 2.4 + i as f32 / 2.0).fract(); let z = p.lerp(vec2(316.0, 208.0), u).lerp(vec2(316.0, 208.0).lerp(vec2(314.6, 199.0), u), u); lueur(z.x, z.y, 9.0, 9.0, hex(0xffe070), v); rond(z.x, z.y, 1.0, hex(0xfff4b0)); } } }
    avec(en(VELO.x, VELO.y - 26.0 * (1.0 - k)) * ech(E, E) * rot((t * 31.0).sin() * 0.012 * v), || {
        ovale(0.0, 0.6, 15.0, 1.4, alpha(l.o(0x4c5040), 0.4 * k));
        // Pas de roues : deux moyeux posés sur des bûches.
        let (ar, av) = (vec2(-10.0, -6.0), vec2(12.0, -6.0));
        for p in [ar, av] { arrondi(p.x - 3.6, -5.0, 7.2, 5.6, 1.4, l.c(0xb07c54)); ovale(p.x, -2.2, 2.0, 2.2, l.c(0xe0b888)); }
        // La dynamo, et sa courroie.
        rond(ar.x, ar.y, 2.6, l.o(0x59606e)); rond(ar.x, ar.y, 1.2, l.c(0xc8d0dc)); for s in [-1.0, 1.0] { ligne(ar.x, ar.y + s * 1.8, PEDALIER.x, PEDALIER.y + s * 2.4, 0.5, o); }
        let tube = |a: Vec2, b: Vec2| trait_(a, b, 1.4, c); let (sl, gu) = (SELLE + vec2(0.4, 1.6), vec2(8.4, -15.6));
        tube(ar, PEDALIER); tube(ar, sl + vec2(0.6, 3.0)); tube(sl, PEDALIER); tube(sl + vec2(0.8, 3.0), gu); tube(PEDALIER, gu); tube(gu + vec2(-0.4, -2.0), av);
        trait_(gu, GUIDON + vec2(0.4, 1.4), 1.1, l.o(0x59606e)); trait_(GUIDON + vec2(-1.0, 1.2), GUIDON + vec2(2.0, 1.8), 1.8, o); arrondi(SELLE.x - 3.4, SELLE.y + 0.4, 7.0, 1.7, 0.8, o);
        // Le porte-bagages.
        ligne(-11.4, -13.4, -3.6, -13.4, 1.0, l.o(0x59606e)); ligne(-10.4, -13.4, ar.x, ar.y, 0.7, l.o(0x59606e));
        rond(PEDALIER.x, PEDALIER.y, 2.6, l.o(0x59606e)); let u = Vec2::from_angle(a) * 3.4; trait_(PEDALIER - u, PEDALIER + u, 1.0, l.c(0xc8d0dc)); for s in [-1.0, 1.0] { let p = PEDALIER + u * s; arrondi(p.x - 1.6, p.y - 0.5, 3.2, 1.1, 0.4, o); }
    });
}
/// Où sont ses deux pieds, sur les pédales.
pub fn pieds(m: &Monde) -> [Vec2; 2] { let u = Vec2::from_angle(pedale(m).0) * 3.4; [PEDALIER - u + vec2(-1.0, 0.0), PEDALIER + u + vec2(-1.0, 0.0)] }
/// Elle a pris la selle. Ses pattes, on ne les voit plus.
fn mouette_a_velo(m: &Monde, l: &Lumiere) {
    if m.gag(Gag::VeloMouette).is_none() { return; } let (a, v) = pedale(m); let s = (a * 2.0).sin();
    avec(en(VELO.x + SELLE.x * E, VELO.y + SELLE.y * E + 1.4 + s * 0.5 * v) * ech(1.25, 1.25), || {
        for i in 0..2 { let u = Vec2::from_angle(a + i as f32 * 3.14); let p = (PEDALIER - SELLE) * (E / 1.25) + u * 3.0; courbe(vec2(0.0, -2.0), vec2(4.0, 1.0), p, 0.9, 0.7, l.c(0xf7a03c)); }
        avec(rot(0.14), || {
            trace("M-7.600 -4C-5 -8.600 0 -10 3 -8.400C5.400 -6.600 4.400 -2.600 1 -1.600C-2 -0.900 -5 -2 -7.600 -4Z", l.c(0xffffff)); trace("M-8.400 -4.200C-6 -7.600 -2 -8.200 1.600 -6.800C0.600 -4 -3 -2.800 -8.400 -4.200Z", l.o(0xc4ccd8));
            avec(en(4.0, -8.6) * rot(0.1 + s * 0.06), || { rond(0.6, -2.4, 3.1, l.c(0xffffff)); trait_(vec2(-0.8, 1.0), vec2(0.5, -1.6), 4.0, l.c(0xffffff)); trace("M3.200 -3L8.600 -1.700L8.200 -0.800L3.200 -0.900Z", l.c(0xf7a03c)); rond(1.9, -2.8, 0.7, l.o(0x2a2436)); ligne(0.8, -4.0, 3.0, -3.3, 0.6, l.o(0x2a2436)); });
        });
        if v > 0.6 { for i in 0..4 { let k = (m.t * 3.0 + i as f32 / 4.0).fract(); ligne(-10.0 - k * 9.0, -9.0 + i as f32 * 3.4, -15.0 - k * 9.0, -9.0 + i as f32 * 3.4, 0.6, alpha(l.c(0xffffff), 0.7 * (1.0 - k))); } }
    });
}
pub fn mouette_occupee(m: &Monde) -> bool { m.gag(Gag::VeloMouette).is_some() }

// ------------------------------------------------------------------ Où ça se dessine

/// Sur l'île, sous le gardien.
pub fn dessous(m: &Monde, l: &Lumiere) { velo(m, l); cales(m, l); }
pub fn sur_l_ile(m: &Monde, l: &Lumiere) { mouette_a_velo(m, l); paquet(m, l); }
