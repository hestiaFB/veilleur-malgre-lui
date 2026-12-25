//! Le bain de pieds : quelqu'un, sous l'eau, trouve ses orteils très drôles. Et voudrait un câlin.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;
use std::f32::consts::PI;

/// Il sort le bout du nez, il approche, il chatouille, il s'enroule. Le gardien ouvre les yeux.
const SORT: f32 = 0.4; const TOUCHE: f32 = 2.0; const SERRE: f32 = 4.3; const VU: f32 = 4.9; const LACHE: f32 = 5.7;
/// Le câlin : il se dresse, il l'enroule, il le soulève, il le repose, il s'en va.
const ENROULE: f32 = 0.9; const LEVE: f32 = 2.2; const POSE: f32 = 5.1; const PART: f32 = 5.8;

/// On le chatouille : il rit, les yeux fermés.
pub fn rire(m: &Monde) -> bool { m.gag(Gag::Chatouille).is_some_and(|q| (TOUCHE..SERRE + 0.2).contains(&q)) }
pub fn yeux_ouverts(m: &Monde) -> bool { m.gag(Gag::Chatouille).is_some_and(|q| q > VU) }
/// De combien il quitte le sol, dans les bras de quelqu'un.
pub fn hauteur(m: &Monde) -> Option<(f32, f32)> { let q = m.gag(Gag::Calin)?; let k = lisse((q - LEVE) / 0.6) * (1.0 - lisse((q - POSE + 0.5) / 0.5)); Some((126.0 - 4.0 * k + (q * 3.4).sin() * 3.0 * k, sol(126.0) + 1.0 - 21.0 * k)) }

fn chair(l: &Lumiere, v: &[(Vec2, f32)]) {
    ruban(&v.iter().map(|(p, e)| (*p + vec2(0.7, 0.8), e + 0.8)).collect::<Vec<_>>(), l.o(0x8c4c94)); ruban(v, l.c(0xc07cc0)); ruban(&v.iter().map(|(p, e)| (*p - vec2(e * 0.18, e * 0.16), e * 0.4)).collect::<Vec<_>>(), l.c(0xdca4d8));
}
/// Les ventouses, le long du bord.
fn ventouses(l: &Lumiere, v: &[(Vec2, f32)], cote: f32) { for i in (3..v.len() - 1).step_by(3) { let (p, e) = v[i]; let d = (v[i + 1].0 - v[i - 1].0).normalize_or_zero().perp() * cote; let c = p + d * e * 0.34; rond(c.x, c.y, (e * 0.2).max(0.5), l.c(0xf8dcee)); } }
fn quad(a: Vec2, b: Vec2, c: Vec2, d: Vec2, e0: f32, e1: f32) -> Vec<(Vec2, f32)> { (0..=28).map(|i| { let k = i as f32 / 28.0; let u = 1.0 - k; (a * u * u * u + b * 3.0 * u * u * k + c * 3.0 * u * k * k + d * k * k * k, e0 + (e1 - e0) * k) }).collect() }

fn chatouille(m: &Monde, l: &Lumiere, q: f32) {
    let t = m.t; let base = vec2(82.0, 240.0); let pied = vec2(100.4, 222.0); let sort = lisse((q - SORT) / 0.8); if sort <= 0.0 { let r = q * 2.0; for i in 0..4 { let u = (r + i as f32 * 0.25).fract(); rond(84.0 + i as f32 * 1.6, 233.0 - u * 3.0, 1.2 * (1.0 - u), alpha(l.c(0xffffff), 0.8)); } return; }
    // Il regarde, il arrive, il gratte. Quand le gardien s'enfuit, il reste tout droit, puis il pique du nez.
    let guette = vec2(86.0 + (t * 2.2).sin() * 1.4, 219.0); let va = lisse((q - 1.2) / 0.8); let gratte = vec2((t * 19.0).sin() * 1.9, (t * 19.0).cos() * 1.0); let autour = lisse((q - SERRE) / 0.5); let seul = lisse((q - LACHE) / 0.4); let triste = lisse((q - LACHE - 0.9) / 0.9);
    let mut bout = guette.lerp(pied + vec2(-2.0, 1.6) + gratte * (1.0 - autour), va); bout = bout.lerp(vec2(88.0, 206.0), seul).lerp(vec2(72.0, 224.0 + (t * 1.6).sin()), triste);
    let mil = vec2(80.0, 222.0).lerp(vec2(78.0, 208.0), va).lerp(vec2(82.0, 214.0), seul).lerp(vec2(80.0, 196.0), triste);
    let v = quad(base, vec2(78.0, 230.0), mil, bout, 8.0, 2.4); let k = sort; coupe(236.0, || avec(en(0.0, 26.0 * (1.0 - k)), || { chair(l, &v); ventouses(l, &v, 1.0);
        // Une boucle autour de la cheville.
        if autour > 0.0 && seul < 0.3 { for i in 0..2 { let y = 219.0 - i as f32 * 3.2; courbe(vec2(97.0, y + 1.0), vec2(101.0, y + 4.0), vec2(105.6, y - 1.0), 2.6 * autour, 2.2 * autour, l.c(0xc07cc0)); for j in 0..3 { rond(98.8 + j as f32 * 2.2, y + 1.6 + (j == 1) as i32 as f32 * 0.6, 0.5, l.c(0xf8dcee)); } } }
    }));
    crate::visiteurs::ecume(m, l, 82.0, 236.0, 17.0 * sort);
    if rire(m) { for i in 0..5 { let u = (t * 3.0 + i as f32 / 5.0).fract(); let a = -0.4 - i as f32 * 0.6; let d = vec2(a.cos(), a.sin()) * (5.0 + 9.0 * u); ovale(pied.x + d.x, pied.y + d.y + 9.0 * u * u, 1.0 * (1.0 - u), 1.3 * (1.0 - u), l.c(0xf0faff)); } }
    // Une larme.
    if triste > 0.9 { let u = (t * 0.7).fract(); ovale(bout.x, bout.y + 1.0 + u * 9.0, 1.1, 1.6, alpha(l.c(0x8cd4f8), 1.0 - u * 0.5)); }
}
fn calin(m: &Monde, l: &Lumiere, q: f32) {
    let t = m.t; let h = &m.heros; let base = vec2(94.0, 244.0); let haut = lisse(q / 0.8); let tour = lisse((q - ENROULE) / 1.1) * (1.0 - lisse((q - POSE) / 0.6)); let part = lisse((q - PART) / 1.0); let serre = 1.0 + 0.1 * (q * 6.0).sin() * tour;
    let taille = vec2(h.x - 7.0, h.y - 17.0); let dresse = vec2(98.0 + (t * 2.0).sin() * 2.0, 172.0); let mut bout = vec2(82.0, 224.0).lerp(dresse, haut).lerp(taille, lisse((q - ENROULE) / 0.5) * (1.0 - lisse((q - POSE - 0.3) / 0.5)));
    // Au revoir, du bout du tentacule.
    if q > POSE + 0.4 { bout.x += (t * 9.0).sin() * 4.0 * lisse((q - POSE - 0.4) / 0.4); }
    let v = quad(base, vec2(84.0, 216.0), vec2(84.0, 178.0).lerp(vec2(94.0, 170.0), tour), bout, 13.0, 5.0 - 1.6 * (1.0 - tour));
    coupe(238.0, || avec(en(0.0, 76.0 * part), || { chair(l, &v); ventouses(l, &v, 1.0); }));
    crate::visiteurs::ecume(m, l, 94.0, 238.0, 25.0 * haut * (1.0 - part));
    // Trois tours, bien serrés. Il l'aime beaucoup.
    for i in 0..3 { let k = (tour * 3.0 - i as f32).clamp(0.0, 1.0); if k > 0.0 { let y = h.y - 17.0 + i as f32 * 4.6; let w = 8.2 * serre; let e = 5.0 - i as f32 * 0.5; let v: Vec<(Vec2, f32)> = (0..=12).map(|j| { let u = j as f32 / 12.0 * k; (vec2(h.x - w + 2.0 * w * u, y - 1.2 * u + (u * PI).sin() * 2.2), e * (0.86 + 0.14 * (u * PI).sin())) }).collect(); chair(l, &v); for j in 1..5 { let u = j as f32 / 5.0; if u < k { rond(h.x - w + 2.0 * w * u, y + 1.0 + (u * PI).sin() * 2.2, 0.8, l.c(0xf8dcee)); } } } }
    if q > LEVE + 0.3 && q < POSE - 0.4 { for i in 0..5 { let u = (t * 0.55 + i as f32 / 5.0).fract(); let p = vec2(h.x + (i as f32 - 2.0) * 7.0 + (u * 7.0 + i as f32).sin() * 2.0, h.y - 40.0 - u * 24.0); let s = 0.9 * lisse(u / 0.15) * (1.0 - lisse((u - 0.75) / 0.25)); avec(en(p.x, p.y) * ech(s, s), || trace("M0 3.600C-5 0 -4.200 -3.600 -2 -3.600C-0.800 -3.600 0 -2.600 0 -2C0 -2.600 0.800 -3.600 2 -3.600C4.200 -3.600 5 0 0 3.600Z", l.c(0xf0506c))); } }
}
/// Les traces de ventouses sur les joues. Dans le repère de la tête.
pub fn marques(m: &Monde, l: &Lumiere) { if m.gag(Gag::Calin).is_some_and(|q| q > POSE) { for (x, y) in [(1.0, 1.8), (-2.2, 0.4), (3.4, -4.0)] { rond(x, y, 1.3, l.c(0xe85a68)); rond(x, y, 0.75, l.c(0xf8b8a8)); } } }
pub fn sur_l_ile(m: &Monde, l: &Lumiere) { if let Some(q) = m.gag(Gag::Chatouille) { chatouille(m, l, q); } if let Some(q) = m.gag(Gag::Calin) { calin(m, l, q); } }
