//! Côté cuisine : la vaisselle au bord de l'eau, et la guimauve de la veillée.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

const PI: f32 = std::f32::consts::PI;

// ------------------------------------------------------------------ La vaisselle

/// Son assiette de tous les jours, ébréchée, ou la belle, à filet doré. Vue presque de face, son milieu à l'origine.
pub fn assiette(l: &Lumiere, belle: bool, t: f32) {
    ovale(0.0, 0.0, 6.4, 5.4, l.o(0xb8c0cc)); ovale(-0.3, -0.4, 6.0, 5.0, l.c(if belle { 0xffffff } else { 0xe6dccb })); ovale(-0.2, -0.3, 3.7, 3.0, l.c(if belle { 0xeef4fc } else { 0xd8cbb6 }));
    if belle {
        for i in 0..14 { let a = i as f32 / 14.0 * 2.0 * PI; ovale(-0.3 + a.cos() * 5.3, -0.4 + a.sin() * 4.4, 0.6, 0.6, l.c(0xf0c050)); } for i in 0..5 { let a = i as f32 * 1.257; rond(-0.2 + a.cos() * 1.3, -0.3 + a.sin() * 1.1, 0.9, l.c(0x5c8cd8)); } rond(-0.2, -0.3, 0.7, l.c(0xf0c050));
        let q = (t * 0.55).fract(); if q < 0.5 { eclat(3.6, -3.8, 4.4 * (q * 2.0 * PI).sin(), hex(0xfffef0)); }
    } else { poly(&[vec2(3.0, -6.4), vec2(7.0, -5.0), vec2(4.0, -2.6), vec2(3.4, -3.6)], l.mer[2]); trait_(vec2(-3.6, 2.4), vec2(-0.6, -0.4), 0.4, l.o(0x9c8c78)); trait_(vec2(-0.6, -0.4), vec2(0.4, 1.4), 0.4, l.o(0x9c8c78)); }
}
fn casserole(l: &Lumiere) { trait_(vec2(4.0, -3.6), vec2(12.0, -5.0), 1.5, l.o(0x5c4038)); arrondi(-5.0, -5.0, 10.0, 6.4, 1.4, l.c(0x9aa8b8)); rect(1.0, -4.6, 3.6, 5.2, l.o(0x8090a4)); ovale(0.0, -5.0, 5.0, 1.2, l.o(0x4c5468)); }
fn ustensile(m: &Monde, l: &Lumiere, i: usize) { match i { 0 => avec(en(0.0, 2.4), || crate::trucs::dessin(m, l, Truc::Tasse, 9.0)), 1 => casserole(l), 2 => avec(en(0.0, 8.0) * ech(0.8, 0.8), || crate::jeux::poele(l, false)), 3 => assiette(l, false, 0.0), _ => crate::visiteurs::botte(l) } }
/// Ce qu'il y a à laver, à côté de lui. Il en manque dès qu'il en jette.
const TAS: [(f32, f32, f32); 3] = [(141.0, -2.6, 0.0), (134.0, -1.6, -0.1), (150.0, -2.0, 1.5)];
/// Quand chacun part. Le premier à la main, comme les autres.
const DEPART: [f32; 3] = [0.1, 1.2, 2.3];
fn tas(m: &Monde, l: &Lumiere) {
    let jete = m.gag(Gag::Jette); let rendu = m.gag(Gag::Rapporte).is_some_and(|q| q > REPOSE);
    for (i, (x, dy, a)) in TAS.into_iter().enumerate() { if !rendu && jete.is_some_and(|q| q > DEPART[i] - 0.3) { continue; } avec(en(x, sol(x) + dy) * rot(a), || ustensile(m, l, i)); }
    if rendu { avec(en(160.0, sol(160.0) - 3.0), || ustensile(m, l, 4)); }
}
fn gerbe(l: &Lumiere, x: f32, y: f32, q: f32, e: f32) { if !(0.0..0.9).contains(&q) { return; } let k = q / 0.9; for i in 0..12 { let d = (hasard(i) - 0.5) * 2.0; rond(x + d * 15.0 * k * e, y - (k * PI).sin() * (8.0 + 12.0 * hasard(i + 30)) * e, (1.7 * (1.0 - k) + 0.3) * e, alpha(l.c(0xf4fcff), 1.0 - k)); } ovale(x, y + 0.6, (5.0 + 12.0 * k) * e, (0.8 + 1.4 * k) * e, alpha(l.c(0xffffff), 0.6 * (1.0 - k))); }
const LOIN: [(f32, f32); 3] = [(62.0, 222.0), (44.0, 214.0), (76.0, 212.0)];
fn jette(m: &Monde, l: &Lumiere, q: f32) {
    for (i, (x, y)) in LOIN.into_iter().enumerate() { let k = (q - DEPART[i] - 0.1) / 0.8; let a = vec2(108.0, 172.0); if (0.0..1.0).contains(&k) { avec(en(a.x + (x - a.x) * k, a.y + (y - a.y) * k - (k * PI).sin() * 34.0) * rot(-k * 9.0), || ustensile(m, l, i)); } gerbe(l, x, y, q - DEPART[i] - 0.9, 1.0); }
    // Puis rien. Une bulle.
    let u = (q - 5.0) / 1.7; if (0.0..1.0).contains(&u) { let (x, y) = (62.0 + (u * 9.0).sin(), 222.0); if u < 0.8 { let r = 2.4 * lisse(u / 0.4); rond(x, y - r * 0.6, r, alpha(l.c(0xe4f6ff), 0.75)); rond(x - r * 0.3, y - r, r * 0.3, WHITE); } else { for i in 0..5 { let d = Vec2::from_angle(i as f32 * 1.256) * (2.4 + 14.0 * (u - 0.8)); rond(x + d.x, y - 1.6 + d.y, 0.5, alpha(l.c(0xffffff), 5.0 * (1.0 - u))); } } }
}
/// La vague qui prend l'assiette, et qui repasse avec l'autre.
pub const PREND: f32 = 1.1; pub const REND: f32 = 2.7;
fn vague(l: &Lumiere, q: f32) {
    let k = |a: f32| (lisse((q - a + 0.7) / 0.6) * (1.0 - lisse((q - a) / 0.8))).max(0.0); let h = k(PREND).max(k(REND)); if h < 0.02 { return; }
    let y = |x: f32| { let u = ((x - 24.0) / 84.0).clamp(0.0, 1.0); 231.0 - (u.powf(2.6) * 50.0 + 3.0 * (x * 0.3 + q * 8.0).sin()) * h * (1.0 - lisse((x - 108.0) / 10.0)) };
    let v: Vec<Vec2> = (0..=48).map(|i| { let x = 18.0 + i as f32 * 2.1; vec2(x, y(x)) }).chain([vec2(119.0, 233.0), vec2(18.0, 233.0)]).collect(); forme(&v, l.mer[2]);
    let c: Vec<(Vec2, f32)> = (12..=48).map(|i| { let x = 18.0 + i as f32 * 2.1; (vec2(x, y(x)), 0.6 + 2.0 * h * i as f32 / 48.0) }).collect(); ruban(&c, l.c(0xffffff));
    for i in 0..12 { let u = (q * 1.6 + hasard(i)).fract(); rond(100.0 + hasard(i + 7) * 15.0 - u * 6.0, 186.0 + 6.0 * hasard(i + 3) - u * 12.0 + u * u * 26.0, 1.4 * h * (1.0 - u) + 0.1, l.c(0xf4fcff)); }
}
/// Le poulpe rend tout. Il a sorti la main vide en dernier.
const REPOSE: f32 = 5.6;
fn rapporte(m: &Monde, l: &Lumiere, q: f32) {
    let sort = lisse(q / 0.9) * (1.0 - lisse((q - 8.6) / 1.0)); if sort <= 0.0 { return; } let (c, o) = (l.c(0xc484bc), l.o(0xa866a8)); let base = vec2(50.0, 230.0); let t = m.t;
    // Les cinq objets, puis la main.
    const BOUTS: [(f32, f32); 6] = [(80.0, 158.0), (57.0, 148.0), (32.0, 152.0), (10.0, 164.0), (4.0, 192.0), (102.0, 183.0)];
    let tend = lisse((q - 2.0) / 0.7); let pose = lisse((q - REPOSE + 0.9) / 0.9); let paye = m.gag(Gag::Pourboire);
    for (i, (x, y)) in BOUTS.into_iter().enumerate() {
        let main = i == 5; let k = if main { tend * sort } else { lisse((q - 0.5 - 0.16 * i as f32) / 0.6) * sort }; if k <= 0.02 { continue; }
        // Il repose tout d'un seul geste, sur l'herbe.
        let depose = vec2(126.0 + 4.0 * i as f32, 184.0); let bout = vec2(x, y + (t * 2.0 + i as f32).sin() * 1.6); let bout = if main { bout + vec2(0.0, if paye.is_none() { 1.6 * (t * 9.0).sin() * lisse((q - 3.2) / 0.2) } else { 0.0 }) } else { bout.lerp(depose, (pose * 2.0).min(1.0) * (1.0 - lisse((q - REPOSE) / 0.6))) }; let p = base.lerp(bout, k);
        let mi = vec2((base.x * 0.4 + p.x * 0.6) + (p.x - base.x) * 0.25, base.y.min(p.y + 26.0) + 4.0); let v = |e: f32| -> Vec<(Vec2, f32)> { (0..=18).map(|j| { let u = j as f32 / 18.0; (base * (1.0 - u) * (1.0 - u) + mi * 2.0 * u * (1.0 - u) + p * u * u, (7.4 - 4.6 * u) * e) }).collect() };
        ruban(&v(1.0), o); ruban(&v(0.62), c); for (p, w) in v(1.0).iter().skip(4).step_by(3) { rond(p.x + w * 0.24, p.y + w * 0.12, w * 0.16, l.c(0xf4cce4)); }
        if main { // La paume ouverte, vers le haut.
            courbe(p, p + vec2(5.6, 1.4), p + vec2(8.4, -3.4), 3.0, 1.0, c); if let Some(r) = paye { avec(en(p.x + 4.0, p.y - 4.0 - 10.0 * (1.0 - lisse(r / 0.3))) * ech(1.1, 1.1), || assiette(l, true, t)); }
        } else if q < REPOSE { avec(en(p.x, p.y - 3.0) * rot((t * 1.6 + i as f32 * 2.0).sin() * 0.14), || ustensile(m, l, i)); }
    }
    coupe(230.0, || avec(en(base.x, 232.0 + 26.0 * (1.0 - sort) + (t * 1.4).sin()), || { trace("M-17 8C-19 -8 -15 -26 0 -26C15 -26 19 -8 17 8Z", c); trace("M5 -25C16 -22 19 -6 17 8L10 8C13 -4 12 -16 5 -25Z", alpha(l.o(0x8c4c94), 0.45)); for (x, y, r) in [(-9.0, -18.0, 1.8), (3.0, -21.6, 1.6)] { ovale(x, y, r, r * 0.8, alpha(l.c(0xf0c0e0), 0.55)); }
        for d in [-6.0, 6.0] { ovale(d, -8.0, 4.0, 4.4, l.c(0xffffff)); rond(d + 1.6, -8.6, 2.1, l.o(0x2a2436)); rond(d + 1.0, -9.6, 0.7, WHITE); } if paye.is_some() { courbe(vec2(-3.0, -2.6), vec2(0.0, 0.6), vec2(3.0, -2.6), 0.8, 0.8, l.o(0x6a3870)); } else { ligne(-2.4, -2.0, 2.4, -2.4, 0.8, l.o(0x6a3870)); } }));
    ovale(base.x, 230.6, 20.0 * sort, 1.8, alpha(l.c(0xffffff), 0.7));
}
/// Le café dans la porcelaine : l'assiette, à la place de la tasse.
pub fn cafe_chic(m: &Monde) -> bool { m.gag(Gag::Pile).is_some() }
pub fn assiette_de_cafe(l: &Lumiere, t: f32) { trace("M-6.400 -1.600C-4 1.600 4 1.600 6.400 -1.600Z", l.o(0xc8d0dc)); ovale(0.0, -1.7, 6.4, 1.6, l.c(0xffffff)); ovale(0.0, -1.7, 5.0, 1.1, l.c(0xf0c050)); ovale(0.0, -1.6, 4.6, 0.9, l.o(0x5c3830)); for i in 0..3 { let k = (t * 0.6 + i as f32 / 3.0).fract(); courbe(vec2(-2.0 + i as f32 * 2.0, -3.0 - k * 5.0), vec2(0.0 + i as f32, -5.0 - k * 5.0), vec2(-2.0 + i as f32 * 2.0, -7.0 - k * 5.0), 0.8, 0.3, alpha(l.c(0xffffff), 0.7 * (1.0 - k))); } }

// ------------------------------------------------------------------ La veillée

/// Zut, elle gonfle. La taille, de 0 à 1.
fn taille(q: f32) -> f32 { let u = ((q - 2.4) / 5.2).clamp(0.0, 1.0); (u * 5.0).floor().min(4.0) / 5.0 + lisse((u * 5.0).fract() / 0.55) / 5.0 * if u < 1.0 { 1.0 } else { 0.0 } + if u >= 1.0 { 0.2 } else { 0.0 } }
/// Son milieu, sa demi-largeur, sa hauteur.
fn mesures(q: f32) -> (f32, f32, f32, f32) { let k = taille(q); let w = 3.4 + 28.0 * k; let h = 5.4 + 48.0 * k; (197.0 - 9.0 * k, 188.0 + (206.0 - 188.0) * lisse(k / 0.35), w, h) }
fn guimauve(m: &Monde, l: &Lumiere, q: f32) {
    let (x, y, w, h) = mesures(q); let t = m.t; let gros = taille(q); let b = 1.0 + 0.018 * (t * 2.1).sin() + 0.05 * (-(q - 7.6).max(0.0) * 2.0).exp() * (q * 14.0).sin() * gros;
    let (lit, blanc, ombre) = (0.45 * l.nuit, l.c(0xfff4ea), l.o(0xe4c8c0)); let blanc = mix(blanc, hex(0xffe8c8), lit);
    // Le bâton, tant qu'il le tient.
    if m.heros.pose == Pose::Assis || q < 7.0 { let a = vec2(m.heros.x - 10.0, m.heros.y - 13.0); trait_(a, vec2(x + w * 0.2, y - h * 0.5), 0.9, l.o(0x8a5c40)); }
    ovale(x, 206.0, w * 1.05, 2.0 * gros, alpha(l.o(0x4c5040), 0.4));
    let (w, h) = (w * (2.0 - b), h * b); let r = w.min(h) * 0.36; arrondi(x - w, y - h, w * 2.0, h, r, ombre); arrondi(x - w, y - h, w * 1.72, h, r, blanc); ovale(x - w * 0.12, y - h + r * 0.42, w * 0.72, r * 0.3, mix(blanc, WHITE, 0.6));
    // Dorée là où le feu a tapé, croquée là où il a mordu.
    for i in 0..4 { let u = i as f32 / 3.0; ovale(x - w * 0.7 + w * 1.3 * u, y - h * 0.1, w * 0.22, h * (0.05 + 0.04 * hasard(i)), alpha(l.c(0xd89a58), 0.75)); } if gros > 0.5 { lueur(x, y - 4.0, w * 1.2, 15.0, hex(0xffb050), 0.35 * gros); }
}
fn mordu(m: &Monde, l: &Lumiere, q: f32, g: f32) {
    let (x, y, w, h) = mesures(g); let bord = x + w * 0.97; let (hx, hy) = (m.heros.x + if m.heros.pose == Pose::Tire { if m.heros.gauche { 2.0 } else { -8.0 } } else if m.heros.gauche { -5.4 } else { 1.0 }, m.heros.y - 27.0 + if m.heros.pose == Pose::Tire { 3.4 } else { 0.0 }); let y0 = (y - h * 0.62).max(hy - 3.0);
    // La trace des dents, puis le fil qui ne veut pas lâcher.
    for i in 0..3 { rond(bord + 0.6, y0 - 3.4 + 3.4 * i as f32, 2.3, l.o(0xe0c4b8)); }
    let long = (hx - bord).max(1.0); let pend = 1.0 + 26.0 / (long + 5.0) + (m.t * 3.0).sin(); let e = (9.0 / long.sqrt()).clamp(1.2, 4.4); let k = lisse(q / 0.2);
    for (d, s) in [(-1.8, 1.0), (1.4, 0.8), (0.0, 0.5)] { let (a, b) = (vec2(bord - 1.0, y0 + d), vec2(hx, hy + d * 0.6)); let v: Vec<(Vec2, f32)> = (0..=16).map(|i| { let u = i as f32 / 16.0; (a * (1.0 - u) + b * u + vec2(0.0, (u * PI).sin() * pend * s), e * s * k * (1.0 - 0.6 * (u * PI).sin())) }).collect(); ruban(&v, blanche(l, if s < 0.6 { 0xffffff } else { 0xfff0e6 })); }
    ovale(hx + 0.6, hy, 3.4 * k, 2.0 * k, blanche(l, 0xfff6ee));
}
/// Blanche, même la nuit.
fn blanche(l: &Lumiere, c: u32) -> Color { mix(l.c(c), hex(0xfff0e4), 0.42 * l.nuit) }
/// Une nappe de guimauve qui coule, posée sur une ligne.
fn nappage(l: &Lumiere, v: &[(f32, f32)], e: f32, q: f32, g: i32) {
    let k = lisse(q / 0.25); let n = ((v[v.len() - 1].0 - v[0].0) / 2.4) as usize; let sur = |x: f32| v.windows(2).find(|w| x <= w[1].0).map_or(v[v.len() - 1].1, |w| w[0].1 + (w[1].1 - w[0].1) * ((x - w[0].0) / (w[1].0 - w[0].0)));
    let p: Vec<(Vec2, f32)> = (0..=n).map(|i| { let x = v[0].0 + (v[v.len() - 1].0 - v[0].0) * i as f32 / n as f32; (vec2(x, sur(x) - e * 0.2), e * k * (0.75 + 0.35 * hasard(g + i as i32))) }).collect(); ruban(&p, blanche(l, 0xfff6ee)); for (p, w) in &p { rond(p.x, p.y, w * 0.5, blanche(l, 0xfff6ee)); }
    for i in 0..(n / 3).max(2) { let x = v[0].0 + (v[v.len() - 1].0 - v[0].0) * (i as f32 + 0.5 * hasard(g + 50 + i as i32) + 0.25) / (n / 3).max(2) as f32; let long = (3.0 + 9.0 * hasard(g + 80 + i as i32)) * e / 5.0 * (0.3 + 0.7 * lisse(q / 5.0)); let y = sur(x); trait_(vec2(x, y), vec2(x, y + long), 1.7 * e / 5.0, blanche(l, 0xfff0e6)); rond(x, y + long, 1.15 * e / 5.0, blanche(l, 0xfff0e6)); }
}
fn eclate(m: &Monde, l: &Lumiere, q: f32) {
    if q < 0.18 { lueur(188.0, 180.0, 170.0, 130.0, hex(0xfffaf0), 1.0 - q / 0.18); }
    // L'île, repeinte.
    let arrive = q - 0.35; if arrive > 0.0 { let s = |v: &[(f32, f32)], e: f32, g: i32| nappage(l, v, e, arrive - hasard(g) * 0.35, g);
        s(&[(109.0, 153.0), (115.0, 146.6), (128.0, 141.6), (142.0, 139.6), (156.0, 141.0), (166.0, 146.0), (171.0, 153.0)], 6.4, 1); s(&[(139.0, 170.0), (152.0, 175.0), (170.0, 178.6), (190.0, 180.0)], 6.0, 2);
        s(&[(112.0, 191.0), (126.0, 191.0), (138.0, 191.0)], 3.6, 3); s(&[(258.0, 175.0), (271.0, 169.0), (284.0, 175.0)], 5.0, 4); s(&[(318.0, 184.0), (326.0, 175.0), (342.0, 174.0), (350.0, 184.0)], 5.6, 5);
        s(&[(290.0, 148.0), (304.0, 150.0), (318.0, 148.0)], 6.2, 6); s(&[(291.5, 118.0), (304.0, 119.4), (312.0, 118.0)], 4.4, 7); s(&[(290.0, 84.0), (304.0, 84.6), (318.0, 84.0)], 3.4, 8);
        for i in 0..11 { let x = 118.0 + 22.0 * i as f32 + 8.0 * hasard(i + 200); let e = 0.6 + 0.6 * hasard(i + 220); let k = lisse(arrive / 0.3) * e; ovale(x, sol(x) + 1.0, 9.0 * k, 3.4 * k, l.o(0xe8d4cc)); ovale(x - 0.6, sol(x) + 0.2, 8.0 * k, 2.9 * k, blanche(l, 0xfff6ee)); }
        // Et lui.
        let h = &m.heros; if !matches!(h.pose, Pose::Cache) { let (x, y) = (h.x, h.y); s(&[(x - 7.6, y - 41.5), (x - 3.0, y - 46.6), (x + 3.0, y - 46.4), (x + 7.4, y - 41.0)], 4.6, 9); s(&[(x - 6.6, y - 24.4), (x, y - 26.4), (x + 6.4, y - 24.4)], 3.8, 10); }
        if let Some(a) = m.objets.get(&Objet::Goeland) { s(&[(a.x - 7.0, a.y - 1.6), (a.x, a.y - 4.6), (a.x + 4.6, a.y - 8.6)], 3.4, 11); } }
    for i in 0..46 { let a = -PI * (0.02 + 0.96 * hasard(i)); let v = 90.0 + 190.0 * hasard(i + 60); let p = vec2(188.0, 182.0) + Vec2::from_angle(a) * v * q + vec2(0.0, 210.0 * q * q); if q < 1.6 && p.y < 214.0 { rond(p.x, p.y, 1.6 + 3.4 * hasard(i + 120), blanche(l, if i % 3 == 0 { 0xf6dcc8 } else { 0xfff6ee })); } }
}

// ------------------------------------------------------------------ Où ça se dessine

/// Sous le gardien.
pub fn dessous(m: &Monde, l: &Lumiere) { if m.gag(Gag::Pile).is_some() { tas(m, l); } }
pub fn sur_l_ile(m: &Monde, l: &Lumiere) {
    if let Some(q) = m.gag(Gag::VagueAssiette) { vague(l, q); let (a, b) = (vec2(106.0, 183.0), vec2(92.0, 226.0)); if (PREND..PREND + 0.5).contains(&q) { let k = (q - PREND) / 0.5; let p = a.lerp(b, k * k); avec(en(p.x, p.y) * rot(-k * 3.0), || assiette(l, false, 0.0)); } if (REND - 0.6..REND).contains(&q) { let k = lisse((q - REND + 0.6) / 0.6); let p = b.lerp(a, k); avec(en(p.x, p.y) * rot(3.0 - k * 3.0), || assiette(l, true, 0.0)); } }
    if let Some(q) = m.gag(Gag::Jette) { jette(m, l, q); }
    if let Some(q) = m.gag(Gag::Rapporte) { rapporte(m, l, q); }
    if let Some(q) = m.gag(Gag::Eclate) { eclate(m, l, q); } else if let Some(q) = m.gag(Gag::Guimauve) { guimauve(m, l, q); if let Some(r) = m.gag(Gag::Collee) { mordu(m, l, r, q); } if m.heros.pose == Pose::Adosse && m.depuis > 0.8 { crate::visites::zzz(l, m.heros.x + 7.0, m.heros.y - 44.0, m.t); } }
}
