//! Ses pompes, avec du monde sur le dos. Chacun pèse, et ça se voit.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;
use std::f32::consts::PI;

/// La mouette se pose, le crabe grimpe, la tortue arrive, grimpe à son tour. Puis il s'écrase, et il explose.
const MOUETTE: f32 = 2.8; const CRABE: f32 = 6.2; const ENTRE: f32 = 7.4; const GRIMPE: f32 = 9.8; const TORTUE: f32 = 11.2; const PLAT: f32 = 12.9;
/// Jusqu'où il remonte : 1 bras tendus, 0 le menton par terre.
const POMPES: [(f32, f32); 25] = [(0.0, 1.0), (0.4, 0.25), (0.8, 1.0), (1.2, 0.25), (1.6, 1.0), (2.0, 0.25), (2.4, 1.0), (MOUETTE, 1.0), (2.96, 0.3), (3.3, 0.55), (3.8, 0.2), (4.5, 0.92), (5.1, 0.2), (5.8, 0.88), (CRABE, 0.88), (6.36, 0.18), (6.7, 0.36), (7.2, 0.12), (8.3, 0.72), (GRIMPE, 0.66), (10.5, 0.4), (TORTUE, 0.16), (12.2, 0.36), (12.7, 0.3), (PLAT, 0.0)];
fn film(m: &Monde) -> Option<f32> { m.gag(Gag::Poids) }
/// Combien pèse ce qu'il porte, de 0 à 1.
pub fn charge(m: &Monde) -> f32 { film(m).map_or(0.0, |q| 0.25 * lisse((q - MOUETTE) / 0.1) + 0.2 * lisse((q - CRABE) / 0.1) + 0.55 * lisse((q - GRIMPE) / 1.4)) }
/// La hauteur de ses épaules et de ses hanches.
pub fn hauteur(m: &Monde) -> Option<f32> {
    let q = film(m)?; let i = POMPES.iter().rposition(|p| p.0 <= q).unwrap_or(0); if i + 1 >= POMPES.len() { return Some(0.0); }
    let ((a, x), (b, y)) = (POMPES[i], POMPES[i + 1]); let k = ((q - a) / (b - a)).clamp(0.0, 1.0); let k = if b == PLAT { k * k } else { k * k * (3.0 - 2.0 * k) };
    Some(x + (y - x) * k + (m.t * 43.0).sin() * 0.05 * charge(m) * lisse((q - MOUETTE) / 0.3))
}
pub fn a_plat(m: &Monde) -> bool { film(m).is_some_and(|q| q >= PLAT) }
/// Il tape du plat de la main : il abandonne.
pub fn tape(m: &Monde) -> f32 { film(m).map_or(0.0, |q| if (13.9..15.4).contains(&q) { ((q - 13.9) * 4.0 * PI).sin().max(0.0) } else { 0.0 }) }
pub fn mouette_prise(m: &Monde) -> bool { film(m).is_some_and(|q| (MOUETTE - 0.8..SAUTE + 1.2).contains(&q)) }
/// Quand il se relève d'un coup, et que tout le monde décolle.
const SAUTE: f32 = 15.7;

/// La mouette, posée, sans rien de particulier. Elle regarde à droite.
pub fn posee(l: &Lumiere, t: f32, tete: f32, aile: f32) {
    for x in [-0.8, 1.0] { ligne(x, -2.0, x, 0.0, 0.5, l.c(0xf7a03c)); ligne(x - 0.6, 0.0, x + 1.2, 0.0, 0.6, l.c(0xf7a03c)); }
    trace("M-7.600 -4C-5 -8.600 0 -10 3 -8.400C5.400 -6.600 4.400 -2.600 1 -1.600C-2 -0.900 -5 -2 -7.600 -4Z", l.c(0xffffff));
    avec(en(0.6, -6.6) * rot(aile) * en(-0.6, 6.6), || { trace("M-8.400 -4.200C-6 -7.600 -2 -8.200 1.600 -6.800C0.600 -4 -3 -2.800 -8.400 -4.200Z", l.o(0xc4ccd8)); trait_(vec2(-8.2, -4.2), vec2(-6.0, -4.6), 0.9, l.o(0x4c5468)); });
    avec(en(3.0, -8.4) * rot(tete), || {
        rond(0.6, -2.4, 3.1, l.c(0xffffff)); trait_(vec2(0.0, 0.4), vec2(0.5, -1.6), 4.0, l.c(0xffffff)); trace("M3.200 -3L8.600 -1.700L8.200 -0.800L3.200 -0.900Z", l.c(0xf7a03c)); rond(7.0, -1.2, 0.4, l.c(0xe8604c));
        if (t * 0.37).fract() > 0.04 { rond(1.7, -3.0, 0.65, l.o(0x2a2436)); rond(1.9, -3.2, 0.2, WHITE); ligne(0.8, -4.0, 2.6, -3.6, 0.4, l.o(0x6a7080)); } else { ligne(1.1, -3.0, 2.3, -3.0, 0.4, l.o(0x2a2436)); }
    });
}
/// Une vraie tortue, avec le poids qui va avec. `rentre` : la tête dans la carapace.
fn tortue(l: &Lumiere, t: f32, marche: bool, rentre: f32) {
    let p = t * 7.0;
    for (i, x) in [-8.4, 7.6].into_iter().enumerate() { let s = if marche { (p + i as f32 * PI).sin() * 1.8 } else { 0.0 }; trait_(vec2(x, -4.0), vec2(x + s, -1.0), 4.6 * (1.0 - 0.6 * rentre), l.o(0x6c9c58)); }
    ligne(-13.0, -4.0, -16.0, -2.4, 1.5 * (1.0 - rentre), l.o(0x6c9c58));
    let c = vec2(17.6 - 8.0 * rentre, -9.6 + 2.0 * rentre + (t * 1.7).sin() * 0.5); courbe(vec2(9.0, -5.0), vec2(14.0, -5.0), c, 5.2, 4.2, l.c(0x8cbc70)); ovale(c.x + 0.6, c.y - 0.6, 3.7, 3.1, l.c(0x9ccc80));
    if rentre < 0.5 { rond(c.x + 2.0, c.y - 1.4, 0.8, l.o(0x2a2436)); ligne(c.x + 0.8, c.y - 2.7, c.x + 3.0, c.y - 2.3, 0.7, l.o(0x5c8c4c)); courbe(c + vec2(1.6, 1.0), c + vec2(2.8, 1.5), c + vec2(4.0, 0.7), 0.5, 0.4, l.o(0x5c8c4c)); }
    for (i, x) in [-5.0, 10.4].into_iter().enumerate() { let s = if marche { (p + 1.6 + i as f32 * PI).sin() * 1.8 } else { 0.0 }; trait_(vec2(x, -4.0), vec2(x + s, -0.8), 5.0 * (1.0 - 0.6 * rentre), l.c(0x8cbc70)); }
    trace("M-14 -3.400C-14.500 -20 13 -21 13.400 -3.400Z", l.c(0xb0885c)); trace("M2 -16.700C9 -16 13.300 -11 13.400 -3.400L4 -3.400C6 -8 5 -14 2 -16.700Z", l.o(0x94704a)); arrondi(-15.0, -4.8, 29.4, 2.4, 1.1, l.c(0xd8b078));
    for (x, y, r) in [(-7.6, -9.0, 3.0), (0.0, -12.0, 3.4), (7.0, -8.6, 2.8), (-1.0, -6.8, 1.9)] { ovale(x, y, r, r * 0.8, l.o(0x7c5c40)); ovale(x - 0.4, y - 0.4, r * 0.7, r * 0.52, l.c(0x9c7850)); }
}
fn crabe(l: &Lumiere, t: f32, marche: bool) { avec(ech(1.2, 1.2), || crate::visiteurs::crabe(l, t, marche)); }
fn choc(l: &Lumiere, p: Vec2, q: f32) { if (0.0..0.35).contains(&q) { let k = q / 0.35; for i in 0..6 { let u = Vec2::from_angle(-0.3 - i as f32 * 0.5); trait_(p + u * (4.0 + 8.0 * k), p + u * (7.0 + 11.0 * k), 0.9, alpha(l.c(0xfff6c8), 1.0 - k)); } } }

/// Tout ce monde, dans son repère à lui : il regarde vers les x positifs. `h` les hanches, `e` les épaules.
pub fn dessus(m: &Monde, l: &Lumiere, h: Vec2, e: Vec2) {
    let Some(q) = film(m) else { return }; let t = m.t; let k = 1.14; let ici = |x: f32, y: f32| vec2(-(x - m.heros.x) / k, (y - m.heros.y) / k); let pente = (e.y - h.y).atan2(e.x - h.x) * 0.7;
    // La tortue : elle marche, elle monte par les bottes, elle s'installe.
    let selle = h + vec2(-1.6, -3.6);
    if q > ENTRE {
        let (p, a) = if q < GRIMPE { (ici(362.0, sol(362.0)).lerp(vec2(-33.0, 0.4), (q - ENTRE) / (GRIMPE - ENTRE)), 0.0) } else { let u = lisse((q - GRIMPE) / (TORTUE - GRIMPE)); (vec2(-33.0, 0.4).lerp(selle, u) - vec2(0.0, (u * PI).sin() * 2.0), -0.42 * (u * PI).sin() + pente * u) };
        avec(en(p.x, p.y) * rot(a) * ech(1.05, 1.05), || tortue(l, t, q < TORTUE, lisse((q - PLAT - 0.6) / 0.4)));
        choc(l, selle + vec2(0.0, -4.0), q - TORTUE);
    }
    // La mouette, sur ses épaules. Elle se pousse quand la tortue s'installe.
    let place = e + vec2(-0.6, -4.2);
    if (MOUETTE - 0.8..MOUETTE).contains(&q) { let u = (q - MOUETTE + 0.8) / 0.8; let p = ici(PERCHOIR.0, PERCHOIR.1).lerp(place, u) - vec2(0.0, (u * PI).sin() * 10.0); avec(en(p.x, p.y), || crate::visiteurs::goeland(l, t)); }
    else if q >= MOUETTE { choc(l, place, q - MOUETTE); let saut = ((q - TORTUE) / 0.3).clamp(0.0, 1.0); let regarde = if (ENTRE + 0.5..GRIMPE + 0.8).contains(&q) { -1.0 } else { 1.0 }; avec(en(place.x, place.y - (saut * PI).sin() * 6.0) * ech(regarde, 1.0) * rot(pente * 0.6 * regarde), || posee(l, t, (t * 2.0).sin() * 0.1 + if q > PLAT { 0.35 } else { 0.0 }, 0.0)); }
    // Le crabe grimpe par la botte, court sur son dos, et finit sur sa casquette.
    let tete = e + vec2(4.8, if q > PLAT { -13.0 } else { -13.4 }); let part = CRABE - 1.5;
    if q > part { let u = ((q - part) / 1.5).min(1.0); let (p, marche) = if u < 0.5 { (ici(330.0, sol(330.0)).lerp(vec2(-15.0, -5.0), u * 2.0), true) } else if u < 0.8 { (vec2(-15.0, -5.0).lerp(h + vec2(0.0, -4.0), (u - 0.5) / 0.3), true) } else if u < 1.0 { let v = (u - 0.8) / 0.2; ((h + vec2(0.0, -4.0)).lerp(tete, v) - vec2(0.0, (v * PI).sin() * 13.0), false) } else { (tete, false) }; choc(l, tete, q - CRABE); avec(en(p.x, p.y), || crabe(l, t, marche)); }
    // Il sue, de plus en plus.
    let c = charge(m); if c > 0.2 && q < PLAT { for i in 0..5 { let u = (t * 1.7 + i as f32 / 5.0).fract(); let d = vec2(e.x + 9.0 + u * (3.0 + i as f32), e.y - 5.0 - 5.0 * u + 15.0 * u * u); if d.y < 0.6 { ovale(d.x, d.y, 0.8, 1.2, alpha(l.c(0x8cd0f4), (c * 1.6).min(1.0) * (1.0 - u * 0.6))); } } let w = lisse((q - CRABE) / 5.0); ovale(e.x + 9.0, 0.6, 8.0 * w, 1.2 * w, alpha(l.c(0x9cd8f4), 0.7)); }
}
/// La poussière quand il touche le sol. Puis tout le monde s'envole.
pub fn sur_l_ile(m: &Monde, l: &Lumiere) {
    let Some(q) = film(m) else { return }; let t = m.t; let h = &m.heros;
    let r = q - PLAT; if (0.0..1.1).contains(&r) { let k = r / 1.1; for i in 0..14 { let d = if i % 2 == 0 { -1.0 } else { 1.0 }; let u = hasard(i); rond(h.x + 2.0 + d * (8.0 + (26.0 + 20.0 * u) * (1.0 - (1.0 - k).powi(3))), h.y - 1.0 - 8.0 * u * k, (2.0 + 3.0 * u) * (1.0 - k), alpha(l.c(0xf0e4c8), 0.85 * (1.0 - k))); } }
    if r > 0.0 { let k = lisse(r / 0.12); for (x, y, a) in [(-16.0, 1.0, -0.3), (14.0, 1.2, 0.2), (2.0, 2.0, 0.1)] { let o = vec2(h.x + x, h.y + y); let u = Vec2::from_angle(a + if x < 0.0 { PI } else { 0.0 }); ruban(&[(o, 1.0), (o + u * 5.0 * k + vec2(0.0, 1.0), 0.8), (o + u * 11.0 * k, 0.2)], l.o(0x4c4238)); } }
    let r = q - SAUTE; if r <= 0.0 { return; }
    // Le crabe et la tortue finissent à l'eau. La mouette, elle, sait voler.
    for (i, (a, b, haut, d)) in [(vec2(h.x + 2.0, h.y - 14.0), vec2(394.0, 224.0), 96.0, 1.3f32), (vec2(h.x - 6.0, h.y - 26.0), vec2(414.0, 220.0), 74.0, 1.1)].into_iter().enumerate() {
        let u = r / d; if u < 1.0 { let p = a.lerp(b, u) - vec2(0.0, 4.0 * haut * u * (1.0 - u)); avec(en(p.x, p.y) * rot(t * 9.0) * en(0.0, if i == 0 { 9.0 } else { 3.0 }), || if i == 0 { tortue(l, t, false, 0.0) } else { crabe(l, t, true) }); }
        else { let v = (r - d) / 1.0; if v < 1.0 { let g = if i == 0 { 1.9 } else { 1.0 }; for j in 0..9 { let s = (j as f32 - 4.0) / 4.0; let p = b + vec2(s * 13.0 * v * g, -((v * PI).sin() * (20.0 - 11.0 * s.abs())) * g); ovale(p.x, p.y, 1.6 * g * (1.0 - v), 2.2 * g * (1.0 - v), l.c(0xf0faff)); } ovale(b.x, b.y + 1.0, (4.0 + 16.0 * v) * g, (1.0 + 2.4 * v) * g, alpha(l.c(0xffffff), 0.6 * (1.0 - v))); } }
    }
    let u = r / 1.2; if u < 1.0 { let u = lisse(u); let p = vec2(h.x - 5.0, h.y - 18.0).lerp(vec2(PERCHOIR.0, PERCHOIR.1), u) - vec2(0.0, (u * PI).sin() * 34.0); avec(en(p.x, p.y) * ech(1.0, 1.0), || crate::visiteurs::goeland(l, t * 1.6)); }
}
