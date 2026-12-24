//! Les numéros de la radio, des grandes histoires, de la vraie météo et des fêtes. Un gag par fonction, ou par bloc.
use crate::decor::Vue;
use crate::gags::passage;
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Le bout de l'antenne, quand la radio est sur l'établi.
const ANTENNE: Vec2 = vec2(133.0, 161.0);
const ENCRE: u32 = 0x3a5cb0;

/// La radio enfle à chaque note.
pub fn enflure(m: &Monde) -> f32 { m.gag(Gag::PosteGonfle).map_or(1.0, |q| 1.0 + 1.5 * lisse(q / 11.0) + (0.05 + 0.05 * lisse(q / 9.0)) * (q * 7.6).sin()) }
/// L'antenne tourne comme une girouette, et lui au bout. Sa place, et s'il regarde à gauche.
pub fn girouette(m: &Monde) -> Option<(f32, f32, bool)> { let q = m.gag(Gag::Girouette)?; let a = tour(q); Some((ANTENNE.x + a.cos() * 26.0, 196.0 - 8.0 * lisse(q / 0.6), a.cos() < 0.0)) }
fn tour(q: f32) -> f32 { let v = 1.5 * q * q; if q < 2.6 { v } else { 10.14 + (q - 2.6) * 7.8 } }
/// La brume se lève un instant.
pub fn trouee(m: &Monde) -> f32 { m.gag(Gag::Trouee).map_or(1.0, |q| 1.0 - 0.9 * passage(q, 3.4)) }
/// De combien le bateau est monté sur les rochers.
pub fn echoue(m: &Monde) -> f32 { m.gag(Gag::Echoue).map_or(0.0, |q| lisse(q / 0.25) * 0.34 + 0.03 * (q * 14.0).sin() * (1.0 - lisse(q / 1.6))) }

// ------------------------------------------------------------------ Chez les autres, dans leur repère

/// Les essuie-glaces de la soucoupe.
pub fn essuie_glaces(m: &Monde, l: &Lumiere) {
    if m.gag(Gag::EssuieGlaces).is_none() { return; }
    let a = (m.t * 6.4).sin() * 0.85;
    for i in 0..9 { let u = (m.t * 1.3 + hasard(i)).fract(); let x = -11.0 + 22.0 * hasard(i + 9); if (x / 12.0 - a).abs() > 0.45 { ovale(x, -13.0 + u * 8.0, 0.6, 1.0, l.c(0xf4fcff)); } }
    for x in [-5.6, 5.6] { let u = Vec2::from_angle(-1.5708 + a); let o = vec2(x, -3.4); trait_(o, o + u * 8.4, 0.9, l.o(0x2a2a3c)); let c = o + u * 7.6; trait_(c - u * 4.6, c + u * 3.4, 1.5, l.o(0x2a2a3c)); rond(o.x, o.y, 1.1, l.o(0x59606e)); }
}
/// Le petit fait tout comme lui.
pub fn poussin(m: &Monde, l: &Lumiere) {
    if m.gag(Gag::PoussinCopie).is_none() { return; }
    let (c, o) = (l.c(0xc8c0bc), l.o(0x8c8480)); let k = lisse(m.depuis / 0.2); let t = m.t;
    let bras = |a: Vec2, b: Vec2, d: Vec2| { courbe(a, b, a.lerp(d, 0.0) + (d - a) * k, 1.7, 1.2, o); courbe(a, b, a + (d - a) * k, 1.1, 0.8, c); };
    match m.heros.pose {
        Pose::Croise => { bras(vec2(-3.0, -4.6), vec2(-1.6, -2.0), vec2(2.4, -3.0)); bras(vec2(1.6, -4.6), vec2(3.0, -2.2), vec2(-1.4, -3.4)); trait_(vec2(1.6, -8.9), vec2(3.6, -8.0), 0.6, l.o(0x20202c)); }
        Pose::Soupire => { for x in [-3.2, 2.0] { bras(vec2(x, -4.6), vec2(x - 0.6, -2.6), vec2(x - 0.2, -0.6)); } let q = (t * 1.2).fract(); rond(6.4 + q * 5.0, -6.0 - q, 0.7 + q * 1.4, alpha(l.c(0xffffff), 0.8 * (1.0 - q))); }
        Pose::Poing | Pose::Colere => { let b = (t * 16.0).sin() * 0.9; bras(vec2(1.4, -4.8), vec2(4.8, -6.4), vec2(4.6 + b, -11.4)); rond(4.6 + b, -11.6, 1.2, c); trait_(vec2(1.6, -8.9), vec2(3.6, -8.0), 0.6, l.o(0x20202c)); }
        Pose::Facepalm => bras(vec2(1.4, -4.8), vec2(5.4, -4.6), vec2(2.8, -7.6)),
        _ => {}
    }
}
/// Le bonhomme de neige croise les bras, exactement comme lui.
pub fn bras_du_bonhomme(m: &Monde, l: &Lumiere) -> bool {
    let Some(q) = m.gag(Gag::BonhommeCroise) else { return false }; let k = lisse(q / 0.5); let c = l.o(0x7a5a44);
    for s in [-1.0, 1.0] { let e = vec2(s * 5.6, -20.0); let co = e + vec2(s * 4.0, 5.0 * k - 3.0 * (1.0 - k)); let p = vec2(e.x + s * 8.0, -26.0).lerp(vec2(-s * 3.6, -16.4 - s), k); trait_(e, co, 1.2, c); trait_(co, p, 1.2, c); trait_(p, p + vec2(-s * 1.8, -1.4), 0.7, c); trait_(p, p + vec2(-s * 2.0, 0.6), 0.7, c); }
    if k > 0.8 { for (a, b) in [(-1.0, 0.8), (4.2, 2.6)] { trait_(vec2(a, -30.4), vec2(b, -29.4), 0.7, l.o(0x2a2436)); } }
    true
}
/// Il lui a mis une carotte plus grosse.
pub fn gros_nez(m: &Monde, l: &Lumiere) { if let Some(q) = m.gag(Gag::GrosNez) { let k = 0.4 + 0.6 * lisse(q / 0.25); avec(en(1.0, -26.0) * ech(k, k), || { forme(&[vec2(0.0, -3.0), vec2(9.0, -2.0), vec2(21.0, 1.6), vec2(9.0, 2.6), vec2(0.0, 2.6)], l.c(0xf7863c)); for x in [4.0, 8.0, 12.0] { ligne(x, -1.8, x + 0.6, 0.2, 0.5, l.o(0xd06a2c)); } }); } }
/// Dans la brume, ce n'est pas un paquebot.
pub fn ombre_de_bateau(m: &Monde, l: &Lumiere, x: f32, y: f32) {
    let Some(q) = m.gag(Gag::OmbreBateau) else { return }; let k = lisse(q / 0.8) * (1.0 - lisse((q - 9.2) / 1.4)); if k <= 0.0 { return; }
    let c = alpha(mix(l.ciel[4], l.o(0x3c4a60), 0.75), k); let bas = 202.0;
    forme(&[vec2(x - 58.0, y - 10.0), vec2(x + 52.0, y - 10.0), vec2(x + 44.0, bas), vec2(x - 46.0, bas)], c); poly(&[vec2(x - 28.0, y - 26.0), vec2(x + 32.0, y - 26.0), vec2(x + 36.0, y - 8.0), vec2(x - 32.0, y - 8.0)], c); poly(&[vec2(x - 16.0, y - 40.0), vec2(x + 20.0, y - 40.0), vec2(x + 22.0, y - 24.0), vec2(x - 18.0, y - 24.0)], c);
    for d in [-6.0, 10.0] { poly(&[vec2(x + d - 4.0, y - 56.0), vec2(x + d + 3.0, y - 56.0), vec2(x + d + 5.0, y - 38.0), vec2(x + d - 4.0, y - 38.0)], c); }
    for i in 0..7 { let d = x - 26.0 + i as f32 * 9.0; rond(d, y - 17.0, 1.6, alpha(hex(0xffe4a0), 0.8 * k)); }
}

// ------------------------------------------------------------------ Sur l'île

pub fn sur_l_ile(m: &Monde, l: &Lumiere) {
    let t = m.t; let h = &m.heros; let f = if h.gauche { -1.0 } else { 1.0 };
    let place = |o: Objet| m.objets.get(&o).map(|a| vec2(a.x, a.y));
    // La foudre tombe sur l'antenne.
    if let Some(q) = m.gag(Gag::FoudreAntenne) { if q < 0.55 {
        let c = hex(0xfff6b0); let s = if (t * 40.0).sin() > 0.0 { 5.0 } else { -5.0 }; let k = 1.0 - lisse((q - 0.35) / 0.2); lueur(ANTENNE.x, ANTENNE.y, 130.0, 130.0, c, 0.9 * k);
        let v = [(vec2(ANTENNE.x + 34.0, -30.0), 6.0), (vec2(ANTENNE.x + 8.0 + s, 30.0), 5.4), (vec2(ANTENNE.x + 26.0 + s, 62.0), 5.0), (vec2(ANTENNE.x - 8.0 - s, 104.0), 4.2), (vec2(ANTENNE.x + 11.0 - s, 126.0), 3.6), (ANTENNE, 1.6)]; ruban(&v.map(|p| (p.0, p.1 * 2.2)), alpha(c, 0.5 * k)); ruban(&v, alpha(WHITE, k));
    } }
    if let Some(q) = m.gag(Gag::Girouette) {
        let a = tour(q); let b = vec2(h.x, h.y - 26.0); let o = vec2(ANTENNE.x - 1.0, 190.0); courbe(o, vec2(o.x, b.y), b, 1.1, 1.0, l.c(0xb8825a)); for d in [-1.6, 0.0, 1.6] { ligne(b.x, b.y, b.x + a.cos() * 4.0, b.y + d, 0.6, l.c(0xc8d0dc)); }
        for i in 0..4 { let u = (t * 1.6 + i as f32 * 0.25).fract(); let v: Vec<(Vec2, f32)> = (0..=10).map(|j| { let w = 6.28 * (u + j as f32 * 0.03); (vec2(o.x + w.cos() * 34.0, 172.0 + i as f32 * 7.0 + w.sin() * 5.0), 1.0 * (j as f32 / 10.0 * 3.1416).sin()) }).collect(); ruban(&v, alpha(l.c(0xffffff), 0.7 * lisse(q / 1.5))); }
    }
    // Un bras vert sort, et tend le constat.
    if let Some(q) = m.gag(Gag::BrasVert) { if let Some(s) = place(Objet::Soucoupe) {
        let k = passage(q, 6.4); let but = vec2(h.x + f * 15.0, h.y - 21.0); let o = s + vec2(4.0, -6.0); let p = o.lerp(but, lisse(q / 0.9) * k); let mi = (o + p) * 0.5 + vec2(0.0, 13.0 + (t * 2.0).sin() * 2.0); courbe(o, mi, p, 3.6, 2.6, hex(0x6fae66)); courbe(o, mi, p, 2.4, 1.6, hex(0x9ad884));
        avec(en(p.x, p.y + 5.0) * ech(1.25, 1.25), || crate::trucs::dessin(m, l, Truc::Constat, q)); for d in [-2.0, 0.0, 2.0] { trait_(p + vec2(d, -1.6), p + vec2(d * 1.3, 1.6), 1.3, hex(0x9ad884)); rond(p.x + d * 1.3, p.y + 1.6, 1.0, hex(0xb8f0a0)); }
        if q > 3.4 { let e = lisse((q - 3.4) / 1.2); let c = p + vec2(1.0, 3.6); ruban(&(0..=14).map(|i| { let u = i as f32 / 14.0 * e; (c + vec2(u * 6.0, (u * 19.0).sin() * 1.1), 0.6) }).collect::<Vec<_>>(), l.o(0x2c3c70)); }
    } }
    if let Some(q) = m.gag(Gag::Piment) { piment(m, l, q); }
    // Du pain, comme à une mouette.
    if let Some(q) = m.gag(Gag::PainsLances) { if let Some(s) = place(Objet::Croisiere) { for i in 0..11 {
        let u = (q - i as f32 * 0.21) / 1.15; if u < 0.0 { continue; } let x0 = s.x - 105.0 * u.min(1.0) * 1.15 + (hasard(i) - 0.5) * 60.0; let tete = i % 4 == 2; let bx = h.x + if tete { 1.0 } else { (hasard(i + 20) - 0.5) * 62.0 }; let by = if tete { h.y - 42.0 } else { sol(bx) + 1.0 };
        let w = u.min(1.0); let p = vec2(x0 + (bx - x0) * w, 132.0 + (by - 132.0) * w - 4.0 * 34.0 * w * (1.0 - w)); let p = if tete && u > 1.0 { let z = ((u - 1.0) * 1.8).min(1.0); let x = bx + 15.0 * z * if i % 8 == 2 { 1.0 } else { -1.0 }; vec2(x, by + (sol(x) + 1.0 - by) * z * z - 9.0 * (z * 3.1416).sin()) } else { p };
        avec(en(p.x, p.y) * rot(if u < 1.0 { t * 9.0 + i as f32 } else { 0.0 }) * ech(1.25, 1.25), || crate::trucs::dessin(m, l, Truc::Pain, 1.0));
    } } }
    // Les grêlons, puis la confiture.
    if let Some(q) = m.gag(Gag::SeauGrele) {
        let (x, y) = (m.seau.x, sol(m.seau.x) + 1.4); let n = ((q * 5.0) as usize).min(17); let conf = m.gag(Gag::Nappage).map_or(0.0, |q| lisse(q / 0.9)); let creux = m.gag(Gag::Nappage).map_or(0.0, |q| lisse((q - 2.0) / 5.0));
        for i in 0..n { let r = i / 6; let w = 4.2 - r as f32 * 1.2; let j = i % 6; let u = ((q - i as f32 * 0.2) / 0.22).min(1.0); let p = vec2(x - w + 2.0 * w * j as f32 / 5.0, y - 9.6 - r as f32 * 2.2 + creux * r as f32 * 1.6); rond(p.x, p.y - 26.0 * (1.0 - u), 1.6, l.o(0xb0cce0)); rond(p.x - 0.2, p.y - 0.2 - 26.0 * (1.0 - u), 1.35, l.c(0xf4fcff)); }
        if conf > 0.0 { let h = y - 14.0 + creux * 3.0; forme(&[vec2(x - 4.0 * conf, h + 2.0), vec2(x - 2.4, h - 1.4), vec2(x + 1.0, h - 1.8), vec2(x + 3.6 * conf, h + 0.6), vec2(x + 4.4 * conf, h + 4.4 * conf), vec2(x + 2.4, h + 2.4), vec2(x, h + 4.8 * conf), vec2(x - 2.0, h + 2.2), vec2(x - 4.4 * conf, h + 4.0 * conf)], l.c(0xd02848)); ovale(x - 0.6, h - 0.4, 1.3, 0.5, l.c(0xf47890)); }
    }
    // L'eau du bain de pieds se met à bouillir.
    if let Some(q) = m.gag(Gag::SeauBout) {
        let (x, y) = (m.seau.x, sol(m.seau.x) - 8.0); let k = lisse(q / 1.4); for i in 0..10 { let u = (t * 2.2 + hasard(i)).fract(); rond(x - 5.0 + hasard(i + 20) * 10.0, y - u * 4.6 * k, (0.7 + 1.5 * hasard(i + 40)) * (u * 3.1416).sin() * k, l.c(0xe4f8ff)); }
        for i in 0..7 { let u = (t * 0.5 + i as f32 / 7.0).fract(); rond(x - 6.0 + hasard(i + 5) * 13.0 + (u * 5.0 + i as f32).sin() * 3.0, y - 4.0 - u * 34.0, 2.0 + u * 5.0, alpha(l.c(0xffffff), 0.45 * k * (1.0 - u))); }
        if q > 3.2 { avec(en(x + 3.6, y - 1.0 + (t * 7.0).sin() * 0.8) * rot(-0.9 + (t * 5.0).sin() * 0.1) * ech(1.1, 1.1), || crate::trucs::dessin(m, l, Truc::Carotte, 1.0)); }
    }
    // Le renne, et ce qu'il tire.
    if m.gag(Gag::Attelage).is_some() { if let (Some(r), Some(x)) = (place(Objet::Renne), place(Objet::Truc(Truc::TenteVole))) { courbe(r + vec2(-6.0, -9.0), (r + x) * 0.5 + vec2(0.0, -4.0), x + vec2(14.0, -7.0), 0.9, 0.9, l.o(0xb8885c)); } }
    // Brûlante, elle ressort du feu et se recolle.
    if let Some(q) = m.gag(Gag::EtiquetteFeu) {
        let o = vec2(FEU_X, 194.0); let but = vec2(h.x + f * 4.6, h.y - 32.0); let u = (q / 1.7).min(1.0); let p = o.lerp(but, lisse((u - 0.35) / 0.65)) - vec2((u * 9.0).sin() * 7.0 * (1.0 - u), (u * 3.1416).sin() * 34.0);
        if q > 0.05 { let braise = 1.0 - lisse((q - 3.4) / 1.0); if u < 1.0 || braise > 0.0 { crate::greffes::flammes(p.x, p.y - 2.0, (0.75 + 0.15 * (t * 9.0).sin()) * braise.max(0.01), t); } avec(en(p.x, p.y) * rot((u * 12.0).sin() * 0.6 * (1.0 - u)) * ech(0.9, 0.9), || crate::fins::etiquette(l, 0.0, 0.0, 0.0, 1.0)); trait_(p + vec2(-5.4, 3.6), p + vec2(5.0, 3.4), 1.2, l.o(0x3a2a2c)); if u >= 1.0 { for i in 0..4 { let w = (t * 0.7 + i as f32 / 4.0).fract(); rond(p.x + (w * 6.0 + i as f32).sin() * 2.0, p.y - 5.0 - w * 16.0, 1.0 + w * 2.4, alpha(l.c(0x7a7488), 0.6 * (1.0 - w))); } } }
    }
    // Le navire a trouvé les rochers.
    if let Some(q) = m.gag(Gag::Echoue) { if let Some(p) = place(Objet::Navire) { if q < 1.1 { for i in 0..18 { let d = (hasard(i) - 0.5) * 2.0; let u = q / (0.6 + 0.5 * hasard(i + 3)); if u < 1.0 { rond(p.x + 18.0 + d * 26.0 * u, p.y - 2.0 - (u * 3.1416).sin() * 24.0 * hasard(i + 7), 1.6 * (1.3 - u), l.c(0xf0fbff)); } } } } }
}

/// Dans la radio : un petit piment rouge, des lunettes noires, et du rythme.
fn piment(m: &Monde, l: &Lumiere, q: f32) {
    let k = passage(q, 15.0); let t = m.t * 7.6; let saut = t.sin().abs(); let (x, y) = (124.0, 143.0);
    for (dx, dy, r) in [(1.0, 41.0, 1.4), (0.0, 35.0, 2.2), (-1.0, 28.0, 3.2)] { rond(x + dx, y + dy, r * k, hex(0xfffdf4)); }
    avec(en(x, y) * ech(k, k), || {
        rond(0.0, 0.0, 25.0 + 0.6 * (t * 0.5).sin(), hex(0x4a3a4c)); rond(0.0, 0.0, 24.0, hex(0xfffdf4));
        for i in 0..10 { let u = Vec2::from_angle(i as f32 * 0.6283 + m.t * 0.5); poly(&[u * 9.0, Vec2::from_angle(i as f32 * 0.6283 + m.t * 0.5 - 0.15) * 23.6, Vec2::from_angle(i as f32 * 0.6283 + m.t * 0.5 + 0.15) * 23.6], hex(0xffdc88)); }
        ovale(0.0, 18.4, 8.0 - 2.4 * saut, 1.4, alpha(hex(0x8a6048), 0.35));
        avec(en(0.0, 3.0 - saut * 5.0) * rot(0.2 * (t * 0.5).sin()), || {
            // Les jambes, puis les bras : une guitare à lui.
            for d in [-1.0, 1.0] { let p = vec2(d * (3.4 + 1.6 * saut), 14.4 + d * 1.6 * (t).sin()); courbe(vec2(d * 1.8, 6.0), vec2(d * 5.0, 9.6), p, 1.4, 1.2, hex(0xa8241c)); ovale(p.x + d, p.y + 0.6, 2.2, 1.2, hex(0x2a2436)); }
            forme(&[vec2(-6.6, -9.4), vec2(-1.0, -12.0), vec2(5.6, -9.6), vec2(7.0, -3.0), vec2(4.8, 4.0), vec2(0.0, 10.0), vec2(-6.6, 13.6), vec2(-9.8, 12.6), vec2(-5.6, 8.2), vec2(-5.4, 2.0), vec2(-7.4, -4.0)], hex(0xd8281c));
            courbe(vec2(-4.4, -7.0), vec2(-5.2, -2.0), vec2(-3.4, 3.4), 1.4, 0.6, alpha(WHITE, 0.55));
            forme(&[vec2(-7.4, -8.4), vec2(-3.0, -13.4), vec2(3.0, -13.6), vec2(6.6, -8.8), vec2(2.6, -10.0), vec2(-0.6, -8.4), vec2(-4.0, -10.0)], hex(0x4c9448)); courbe(vec2(0.0, -12.6), vec2(0.4, -16.4), vec2(3.6, -17.6), 2.2, 1.5, hex(0x4c9448));
            for d in [-2.6, 3.2] { arrondi(d - 2.7, -6.4, 5.4, 3.7, 1.3, hex(0x16141e)); ligne(d - 1.4, -5.6, d + 0.4, -5.6, 0.6, hex(0x8c90a8)); } ligne(-0.4, -5.6, 1.0, -5.6, 0.9, hex(0x16141e));
            let bouche = 0.8 + 1.3 * (t * 0.5).sin().abs(); ovale(0.6, 0.2, 2.6, bouche, hex(0x5c1018)); if bouche > 1.0 { rect(-1.2, 0.2 - bouche * 0.8, 3.6, 0.7, WHITE); }
            avec(en(1.0, 5.6) * rot(-0.34), || { trait_(vec2(2.0, 0.0), vec2(15.0, 0.0), 1.3, hex(0x7a4c34)); rect(14.4, -1.4, 2.6, 2.8, hex(0x3a2a2c)); ovale(-3.4, 0.0, 4.2, 3.6, hex(0xf0b030)); ovale(1.0, 0.0, 3.0, 2.8, hex(0xf0b030)); rond(-1.0, 0.0, 1.3, hex(0x5c3420)); ligne(-5.0, 0.0, 14.0, 0.0, 0.4, WHITE); });
            let g = (t * 2.0).sin(); courbe(vec2(-5.6, -1.6), vec2(-9.4, 2.0), vec2(-2.4, 6.0 + g * 1.8), 1.5, 1.2, hex(0xd8281c)); rond(-2.4, 6.0 + g * 1.8, 1.4, hex(0xfffdf4)); courbe(vec2(6.0, -2.0), vec2(11.4, -2.4), vec2(11.0, 1.6), 1.5, 1.2, hex(0xd8281c)); rond(11.0, 1.8, 1.4, hex(0xfffdf4));
        });
    });
    // Et des notes qui sortent en rythme.
    for i in 0..5 { let u = (m.t * 0.5 + i as f32 / 5.0).fract(); let s = if i % 2 == 0 { 1.0 } else { -1.0 }; let p = vec2(x + s * (24.0 + u * 20.0), y + 6.0 - u * 24.0 + (u * 9.0).sin() * 3.0); let c = alpha(l.c([0xe8604c, 0x3a5cb0, 0xf0b030, 0x4c9448, 0xe8604c][i as usize]), k * (1.0 - u)); ovale(p.x, p.y, 2.0, 1.5, c); ligne(p.x + 1.6, p.y, p.x + 1.6, p.y - 6.6, 0.8, c); trait_(vec2(p.x + 1.6, p.y - 6.6), vec2(p.x + 4.4, p.y - 5.0), 1.1, c); }
}

// ------------------------------------------------------------------ Dans le ciel, et tout près de nous

pub fn devant(m: &Monde, l: &Lumiere, v: &Vue) {
    if let Some(q) = m.gag(Gag::EtoileRit) {
        // Elle s'arrête, elle écoute, elle éclate de rire, elle repart.
        let vient = lisse(q / 0.8); let part = ((q - 6.0) / 0.7).max(0.0); if part < 1.0 {
            let rit = lisse((q - 3.0) / 0.2) * (1.0 - lisse((q - 5.7) / 0.3)); let b = (m.t * 26.0).sin() * rit; let p = vec2(400.0, -10.0).lerp(vec2(212.0, 72.0), vient) + vec2(-260.0, 60.0) * part * part + vec2(0.0, b * 1.8);
            let a = -0.2 + 0.24 * b + if q > 1.0 && q < 3.0 { 0.2 } else { 0.0 }; let file = (1.0 - vient).max(lisse(part * 3.0)); if file > 0.0 { ruban(&[(p + vec2(90.0, -32.0) * file, 0.2), (p, 13.0)], alpha(hex(0xfff0b0), 0.8 * file)); }
            lueur(p.x, p.y, 74.0, 74.0, hex(0xfff0b0), 0.6);
            avec(en(p.x, p.y) * rot(a) * ech(1.35, 1.35), || {
                let e: Vec<Vec2> = (0..10).map(|i| Vec2::from_angle(-1.5708 + i as f32 * 0.62832) * if i % 2 == 0 { 15.0 } else { 7.6 }).collect(); poly(&e.iter().map(|p| *p * 1.1).collect::<Vec<_>>(), hex(0xe8a840)); poly(&e, hex(0xffe88c));
                let n = hex(0x4a3040); if rit > 0.4 { for d in [-3.0, 3.0] { ligne(d - 1.6, -2.4, d, -3.6, 0.8, n); ligne(d, -3.6, d + 1.6, -2.4, 0.8, n); } ovale(0.0, 2.2, 3.4, 2.4 + b.abs(), n); ovale(0.0, 3.6, 2.0, 1.0, hex(0xf07868)); for d in [-1.0, 1.0] { let w = (m.t * 1.8 + d).fract(); ovale(d * (6.0 + 6.0 * w), -2.0 + 8.0 * w * w, 0.8, 1.2, hex(0x8cccf4)); } }
                else { for d in [-3.0, 3.0] { ovale(d, -2.6, 1.1, 1.6, n); rond(d - 0.3, -3.2, 0.45, WHITE); } if q < 2.0 { ligne(-1.4, 2.6, 1.4, 2.6, 0.8, n); } else { rond(0.0, 2.8, 1.1, n); } }
            });
        }
    }
    if let Some(q) = m.gag(Gag::NuageMouette) { if let Some(n) = m.objets.get(&Objet::NuageLui) {
        // Un nuage-mouette vient se poser sur la tête du premier.
        let k = lisse(q / 3.2); let p = vec2(n.x - 210.0 * (1.0 - k), n.y - 33.0 - 16.0 * (k * 3.1416).sin() + (m.t * 0.9).sin() * 1.2); let vol = 1.0 - lisse((q - 2.9) / 0.5); let (c, o) = (mix(l.nuage[0], WHITE, 0.5), mix(l.nuage[1], l.nuage[0], 0.4)); let b = (m.t * 5.0).sin();
        let pate = |d: Vec2, c: Color| { for (x, y, r) in [(-13.0, 0.0, 5.0), (-6.0, 1.4, 7.2), (2.0, 1.0, 7.4), (8.0, -2.0, 5.6), (11.6, -9.6, 5.6), (-18.0, -1.4, 3.2)] { rond(p.x + x + d.x, p.y + y + d.y, r, c); } };
        pate(vec2(0.6, 1.4), o); pate(vec2(0.0, 0.0), c); if vol > 0.0 { for (i, r) in [5.0, 4.4, 3.6, 2.8].into_iter().enumerate() { let i = i as f32; rond(p.x - 3.0 - i * 4.4, p.y - 6.0 - i * (4.6 + b * 3.0) * vol, r, if i > 1.0 { o } else { c }); } } else { for i in 0..4 { rond(p.x - 11.0 + i as f32 * 4.6, p.y - 1.0 + (i as f32 * 2.0).sin(), 3.0, o); } }
        poly(&[vec2(p.x + 16.4, p.y - 11.0), vec2(p.x + 24.6, p.y - 8.0), vec2(p.x + 16.0, p.y - 7.0)], mix(l.c(0xf7a03c), c, 0.35)); rond(p.x + 13.4, p.y - 11.0, 1.1, l.o(0x2a3450)); rond(p.x + 13.1, p.y - 11.4, 0.4, WHITE);
    } }
    if let Some(q) = m.gag(Gag::LettreEncre) { lettre(m, v, q); }
}
/// L'encre coule. À la fin, il ne reste qu'un cœur.
fn lettre(m: &Monde, v: &Vue, q: f32) {
    let k = passage(q, 6.4); let x = ((v.x0 + v.x1) * 0.5 - 10.0).max(v.x0 + 60.0); let _ = m; let c = hex(ENCRE);
    avec(en(x, 84.0 + 20.0 * (1.0 - k)) * rot(0.05) * ech(k, k), || {
        arrondi(-37.0, -47.0, 78.0, 98.0, 1.5, alpha(hex(0x2a2436), 0.25)); arrondi(-39.0, -49.0, 78.0, 98.0, 1.5, hex(0xfffaec)); poly(&[vec2(39.0, -49.0), vec2(25.0, -49.0), vec2(39.0, -36.0)], hex(0xe0d4bc));
        let fond = lisse((q - 1.2) / 3.2);
        for i in 0..8 { let y = -36.0 + i as f32 * 8.4; let w = [44.0, 58.0, 54.0, 60.0, 50.0, 57.0, 60.0, 30.0][i as usize]; let e: Vec<(Vec2, f32)> = (0..=26).map(|j| { let u = j as f32 / 26.0; (vec2(-30.0 + w * u, y + (u * w * 0.9 + i as f32).sin() * 1.2 * (1.0 - fond) + fond * 22.0 * hasard(i * 7 + j / 4) * (1.0 + 0.4 * (j as f32).sin())), 1.1 + 1.6 * fond) }).collect(); ruban(&e, alpha(c, 1.0 - fond)); }
        for i in 0..13 { let xx = -31.0 + i as f32 * 5.0; let y0 = -38.0 + hasard(i) * 46.0; let long = fond * (20.0 + 46.0 * hasard(i + 30)); let e = (y0 + long).min(49.0); trait_(vec2(xx, y0), vec2(xx, e), 1.7, alpha(c, 0.8 * passage(q - 1.2, 3.8))); rond(xx, e, 1.5, alpha(c, 0.8 * passage(q - 1.2, 3.8))); }
        let g = lisse((q - 2.6) / 1.2); if g > 0.0 { let b = 1.0 + 0.06 * (m.t * 6.0).sin(); avec(en(0.0, 3.0) * ech(2.6 * b * g, 2.6 * b * g), || trace("M0 7C-9 1 -8 -6 -3.800 -6C-1.600 -6 -0.400 -4.600 0 -3.400C0.400 -4.600 1.600 -6 3.800 -6C8 -6 9 1 0 7Z", hex(0xe0484c))); }
    });
}
/// Le cadeau qui attend son jour, au pied du sapin.
pub fn cadeau(m: &Monde, l: &Lumiere) { if m.traces.contains(&Trace::Cadeau) && !m.objets.contains_key(&Objet::Caisse) { avec(en(CADEAU.0, CADEAU.1) * ech(0.8, 0.8), || crate::visiteurs::caisse(l, true)); } }
pub const CADEAU: (f32, f32) = (241.0, 198.0);
