//! Les catastrophes de la fin en plus fort, et le feu d'artifice quand tout finit bien. Un gag par bloc.
use crate::decor::{lanterne, tour, Vue, HORIZON};
use crate::fins::gerbe;
use crate::gags::passage;
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

// ------------------------------------------------------------------ Ce que tout le décor subit

/// Le choc de la météorite : l'île saute, retombe, et rebondit.
pub fn ile(m: &Monde) -> Affine2 {
    let Some(q) = m.gag(Gag::Impact) else { return Affine2::IDENTITY };
    let saut = |a: f32, d: f32, h: f32| { let k = (q - a) / d; if (0.0..1.0).contains(&k) { 4.0 * k * (1.0 - k) * h } else { 0.0 } };
    en(240.0, 240.0 - saut(0.05, 0.85, 34.0) - saut(0.9, 0.4, 9.0)) * rot(0.05 * (q * 7.0).sin() * (-q * 1.9).exp()) * en(-240.0, -240.0)
}
/// Le trou qui siffle : de moins en moins d'air, de moins en moins de phare. Dans le repère de son pied.
pub fn mou(m: &Monde) -> Affine2 {
    let Some(q) = m.gag(Gag::Fuite) else { return Affine2::IDENTITY };
    let k = lisse(q / 3.0); let penche = (m.t * 3.1).sin() * 0.05 * k + 0.16 * k * (q * 1.3).sin();
    Affine2::from_mat2(Mat2::from_cols(vec2(1.0 + 0.16 * k + 0.03 * (m.t * 21.0).sin() * k, 0.0), vec2(penche, 1.0 - 0.24 * k)))
}
/// Le souffle d'une explosion emporte même la mouette, à reculons.
pub fn a_reculons(m: &Monde) -> bool { m.gag(Gag::SouffleD).is_some() }

// ------------------------------------------------------------------ Dans le repère du phare

pub fn sur_le_phare(m: &Monde, l: &Lumiere) {
    // Un gros bouton, et une main barrée au-dessus : tout le monde comprend.
    if m.gag(Gag::BoutonRouge).is_some() {
        let appuie = m.heros.pose == Pose::Interrupteur && m.depuis > 0.25 || m.effet(Effet::Decollage).is_some(); let e = 0.5 + 0.5 * (m.t * 6.0).sin();
        avec(en(-7.4, 82.0), || {
            arrondi(-4.6, -4.4, 9.2, 9.0, 1.0, l.c(0xf4c840)); for (x, y) in [(-3.8, -3.6), (3.8, -3.6), (-3.8, 3.8), (3.8, 3.8)] { rond(x, y, 0.4, l.o(0x59606e)); }
            lueur(0.0, 0.0, 12.0, 12.0, hex(0xff5040), 0.5 * e); rond(0.0, 0.3, 3.4, l.o(0x59606e)); let d = if appuie { 0.0 } else { -0.8 }; rond(0.0, 0.3, 2.7, l.o(0x9c2020)); rond(0.0, d, 2.6, hex(0xf03c30)); ovale(-0.8, d - 0.9, 0.9, 0.6, alpha(WHITE, 0.7));
            avec(en(0.0, -10.4), || {
                rond(0.0, 0.0, 4.7, l.c(0xe03c34)); rond(0.0, 0.0, 3.8, l.c(0xffffff)); let n = l.o(0x2a2436);
                for (x, h) in [(-1.3, -2.0), (-0.4, -2.6), (0.5, -2.5), (1.3, -1.8)] { trait_(vec2(x, 0.6), vec2(x, h), 0.8, n); } arrondi(-1.7, -0.3, 3.4, 2.7, 1.0, n); trait_(vec2(-1.4, 1.4), vec2(-2.5, -0.2), 0.8, n);
                ligne(-2.9, -2.9, 2.9, 2.9, 1.0, l.c(0xe03c34));
            });
        });
    }
    // Le trou du bec, ce qui en sort, et les plis de la peau.
    if let Some(q) = m.gag(Gag::Fuite) {
        let k = lisse(q / 3.0); let o = vec2(-tour(58.0) + 0.6, 58.0);
        for i in 0..12 { let y = 6.0 + i as f32 * 9.0; let w = tour(y) * 0.92; let c = alpha(l.o(0x9c7468), 0.55 * k); courbe(vec2(-w, y - 2.0), vec2((hasard(i) - 0.5) * 12.0, y + 5.0 * k + 2.0), vec2(w, y - 1.0 + 3.0 * hasard(i + 4)), 0.5, 1.1, c); }
        rond(o.x, o.y, 1.5, l.o(0x2c2030));
        for i in 0..14 { let u = (m.t * 2.4 + hasard(i)).fract(); let a = 3.1416 + (hasard(i + 20) - 0.5) * 0.7; let d = Vec2::from_angle(a); trait_(o + d * (3.0 + 26.0 * u), o + d * (8.0 + 34.0 * u), 0.9 * (1.0 - u), alpha(WHITE, 0.9 * (1.0 - u))); }
        for i in 0..7 { let u = (m.t * 1.7 + i as f32 / 7.0).fract(); rond(o.x - 6.0 - 26.0 * u, o.y + (hasard(i) - 0.5) * 12.0 * u, 1.0 + 4.0 * u, alpha(l.c(0xffffff), 0.6 * (1.0 - u))); }
    }
}

// ------------------------------------------------------------------ Derrière l'île

pub fn derriere(m: &Monde, l: &Lumiere, v: &Vue) {
    // Une lueur grandit, là-haut.
    if let Some(q) = m.gag(Gag::Lueur) {
        let k = (q / 3.4).min(1.0).powi(2); let p = vec2(v.x1 - 24.0, v.y0 + 14.0); let b = 0.85 + 0.15 * (m.t * 23.0).sin();
        lueur(p.x, p.y, 60.0 + 260.0 * k, 50.0 + 200.0 * k, hex(0xff9a40), 0.9 * k * b); lueur(p.x, p.y, 20.0 + 90.0 * k, 20.0 + 90.0 * k, hex(0xfff0b0), k * b); eclat(p.x, p.y, 6.0 + 26.0 * k * b, hex(0xfff8d8));
    }
    if let Some(q) = m.gag(Gag::AuLoin) { au_loin(m, l, q); }
    if let Some(q) = m.gag(Gag::FeuFinal) { feu_final(m, l, q); }
}
/// Il retombe derrière l'horizon, sur la montagne. On le voit avant de l'entendre.
fn au_loin(m: &Monde, l: &Lumiere, q: f32) {
    let but = vec2(88.0, HORIZON - 15.0); let k = (q / 1.5).min(1.0); let p = |k: f32| vec2(262.0 + (but.x - 262.0) * k, -20.0 + (but.y + 20.0) * k * k);
    if q < 1.5 {
        for i in 1..16 { let u = k - i as f32 * 0.03; if u < 0.0 { break; } let c = p(u); rond(c.x, c.y, 1.4 + i as f32 * 0.28, alpha(l.c(0xffffff), 0.6 * (1.0 - i as f32 / 16.0))); }
        let c = p(k); let d = p(k + 0.02) - c; lueur(c.x, c.y, 16.0, 16.0, hex(0xffa850), 0.8);
        avec(en(c.x, c.y) * rot(d.y.atan2(d.x) + 1.5708) * ech(0.17, 0.17) * en(0.0, -50.0), || { for i in 0..6 { rect(-tour(i as f32 * 19.0), i as f32 * 19.0, tour(i as f32 * 19.0) * 2.0, 19.4, if i % 2 == 1 { l.c(0xe0705c) } else { l.c(0xfff3de) }); } rect(-7.0, -17.0, 14.0, 17.0, l.o(0x4c5c74)); poly(&[vec2(-10.0, -16.0), vec2(0.0, -30.0), vec2(10.0, -16.0)], l.c(0xe0705c)); for (w, h) in [(12.0, 60.0), (6.0, 34.0)] { poly(&[vec2(-w, 113.0), vec2(w, 113.0), vec2(0.0, 113.0 + h)], hex(if w > 8.0 { 0xf79a3c } else { 0xfff0b0 })); } });
        return;
    }
    // Le champignon.
    let t = q - 1.5; let g = lisse(t / 0.5) * 0.7 + 0.3 * lisse(t / 5.0); let fin = 1.0 - lisse((t - 9.0) / 4.0);
    lueur(but.x, but.y - 14.0, 130.0, 100.0, hex(0xffb050), (1.0 - t / 1.6).max(0.0)); lueur(but.x, but.y - 8.0, 46.0, 40.0, hex(0xff8a3c), 0.7 * fin);
    let feu = 1.0 - lisse(t / 2.6); let ton = |i: i32, k: f32| mix(mix(l.o(0x7a7080), l.c(0xd8c8bc), 0.7 * hasard(i)), hex([0xffd070, 0xf08a3c, 0xf0643c][i as usize % 3]), feu * k);
    for i in 0..9 { let u = i as f32 / 8.0; rond(but.x + (u * 9.0 + m.t).sin() * 1.2, but.y - u * 30.0 * g, (4.6 - 1.6 * u) * g, alpha(ton(i, 1.0), fin)); }
    for i in 0..26 { let a = i as f32 * 2.399_963; let r = (i as f32 / 26.0).sqrt() * 17.0 * g; rond(but.x + a.cos() * r + (m.t * 0.6 + i as f32).sin() * 0.7, but.y - 33.0 * g + a.sin() * r * 0.62 - 1.4 * t.min(6.0), 6.2 * g, alpha(ton(i + 9, 0.9), fin)); }
    if t < 0.9 { let k = t / 0.9; for i in 0..16 { let a = i as f32 * 0.3927; let d = Vec2::from_angle(a); trait_(but + d * (12.0 + 40.0 * k), but + d * (22.0 + 74.0 * k), 2.6 * (1.0 - k), alpha(hex(0xfff0b0), 1.0 - k)); } }
}
const TONS: [u32; 6] = [0xff5a48, 0xffc83c, 0x50d880, 0x58a8ff, 0xf070e0, 0xfff0c8];
/// Quinze secondes de fête : ça monte de derrière l'île, ça s'ouvre au-dessus du phare. À la fin, tout le ciel est en or.
fn feu_final(m: &Monde, l: &Lumiere, q: f32) {
    let bouquet = 11.0;
    for i in 0..34 {
        let d = if i < 18 { 0.2 + i as f32 * 0.58 + hasard(i) * 0.25 } else { bouquet + (i - 18) as f32 * 0.11 }; if q < d { continue; }
        let c = hex(if i < 18 { TONS[i as usize * 5 % 6] } else { [0xffc83c, 0xffe48a, 0xffa83c][i as usize % 3] });
        let b = vec2(if i % 4 == 1 { PHARE_X - 14.0 + hasard(i * 5) * 40.0 } else { 74.0 + hasard(i * 5) * 340.0 }, 20.0 + hasard(i * 5 + 1) * 62.0); let a = vec2(b.x + (240.0 - b.x) * 0.45, 214.0);
        let k = (q - d) / 0.8; let p = |k: f32| vec2(a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * (1.0 - (1.0 - k).powi(2)));
        if k < 1.0 { let v: Vec<(Vec2, f32)> = (0..=8).map(|j| { let u = j as f32 / 8.0; (p((k - 0.26 * (1.0 - u)).max(0.0)), 0.2 + 1.5 * u) }).collect(); ruban(&v, alpha(mix(c, WHITE, 0.4), 0.85)); let o = p(k); eclat(o.x, o.y, 4.0, hex(0xfff6d0)); continue; }
        let long = if i >= 18 { 3.0 } else { 1.9 }; let u = (q - d - 0.8) / long; if u >= 1.0 { continue; }
        // Sur la mer aussi.
        let y = HORIZON + 26.0 + hasard(i + 7) * 40.0; lueur(b.x, y, 34.0, 12.0, c, 0.5 * (1.0 - u) * (u * 9.0).min(1.0));
        match if i >= 18 { 9 } else { i % 6 } {
            2 => coeur(b, u, c),
            4 => for (g, h) in [(1.25, c), (0.62, hex(TONS[(i as usize * 5 + 3) % 6]))] { gerbe(b.x, b.y, h, u, g); },
            5 => { let e = 1.0 - (1.0 - u).powi(3); for j in 0..26 { let a = j as f32 * 0.24166; let r = 34.0 * e; let s = b + vec2(a.cos() * r, a.sin() * r * 0.36 + u * u * 12.0); eclat(s.x, s.y, 3.4 * (1.0 - u), c); } gerbe(b.x, b.y, hex(0xfff0c8), u, 0.7); }
            9 => saule(m, b, u, c, 0.8 + 0.5 * hasard(i + 3)),
            _ => gerbe(b.x, b.y, c, u, 1.0 + 0.35 * hasard(i + 3)),
        }
    }
    let _ = l;
}
/// Un cœur, un peu de travers. Personne n'a avoué.
fn coeur(b: Vec2, u: f32, c: Color) {
    let e = 1.0 - (1.0 - u).powi(3); lueur(b.x, b.y, 60.0, 60.0, c, 0.4 * (1.0 - u).powi(2));
    for j in 0..30 { let a = j as f32 / 30.0 * std::f32::consts::TAU; let p = vec2(16.0 * a.sin().powi(3), -(13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos())) * 2.0 * e; let p = b + p + vec2(0.0, u * u * 14.0); rond(p.x, p.y, 1.7 * (1.0 - u * 0.7), alpha(mix(c, WHITE, 0.3), 1.0 - u * u)); }
}
/// Le saule doré, qui retombe longtemps.
fn saule(m: &Monde, b: Vec2, u: f32, c: Color, g: f32) {
    let e = 1.0 - (1.0 - u).powi(3); lueur(b.x, b.y, 74.0 * g, 60.0 * g, c, 0.4 * (1.0 - u).powi(2));
    for j in 0..26 { let a = j as f32 * 0.24166; let p = |u: f32, e: f32| b + vec2(a.cos() * 44.0 * g * e, a.sin() * 26.0 * g * e + u * u * 62.0 * g); let v: Vec<(Vec2, f32)> = (0..=5).map(|i| { let k = i as f32 / 5.0; let w = (u - 0.24 * (1.0 - k)).max(0.0); (p(w, 1.0 - (1.0 - w).powi(3)), 0.2 + 1.0 * k) }).collect(); ruban(&v, alpha(c, (1.0 - u) * 0.95)); let o = p(u, e); if (m.t * 11.0 + j as f32 * 2.3).sin() > 0.2 { eclat(o.x, o.y, 2.2 * (1.0 - u), hex(0xfff6d0)); } }
}

// ------------------------------------------------------------------ Sur l'île

pub fn sur_l_ile(m: &Monde, l: &Lumiere) {
    let t = m.t;
    // Tout ce qui était posé s'envole, et retombe.
    if let Some(q) = m.gag(Gag::Impact) {
        let vol = |d: f32, h: f32, tour: f32| { let k = (q / d).min(1.0); (-4.0 * k * (1.0 - k) * h, tour * k) };
        if m.enleves.contains(&Decor::Maison) { let (y, a) = vol(1.9, 118.0, 6.2832); avec(en(334.0, 190.0 + y) * rot(a) * en(-334.0, -190.0), || crate::decor::maison_seule(m, l)); }
        if m.enleves.contains(&Decor::Tente) { let (y, a) = vol(2.1, 150.0, -6.2832); avec(en(164.0, 202.0 + y) * rot(a), || crate::trucs::dessin(m, l, Truc::TenteVole, q)); }
        for i in 0..5 { let (y, a) = vol(1.5 + 0.12 * i as f32, 70.0 + 26.0 * i as f32, 9.4 + i as f32); avec(en(186.0 + i as f32 * 5.0, 201.0 + y) * rot(a), || { rect(-5.0, -1.4, 10.0, 2.8, l.c(0xa87850)); ovale(5.0, 0.0, 0.9, 1.4, l.c(0xf0d0a0)); }); }
    }
    // Il aiguise son bec : enfin, elle.
    if let Some(q) = m.gag(Gag::Aiguise) { if let Some(g) = m.objets.get(&Objet::Goeland) {
        let k = passage(q, 2.6); let b = (t * 13.0).sin(); let p = vec2(g.x + 10.6, g.y - 5.0 + b * 1.6);
        avec(en(g.x + 12.4, g.y - 1.0) * rot(0.25) * ech(k, k), || { arrondi(-2.0, -9.0, 4.0, 13.0, 0.6, l.o(0x8a94a4)); arrondi(-2.0, -9.0, 2.6, 13.0, 0.6, l.c(0xb8c0cc)); });
        for i in 0..12 { let u = (t * 3.4 + hasard(i)).fract(); let a = -0.9 + hasard(i + 9) * 1.6 + if b > 0.0 { 1.2 } else { -0.8 }; let d = Vec2::from_angle(a); trait_(p + d * 9.0 * u, p + d * (9.0 * u + 2.4), 0.6 * (1.0 - u) * k, hex([0xfff0a0, 0xffb040][i as usize % 2])); }
        eclat(p.x, p.y, 2.6 * k * (0.5 + 0.5 * b.abs()), hex(0xfff8d8));
    } }
    // Elle pique. Tout se fige.
    if let Some(q) = m.gag(Gag::Pique) { let o = vec2(PHARE_X - tour(58.0) - 0.4, GALERIE_Y + 58.0); if q < 0.5 { let k = q / 0.5; for i in 0..7 { let d = Vec2::from_angle(2.2 + i as f32 * 0.32); trait_(o + d * (3.0 + 5.0 * k), o + d * (6.0 + 9.0 * k), 1.2 * (1.0 - k), hex(0xfff0b0)); } } rond(o.x + 1.2, o.y, 1.3, l.o(0x2c2030)); }
    // Il fait bouillir la mer.
    if let Some(q) = m.gag(Gag::Bouillon) {
        let k = passage(q, 9.0); let (x, y) = (92.0, 236.0); lueur(x, y, 46.0, 14.0, hex(0xff8a50), 0.35 * k);
        for i in 0..24 { let u = (t * 1.9 + hasard(i)).fract(); let r = (0.8 + 2.4 * hasard(i + 5)) * (u * 3.1416).sin() * k; let px = x + (hasard(i + 11) - 0.5) * 66.0; let py = y + 2.0 + (hasard(i + 17) - 0.5) * 9.0 - 2.0 * u; ovale(px, py, r, r * 0.8, alpha(l.c(0xf4fcff), 0.9)); ovale(px - r * 0.2, py - r * 0.2, r * 0.6, r * 0.45, alpha(l.mer[1], 0.6)); }
        for i in 0..16 { let u = (t * 0.55 + hasard(i + 30)).fract(); rond(x + (hasard(i + 40) - 0.5) * 50.0 + (u * 6.0 + i as f32).sin() * 5.0, y - 4.0 - 66.0 * u, 3.0 + 9.0 * u, alpha(l.c(0xffffff), 0.5 * k * (1.0 - u) * (u * 6.0).min(1.0))); }
    }
}

// ------------------------------------------------------------------ La voisine

/// Elle arrive en marche arrière : la tête à droite, l'arrière vers nous.
pub fn voisine(m: &Monde, l: &Lumiere, a: &Acteur, tortue: impl FnOnce()) {
    avec(en(2.0 * a.x, 0.0) * ech(-1.0, 1.0), tortue);
    let y = a.y + (m.t * 1.3).sin() * 1.2; let recule = m.gag(Gag::FeuxDeRecul).is_some();
    // Un pare-chocs, deux feux, et le bruit qu'on devine.
    arrondi(a.x - 55.0, y - 6.0, 6.0, 4.4, 1.4, l.o(0x8a94a4));
    let on = recule && (m.t * 2.4).fract() < 0.55;
    for (dy, c) in [(-15.0, 0xfff4d0), (-10.0, 0xff7a3c)] { let p = vec2(a.x - 50.5 + (dy + 15.0) * -0.24, y + dy); if on { lueur(p.x, p.y, 30.0, 26.0, hex(c), 0.9); } rond(p.x, p.y, 2.9, l.o(0x59606e)); rond(p.x, p.y, 2.2, if on { hex(c) } else { l.o(0xb08868) }); }
    if on { for i in 0..3 { let r = 7.0 + i as f32 * 5.0; let v: Vec<(Vec2, f32)> = (0..=8).map(|j| { let u = 3.1416 + (j as f32 / 8.0 - 0.5) * 1.1; (vec2(a.x - 53.0, y - 13.0) + Vec2::from_angle(u) * r, 1.3) }).collect(); ruban(&v, alpha(hex(0xfff0b0), 0.9 - 0.2 * i as f32)); } }
    let Some(q) = m.gag(Gag::Invite) else { return };
    // Le volet s'ouvre. Un bras, une tasse. Puis une chaise : ce n'est pas une question.
    let o = vec2(a.x - 11.0, y - 45.0); let ouvre = lisse(q / 0.3); let tendu = |a: f32, b: f32| lisse((q - a) / 0.6) * (1.0 - lisse((q - b) / 0.5));
    let siege = vec2(a.x - 33.0, y - 30.0); let porte = tendu(3.9, 5.2);
    if q > 3.9 { let p = if q < 4.7 { o.lerp(siege, lisse((q - 3.9) / 0.6)) } else { siege }; avec(en(p.x, p.y) * ech(-1.0, 1.0), || crate::trucs::dessin(m, l, Truc::Chaise, 9.0)); }
    let tasse = tendu(0.4, 3.0); let main = if porte > 0.0 { o.lerp(siege + vec2(3.0, -16.0), porte) } else { o.lerp(vec2(a.x - 58.0, y - 20.0), tasse) }; let k = tasse.max(porte);
    rond(o.x, o.y, 4.0 * ouvre, if l.nuit > 0.3 { hex(0xffd878) } else { l.o(0x6a5a70) }); avec(en(o.x - 1.0, o.y - 4.0) * rot(0.9 * ouvre), || rect(-1.4, 0.0, 1.8, 8.4, l.c(0xe1907a)));
    if k > 0.02 { let c = (o + main) * 0.5 + vec2(4.0, 10.0 * k); courbe(o, c + vec2(0.0, 1.0), main + vec2(0.0, 1.0), 5.0, 3.8, l.o(0xa878b8)); courbe(o, c, main, 4.4, 3.2, l.c(0xc49ad0)); rond(main.x, main.y, 2.3, l.c(0xf6c6a2)); if tasse > 0.0 && q < 2.8 { avec(en(main.x - 1.0, main.y - 1.0) * ech(-1.2, 1.2), || crate::trucs::dessin(m, l, Truc::Tasse, 9.0)); } }
}

// ------------------------------------------------------------------ Le phare gonflable

/// Où passe le bout de la lanterne. Avant l'instant 0, il est encore debout.
fn trajet(t: f32) -> Vec2 {
    let depart = vec2(PHARE_X, GALERIE_Y + 24.0); if t <= 0.0 { return depart + vec2(0.0, -t * 330.0); }
    let p = vec2(232.0 + (t * 3.1 + 0.5).sin() * 138.0 + 26.0 * (t * 7.1).sin(), 76.0 + (t * 4.7 + 1.2).cos() * 44.0 - 14.0 * (t * 8.3).sin());
    depart.lerp(p, lisse(t / 0.5)).lerp(vec2(146.0, 128.0), lisse((t - 3.4) / 0.7))
}
/// Il part en zigzag, tout mou. Puis il pend sur le pin, comme une chaussette.
pub fn ballon(m: &Monde, l: &Lumiere) {
    let t = m.phare.depuis; if m.phare.panne != Some(Panne::Degonfle) { return; }
    let g = 1.0 - 0.4 * lisse(t / 4.0); let long = 92.0 * g; const N: usize = 36;
    // La file : chaque morceau repasse là où la tête est passée.
    let mut file = Vec::with_capacity(N + 1); { let mut u = t; let mut p = trajet(u); file.push(p); for _ in 0..N { let mut reste = long / N as f32; for _ in 0..40 { let q = trajet(u - 0.004); let d = p.distance(q); u -= 0.004; if d >= reste { p = p.lerp(q, reste / d.max(1e-4)); break; } reste -= d; p = q; } file.push(p); } }
    let b = (m.t * 1.5).sin() * (1.0 + 5.0 * (-(t - 4.1).max(0.0) * 1.6).exp()); let pose = lisse((t - 3.9) / 0.3);
    let drape = |k: f32| { let (a, h, z) = (vec2(163.0 + b, 187.0), vec2(150.0, 138.0), vec2(127.0 - b * 0.6, 182.0)); if k < 0.5 { let k = k * 2.0; a.lerp(vec2(163.0, 142.0), k).lerp(vec2(163.0, 142.0).lerp(h, k), k) } else { let k = (k - 0.5) * 2.0; h.lerp(vec2(131.0, 138.0), k).lerp(vec2(131.0, 138.0).lerp(z, k), k) } };
    let v: Vec<Vec2> = (0..=N).map(|i| file[i].lerp(drape(i as f32 / N as f32), pose)).collect();
    // Le souffle, derrière lui.
    if t < 3.9 { let z = v[N]; let d = (z - v[N - 3]).normalize_or_zero(); for i in 0..14 { let u = (t * 3.0 + hasard(i)).fract(); let e = vec2(-d.y, d.x) * (hasard(i + 9) - 0.5) * 16.0 * u; let p = z + d * 34.0 * u + e; rond(p.x, p.y, 1.4 + 4.6 * u, alpha(l.c(0xffffff), 0.7 * (1.0 - u))); } }
    let plat = 0.8 + 0.2 * pose; let large = |i: usize| tour(i as f32 / N as f32 * 113.0) * g * plat * (1.0 + 0.16 * (i as f32 * 1.1 - m.t * 27.0).sin() * (1.0 - pose));
    let cote = |i: usize| { let d = (v[(i + 1).min(N)] - v[i.saturating_sub(1)]).normalize_or_zero(); vec2(-d.y, d.x) };
    for i in 0..N { let c = if i / 6 % 2 == 1 { 0xe0705c } else { 0xfff3de }; let (a, z, u, w) = (v[i], v[i + 1], cote(i), cote(i + 1)); let (r, s) = (large(i), large(i + 1)); poly(&[a - u * r, a + u * r, z + w * s, z - w * s], l.c(c)); let (f0, f1) = if u.x > 0.0 { (0.2, 1.0) } else { (-1.0, -0.2) }; poly(&[a + u * r * f0, a + u * r * f1, z + w * s * f1, z + w * s * f0], l.o(c)); }
    for i in [9usize, 20] { let (p, d) = (v[i], v[i + 1] - v[i]); avec(en(p.x, p.y) * rot(d.y.atan2(d.x) - 1.5708) * ech(g, g), || { arrondi(-2.8, -4.4, 5.6, 9.0, 2.4, l.c(0xfffcec)); arrondi(-1.9, -3.4, 3.8, 7.0, 1.7, l.o(0x8fb4c4)); }); }
    for i in (3..N).step_by(4) { let (p, u, r) = (v[i], cote(i), large(i)); courbe(p - u * r * 0.9, p + (v[i + 1] - v[i]) * 1.6, p + u * r * (0.1 + 0.6 * hasard(i as i32)), 0.4, 0.9, alpha(l.o(0x9c7468), 0.6)); }
    // Le bas, noué comme un ballon. La lanterne, en tête.
    let (z, d) = (v[N], v[N] - v[N - 1]); avec(en(z.x, z.y) * rot(d.y.atan2(d.x) - 1.5708) * ech(g, g), || trace("M-13 0C-6 4 -4 5 -2.600 7L-6 13L0 11L6 13L2.600 7C4 5 6 4 13 0Z", l.o(0xe0705c)));
    let (p, d) = (v[0], v[1] - v[0]); let a = d.y.atan2(d.x) - 1.5708; avec(en(p.x, p.y) * rot(a) * ech(g * (1.0 + 0.1 * (1.0 - pose) * (m.t * 31.0).sin()), g * (1.0 - 0.3 * pose)), || lanterne(m, l, 0.0));
}

// ------------------------------------------------------------------ Tout près de nous

pub fn devant(m: &Monde, l: &Lumiere, v: &Vue) {
    let (w, h) = (v.x1 - v.x0, v.y1 - v.y0); let plein = |c: Color| rect(v.x0 - 8.0, v.y0 - 8.0, w + 16.0, h + 16.0, c);
    if let Some(q) = m.gag(Gag::Lueur) { plein(alpha(hex(0xff9040), 0.26 * (q / 3.4).min(1.0).powi(2) * (0.85 + 0.15 * (m.t * 23.0).sin()))); }
    if let Some(q) = m.gag(Gag::Impact) {
        // Le blanc, l'onde, puis une couronne d'eau tout autour de l'île.
        if q < 0.35 { plein(alpha(hex(0xfff6dc), 0.9 * (1.0 - q / 0.35))); }
        if q < 1.0 { let k = lisse(q / 1.0); for (e, a) in [(1.0, 0.8), (0.8, 0.4)] { let v: Vec<(Vec2, f32)> = (0..=48).map(|i| { let a = i as f32 / 48.0 * std::f32::consts::TAU; (vec2(PHARE_X + a.cos() * 330.0 * k * e, 196.0 + a.sin() * 120.0 * k * e), 9.0 * (1.0 - k)) }).collect(); ruban(&v, alpha(hex(0xfff2d0), a * (1.0 - k))); } }
        for i in 0..70 { let k = (q - 0.75 - 0.12 * hasard(i)) / (0.8 + 0.5 * hasard(i + 3)); if !(0.0..1.0).contains(&k) { continue; } let u = hasard(i + 60) * 2.0 - 1.0; let x = 240.0 + u * 140.0 + u * 30.0 * k; ovale(x, 240.0 - 4.0 * k * (1.0 - k) * (26.0 + 60.0 * hasard(i + 20)), 2.6 * (1.0 - k * 0.6), 3.4 * (1.0 - k * 0.6), alpha(l.c(0xf0fbff), 1.0 - k * k)); }
    }
    if let Some(q) = m.gag(Gag::AuLoin) { let t = q - 1.5; if (0.0..0.5).contains(&t) { plein(alpha(hex(0xfff2d0), 0.75 * (1.0 - t / 0.5))); } }
    // Tout ce que le vent emporte : des traits, des feuilles, des gouttes.
    for (g, s) in [(Gag::SouffleD, 1.0), (Gag::SouffleG, -1.0)] { if let Some(q) = m.gag(g) {
        let k = passage(q, 1.9); let front = v.x0 + (w + 300.0) * q / 0.7; let x0 = |x: f32| if s > 0.0 { x } else { v.x0 + v.x1 - x };
        for i in 0..54 { let u = (q * 2.1 + hasard(i)).fract(); let x = v.x0 - 60.0 + (w + 120.0) * u; if x > front { continue; } let y = v.y0 + h * (0.28 + 0.62 * hasard(i + 60)); let long = 26.0 + 50.0 * hasard(i + 90); trait_(vec2(x0(x - long), y), vec2(x0(x), y + (hasard(i) - 0.5) * 6.0), 0.4 + 1.3 * hasard(i + 33), alpha(l.c(0xffffff), 0.62 * k)); }
        for i in 0..22 { let u = (q * 1.3 + hasard(i + 200)).fract(); let x = v.x0 - 20.0 + (w + 40.0) * u; if x > front { continue; } let y = 120.0 + 96.0 * hasard(i + 210) - 26.0 * (u * 6.0 + i as f32).sin(); avec(en(x0(x), y) * rot(q * 14.0 + i as f32), || ovale(0.0, 0.0, 3.2 * k, 1.5 * k, l.c([0x9fbe68, 0xc8a050, 0xf0e4cc][i as usize % 3]))); }
        // Le nez d'où ça vient, s'il y en a un.
        if m.heros.pose == Pose::Eternue || m.porte(Habit::Main(Truc::Mouchoir)).is_some() { let o = vec2(m.heros.x + s * 8.0, m.heros.y - 29.0); for i in 0..30 { let u = (q * 1.8 + hasard(i + 300)).fract(); let e = (hasard(i + 310) - 0.5) * 78.0 * u; rond(o.x + s * 130.0 * u, o.y + e, 2.0 + 11.0 * u, alpha(l.c(0xffffff), 0.6 * k * (1.0 - u))); } }
    } }
    if let Some(q) = m.gag(Gag::DansLePhare) { dans_le_phare(m, l, v, q); }
}
/// Dans le phare, on n'y voit rien. Il craque une allumette. Il aurait mieux fait de chercher encore.
fn dans_le_phare(m: &Monde, l: &Lumiere, v: &Vue, q: f32) {
    let (w, h) = (v.x1 - v.x0, v.y1 - v.y0); let (cx, cy) = ((v.x0 + v.x1) * 0.5, (v.y0 + v.y1) * 0.5); rect(v.x0 - 8.0, v.y0 - 8.0, w + 16.0, h + 16.0, hex(0x0a0912));
    let e = (h / 270.0).min(w / 380.0); let _ = l; let j = Lumiere::jour();
    let feu = lisse((q - 1.9) / 0.25); let p = vec2(-10.0 - 62.0 * lisse((q - 2.6) / 0.5) + 92.0 * lisse((q - 4.4) / 0.6), 34.0 - 4.0 * (q * 2.0).sin());
    avec(en(cx, cy) * ech(e, e), || {
        if feu > 0.0 {
            let b = 0.92 + 0.08 * (m.t * 17.0).sin(); lueur(p.x, p.y - 14.0, 190.0 * b * feu, 150.0 * b * feu, hex(0xffa850), 0.42); lueur(p.x, p.y - 14.0, 84.0 * b, 74.0 * b, hex(0xffd888), 0.6 * feu);
            // La caisse sort du noir la première, et sa figure ensuite.
            let voit = lisse((q - 2.8) / 0.5); if voit > 0.0 { avec(en(-112.0, 66.0) * ech(5.4, 5.4), || crate::fins::caisse_de_fusees(&j.teinte(0x120c18, 1.0 - 0.85 * voit))); }
            let lui = lisse((q - 4.7) / 0.6); if lui > 0.0 { avec(en(104.0, 14.0) * ech(0.92, 0.92), || crate::rares::visage(m, &j.teinte(0x120c18, 1.0 - 0.8 * lui), &crate::rares::Visage { voit: true, ..Default::default() })); }
            // Une mèche a pris, bien sûr.
            if q > 5.4 { let k = (q - 5.4) / 1.6; let s = vec2(-88.0 + 4.0 * (m.t * 9.0).sin(), 6.0 - 16.0 * k); lueur(s.x, s.y, 46.0, 46.0, hex(0xffe08a), 0.9); for i in 0..14 { let u = (m.t * 3.0 + hasard(i)).fract(); let d = Vec2::from_angle(hasard(i + 7) * 6.2832); trait_(s + d * 20.0 * u, s + d * (20.0 * u + 5.0), 1.4 * (1.0 - u), hex(0xfff0a0)); } eclat(s.x, s.y, 9.0, hex(0xffffff)); }
            avec(en(p.x, p.y) * ech(3.4, 3.4), || crate::trucs::dessin(m, &j, Truc::Allumette, 9.0)); arrondi(p.x - 9.0, p.y - 3.0, 20.0, 17.0, 7.0, hex(0xe8b088)); arrondi(p.x - 7.0, p.y - 5.0, 9.0, 12.0, 4.0, hex(0xf8cca4)); trait_(vec2(p.x + 2.0, p.y + 12.0), vec2(p.x + 22.0, p.y + 90.0), 20.0, hex(0xd09030));
        } else {
            // Rien que ses yeux, qui cherchent. Le frottement d'une allumette.
            let r = (q * 2.6).sin() * 9.0; if !(0.9..1.02).contains(&q) { for x in [84.0, 122.0] { ovale(x, -4.0, 13.0, 13.0, WHITE); rond(x + r, -2.0, 5.4, BLACK); } }
            if q > 1.4 { for i in 0..9 { let u = (q * 6.0 + hasard(i)).fract(); let d = Vec2::from_angle(-2.6 + 2.0 * hasard(i + 4)); trait_(p + d * 22.0 * u, p + d * (22.0 * u + 6.0), 1.6 * (1.0 - u), hex(0xffd070)); } }
        }
    });
    if q > 6.6 { rect(v.x0 - 8.0, v.y0 - 8.0, w + 16.0, h + 16.0, alpha(WHITE, lisse((q - 6.6) / 0.35))); }
}
