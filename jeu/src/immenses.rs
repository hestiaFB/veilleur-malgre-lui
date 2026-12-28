//! Les scènes rares où tout le décor s'en mêle : la baignoire, la tortue, le studio, le chat.
use crate::decor::{Vue, HORIZON, NIVEAU};
use crate::geants::{petit_phare, phare_seul};
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use crate::visiteurs::ecume;
use macroquad::prelude::*;

type Regard = (Vec2, f32, f32);
pub fn regard(m: &Monde, n: Regard) -> Regard {
    if let Some(q) = m.effet(Effet::Bouchon) { let k = lisse((q - DECOUVRE) / 2.4) * (1.0 - lisse((rempli(m) - 2.6) / 2.6)); return (n.0.lerp(vec2(254.0, 168.0), k), 1.0 - 0.42 * k, 0.0); }
    if let Some(q) = m.gag(Gag::Tortue) { let nez = lisse((q - TOURNE - 0.6) / 1.2) * (1.0 - lisse((q - PARTIE) / 1.4)); let large = lisse((q - PARTIE - 0.6) / 1.8) * 1.0; return (n.0.lerp(vec2(132.0, 156.0), nez).lerp(vec2(232.0, 156.0), large), 1.0 + 0.75 * nez - 0.24 * large, 0.0); }
    n
}
pub fn ile(m: &Monde) -> Affine2 {
    if let Some(q) = m.gag(Gag::Tortue) { let k = levee(q); let n = lisse((q - PARTIE) / 1.5); let r = (q * 2.6).sin(); return en(-4.0 * n * r, -24.0 * k + n * r * 1.8 + tremble(q)) * en(240.0, 240.0) * rot(-0.02 * n + r * 0.009 * n) * en(-240.0, -240.0); }
    if let Some(q) = m.gag(Gag::Demonte) { return en(0.0, -330.0 * hisse(q)); }
    if m.gag(Gag::Robinet).is_some_and(|r| r > 4.4) { let k = lisse((rempli(m) - 4.4) / 1.0); return en(0.0, (m.t * 1.7).sin() * 3.4 * k - 3.0 * k) * en(240.0, 236.0) * rot((m.t * 1.3).sin() * 0.022 * k) * en(-240.0, -236.0); }
    Affine2::IDENTITY
}
pub fn sans_ile(m: &Monde) -> bool { m.gag(Gag::Demonte).is_some_and(|q| hisse(q) >= 1.0) }
pub fn a_part(m: &Monde) -> bool { m.gag(Gag::Demonte).is_some_and(|q| hisse(q) > 0.0) }
pub fn sans_premier_plan(m: &Monde) -> bool { m.effet(Effet::Bouchon).is_some() || m.gag(Gag::Tortue).is_some() || m.gag(Gag::Demonte).is_some() }
pub fn derriere(m: &Monde, l: &Lumiere, v: &Vue) { salle_de_bains(m, l, v); tortue_derriere(m, l, v); studio(m, l, v); chat_derriere(m, l, v); }
pub fn apres_ile(m: &Monde, l: &Lumiere, v: &Vue) { fond_du_bain(m, l, v); tortue_devant(m, l, v); chat_devant(m, l); }
pub fn sur_l_ile(m: &Monde, l: &Lumiere) { canard_phare(m, l); seau_du_chat(m, l); costume(m, l); }
pub fn devant(m: &Monde, l: &Lumiere, v: &Vue) { oeil_immense(m, l, v); seul(m, l, v); }
pub fn ecran(m: &Monde, l: &Lumiere, v: &Vue) { truffe(m, l, v); }

// ------------------------------------------------------------------ Le bouchon
const DECOUVRE: f32 = 4.6; pub const GLISSE: f32 = 8.0;
/// Depuis quand le robinet coule.
fn rempli(m: &Monde) -> f32 { m.gag(Gag::Robinet).unwrap_or(-1.0) }
/// De plein (0) à vide (1), et retour.
pub fn vidange(m: &Monde) -> f32 { m.effet(Effet::Bouchon).map_or(0.0, |t| lisse(t / 5.4) * (1.0 - lisse((rempli(m) - 0.7) / 4.0))) }
fn surface(m: &Monde, v: &Vue) -> f32 { HORIZON + vidange(m) * (v.y1.max(270.0) - HORIZON + 4.0).max(122.0) }
const BONDE: Vec2 = Vec2::new(56.0, 248.0);
const DE_LUI: Vec2 = Vec2::new(452.0, 268.0);
/// Le carrelage, le rebord et les deux robinets. Et ceux qui tournent, quand ils passent derrière l'île.
fn salle_de_bains(m: &Monde, l: &Lumiere, v: &Vue) {
    let Some(t) = m.effet(Effet::Bouchon) else { return }; let r = rempli(m); let k = lisse((t - DECOUVRE) / 1.8) * (1.0 - lisse((r - 4.2) / 1.6));
    if k > 0.0 {
        let l = &l.pres(0.3); let haut = HORIZON - 6.0; let c = |c: u32| alpha(l.c(c), k);
        rect(v.x0, v.y0, v.x1 - v.x0, haut - v.y0, P::V(v.y0, alpha(l.o(0x88b8c4), k), haut, c(0xb4d8dc)));
        let mut y = haut; while y > v.y0 { ligne(v.x0, y, v.x1, y, 1.3, c(0xe0f0ec)); y -= 42.0; } let mut x = -160.0; while x < v.x1 { ligne(x, v.y0, x, haut, 1.3, c(0xe0f0ec)); x += 42.0; } for i in 0..12 { let (x, y) = (-158.0 + (hasard(i) * 18.0).floor() * 42.0, haut - 40.0 - (hasard(i + 9) * 5.0).floor() * 42.0); rect(x + 1.0, y + 0.6, 39.6, 39.2, alpha(l.c(0x7cb0c0), 0.55 * k)); }
        rect(v.x0, haut - 6.0, v.x1 - v.x0, 14.0, P::V(haut - 6.0, c(0xffffff), haut + 8.0, c(0xdce6ec))); rect(v.x0, haut + 7.0, v.x1 - v.x0, 2.6, alpha(l.o(0x8898b0), 0.5 * k));
        // Le shampoing et le savon, au bord.
        avec(en(18.0, haut - 5.0), || { arrondi(-17.0, -72.0, 34.0, 72.0, 7.0, P::H(-17.0, c(0xf0885c), 17.0, alpha(l.o(0xd06840), k))); rect(-7.0, -86.0, 14.0, 15.0, c(0xfff3de)); arrondi(-13.0, -52.0, 26.0, 30.0, 3.0, c(0xfff3de)); avec(en(0.0, -30.0) * ech(0.7, 0.7), || if k > 0.6 { petit_phare(l, 0xe0705c, 0.0) }); });
        avec(en(-42.0, haut - 5.0), || { arrondi(-24.0, -13.0, 48.0, 13.0, 5.5, c(0xf4b0c0)); ovale(-6.0, -10.0, 9.0, 1.8, alpha(WHITE, 0.6 * k)); for (x, r) in [(20.0, 7.0), (29.0, 5.0), (25.0, 3.6)] { rond(x, -14.0 - r, r, alpha(WHITE, 0.6 * k)); } });
        // Deux robinets immenses. Le bec est au-dessus de l'île.
        for (x, c2, i) in [(396.0, 0xe8604c, 0), (520.0, 0x5c8cc0, 1)] { let ouvre = if i == 1 { lisse((r - 0.1) / 0.6) } else { 0.0 }; let (a, b) = (c(0xeef4f8), alpha(l.o(0x92a2b6), k)); arrondi(x - 17.0, haut - 52.0, 34.0, 50.0, 4.0, P::H(x - 17.0, a, x + 17.0, b)); arrondi(x - 23.0, haut - 12.0, 46.0, 9.0, 4.0, b); avec(en(x, haut - 58.0) * rot(ouvre * 2.4), || { for j in 0..3 { avec(rot(j as f32 * 1.0472), || arrondi(-31.0, -6.0, 62.0, 12.0, 6.0, P::V(-6.0, a, 6.0, b))); } rond(0.0, 0.0, 11.0, c(c2)); rond(-3.0, -3.0, 3.4, alpha(WHITE, 0.6 * k)); }); }
        let (a, b) = (c(0xeef4f8), alpha(l.o(0x92a2b6), k)); let bec: Vec<(Vec2, f32)> = [(458.0, haut - 4.0), (458.0, haut - 90.0), (448.0, haut - 126.0), (418.0, haut - 142.0), (386.0, haut - 134.0), (376.0, haut - 108.0)].into_iter().map(|(x, y)| (vec2(x, y), 30.0)).collect(); let fin: Vec<(Vec2, f32)> = bec.iter().map(|(p, _)| (*p + vec2(-6.0, -4.0), 7.0)).collect(); ruban(&bec, b); ruban(&bec.iter().map(|(p, _)| (*p + vec2(-2.0, -1.4), 24.0)).collect::<Vec<_>>(), a); ruban(&fin, alpha(WHITE, 0.8 * k)); arrondi(357.0, haut - 112.0, 38.0, 11.0, 4.0, b);
        if r > 0.6 && r < 5.0 { let bas = surface(m, v).min(v.y1); let w = 11.0 + (m.t * 23.0).sin(); rect(376.0 - w, haut - 102.0, w * 2.0, bas - haut + 102.0, P::H(376.0 - w, c(0xe8fafc), 376.0 + w, c(0x8cd0e0))); for i in 0..3 { let x = 368.0 + i as f32 * 7.0; let u = (m.t * 3.0 + i as f32 * 0.4).fract(); ligne(x, haut - 98.0 + u * 70.0, x, haut - 60.0 + u * 90.0, 2.0, alpha(WHITE, 0.7)); } for i in 0..16 { let u = (m.t * 2.0 + hasard(i)).fract(); let d = (hasard(i + 8) - 0.5) * 2.0; rond(376.0 + d * 54.0 * u, bas - (u * 3.1416).sin() * 26.0 * hasard(i + 3), 4.0 * (1.0 - u) + 1.0, alpha(WHITE, 0.85 * (1.0 - u))); } }
        if r > 0.1 && r < 0.9 { eclat(520.0 + 24.0, haut - 84.0, 10.0 * (1.0 - r / 0.9), WHITE); }
    }
    tourbillon(m, l, v, t, false);
}
/// Le bateau, la baleine et le canard font le manège, puis ils passent par le trou.
fn tourbillon(m: &Monde, l: &Lumiere, v: &Vue, t: f32, devant: bool) {
    if t > 6.4 { return; } let y0 = surface(m, v); let vif = lisse(t / 0.8);
    if !devant { let c = vec2(BONDE.x, (y0 + 34.0).min(BONDE.y)); for b in 0..4 { let pts: Vec<(Vec2, f32)> = (0..=46).map(|i| { let u = i as f32 / 46.0; let a = u * 11.0 + b as f32 * 1.571 - t * 4.2; let r = u.powf(0.8); let k = lisse(u * 1.4); (vec2(c.x + (240.0 - c.x) * u * u + a.cos() * 236.0 * r, c.y + (208.0_f32.max(y0 + 20.0) - c.y) * u * u + a.sin() * 40.0 * r), 0.6 + 3.4 * k * (1.0 - u * 0.4)) }).collect(); if t < 5.4 { ruban(&pts, alpha(WHITE, 0.4 * vif * (1.0 - lisse((t - 4.4) / 1.0)))); } } }
    for (i, (phase, large, haut)) in [(0.0f32, 196.0, 34.0), (2.3, 214.0, 42.0), (4.3, 180.0, 30.0)].into_iter().enumerate() {
        let a = phase + 0.5 * t + 0.42 * t * t; let fin = lisse((t - 4.0 - i as f32 * 0.55) / 0.9); if fin >= 1.0 || ((a.sin() > 0.0) != devant && fin == 0.0) || (fin > 0.0 && !devant) { continue; }
        let p = vec2(240.0 + a.cos() * large, (206.0f32).max(y0 + 6.0) + a.sin() * haut).lerp(BONDE, fin); let e = (0.8 + 0.25 * a.sin()) * (1.0 - fin).max(0.02) * lisse(t / 0.5); let f = if a.sin() > 0.0 { -1.0 } else { 1.0 };
        avec(en(p.x, p.y) * rot(fin * 9.0 + (t * 5.0 + phase).sin() * 0.16) * ech(e * f, e), || match i {
            0 => { trace("M-34 -6L36 -6L27 10L-26 10Z", l.o(0x34507c)); rect(-34.0, -8.6, 70.0, 3.4, l.c(0xfff3de)); rect(-20.0, -22.0, 28.0, 14.0, l.c(0xfff3de)); for x in [-14.0, -6.0, 2.0] { rond(x, -15.0, 2.0, l.o(0x34507c)); } rect(-4.0, -34.0, 8.0, 12.0, l.c(0xe8604c)); ligne(22.0, -8.0, 22.0, -36.0, 1.4, l.o(0x59606e)); trace("M22 -36L36 -31L22 -26Z", l.c(0xf0b840)); for d in [-1.0, 1.0] { trait_(vec2(14.0, -9.0), vec2(14.0 + d * 7.0, -21.0 + (t * 20.0).sin() * 2.0), 2.0, l.c(0xf6c6a2)); } rond(14.0, -14.0, 3.6, l.c(0xf6c6a2)); }
            1 => { trace("M-52 6C-50 -18 -18 -28 14 -22C40 -17 50 -2 46 10C30 18 -30 20 -52 6Z", P::V(-24.0, l.c(0x5c84a8), 14.0, l.o(0x40607c))); trace("M-48 8C-30 20 28 18 46 10C40 2 -20 8 -48 8Z", l.c(0xe8f0f4)); trace("M40 -2C54 -8 58 -20 54 -28C64 -26 70 -22 72 -14C78 -22 86 -22 92 -20C86 -6 68 6 46 8Z", l.o(0x40607c)); rond(-34.0, -4.0, 2.6, WHITE); rond(-34.6, -4.0, 1.5, l.o(0x20202c)); for d in [-1.0, 1.0] { courbe(vec2(-18.0, -24.0), vec2(-18.0 + d * 4.0, -40.0), vec2(-18.0 + d * 13.0, -34.0), 2.6, 1.0, alpha(WHITE, 0.8)); } }
            _ => avec(ech(0.42, 0.42), || crate::visiteurs::canard_nu(m, l)),
        });
        if fin == 0.0 { ecume(m, l, p.x, p.y + 7.0 * e, 70.0 * e); }
    }
}
/// Devant l'île, au fond : tous ceux qu'il a déjà perdus. Le sien les rejoint.
fn fond_du_bain(m: &Monde, l: &Lumiere, v: &Vue) {
    let Some(t) = m.effet(Effet::Bouchon) else { return }; tourbillon(m, l, v, t, true); if t < 2.0 { return; }
    let y0 = surface(m, v); let coule = rempli(m) > 0.5; let sale = l.teinte(0x8ab0a0, 0.3);
    let couche = |l: &Lumiere, p: Vec2, a: f32, e: f32, neuf: bool| { if y0 > p.y - 26.0 && !coule || y0 > p.y + 22.0 { ovale(p.x, p.y + 12.0, 66.0 * e, 5.0, alpha(l.o(0x8898b0), 0.35)); avec(en(p.x, p.y) * rot(a) * ech(e, e) * en(0.0, -46.0), || phare_seul(m, l, 0.0)); if !neuf { for i in 0..5 { let u = -46.0 + i as f32 * 23.0; let c = vec2(p.x + a.sin() * u * e, p.y - a.cos() * u * e - 4.0); courbe(c, c + vec2(3.0, 8.0), c + vec2(-2.0, 15.0), 4.0, 1.0, l.o(0x5c8c68)); } } } };
    if y0 > 230.0 { for (x, y, a, e) in [(-118.0, 300.0, 1.74, 0.84), (36.0, 322.0, 1.46, 0.96), (182.0, 298.0, -1.7, 0.84), (336.0, 324.0, 1.62, 0.98)] { couche(&sale, vec2(x, y), a, e, false); } }
    // Le sien glisse du rocher, et se couche au bout du rang.
    let q = t - GLISSE; if q > 0.0 && m.phare.panne == Some(Panne::Saisi) {
        let k = (q / 1.3).min(1.0); let rebond = if q > 1.3 { (-(q - 1.3) * 4.0).exp() * ((q - 1.3) * 14.0).sin().abs() * 9.0 } else { 0.0 }; let p = vec2(PHARE_X, 146.0).lerp(DE_LUI, lisse(k)) - vec2(0.0, 4.0 * k * (1.0 - k) * 26.0 + rebond); couche(l, p, 1.52 * k * k, 1.0 - 0.06 * k, true);
        if (1.3..2.2).contains(&q) { let u = (q - 1.3) / 0.9; for i in 0..14 { let d = (hasard(i) - 0.5) * 2.0; rond(DE_LUI.x + d * 80.0 * (0.4 + u), DE_LUI.y + 12.0 - 22.0 * u * hasard(i + 5), 3.0 + 8.0 * u, alpha(WHITE, 0.5 * (1.0 - u))); } }
    }
    if rempli(m) > 0.0 && y0 < v.y1 { rect(v.x0, y0.max(250.0), v.x1 - v.x0, (v.y1 - y0.max(250.0)).max(0.0), alpha(l.mer[1], 0.55)); }
}
/// Le canard de bain sort du robinet avec l'eau, monte sur l'île, et fait le phare.
fn canard_phare(m: &Monde, l: &Lumiere) {
    let q = rempli(m) - 1.6; if q < 0.0 { return; } let k = ((q - 1.7) / 0.8).clamp(0.0, 1.0); let s = sol(PHARE_X);
    let p = if q < 1.7 { vec2(376.0, (90.0 + 260.0 * q * q).min(236.0) + if q > 0.76 { (q * 5.0).sin() * 2.0 - 4.0 } else { 0.0 }) } else { vec2(376.0, 232.0).lerp(vec2(PHARE_X + 2.0, s - 4.0), k) - vec2(0.0, 4.0 * k * (1.0 - k) * 54.0) }; let pose = q - 2.5; let e = if pose > 0.0 { 1.0 + 0.2 * (-pose * 5.0).exp() * (pose * 20.0).cos() } else { 1.0 }; let g = 0.34 + 0.2 * k;
    avec(en(p.x, p.y) * ech(g * (2.0 - e), g * e), || crate::visiteurs::canard_nu(m, l));
    if pose > 0.5 && ((pose - 0.5) * 0.8).fract() < 0.55 { let o = p + vec2(-29.0, -56.0) * g / 0.66 * 0.94; let f = (((pose - 0.5) * 0.8).fract() / 0.55 * 3.1416).sin().sqrt(); lueur(o.x, o.y, 60.0, 50.0, hex(0xffe48a), 0.95 * f); for s in [-1.0, 1.0] { poly(&[vec2(o.x, o.y - 2.0), vec2(o.x + s * 230.0, o.y - 19.0), vec2(o.x + s * 230.0, o.y + 19.0), vec2(o.x, o.y + 2.0)], P::H(o.x, alpha(hex(0xfff2c0), 0.75 * f), o.x + s * 230.0, alpha(hex(0xfff2c0), 0.0))); } for x in [-9.0, 0.0] { rond(o.x + x, o.y, 4.0, alpha(hex(0xfffbe0), f)); } }
}

// ------------------------------------------------------------------ La tortue
const OUVRE: f32 = 2.2; const LEVE: f32 = 6.4; const TOURNE: f32 = 10.0; pub const AVALE: f32 = 15.0; pub const PARTIE: f32 = 17.6;
fn tremble(q: f32) -> f32 { let k = if q < OUVRE { (q * 1.4).sin().abs() } else if (LEVE..LEVE + 3.0).contains(&q) { 1.0 } else { 0.0 }; (q * 44.0).sin() * 1.3 * k }
fn levee(q: f32) -> f32 { lisse((q - LEVE) / 2.8) }
const PEAU: [u32; 3] = [0x86b088, 0x628e74, 0xa8cc98];
/// Son œil, au ras de l'eau. Il prend toute la place, et il la cherche encore.
fn oeil_immense(m: &Monde, l: &Lumiere, v: &Vue) {
    let Some(q) = m.gag(Gag::Tortue) else { return }; let t = q - OUVRE; if !(0.0..4.2).contains(&t) { return; }
    let k = lisse(t / 0.8) * (1.0 - lisse((t - 3.5) / 0.7)); let l = &l.pres(0.2); let c = vec2((v.x0 + v.x1) * 0.5 - 16.0, v.y1 + 170.0 - 196.0 * k); let (p, o, n) = (l.c(PEAU[0]), l.o(PEAU[1]), l.o(0x34503f));
    let bord: Vec<Vec2> = (0..=40).map(|i| { let u = i as f32 / 20.0 - 1.0; vec2(c.x + u * 262.0, c.y - 78.0 * (1.0 - u.powi(4)).max(0.0).sqrt() - (u * 9.0).sin() * 3.0) }).chain([vec2(c.x + 262.0, v.y1 + 200.0), vec2(c.x - 262.0, v.y1 + 200.0)]).collect(); forme(&bord, P::V(c.y - 80.0, p, c.y + 80.0, o));
    for i in 0..26 { let (x, y) = ((hasard(i) - 0.5) * 460.0, -46.0 + hasard(i + 5) * 120.0); if (x / 96.0).powi(2) + (y / 60.0).powi(2) > 1.0 { ovale(c.x + x, c.y + y, 13.0 + 9.0 * hasard(i + 9), 8.0 + 6.0 * hasard(i + 12), alpha(o, 0.7)); } }
    // Des algues et de l'herbe, là où personne n'a tondu depuis cent ans.
    for i in 0..15 { let x = c.x - 190.0 + i as f32 * 27.0; let y = c.y - 66.0 + ((x - c.x) / 190.0).powi(4) * 40.0; courbe(vec2(x, y), vec2(x - 3.0, y - 15.0), vec2(x + (m.t * 1.4 + i as f32).sin() * 5.0, y - 24.0 - hasard(i) * 12.0), 5.0, 0.8, l.c(if i % 3 == 0 { 0x6c9c5c } else { 0x9fae69 })); }
    let clin = 1.0 - ((t - 2.2).abs() / 0.14).min(1.0); let ouvre = lisse((t - 0.9) / 0.7) * (1.0 - clin) ; ovale(c.x, c.y + 4.0, 98.0, 62.0, n); ovale(c.x, c.y + 4.0, 92.0, 56.0, l.c(PEAU[2]));
    if ouvre > 0.04 {
        let h = 48.0 * ouvre; ovale(c.x, c.y + 4.0, 84.0, h, l.c(0xfff0c0)); let suit = vec2(((t - 1.4) * 1.7).sin() * 22.0, -10.0); let i = c + suit + vec2(0.0, 4.0);
        // L'iris, coupé par les paupières.
        let ell = |r: f32, e: f32| (0..40).map(|j| { let a = j as f32 * 0.15708; let x = i.x + a.cos() * r * e; let lim = h * (1.0 - ((x - c.x) / 84.0).powi(2)).max(0.0).sqrt() - 1.0; vec2(x, (i.y + a.sin() * r).clamp(c.y + 4.0 - lim, c.y + 4.0 + lim)) }).collect::<Vec<_>>();
        forme(&ell(44.0, 1.0), l.o(0xc8883c)); forme(&ell(39.0, 1.0), l.c(0xf0b850)); for j in 0..16 { let a = j as f32 * 0.3927; let d = Vec2::from_angle(a); let q = i + d * 34.0; if ((q.x - c.x) / 80.0).powi(2) + ((q.y - c.y - 4.0) / h.max(1.0)).powi(2) < 0.9 { trait_(i + d * 20.0, q, 2.4, alpha(l.o(0xc8883c), 0.8)); } } forme(&ell(24.0, 0.8), l.o(0x20202c)); if ouvre > 0.7 { ovale(i.x - 14.0, i.y - 16.0, 9.0, 7.0, WHITE); ovale(i.x + 12.0, i.y + 12.0, 4.0, 3.0, alpha(WHITE, 0.7)); }
        // Dans son œil : l'île.
        if ouvre > 0.8 { avec(en(i.x - 13.0, i.y - 13.0) * ech(0.42, 0.42), || petit_phare(l, 0xe0705c, 0.0)); }
    } else { courbe(vec2(c.x - 86.0, c.y + 4.0), vec2(c.x, c.y + 40.0), vec2(c.x + 86.0, c.y + 4.0), 5.0, 5.0, n); }
    for (y, e) in [(-58.0, 6.0), (-72.0, 3.6)] { courbe(vec2(c.x - 94.0, c.y + y + 34.0), vec2(c.x, c.y + y - 26.0), vec2(c.x + 96.0, c.y + y + 36.0), e, e, o); }
    // L'eau ruisselle.
    for i in 0..22 { let u = (m.t * 0.9 + hasard(i)).fract(); let x = c.x + (hasard(i + 4) - 0.5) * 440.0; ovale(x, c.y - 60.0 + u * u * 120.0, 2.2, 5.0, alpha(l.c(0xe4f6fc), 0.8 * (1.0 - u))); }
}
/// Sa tête, de profil, tournée vers la droite. `ouvre` : ses paupières ; `gueule` : elle mange.
fn tete(l: &Lumiere, t: f32, ouvre: f32, gueule: f32, mache: f32) {
    if gueule > 0.0 { avec(en(2.0, 2.0) * rot(0.5 * gueule), || trace("M-8 0C-2 4 10 4 18 0C17 7 8 9 0 8C-6 7 -9 4 -8 0Z", l.o(PEAU[1]))); ovale(13.0, 5.0, 8.0, 5.0 * gueule, l.o(0x8c3c4c)); }
    trace("M-11 6C-15 -4 -9 -15 3 -15C14 -15 21 -9 21 -2C21 4 15 8 6 9C0 10 -8 10 -11 6Z", l.c(PEAU[0])); trace("M-11 6C-4 7 12 6 21 -2C21 4 15 8 6 9C0 10 -8 10 -11 6Z", l.o(PEAU[1]));
    for (x, y, r) in [(-4.0, -9.0, 2.6), (1.6, -12.0, 2.0), (-7.4, -3.0, 2.2), (-1.4, -4.6, 1.8)] { ovale(x, y, r, r * 0.8, l.o(PEAU[1])); }
    courbe(vec2(20.4, 0.6), vec2(14.0, 3.6 + mache), vec2(6.0, 1.4), 1.1, 0.8, l.o(0x3c5c4c)); rond(18.6, -5.0, 0.7, l.o(0x3c5c4c)); if mache != 0.0 { rond(8.0, 5.0, 3.4 + mache, l.c(PEAU[0])); }
    ovale(9.4, -7.6, 4.0, 4.2, l.o(PEAU[1])); if ouvre > 0.15 { ovale(9.6, -7.2, 3.3, 3.5 * ouvre, l.pres(0.4).c(0xfff0c0)); ovale(10.6, -6.8, 1.7, 2.3 * ouvre, l.o(0x20202c)); rond(11.1, -7.8, 0.6, WHITE); } else { courbe(vec2(6.2, -6.8), vec2(9.6, -4.6), vec2(13.0, -6.8), 0.9, 0.9, l.o(0x3c5c4c)); }
    trace("M4.600 -11.800C7 -14.600 12 -14.400 14.400 -11C11 -12.400 8 -12.400 4.600 -11.800Z", l.c(PEAU[2]));
    for i in 0..5 { let x = -5.0 + i as f32 * 2.0; courbe(vec2(x, -13.4), vec2(x - 0.4, -16.4), vec2(x + (t * 1.6 + i as f32).sin(), -19.0 - hasard(i) * 2.0), 1.1, 0.2, l.c(0x9fae69)); }
}
/// Sa carapace, sous l'île, avec ses nageoires. Dans le repère de l'île.
fn carapace(m: &Monde, l: &Lumiere, nage: f32) {
    let r = |i: f32| (m.t * 2.6 + i).sin() * nage;
    for (x, y, i, s) in [(92.0, 262.0, 0.0, 1.0), (372.0, 264.0, 1.6, 0.8)] { avec(en(x + 14.0, y - 8.0) * rot(0.65 + r(i) * 0.5) * ech(1.9 * s, 1.9 * s), || { trace("M-6 -7C6 -10 30 -6 44 8C34 12 10 12 -6 7Z", P::V(-8.0, l.c(PEAU[0]), 10.0, l.o(PEAU[1]))); for (x, y) in [(8.0, -1.0), (18.0, 1.0), (28.0, 4.0), (12.0, 5.0), (22.0, 7.0)] { ovale(x, y, 3.0, 2.0, alpha(l.o(PEAU[1]), 0.8)); } }); }
    ovale(240.0, 238.0, 158.0, 34.0, P::V(206.0, l.c(0xb08c54), 272.0, l.o(0x7c5c3c))); for i in 0..9 { let x = 104.0 + i as f32 * 34.0; let u = (x - 240.0) / 158.0; let b = 238.0 + 34.0 * (1.0 - u * u).max(0.0).sqrt(); poly(&[vec2(x - 13.0, 230.0), vec2(x + 13.0, 230.0), vec2(x + 15.0 - u * 4.0, b - 13.0), vec2(x, b - 6.0), vec2(x - 15.0 - u * 4.0, b - 13.0)], l.c(0xc8a464)); poly(&[vec2(x - 8.0, 234.0), vec2(x + 8.0, 234.0), vec2(x + 9.0 - u * 3.0, b - 16.0), vec2(x, b - 11.0), vec2(x - 9.0 - u * 3.0, b - 16.0)], l.o(0xa07c48)); }
}
/// Le cou, du rocher jusqu'à la tête.
fn cou(l: &Lumiere, a: Vec2, b: Vec2, e: f32) { let c = vec2(a.x * 0.2 + b.x * 0.8, a.y + 6.0); courbe(a, c, b, 30.0 * e, 20.0 * e, l.o(PEAU[1])); courbe(a + vec2(0.0, -3.0), c + vec2(-3.0, -3.0), b + vec2(-3.0, -1.0), 20.0 * e, 12.0 * e, l.c(PEAU[0])); for i in 0..5 { let q = i as f32 / 5.0; let p = b.lerp(c, 0.15 + q * 0.7); ligne(p.x - 7.0 * e, p.y + 1.0, p.x + 6.0 * e, p.y, 0.8, alpha(l.o(0x3c5c4c), 0.5)); } }
/// Le paysage défile : c'est bien l'île qui avance.
fn tortue_derriere(m: &Monde, l: &Lumiere, v: &Vue) {
    let Some(q) = m.gag(Gag::Tortue) else { return }; let d = lisse((q - PARTIE) / 2.0); let s = (q - PARTIE - 0.6).max(0.0);
    if d > 0.0 {
        // Elle va vers la gauche : tout le reste s'en va vers la droite.
        let w = v.x1 - v.x0 + 260.0; let loin = &l.teinte(0xb4c4dc, 0.35);
        for i in 0..5 { let x = v.x0 - 130.0 - 60.0 * (1.0 - d) + (i as f32 * 0.21 * w + s * 15.0).rem_euclid(w); let k = d * lisse((x - v.x0 + 128.0) / 40.0); if k < 0.99 && s < 4.0 && x > v.x0 + 60.0 { continue; } let y = HORIZON + 3.0; avec(en(x, y), || match i {
            0 => { trace("M-46 0C-34 -20 -20 -24 -8 -16C4 -34 22 -28 34 -10C40 -6 44 -2 48 0Z", loin.o(0x7c9c84)); trace("M-46 0C-20 -6 20 -6 48 0Z", loin.c(0xe8dcb4)); }
            1 => { ovale(0.0, 0.0, 22.0, 4.0, loin.c(0xe8dcb4)); courbe(vec2(-2.0, -2.0), vec2(2.0, -18.0), vec2(9.0, -28.0), 3.0, 1.8, loin.o(0x9c6c58)); for a in [-2.8f32, -2.2, -1.2, -0.5, 0.1] { courbe(vec2(9.0, -28.0), vec2(9.0 + a.cos() * 9.0, -34.0 + a.sin() * 3.0), vec2(9.0 + a.cos() * 17.0, -26.0 + a.sin() * 5.0), 3.0, 0.6, loin.c(0x6ca46c)); } }
            2 => { avec(ech(1.2, 1.2), || petit_phare(loin, 0x5c8cc0, 1.0)); ovale(0.0, 0.0, 14.0, 2.6, loin.o(0x8a7c84)); }
            3 => { trace("M-30 0L-18 -26L-6 -14L8 -36L30 0Z", loin.c(0xf0f8fc)); trace("M8 -36L30 0L10 0L4 -16Z", loin.o(0xb4d0e4)); }
            _ => { for (x, h) in [(-24.0, 16.0), (-12.0, 28.0), (0.0, 20.0), (13.0, 34.0), (26.0, 14.0)] { rect(x - 5.0, -h, 10.0, h, loin.o(0x8a90ac)); for j in 0..(h / 6.0) as i32 { rect(x - 2.6, -h + 3.0 + j as f32 * 6.0, 1.8, 2.4, hex(0xffe9a8)); } } }
        }); }
        for i in 0..26 { let y = HORIZON + 12.0 + hasard(i) * 104.0; let e = (y - HORIZON) / 60.0; let x = v.x0 - 60.0 + (hasard(i + 7) * w + s * 44.0 * e).rem_euclid(w); ligne(x, y, x + 30.0 * e, y, 0.8 + e * 0.7, alpha(WHITE, 0.45 * d)); }
        if (s * 44.0 / w) > 0.0 { let x = v.x0 - 60.0 + (s * 34.0 + 40.0).rem_euclid(w * 1.6); avec(en(x, 196.0) * rot((m.t * 2.0).sin() * 0.12), || { trace("M-7 4L-4 -12L4 -12L7 4Z", l.c(0xe8604c)); rect(-5.4, -5.0, 10.8, 3.6, l.c(0xfff3de)); rond(0.0, -14.0, 2.6, hex(0xffe48a)); ovale(0.0, 4.0, 10.0, 2.0, alpha(WHITE, 0.7)); }); }
    }
    // Elle, dessous. L'eau la cache tant qu'elle ne s'est pas levée.
    let k = levee(q); if k > 0.0 { coupe(NIVEAU + 13.0, || avec(ile(m), || carapace(m, l, d))); }
}
/// Les cascades, la tête et l'écume. Et le phare, qui finit à la mer.
fn tortue_devant(m: &Monde, l: &Lumiere, _v: &Vue) {
    let Some(q) = m.gag(Gag::Tortue) else { return }; let k = levee(q); let nage = lisse((q - PARTIE) / 1.5);
    // L'eau qu'elle soulève retombe du bord de sa carapace : des nappes d'abord, puis des filets, puis des gouttes.
    let w = ile(m); let eau = q - LEVE - 0.2; let (blanc, bleu) = (l.c(0xf4fcff), l.c(0xa4d8e8));
    if (0.0..7.0).contains(&eau) { for i in 0..19 {
        let x = 104.0 + i as f32 * 14.6 + 7.0 * hasard(i); let u = (x - 240.0) / 158.0; let y0 = w.transform_point2(vec2(x, 236.0 + 20.0 * (1.0 - u * u).max(0.0).sqrt())).y - 9.0;
        crate::vague::cascade(l, m.t, i, x, y0, NIVEAU + 15.0, eau - 0.5 * hasard(i + 3), 2.6 + 3.4 * hasard(i + 12), 4.0 + 15.0 * hasard(i + 5));
    } }
    // Elle goutte encore longtemps.
    if (2.0..11.0).contains(&eau) { for i in 0..22 { let g = (m.t * 0.9 + hasard(i)).fract(); let x = 100.0 + hasard(i + 40) * 280.0; let u = (x - 240.0) / 158.0; let y0 = w.transform_point2(vec2(x, 238.0 + 30.0 * (1.0 - u * u).max(0.0).sqrt())).y - 8.0; let y = y0 + 60.0 * g * g; if y < NIVEAU + 13.0 { ovale(x, y, 0.8, 1.6, alpha(blanc, 0.9)); } } }
    // Le phare touche l'eau : une gerbe, puis des bulles.
    if m.phare.panne == Some(Panne::TombeD) { let g = m.phare.depuis - 2.12; let o = vec2(402.0, NIVEAU + 12.0);
        if (0.0..1.5).contains(&g) { let k = g / 1.5; for i in 0..46 { let a = -2.75 + 2.4 * hasard(i); let v = 50.0 + 95.0 * hasard(i + 50); let p = o + vec2((hasard(i + 90) - 0.5) * 40.0 + a.cos() * v * 0.7 * g, a.sin() * v * g + 90.0 * g * g); if p.y < o.y + 3.0 { rond(p.x, p.y, (1.2 + 3.4 * hasard(i + 7)) * (1.0 - 0.6 * k), alpha(if i % 4 == 0 { bleu } else { blanc }, 1.0 - k * k)); } } for r in [0.5, 1.0] { ecume(m, l, o.x, o.y + 2.0 * r, (50.0 + 90.0 * k) * r * (1.0 - k * k)); } }
        if (0.9..5.0).contains(&g) { for i in 0..7 { let u = (g * 0.9 + hasard(i)).fract(); rond(o.x + (hasard(i + 4) - 0.5) * 40.0, o.y - 1.0 - 2.0 * u, 2.6 * u * (1.0 - lisse((g - 3.6) / 1.4)), alpha(WHITE, 0.7 * (1.0 - u))); } }
    }
    if k > 0.0 { for (x, e) in [(150.0, 110.0), (250.0, 130.0), (346.0, 96.0)] { ecume(m, l, x, NIVEAU + 13.0 + (m.t * 1.6 + x).sin(), e * k); } }
    if nage > 0.0 { for i in 0..5 { let u = (m.t * 0.6 + i as f32 / 5.0).fract(); ecume(m, l, 392.0 + u * 90.0, 240.0 + i as f32 * 4.0, 44.0 * (1.0 - u) * nage); } }
    let h = q - TOURNE; if h > 0.0 {
        let sort = lisse(h / 1.6); let recule = lisse((q - PARTIE + 0.3) / 1.0); let b = vec2(96.0, 262.0).lerp(vec2(94.0, 152.0), sort).lerp(vec2(64.0, 196.0), recule) + vec2(0.0, (m.t * 1.4).sin() * 1.6 + nage * (m.t * 2.6).sin() * 3.0) + vec2(if (AVALE - 0.35..AVALE + 0.1).contains(&q) { 9.0 } else { 0.0 }, 0.0);
        let mange = lisse((q - AVALE + 0.8) / 0.3) * (1.0 - lisse((q - AVALE) / 0.12)); let mache = if (AVALE + 0.1..AVALE + 1.5).contains(&q) { ((q - AVALE) * 11.0).sin() * 1.2 } else { 0.0 }; let f = if recule > 0.5 { -1.0 } else { 1.0 };
        coupe(NIVEAU + 13.0, || { cou(l, vec2(128.0, 254.0), b + vec2(0.0, 13.0), 1.25); avec(en(b.x, b.y) * ech(f * 1.9, 1.9) * rot(if recule > 0.5 { 0.04 } else { -0.04 }), || tete(l, m.t, if (m.t * 0.31).fract() < 0.05 { 0.1 } else { 1.0 }, mange, mache)); });
        if q > AVALE + 0.5 && q < AVALE + 1.5 { let u = q - AVALE - 0.5; for i in 0..3 { rond(b.x + 30.0 + i as f32 * 5.0, b.y - 18.0 - u * 26.0 - i as f32 * 6.0, 2.0 + u * 4.0, alpha(WHITE, 0.7 * (1.0 - u))); } }
        ecume(m, l, b.x + 6.0, NIVEAU + 13.0, 56.0 * sort);
    }
}
/// Vrai quand l'île n'est plus dans l'eau : plus d'écume à ses pieds.
pub fn au_sec(m: &Monde) -> bool { m.gag(Gag::Tortue).is_some_and(|q| q > LEVE + 0.4) || m.gag(Gag::Demonte).is_some_and(|q| (TAPIS * 0.6..REPRISE + 2.2).contains(&q)) }

// ------------------------------------------------------------------ Coupez !
const TAPIS: f32 = 3.2; const CIEL: f32 = 3.4; const LAMPE: f32 = 5.6; pub const MUE: f32 = 6.6; const HISSE: f32 = 9.6; pub const REPRISE: f32 = 17.0;
/// La fin remonte tout en trois secondes. `d` : quand ça commence, `n` : combien de temps.
fn retour(q: f32, d: f32, n: f32) -> f32 { ((q - REPRISE - d) / n).clamp(0.0, 1.0) }
fn hisse(q: f32) -> f32 { let k = ((q - HISSE) / 1.7).clamp(0.0, 1.0); let r = retour(q, 1.5, 0.7); let rebond = if q > REPRISE + 2.2 { 0.02 * (-(q - REPRISE - 2.2) * 5.0).exp() * ((q - REPRISE - 2.2) * 22.0).sin().abs() } else { 0.0 }; let h = k * k * (1.0 - r * r) + rebond; if h < 0.002 { 0.0 } else { h } }
/// Derrière le ciel, il y avait un studio.
fn studio(m: &Monde, l0: &Lumiere, v: &Vue) {
    let Some(q) = m.gag(Gag::Demonte) else { return }; let w = v.x1 - v.x0; let l = &Lumiere::jour(); let nuit = 1.0 - 0.45 * lisse((q - LAMPE) / 0.2) * (1.0 - retour(q, 0.1, 0.3)); let n = |c: u32| mix(hex(0x14121c), l.c(c), nuit);
    // Le ciel : une toile peinte, qui se décroche.
    let c = q - CIEL; let tombe = (c / 0.9).clamp(0.0, 1.0); let tombe = tombe * tombe * (1.0 - lisse(retour(q, 0.2, 0.9)));
    if tombe > 0.0 {
        rect(v.x0, v.y0, w, HORIZON - v.y0 + 2.0, P::V(v.y0, n(0x34303c), HORIZON, n(0x5c5464))); let mut x = v.x0 + 20.0; while x < v.x1 { ligne(x, v.y0, x, HORIZON, 1.0, n(0x4a4452)); x += 46.0; }
        // Les passerelles, les projecteurs, une échelle, une sortie.
        for y in [26.0, 34.0] { ligne(v.x0, y, v.x1, y, 2.6, n(0x8a8496)); } for i in 0..16 { let x = v.x0 + i as f32 * w / 15.0; ligne(x, 26.0, x + w / 30.0, 34.0, 1.2, n(0x8a8496)); }
        for (i, x) in [70.0, 176.0, 392.0].into_iter().enumerate() { let a = [0.5, 0.15, -0.45][i]; ligne(x, 34.0, x, 44.0, 2.0, n(0x59606e)); avec(en(x, 48.0) * rot(a), || { arrondi(-10.0, -6.0, 20.0, 21.0, 4.0, n(0x2c2838)); poly(&[vec2(-10.0, 15.0), vec2(10.0, 15.0), vec2(14.0, 22.0), vec2(-14.0, 22.0)], n(0x4a4452)); ovale(0.0, 16.0, 9.0, 2.4, hex(0xfff0c0)); poly(&[vec2(-8.0, 17.0), vec2(8.0, 17.0), vec2(48.0, 150.0), vec2(-48.0, 150.0)], P::V(17.0, alpha(hex(0xfff0c0), 0.28), 150.0, alpha(hex(0xfff0c0), 0.0))); }); }
        for x in [30.0, 44.0] { ligne(x, 60.0, x - 5.0, HORIZON, 1.8, n(0xc89a60)); } for i in 0..8 { let y = 66.0 + i as f32 * 12.0; ligne(29.4 - i as f32 * 0.6, y, 43.6 - i as f32 * 0.6, y, 1.5, n(0xc89a60)); }
        rect(436.0, 104.0, 26.0, HORIZON - 104.0, n(0x6a7a8c)); rect(436.0, 104.0, 13.0, HORIZON - 104.0, n(0x7c8c9c)); rond(452.0, 134.0, 1.6, n(0xf0c860)); arrondi(436.0, 92.0, 26.0, 9.0, 1.6, hex(0x3cc878)); trace_fleche(449.0, 96.5);
        // Le soleil était une lampe, tenue par une perche. Clic.
        let (x, y, soleil) = crate::decor::astre(m); let y = y.max(62.0); let on = nuit > 0.99; ligne(x, 34.0, x, y - 14.0, 3.0, n(0x59606e)); let (r, vif) = (17.0, if on { hex(if soleil { 0xffe08a } else { 0xf4f0dc }) } else { n(0x8a8090) }); if on { lueur(x, y, 80.0, 80.0, vif, 0.7); } arrondi(x - 9.0, y - 27.0, 18.0, 11.0, 2.0, n(0x2c2838)); rond(x, y, r + 2.6, n(0x2c2838)); rond(x, y, r, vif); ligne(x + 13.0, y + 9.0, x + 13.0, y + 34.0, 0.9, n(0xd8d0c8)); rond(x + 13.0, y + 35.0, 2.0, n(0xe8604c));
        if (0.0..0.35).contains(&(q - LAMPE)) { eclat(x + 13.0, y + 35.0, 9.0, WHITE); }
    }
    if tombe < 1.0 && c > 0.0 && q < REPRISE + 1.12 { let y = tombe * (HORIZON + 40.0 - v.y0); let bas = HORIZON + 1.0; let haut = v.y0 + y; if haut < bas { let l = l0; let mou = tombe * 26.0; let pli: Vec<Vec2> = (0..=24).map(|i| { let x = v.x0 + w * i as f32 / 24.0; vec2(x, haut + (i as f32 * 1.3).sin() * mou * 0.4 + mou * ((i as f32 / 24.0 - 0.5) * 2.0).powi(2)) }).chain([vec2(v.x1, bas), vec2(v.x0, bas)]).collect(); forme(&pli, P::V(haut, l.ciel[1], bas, l.ciel[4])); for i in 0..12 { let x = v.x0 + w * (i as f32 + 0.5) / 12.0; courbe(vec2(x, haut + 10.0), vec2(x + 5.0 * tombe, (haut + bas) * 0.5), vec2(x, bas), 0.4, 2.6 * tombe + 0.1, alpha(l.ciel[0], 0.4)); } let (x, y0, _) = crate::decor::astre(m); if crate::decor::astre_leve(m) && y0 + y < bas - 18.0 { rond(x, y0 + y, 16.0, alpha(l.orbe[0], 0.9)); } rect(v.x0, haut - 3.0, w, 3.6, alpha(l0.o(0xb8825a), if tombe > 0.0 { 1.0 } else { 0.0 })); } }
    if tombe >= 1.0 { for i in 0..22 { let x = v.x0 + w * i as f32 / 21.0; ovale(x, HORIZON + 1.0 + hasard(i) * 3.0, 17.0, 6.0 + 4.0 * hasard(i + 4), mix(hex(0x14121c), if i % 2 == 0 { l0.ciel[1] } else { l0.ciel[3] }, nuit)); } }
    // La mer : un tapis. On le roule vers la gauche, et il y a un plancher dessous.
    let r = retour(q, 0.9, 1.1); let k = lisse(q / TAPIS) * (1.0 - r); if k <= 0.0 { return; } let x = v.x1 + 20.0 - (w + 70.0) * k; let bas = v.y1.max(270.0);
    if x < v.x1 { let a = x.max(v.x0); poly(&[vec2(a, HORIZON), vec2(v.x1, HORIZON), vec2(v.x1, bas), vec2(a, bas)], P::V(HORIZON, n(0xb08a64), bas, n(0xd8b080))); for i in 0..18 { let u = i as f32 / 17.0; let (xa, xb) = (240.0 + (u - 0.5) * w * 1.05, 240.0 + (u - 0.5) * w * 2.1); if xa > a { ligne(xa, HORIZON, xb, bas, 1.0, n(0x8a6848)); } else { let t = ((a - xa) / (xb - xa)).clamp(0.0, 1.0); if xb > a { ligne(a, HORIZON + (bas - HORIZON) * t, xb, bas, 1.0, n(0x8a6848)); } } } }
    if x > v.x0 - 26.0 { let g = 9.0 + 15.0 * k; poly(&[vec2(x - g, HORIZON - g * 0.8), vec2(x + g, HORIZON - g * 0.8), vec2(x + g * 1.5, bas), vec2(x - g * 1.5, bas)], P::H(x - g, l0.mer[0], x + g * 1.2, mix(l0.mer[2], BLACK, 0.25))); for i in 0..7 { let y = HORIZON + 8.0 + i as f32 * 17.0; let d = ((y * 0.2 - x * 0.12).sin()) * g * 0.5; ligne(x + d - 5.0, y, x + d + 5.0, y, 1.4, alpha(WHITE, 0.6)); } ovale(x, HORIZON - g * 0.8, g, g * 0.5, n(0xe8d0a8)); for i in 1..4 { let e = g * (1.0 - i as f32 * 0.26); ovale(x, HORIZON - g * 0.8, e, e * 0.5, if i % 2 == 1 { l0.mer[1] } else { n(0xe8d0a8) }); }
        // Il pousse de toutes ses forces.
        if q < TAPIS || r > 0.0 { avec(en(x + g + 13.0, 200.0 - (m.t * 20.0).sin().abs() * 0.8) * ech(-1.25, 1.25), || crate::fins::machiniste(l, m.t, vec2(9.0, -25.0))); } }
}
fn trace_fleche(x: f32, y: f32) { ligne(x - 6.0, y, x + 5.0, y, 1.6, WHITE); poly(&[vec2(x + 3.0, y - 3.2), vec2(x + 8.0, y), vec2(x + 3.0, y + 3.2)], WHITE); }
/// La mouette aussi était un costume. Dedans, une mouette plus petite.
fn costume(m: &Monde, l: &Lumiere) {
    let Some(q) = m.gag(Gag::Demonte) else { return }; let t = q - MUE; if t < 0.0 || q > REPRISE + 2.4 { return; }
    avec(en(271.0, 167.0), || {
        // Le costume se dégonfle et pend sur l'ardoise.
        let k = lisse((t - 0.7) / 0.6); avec(en(-7.0 * k, 4.0 * k) * ech(1.35 + 0.3 * k, 1.35 * (1.0 - 0.62 * k)), || { let blanc = l.c(0xffffff); trace("M-10 1C-7 -4 2 -5 5 -9C6 -12 11 -12 12 -8C12 -3 7 3 0 4C-5 4 -9 3 -10 1Z", blanc); trace("M-10 1C-6 -4 0 -4 3 -1C-1 2 -6 3 -10 1Z", l.o(0xb8c4d4)); trace("M12 -9L18 -7.400L12 -6Z", l.c(0xf7a03c)); if k < 0.5 { rond(9.4, -9.0, 0.7, l.o(0x2a2436)); } else { ligne(8.4, -9.8, 10.4, -8.2, 0.5, l.o(0x59606e)); ligne(10.4, -9.8, 8.4, -8.2, 0.5, l.o(0x59606e)); } });
        // La fermeture éclair descend.
        let z = lisse(t / 0.7); if k < 1.0 { ligne(2.0, -9.0, 2.0 - 5.0 * z, -9.0 + 13.0 * z, 1.6, l.o(0x59606e)); rond(2.0 - 5.0 * z, -9.0 + 13.0 * z, 1.5, l.c(0xf0c860)); }
        // Elle s'étire, enfin.
        let s = lisse((t - 0.6) / 0.5); if s > 0.0 { let ouf = if (1.2..2.6).contains(&t) { ((t - 1.2) * 7.0).sin() } else { 0.0 }; avec(en(9.0 * s, -5.0 * s) * ech(0.82, 0.82), || { for x in [-1.6, 1.6] { ligne(x, 0.0, x, 4.6, 0.8, l.c(0xf7a03c)); } ovale(0.0, -4.0, 6.0, 4.8, l.c(0xd8dce4)); ovale(1.0, -3.0, 3.6, 3.2, l.c(0xf4f4f8)); rond(2.6, -11.0, 3.8, l.c(0xe8ecf2)); trace("M6 -12L10.500 -10.600L6 -9.600Z", l.c(0xf7a03c)); rond(4.0, -11.8, 0.8, l.o(0x2a2436)); for d in [-1.0, 1.0] { courbe(vec2(d * 3.0, -5.0), vec2(d * 8.0, -8.0 - 4.0 * ouf), vec2(d * 11.0, -5.0 - 8.0 * ouf), 2.4, 0.7, l.o(0xa8b4c8)); } if (1.2..2.4).contains(&t) { for i in 0..3 { let u = ((t - 1.2) * 1.4 + i as f32 / 3.0).fract(); ovale(8.0 + i as f32 * 3.0, -16.0 - u * 6.0, 0.9, 1.4, alpha(l.c(0xbfe6f0), 1.0 - u)); } } }); }
    });
}
/// Tout est parti. Il reste un plancher, un rond de lumière, et lui, avec son café.
fn seul(m: &Monde, l: &Lumiere, v: &Vue) {
    let Some(q) = m.gag(Gag::Demonte) else { return }; let h = hisse(q); if h <= 0.0 { return; } let haut = -330.0 * h;
    // Les cordes qui hissent l'île.
    if h < 1.0 { for x in [118.0, 200.0, 300.0, 362.0] { ligne(x, v.y0 - 4.0, x, 206.0 + haut, 1.4, l.o(0xc8a878)); rond(x, 206.0 + haut, 2.4, l.o(0x59606e)); } }
    let k = lisse((q - HISSE - 1.2) / 0.6) * (1.0 - retour(q, 1.0, 0.5)); if k > 0.0 { rect(v.x0, v.y0, v.x1 - v.x0, v.y1 - v.y0, alpha(hex(0x0c0a14), 0.42 * k)); poly(&[vec2(238.0, 34.0), vec2(250.0, 34.0), vec2(300.0, 234.0), vec2(188.0, 234.0)], P::V(34.0, alpha(hex(0xfff0c0), 0.34 * k), 234.0, alpha(hex(0xfff0c0), 0.12 * k))); ovale(244.0, 234.0, 58.0, 11.0, alpha(hex(0xfff0c0), 0.5 * k)); }
    let y = 204.0 + 30.0 * lisse((q - HISSE) / 0.5) * (1.0 - retour(q, 1.9, 0.3)); avec(en(0.0, y - 204.0), || crate::heros::dessiner(m, &l.pres(0.5 * k)));
}

// ------------------------------------------------------------------ Le chat
const BOND: f32 = 4.2; const SURGIT: f32 = 6.6; const TATE: f32 = 9.4; const TAPES: f32 = 12.4; const FIXE: f32 = 13.6; const PLOUF: f32 = 15.6; pub const PHARE: f32 = 18.0; pub const CHUTE: f32 = 22.4; const LECHE: f32 = 23.6; const NEZ: f32 = 26.0; const COUCHE: f32 = 30.6;
const FOURRURE: [u32; 4] = [0xf0a458, 0xd07c3c, 0xa85c2c, 0xfff3de];
/// De combien il a déjà poussé le phare : trois petites poussées, de plus en plus franches.
pub fn poussee(m: &Monde) -> f32 { m.gag(Gag::Chat).map_or(0.0, |q| { let t = q - PHARE; 0.05 * lisse((t - 0.9) / 0.5) + 0.07 * lisse((t - 2.2) / 0.5) + 0.16 * lisse((t - 3.7) / 0.7) }) }
/// Ce que dit sa tête.
struct Mine { regard: Vec2, pupille: f32, paupiere: f32, langue: f32, ferme: bool }
/// Où il est, de face, derrière l'île. Et de combien il penche.
fn place(q: f32) -> (Vec2, f32) {
    let monte = lisse((q - SURGIT) / 0.8); let penche = lisse((q - PLOUF - 0.5) / 0.5) * (1.0 - lisse((q - PLOUF - 1.9) / 0.4)) + 0.8 * lisse((q - CHUTE - 0.5) / 0.4) * (1.0 - lisse((q - CHUTE - 1.1) / 0.3)); let part = lisse((q - NEZ + 0.6) / 0.7);
    (vec2(374.0 - 34.0 * penche, 290.0 - 168.0 * monte + 30.0 * penche + 190.0 * part), -0.24 * penche)
}
/// La patte : où est le bout, et de combien elle est sortie.
fn patte(m: &Monde, q: f32) -> Option<(Vec2, f32)> {
    if q > LECHE && q < NEZ - 0.6 { return Some((vec2(361.0, 142.0 + (q * 6.0).sin() * 4.0), 1.0)); }
    let s = seau(q); let bord = vec2(s.x + 10.0, s.y - 5.0); let repos = vec2(340.0, 188.0); let aller = |a: f32, b: f32| lisse((q - a) / 0.35) * (1.0 - lisse((q - b) / 0.3));
    if q > TATE && q < PLOUF + 0.8 {
        // Du bout des coussinets, il hésite, il touche, il retire. Puis deux petites tapes.
        let k = if q < TATE + 1.6 { lisse((q - TATE) / 0.9) * (1.0 - lisse((q - TATE - 1.25) / 0.16)) } else { aller(TAPES - 0.5, PLOUF + 0.25) }; if k < 0.02 { return Some((repos, 0.4)); }
        let tape = |a: f32| { let u = q - a; if (0.0..0.34).contains(&u) { (u / 0.34 * 3.1416).sin() } else { 0.0 } }; let leve = tape(TAPES - 0.12) + tape(TAPES + 0.42) + 1.5 * tape(PLOUF - 0.3); let flotte = if q < TATE + 1.6 { vec2(5.0 * (1.0 - lisse((q - TATE - 0.8) / 0.2)), (q * 9.0).sin() * 1.6 * (1.0 - lisse((q - TATE - 0.9) / 0.1))) } else { vec2(0.0, 0.0) };
        return Some((repos.lerp(bord + flotte + vec2(leve * 7.0, -leve * 10.0), k), 0.4 + 0.6 * k));
    }
    let t = q - PHARE; if (0.0..CHUTE - PHARE + 0.5).contains(&t) {
        let k = (lisse(t / 0.6) - 0.35 * lisse((t - 1.5) / 0.2) + 0.35 * lisse((t - 1.9) / 0.3) - 0.3 * lisse((t - 2.8) / 0.2) + 0.3 * lisse((t - 3.4) / 0.3)).clamp(0.0, 1.0); let c = if m.phare.panne.is_some() { vec2(296.0, 146.0) } else { crate::decor::pivot(m).transform_point2(vec2(PHARE_X + crate::decor::tour(44.0) + 6.0, GALERIE_Y + 44.0)) }; return Some((repos.lerp(c, k), 0.4 + 0.6 * k));
    }
    if q > SURGIT + 0.8 && q < NEZ - 0.6 { Some((repos, 0.4)) } else { None }
}
/// Le seau : posé, un peu poussé, au bord, puis au fond.
fn seau(q: f32) -> Vec2 { let b = vec2(264.0, sol(264.0) + 1.4); let k = 0.24 * lisse((q - TAPES) / 0.12) + 0.3 * lisse((q - TAPES - 0.54) / 0.12) + 0.46 * lisse((q - PLOUF + 0.1) / 0.14); let p = b + vec2(-26.0, 9.0) * k; let t = (q - PLOUF).max(0.0); p + vec2(-22.0 * t, 90.0 * t * t) }
fn seau_du_chat(m: &Monde, l: &Lumiere) { let Some(q) = m.gag(Gag::Chat) else { return }; let p = seau(q); if p.y > 244.0 { return; } let a = -(q - PLOUF).max(0.0) * 5.0 + if q > TAPES + 0.6 { -0.09 * (1.0 + 0.4 * (q * 6.0).sin()) } else { 0.0 }; avec(en(p.x, p.y) * rot(a), || crate::seau::seul(l)); }
/// Vrai quand le chat joue avec le seau : il n'est plus à sa place.
pub fn a_pris_le_seau(m: &Monde) -> bool { m.gag(Gag::Chat).is_some() }
fn mine(m: &Monde, q: f32) -> Mine {
    let lampe = vec2(-3.6, -5.0); let bas = vec2(-3.6, 4.4); let lui = vec2(-4.4, 3.0); let ailleurs = vec2(4.2, -3.8); let cligne = (m.t * 0.23).fract() < 0.03;
    let (regard, pupille, paupiere) = if q < TATE - 0.5 { (lampe, 1.35, 0.0) } else if q < TATE + 1.3 { (bas, 1.0, 0.1) } else if q < TAPES - 0.6 { (ailleurs, 0.6, 0.35) } else if q < FIXE { (bas, 1.0, 0.15) } else if q < PLOUF - 0.2 { (lui, 0.5, 0.45) } else if q < PLOUF + 1.9 { (bas + vec2(-0.6, 1.0), 1.75, 0.0) } else if q < PHARE + 1.5 { (lampe, 1.1, 0.0) } else if q < PHARE + 3.3 { (lui, 0.5, 0.45) } else if q < CHUTE + 1.1 { (bas, 1.75, 0.0) } else { (vec2(0.0, 2.0), 0.8, 0.5) };
    Mine { regard, pupille, paupiere, langue: if q > LECHE { 0.5 + 0.5 * (q * 6.0).sin() } else { 0.0 }, ferme: cligne || (q > LECHE && (q * 6.0).sin() < 0.0) }
}
/// Sa tête, de face, centrée en (0, 0) et large de 76.
fn tete_de_chat(m: &Monde, l: &Lumiere, q: &Mine) {
    let (r, s, z, b, n) = (l.c(FOURRURE[0]), l.o(FOURRURE[1]), l.o(FOURRURE[2]), l.c(FOURRURE[3]), l.o(0x59303c));
    let o = (m.t * 0.7).sin().max(0.93) - 0.93; for (d, c) in [(-1.0, r), (1.0, s)] { avec(ech(d, 1.0) * rot(o * 3.0), || { trace("M35 -6C39 -20 40 -34 37 -45C27 -41 15 -33 7 -25Z", c); trace("M31 -13C34 -22 35 -31 34 -38C27 -35 20 -30 14 -25Z", l.c(0xf4b0a4)); for i in 0..3 { let x = 19.0 + i as f32 * 4.0; courbe(vec2(x, -22.0), vec2(x + 3.0, -27.0), vec2(x + 2.0 + i as f32, -32.0), 1.6, 0.3, b); } }); }
    trace("M-39 2C-41 -20 -22 -30 0 -30C22 -30 41 -20 39 2C39 10 43 14 45 17C39 18 36 19 32 20C24 30 10 32 0 32C-10 32 -24 30 -32 20C-36 19 -39 18 -45 17C-43 14 -39 10 -39 2Z", P::H(-38.0, r, 40.0, mix(r, s, 0.8)));
    for (x, h) in [(-10.0, 10.0), (0.0, 13.0), (10.0, 10.0)] { ruban(&[(vec2(x, -29.0 + f32::abs(x) * 0.16), 5.4), (vec2(x * 0.9, -29.0 + h * 0.6), 3.6), (vec2(x * 0.8, -29.0 + h), 0.4)], z); } for d in [-1.0, 1.0] { for y in [2.0, 10.0] { courbe(vec2(d * 39.0, y - 2.0), vec2(d * 31.0, y), vec2(d * 25.0, y - 1.0), 3.2, 0.4, z); } }
    for x in [-15.5, 15.5] {
        if q.ferme { courbe(vec2(x - 9.0, -4.0), vec2(x, 2.0), vec2(x + 9.0, -4.0), 1.7, 1.7, n); continue; }
        ovale(x, -3.0, 10.4, 9.8, n); ovale(x, -3.0, 9.0, 8.4, P::V(-11.0, l.pres(0.7).c(0xa8d060), 6.0, l.pres(0.7).c(0xe4f090))); let p = vec2(x, -3.0) + q.regard * (1.0 - 0.3 * (q.pupille - 1.0).max(0.0)); ovale(p.x, p.y, (3.0 * q.pupille).min(6.6), (6.0 + q.pupille).min(7.6), l.o(0x20202c)); rond(p.x - 1.6, p.y - 3.0, 1.9, WHITE); rond(p.x + 1.6, p.y + 2.6, 0.9, alpha(WHITE, 0.7));
        if q.paupiere > 0.0 { let h = -13.2 + 20.0 * q.paupiere; forme(&(0..=12).map(|i| { let a = 3.1416 + i as f32 / 12.0 * 3.1416; vec2(x + a.cos() * 10.8, (-3.0 + a.sin() * 10.2).min(h)) }).chain([vec2(x + 10.4, h), vec2(x - 10.4, h)]).collect::<Vec<_>>(), r); ligne(x - 9.0, h, x + 9.0, h, 1.4, n); }
    }
    ovale(0.0, 24.0, 7.0, 5.0, b); if q.langue > 0.0 { trace("M-4 17C-4 26 4 26 4 17Z", l.c(0xf0809c)); }
    for d in [-1.0, 1.0] { ovale(d * 7.0, 15.0, 9.4, 6.8, b); for (a, y) in [(16.0, 14.0), (13.0, 17.0), (11.0, 13.0)] { rond(d * a * 0.8, y, 0.6, alpha(z, 0.7)); } } trace("M-5 6.500C-2.500 5.200 2.500 5.200 5 6.500C4 9.600 1.600 11.600 0 11.900C-1.600 11.600 -4 9.600 -5 6.500Z", l.c(0xf08c8c)); ovale(-1.6, 7.4, 1.6, 0.8, alpha(WHITE, 0.5));
    for d in [-1.0, 1.0] { courbe(vec2(0.0, 11.6), vec2(d * 1.8, 17.4), vec2(d * 8.0, 15.6), 1.1, 0.7, n); for y in [11.0, 15.0, 19.0] { courbe(vec2(d * 14.0, y), vec2(d * 32.0, y - 4.0), vec2(d * 54.0, y - 4.0 + (y - 15.0) * 1.4 + (m.t * 2.0).sin()), 0.8, 0.3, alpha(l.c(0xffffff), 0.9)); } }
}
/// Deux yeux qui s'allument au loin, un bond, puis lui, assis derrière l'île.
fn chat_derriere(m: &Monde, l: &Lumiere, v: &Vue) {
    let Some(q) = m.gag(Gag::Chat) else { return }; let l = &l.pres(0.35); let (r, s, z, b) = (l.c(FOURRURE[0]), l.o(FOURRURE[1]), l.o(FOURRURE[2]), l.c(FOURRURE[3]));
    if q < BOND { let k = lisse((q - 0.6) / 0.25); let x = 116.0 + (q * 1.15).sin() * 62.0; let y = HORIZON + 9.0; let ferme = (1.9..2.05).contains(&q) || (3.0..3.12).contains(&q); if k > 0.0 { trace_oreilles(l, x, y, k); if !ferme { for d in [-1.0, 1.0] { lueur(x + d * 7.0, y, 13.0, 9.0, hex(0xb8f070), 0.8 * k); ovale(x + d * 7.0, y, 3.8, 3.2, alpha(hex(0xd8f888), k)); ovale(x + d * 7.0 + (q * 1.15).cos() * 1.2, y, 1.0, 2.8, hex(0x20202c)); } } ovale(x, y + 7.0, 24.0, 2.0, alpha(WHITE, 0.4 * k)); } }
    // Le bond : tout le ciel, d'un bord à l'autre, après une lumière qui ne se laisse pas attraper.
    let t = (q - BOND) / 1.5; if (0.0..1.0).contains(&t) {
        let p = vec2(40.0 + 440.0 * t, HORIZON + 70.0 - (t * 3.1416).sin() * 178.0); let a = -0.75 + 1.6 * t; lueur(p.x + 130.0 * (1.0 - t * 0.6), p.y - 26.0 + 60.0 * t, 40.0, 40.0, hex(0xfff2c0), 0.8);
        avec(en(p.x, p.y) * rot(a) * ech(1.45, 1.45), || { let bat = (t * 9.0).sin();
            let queue: Vec<(Vec2, f32)> = (0..=10).map(|i| { let u = i as f32 / 10.0; (vec2(-52.0 - 48.0 * u, -8.0 - 18.0 * (u * 2.4 + bat).sin()), 13.0 - 5.0 * u) }).collect(); ruban(&queue, s); for (x0, x1, y1, c) in [(-44.0, -74.0, 26.0, s), (34.0, 80.0, -2.0, s), (-38.0, -62.0, 34.0, r), (42.0, 88.0, 10.0, r)] { courbe(vec2(x0, 4.0), vec2((x0 + x1) * 0.5, 20.0), vec2(x1, y1), 20.0, 12.0, c); ovale(x1, y1, 8.4, 7.4, b); }
            trace("M-58 -4C-52 -28 -14 -30 14 -26C40 -23 58 -14 56 4C44 22 4 22 -22 20C-44 20 -60 12 -58 -4Z", P::V(-28.0, r, 22.0, mix(r, b, 0.5))); for i in 0..6 { let x = -44.0 + i as f32 * 15.0; courbe(vec2(x, -25.0 + (x / 40.0).powi(2) * 6.0), vec2(x + 5.0, -14.0), vec2(x + 2.0, -5.0), 5.0, 0.6, z); }
            avec(en(68.0, -14.0) * rot(0.1) * ech(0.72, 0.72), || tete_de_chat(m, l, &Mine { regard: vec2(4.6, -2.0), pupille: 1.7, paupiere: 0.0, langue: 0.0, ferme: false })); });
    }
    let e = q - BOND - 1.45; if (0.0..1.3).contains(&e) { let k = e / 1.3; for i in 0..40 { let d = (hasard(i) - 0.5) * 2.0; ovale(452.0 + d * 120.0 * k, 236.0 - (k * 3.1416).sin() * (40.0 + 150.0 * hasard(i + 6)), 4.0 + 3.0 * hasard(i + 2), 6.0, alpha(l.c(0xf0fbff), 1.0 - k)); } }
    if q > SURGIT && q < NEZ + 0.2 {
        let (p, a) = place(q); coupe(218.0, || avec(en(p.x, p.y) * rot(a), || {
            let w = (m.t * if (FIXE..PLOUF).contains(&q) { 4.0 } else { 1.5 }).sin(); let queue: Vec<(Vec2, f32)> = (0..=14).map(|i| { let k = i as f32 / 14.0; (vec2(48.0 + k * 22.0 + (k * 4.0 + w).sin() * 8.0, 100.0 - k * 100.0), 14.0 - 4.0 * k) }).collect(); ruban(&queue, s); for i in [4, 7, 10, 13] { let (p, e) = queue[i]; ligne(p.x - e * 0.4, p.y, p.x + e * 0.4, p.y + 0.8, 3.4, z); }
            trace("M-36 116C-46 62 -32 18 0 14C36 18 56 62 50 116Z", P::H(-42.0, r, 52.0, s)); trace("M-22 116C-28 72 -18 32 -2 30C14 32 20 72 14 116Z", b); for (y, w) in [(50.0f32, 13.0), (67.0, 15.0), (84.0, 15.0)] { courbe(vec2(47.0 - (66.0 - y).abs() * 0.1, y), vec2(38.0, y + 3.0), vec2(42.0 - w, y + 1.0), 4.6, 0.6, z); }
            let doute = if (TATE + 1.4..TAPES - 0.6).contains(&q) { 0.14 } else if q < TATE - 0.5 { (q * 1.6).sin() * 0.07 } else { 0.0 }; avec(rot(doute), || tete_de_chat(m, l, &mine(m, q)));
        })); ecume(m, l, p.x + 4.0, 218.0, 108.0);
    }
    // Couché en rond, tout autour de l'île. Il respire.
    let t = lisse((q - COUCHE) / 1.4); if t > 0.0 { let souffle = (m.t * 1.3).sin(); avec(en(0.0, 70.0 * (1.0 - t)), || {
        let h = 74.0 + souffle * 2.0; coupe(236.0, || { let dos: Vec<Vec2> = (0..=36).map(|i| { let a = 3.1416 + i as f32 / 36.0 * 3.1416; vec2(248.0 + a.cos() * 196.0, 214.0 + a.sin() * h) }).chain([vec2(444.0, 240.0), vec2(52.0, 240.0)]).collect(); forme(&dos, P::V(214.0 - h, r, 232.0, s)); for i in 0..11 { let a = 3.36 + i as f32 * 0.268; let d = vec2(a.cos() * 196.0, a.sin() * h); let c = vec2(248.0, 214.0); ruban(&[(c + d * 0.99, 2.0), (c + d * 0.94 + vec2(2.0, 0.0), 8.0), (c + d * 0.86 + vec2(4.0, 0.0), 7.0), (c + d * 0.72 + vec2(2.0, 0.0), 0.6)], z); } for i in 0..44 { let a = 3.2 + i as f32 * 0.068; let d = vec2(a.cos() * 196.0, a.sin() * h); let c = vec2(248.0, 214.0); courbe(c + d * 0.99, c + d * 1.01, c + d * (1.025 + 0.02 * hasard(i)) + vec2(3.0, 0.0), 4.0, 0.6, r); } });
    }); }
    let _ = v;
}
fn trace_oreilles(l: &Lumiere, x: f32, y: f32, k: f32) { avec(en(x, y + 7.0 - 7.0 * k), || { let c = l.o(0x4c3448); ovale(0.0, 3.0, 17.0, 10.0, c); for d in [-1.0, 1.0] { avec(ech(d, 1.0), || trace("M15 0L16 -17L3 -7Z", c)); } }); }
/// Devant l'île : la patte, puis la tête posée et la queue qui fait le tour.
fn chat_devant(m: &Monde, l: &Lumiere) {
    let Some(q) = m.gag(Gag::Chat) else { return }; let l = &l.pres(0.35); let (r, s, z, b) = (l.c(FOURRURE[0]), l.o(FOURRURE[1]), l.o(FOURRURE[2]), l.c(FOURRURE[3]));
    if let Some((h, k)) = patte(m, q) { let (p, _) = place(q); if q > SURGIT + 0.6 {
        let e = p + vec2(-20.0, 44.0); let coude = (e + h) * 0.5 + vec2(10.0, 16.0 - 10.0 * k); let dir = (h - coude).normalize_or_zero(); courbe(e, coude, h, 23.0, 16.0, s); courbe(e + vec2(0.0, -2.0), coude + vec2(0.0, -2.4), h + vec2(0.0, -1.0), 17.0, 12.0, r);
        for u in [0.3, 0.5, 0.7] { let c = e * (1.0 - u) * (1.0 - u) + coude * 2.0 * u * (1.0 - u) + h * u * u; let d = ((h - e).normalize_or_zero()).perp() * 8.6; courbe(c - d, c + (h - e).normalize_or_zero() * 3.0, c + d * 0.3, 3.6, 0.6, z); }
        // La patte, ses quatre doigts, ses coussinets, et les griffes à moitié sorties pour le phare.
        avec(en(h.x, h.y) * rot(dir.y.atan2(dir.x)), || { ovale(0.0, 0.0, 11.4, 10.0, b); let ouvre = if q > PHARE && q < CHUTE + 0.5 { 1.0 } else { 0.0 }; for (i, y) in [-6.6f32, -2.3, 2.3, 6.6].into_iter().enumerate() { let x = 7.4 - y.abs() * 0.36; if ouvre > 0.0 { trace_griffe(x + 3.4, y * 1.15, y * 0.05); } ovale(x, y * (1.0 + 0.16 * ouvre), 4.6, 2.9, b); ovale(x + 1.8, y * (1.0 + 0.16 * ouvre), 2.0, 1.5, l.c(0xf4a0a0)); if i < 3 { ligne(x - 1.0, y + 2.2, x + 2.0, y + 2.2, 0.5, l.o(0xc8a890)); } } ovale(-1.0, 0.0, 4.4, 4.8, l.c(0xf4a0a0)); });
    } }
    let f = q - PLOUF - 0.5; if (0.0..1.2).contains(&f) { let k = f / 1.2; let c = vec2(224.0, 244.0); for i in 0..22 { let d = (hasard(i) - 0.5) * 2.0; ovale(c.x + d * 40.0 * k, c.y - (k * 3.1416).sin() * (16.0 + 46.0 * hasard(i + 6)), 2.4, 3.4, alpha(l.c(0xf0fbff), 1.0 - k)); } for i in 0..2 { let u = (k * 1.2 - i as f32 * 0.2).clamp(0.0, 1.0); ovale(c.x, c.y, 36.0 * u, 7.0 * u, alpha(WHITE, 0.4 * (1.0 - u))); } }
    let t = lisse((q - COUCHE) / 1.4); if t > 0.0 { let souffle = (m.t * 1.3).sin(); avec(en(0.0, 80.0 * (1.0 - t)), || {
        // La queue fait le tour par devant.
        let queue: Vec<(Vec2, f32)> = (0..=22).map(|i| { let u = i as f32 / 22.0; let a = 0.1 + u * 1.95; (vec2(250.0 + a.cos() * 184.0, 222.0 + a.sin() * 32.0), 27.0 - 11.0 * u) }).collect(); ruban(&queue, s); ruban(&queue.iter().map(|(p, e)| (*p - vec2(0.0, 2.4), e * 0.7)).collect::<Vec<_>>(), r); for i in [3, 7, 11, 15, 19] { let (p, e) = queue[i]; courbe(p - vec2(1.0, e * 0.5), p + vec2(3.0, 0.0), p + vec2(0.0, e * 0.42), 5.0, 2.0, z); } let (p, _) = queue[22]; rond(p.x + (m.t * 0.9).sin() * 2.0, p.y, 9.0, b);
        // La tête sur les pattes. Il dort.
        ovale(96.0, 250.0, 70.0, 12.0, alpha(l.mer[2], 0.5)); for x in [70.0, 104.0] { ovale(x, 247.0, 25.0, 10.0, r); ovale(x - 14.0, 248.0, 11.0, 8.6, b); for i in 0..3 { ligne(x - 21.0 + i as f32 * 4.0, 246.0, x - 22.0 + i as f32 * 4.0, 252.0, 0.8, l.o(0xc8a890)); } } avec(en(86.0, 219.0 + souffle * 1.2) * rot(-0.1) * ech(1.02, 1.0), || tete_de_chat(m, l, &Mine { regard: vec2(0.0, 0.0), pupille: 1.0, paupiere: 0.0, langue: 0.0, ferme: true }));
        for i in 0..3 { let u = (m.t * 0.28 + i as f32 / 3.0).fract(); rond(48.0 - u * 16.0 + (u * 7.0).sin() * 3.0, 196.0 - u * 40.0, 1.6 + 3.0 * u, alpha(WHITE, 0.55 * (1.0 - u))); }
    }); }
}
fn trace_griffe(x: f32, y: f32, a: f32) { avec(en(x, y) * rot(a), || trace("M0 -1.100C2.600 -1.100 5 0 6 2C3.600 1.600 1.600 1.400 0 1.100Z", hex(0xfff6ea))); }
/// Il a fini. Il vient voir qui regarde.
fn truffe(m: &Monde, l: &Lumiere, v: &Vue) {
    let Some(q) = m.gag(Gag::Chat) else { return }; let t = q - NEZ; if !(0.0..4.6).contains(&t) { return; } let l = &l.pres(0.4); let c = vec2((v.x0 + v.x1) * 0.5, (v.y0 + v.y1) * 0.5); let k = lisse(t / 0.7) * (1.0 - lisse((t - 4.0) / 0.6)); let contre = lisse((t - 1.0) / 0.4) * (1.0 - lisse((t - 3.7) / 0.3)); let renifle = if contre > 0.5 { (t * 13.0).sin() } else { 0.0 }; let e = 4.3 + 0.75 * contre;
    // La buée de son souffle.
    if contre > 0.0 { lueur(c.x - 34.0, c.y + 66.0, 74.0 + 10.0 * renifle, 40.0, WHITE, 0.5 * contre); lueur(c.x + 34.0, c.y + 66.0, 74.0 + 10.0 * renifle, 40.0, WHITE, 0.5 * contre); }
    avec(en(c.x + (t * 1.2).sin() * 5.0, c.y + 24.0 + 330.0 * (1.0 - k)) * rot((t * 1.1).sin() * 0.05) * ech(e, e), || { avec(ech(1.0, 1.0), || tete_de_chat(m, l, &Mine { regard: vec2((t * 1.9).sin() * 1.6 * (1.0 - contre), 2.0 * contre), pupille: 1.9, paupiere: 0.0, langue: 0.0, ferme: (2.7..2.85).contains(&t) }));
        // Le nez écrasé contre la vitre, et ses moustaches qui plient.
        if contre > 0.0 { ovale(0.0, 8.6, (7.4 + renifle * 0.3) * contre, 4.8 * contre, l.c(0xf4a0a0)); ovale(0.0, 8.8, 5.4 * contre, 3.2 * contre, l.c(0xf8bcb4)); for d in [-1.0, 1.0] { ovale(d * 2.8, 10.0, 1.1, 0.8 + 0.2 * renifle, l.o(0x8c4048)); } } });
    let trace_ = (t - 3.8).max(0.0); if trace_ > 0.0 { ovale(c.x, c.y + 66.0, 30.0, 19.0, alpha(WHITE, 0.3 * (1.0 - trace_ / 0.8).max(0.0))); }
}
