//! Trois jeux où il perd : la balance, les ricochets, le cerf-volant.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use crate::sieste::Bete;
use macroquad::prelude::*;

const PI: f32 = std::f32::consts::PI;
/// Une mouette posée, sans histoire. `ouvert` : elle crie.
pub fn posee(l: &Lumiere, t: f32, ouvert: bool) {
    for x in [-0.8, 1.0] { ligne(x, -2.0, x, 0.0, 0.5, l.c(0xf7a03c)); ligne(x - 0.6, 0.0, x + 1.2, 0.0, 0.6, l.c(0xf7a03c)); }
    trace("M-7.600 -4C-5 -8.600 0 -10 3 -8.400C5.400 -6.600 4.400 -2.600 1 -1.600C-2 -0.900 -5 -2 -7.600 -4Z", l.c(0xffffff)); trace("M-8.400 -4.200C-6 -7.600 -2 -8.200 1.600 -6.800C0.600 -4 -3 -2.800 -8.400 -4.200Z", l.o(0xc4ccd8)); trait_(vec2(-8.2, -4.2), vec2(-6.0, -4.6), 0.9, l.o(0x4c5468));
    avec(en(3.0, -8.4) * rot((t * 0.9).sin() * 0.14), || { rond(0.6, -2.4, 3.1, l.c(0xffffff)); trait_(vec2(0.0, 0.4), vec2(0.5, -1.6), 4.0, l.c(0xffffff)); if ouvert { avec(en(3.2, -2.2) * rot(-0.4), || trace("M-0.400 -0.900L5.400 -0.200L-0.400 0.700Z", l.c(0xf7a03c))); avec(en(3.2, -1.8) * rot(0.3), || trace("M-0.400 -0.500L4.800 0.300L-0.400 0.900Z", l.o(0xe88830))); } else { trace("M3.200 -3L8.600 -1.700L8.200 -0.800L3.200 -0.900Z", l.c(0xf7a03c)); } rond(1.7, -3.0, 0.65, l.o(0x2a2436)); ligne(0.8, -4.0, 2.6, -3.6, 0.4, l.o(0x6a7080)); });
}

// ------------------------------------------------------------------ La balance

/// Le milieu du plateau, son dessus, le milieu du cadran.
const PLAT: f32 = 234.0; const CADRAN: Vec2 = vec2(251.0, 150.0); const R: f32 = 10.6;
fn dessus() -> f32 { sol(PLAT) - 3.6 }
/// Les copines : où elles se posent, dans quel sens, et quand elles arrivent.
const COPINES: [(f32, f32, f32, f32); 8] = [(222.0, 0.0, 1.0, 0.0), (244.0, 0.0, -1.0, 0.35), (251.0, -61.0, -1.0, 0.7), (221.0, -10.0, 1.0, 1.0), (234.6, -45.6, 1.0, 1.25), (245.0, -10.0, -1.0, 1.5), (222.0, -20.0, -1.0, 1.75), (235.0, -56.0, -1.0, 2.0)];
/// L'aiguille fait ses trois tours, puis elle saute.
const TOURS: f32 = 2.1; const SAUTE: f32 = 4.3;
/// De 0 à 1, un tour de cadran.
fn poids(m: &Monde) -> f32 {
    let pres = |x: f32, y: f32, c: f32| (1.0 - (x - c).abs() / 9.0).clamp(0.0, 1.0).min(1.0) * if y < dessus() + 1.6 && y > dessus() - 9.0 { 1.0 } else { 0.0 };
    let lui = if matches!(m.heros.pose, Pose::Pompes) || m.heros.y > dessus() + 1.6 { 0.0 } else { (1.6 - (m.heros.x - PLAT).abs() / 8.0).clamp(0.0, 1.0) };
    let elle = m.objets.get(&Objet::Goeland).map_or(0.0, |a| pres(a.x, a.y, 224.0)); let crabe = m.objets.get(&Objet::Crabe).map_or(0.0, |a| if a.y < dessus() + 1.6 { (1.6 - (a.x - PLAT).abs() / 8.0).clamp(0.0, 1.0) } else { 0.0 });
    0.17 * lui + elle * (0.44 + 0.05 * (m.t * 13.0).sin()) + crabe * (0.5 + 0.012 * (m.t * 17.0).sin()) + 0.006 * (m.t * 8.0).sin() * lui
}
fn balance(m: &Monde, l: &Lumiere) {
    let (x, y) = (PLAT, sol(PLAT) + 0.4); let vol = m.gag(Gag::Volee); let tasse = vol.map_or(0.0, |q| 1.4 * lisse(q / 2.0));
    ovale(x + 2.0, y + 1.0, 19.0, 1.5, alpha(l.o(0x4c5040), 0.4));
    arrondi(CADRAN.x - 2.0, CADRAN.y + 8.0, 4.0, y - CADRAN.y - 8.0, 0.8, l.c(0xf4ecd8)); rect(CADRAN.x + 0.6, CADRAN.y + 8.0, 1.4, y - CADRAN.y - 9.0, l.o(0xd0c0a8));
    arrondi(x - 14.0, y - 1.8, 32.0, 2.2, 0.8, l.o(0x4a6690)); arrondi(x - 13.0, y - 4.0 + tasse, 26.0, 2.6, 0.9, l.c(0x5c88b8)); for i in 0..6 { ligne(x - 10.0 + i as f32 * 4.0, y - 3.2 + tasse, x - 8.0 + i as f32 * 4.0, y - 3.2 + tasse, 0.5, l.o(0x3c5880)); }
    rond(CADRAN.x, CADRAN.y, R + 1.6, l.c(0xe8604c)); rond(CADRAN.x, CADRAN.y, R, l.c(0xfffaec));
    for i in 0..20 { let a = i as f32 / 20.0 * 2.0 * PI - PI / 2.0; let u = Vec2::from_angle(a); let g = i % 5 == 0; trait_(CADRAN + u * (R - 1.0), CADRAN + u * (R - if g { 3.6 } else { 2.2 }), if g { 0.9 } else { 0.5 }, l.o(if i > 12 { 0xd04838 } else { 0x4a4458 })); }
    let k = poids(m); let mut a = k * 2.0 * PI; let mut parti = None;
    if let Some(q) = vol { a += (0.5 * lisse(q / TOURS) + 3.4 * ((q - TOURS) / (SAUTE - TOURS)).clamp(0.0, 1.0).powi(2)) * 2.0 * PI; if q > SAUTE { parti = Some(q - SAUTE); } }
    let aig = |p: Vec2, a: f32| { let u = Vec2::from_angle(a - PI / 2.0); let n = vec2(-u.y, u.x); poly(&[p + u * 8.4, p - u * 2.4 + n * 1.2, p - u * 2.4 - n * 1.2], l.c(0xd83c34)); };
    if let Some(q) = parti { let p = CADRAN + vec2(26.0 * q, -92.0 * q + 74.0 * q * q); if p.y < 206.0 { aig(p, a + q * 15.0); } else { avec(en(CADRAN.x + 38.0, 205.0), || aig(vec2(0.0, -6.0), PI)); }
        // Le ressort suit.
        let d = 9.0 * (1.0 - (-q * 5.0).exp()); let v: Vec<(Vec2, f32)> = (0..=36).map(|i| { let u = i as f32 / 36.0; let b = u * 26.0; (CADRAN + vec2(u * d + b.cos() * 1.4, -u * d * 0.9 + b.sin() * 1.7 + (m.t * 12.0).sin() * u * 0.8), 0.7) }).collect(); ruban(&v, l.o(0x7a8494));
    } else { aig(CADRAN, a); }
    rond(CADRAN.x, CADRAN.y, 1.3, l.o(0x4a4458));
}
/// Elles arrivent une par une, puis elles se partagent la crêpe.
fn volee(m: &Monde, l: &Lumiere, q: f32) {
    let part = m.gag(Gag::Partage);
    for (i, (x, dy, f, t0)) in COPINES.into_iter().enumerate() {
        let k = lisse((q - t0) / 0.95); if k <= 0.0 { continue; } let sur_lui = i == 4 || i == 7; let o = if sur_lui { vec2(m.heros.x - PLAT, m.heros.y - dessus()) } else { Vec2::ZERO };
        let but = vec2(x, dessus() + dy) + o; let dep = vec2(if i % 2 == 0 { -30.0 } else { 500.0 }, 20.0 + 14.0 * i as f32); let mut p = dep.lerp(but, k); let mut f = f; let mut vol = k < 1.0;
        if let Some(r) = part { let s = lisse((r - i as f32 * 0.07) / 0.6); let c = vec2(CREPE + (i as f32 - 3.5) * 8.4, sol(CREPE) + 1.0 + (i % 2) as f32 * 2.6); p = p.lerp(c, s) - vec2(0.0, (s * PI).sin() * 16.0); vol = s > 0.0 && s < 1.0; f = if c.x < CREPE { 1.0 } else { -1.0 }; }
        if vol { avec(en(p.x, p.y - 4.0) * ech(if k < 1.0 { (but.x - dep.x).signum() } else { f }, 1.0), || crate::visiteurs::goeland(l, m.t + i as f32 * 0.3)); } else { let s = part.map_or(0.0, |r| (r * 7.0 + i as f32).sin().max(0.0)); avec(en(p.x, p.y) * ech(f, 1.0) * rot(s * 0.3), || { posee(l, m.t + i as f32, part.is_none() && ((m.t * 2.0 + i as f32 * 0.6).sin() > 0.4)); if part.is_some_and(|r| r > 0.9) { avec(en(10.6, -11.0) * ech(0.45, 0.45), || crate::trucs::dessin(m, l, Truc::Crepe, 9.0)); } }); }
    }
}
/// Là où il a reposé la crêpe.
const CREPE: f32 = 206.0;

// ------------------------------------------------------------------ Les ricochets

fn galet(l: &Lumiere, p: Vec2, e: f32, t: f32) { avec(en(p.x, p.y) * rot(t * 9.0) * ech(e, e), || { ovale(0.0, 0.0, 2.6, 1.5, l.o(0x5c5468)); ovale(-0.3, -0.3, 2.0, 1.0, l.c(0x9c94a8)); }); }
fn ronds(l: &Lumiere, p: Vec2, q: f32, e: f32) { if !(0.0..1.4).contains(&q) { return; } let k = q / 1.4; ovale(p.x, p.y, (3.0 + 11.0 * k) * e, (0.6 + 2.2 * k) * e, alpha(l.c(0xffffff), 0.55 * (1.0 - k))); if k < 0.35 { for i in 0..5 { let d = (i as f32 - 2.0) * 1.6; let u = k / 0.35; rond(p.x + d * (1.0 + u) * e, p.y - ((u * PI).sin() * (6.0 - d.abs()) + 0.5) * e, 0.9 * e * (1.0 - u) + 0.2, l.c(0xf4fcff)); } } }
/// Une suite de rebonds : où, à quelle taille, et combien de temps en l'air. Rend vrai tant qu'il vole.
fn rebonds(l: &Lumiere, v: &[(f32, f32, f32, f32)], q: f32, t: f32) -> bool {
    let mut t0 = 0.0; let mut vole = false;
    for w in v.windows(2) { let ((x0, y0, e0, _), (x1, y1, e1, d)) = (w[0], w[1]); let k = (q - t0) / d; if (0.0..1.0).contains(&k) { let e = e0 + (e1 - e0) * k; galet(l, vec2(x0 + (x1 - x0) * k, y0 + (y1 - y0) * k - (k * PI).sin() * d * 38.0 * e.min(1.4)), e, t); vole = true; } t0 += d; ronds(l, vec2(x1, y1), q - t0, e1); }
    vole
}
const ALLER: [(f32, f32, f32, f32); 10] = [(113.0, 180.0, 1.5, 0.0), (90.0, 224.0, 1.5, 0.34), (70.0, 208.0, 1.25, 0.42), (54.0, 195.0, 1.0, 0.38), (42.0, 185.0, 0.8, 0.34), (33.0, 177.0, 0.65, 0.3), (26.0, 171.0, 0.5, 0.26), (21.0, 166.5, 0.4, 0.22), (17.0, 163.0, 0.32, 0.2), (14.0, 160.0, 0.25, 0.18)];
const RETOUR: [(f32, f32, f32, f32); 4] = [(470.0, 162.0, 0.4, 0.0), (440.0, 180.0, 0.8, 0.4), (412.0, 204.0, 1.1, 0.42), (384.0, 226.0, 1.4, 0.44)];
/// Après ses rebonds, il passe par-dessus l'île, et il arrive.
pub const TOUCHE: f32 = 2.36;
fn retour(l: &Lumiere, q: f32, t: f32) {
    rebonds(l, &RETOUR, q, t); let k = (q - 1.26) / (TOUCHE - 1.26);
    if (0.0..1.0).contains(&k) { galet(l, vec2(384.0 - 258.0 * k, 226.0 - 64.0 * k - (k * PI).sin() * 62.0), 1.5, t); }
    let r = q - TOUCHE; if r > 0.0 { let a = vec2(126.0, 162.0); let b = vec2(98.0, 228.0); let k = r / 0.7; if k < 1.0 { galet(l, vec2(a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k * k - (k * PI).sin() * 6.0), 1.5, t); } ronds(l, b, r - 0.7, 1.4); }
}
/// Sa tête, sans sa casquette.
pub fn tete_nue(m: &Monde) -> bool { m.gag(Gag::GaletRetour).is_some_and(|q| q > TOUCHE) || m.gag(Gag::PingPong).is_some_and(|q| q > fin()) }

/// Le ping-pong : l'heure de chaque coup. Les pairs sont à lui, les impairs au poisson.
fn coup_de(n: usize) -> f32 { (0..n).map(|i| (1.05 * 0.9f32.powi(i as i32)).max(0.17)).sum() }
const COUPS: usize = 31;
fn fin() -> f32 { coup_de(COUPS + 1) }
/// Le coup en cours, et où on en est, de 0 à 1.
fn echange(q: f32) -> (usize, f32) { let mut n = 0; while n < COUPS && q >= coup_de(n + 1) { n += 1; } (n, ((q - coup_de(n)) / (coup_de(n + 1) - coup_de(n))).clamp(0.0, 1.0)) }
/// Son bras : 0 en arrière, 1 juste après la frappe.
pub fn frappe(m: &Monde) -> f32 { let Some(q) = m.gag(Gag::PingPong) else { return 0.0 }; if q > fin() { return 1.0; } let (n, k) = echange(q); if n % 2 == 0 { 1.0 - lisse((k - 0.35) / 0.6) } else { lisse((k - 0.72) / 0.28) } }
const LUI: Vec2 = vec2(109.0, 176.0); const POISSON: Vec2 = vec2(58.0, 208.0);
fn ping_pong(m: &Monde, l: &Lumiere, q: f32) {
    let (n, k) = echange(q); let vite = (n as f32 / 20.0).min(1.0); let fini = q > fin();
    // Le poisson, debout dans l'eau, frappe de la queue. Il ne transpire pas.
    let f = if fini { 0.0 } else if n % 2 == 1 { 1.0 - lisse((k - 0.3) / 0.5) } else { lisse((k - 0.65) / 0.35) }; let sort = lisse((q - 0.35) / 0.45);
    let y = 226.0 + 20.0 * (1.0 - sort) - f * 9.0 + (m.t * 3.0).sin();
    if q < fin() + 0.5 { coupe(227.0, || avec(en(53.0, y - 11.0) * ech(1.7, 1.7) * rot(1.35 + 0.75 * f), || { avec(ech(-1.0, 1.0) * en(-2.0, 0.0), || crate::visiteurs::poisson(l)); })); }
    ovale(53.0, 227.4, 12.0, 1.5, alpha(l.c(0xffffff), 0.7 * sort));
    // La sueur, de son côté à lui.
    if n > 9 && !fini { for i in 0..4 { let u = (m.t * 2.0 + i as f32 / 4.0).fract(); let d = if i % 2 == 0 { -1.0 } else { 1.0 }; ovale(126.0 + d * (6.0 + u * 8.0), 164.0 - u * 6.0 + u * u * 16.0, 0.8, 1.2, alpha(l.c(0x8cd0f4), 1.0 - u)); } }
    if !fini {
        let (a, b) = if n % 2 == 0 { (LUI, POISSON) } else { (POISSON, LUI) }; let p = |k: f32| a.lerp(b, k) - vec2(0.0, (k * PI).sin() * (26.0 - 18.0 * vite));
        if vite > 0.3 { let v: Vec<(Vec2, f32)> = (0..=6).map(|i| (p((k - 0.42 * vite * (1.0 - i as f32 / 6.0)).max(0.0)), 0.3 + 2.0 * i as f32 / 6.0)).collect(); ruban(&v, alpha(l.c(0xffffff), 0.5 * vite)); }
        galet(l, p(k), 1.4, m.t * 2.0);
        for (c, d) in [(LUI, 0), (POISSON, 1)] { if n % 2 == d && k < 0.3 && n > 0 { for i in 0..5 { let u = Vec2::from_angle(i as f32 * 1.256 + n as f32); trait_(c + u * (3.0 + 12.0 * k), c + u * (5.0 + 18.0 * k), 0.8, alpha(l.c(0xfff6c8), 1.0 - k / 0.3)); } } }
    } else { let r = q - fin(); let k = r / 0.9; let p = vec2(114.0 + 300.0 * k, 170.0 - 90.0 * k + 160.0 * k * k); if k < 1.0 { galet(l, p, 1.4, m.t); }
        // Le vainqueur saute de joie.
        let s = (r * 1.1 - 0.5).max(0.0).fract(); if r > 0.5 { let u = s; coupe(227.0, || avec(en(34.0 + 38.0 * u, 230.0 - (u * PI).sin() * 34.0) * ech(1.7, 1.7) * rot(-1.0 + 2.0 * u), || avec(ech(-1.0, 1.0), || crate::visiteurs::poisson(l)))); } }
    if fini { let k = lisse((q - fin()) / 0.7); let p = vec2(126.0 + 22.0 * k, 158.0 + 46.0 * k * k - (k * PI).sin() * 20.0); avec(en(p.x, p.y) * rot(k * 6.2), || crate::heros::casquette(l)); }
}
/// Les points, à la craie. Elle n'est pas du tout de parti pris.
pub fn sur_l_ardoise(m: &Monde, l: &Lumiere) {
    let Some(q) = m.gag(Gag::PingPong) else { return }; let craie = mix(l.c(0xfffdf0), hex(0xfffdf0), 0.4); let (n, _) = echange(q);
    avec(en(271.0, sol(271.0) + 1.0) * rot(-0.02), || {
        arrondi(-9.6, -27.1, 19.2, 17.2, 0.8, l.o(0x3f5a52)); arrondi(-9.6, -27.1, 19.2, 17.2, 0.8, alpha(l.c(0x55776a), 0.8)); ligne(0.0, -25.6, 0.0, -11.4, 0.5, craie);
        let (a, b) = if q > fin() { (9, 0) } else { ((n / 4).min(8) as i32, 0) };
        for (v, x) in [(a, -4.6), (b, 4.8)] { crate::decor::chiffres(v, x, -16.6, 7.6, |p, _| rond(p.x, p.y, 0.7, craie)); }
        avec(en(-4.6, -24.0) * ech(0.42, 0.42), || forme(&[vec2(-6.0, 0.0), vec2(-1.0, -3.6), vec2(4.0, 0.0), vec2(8.0, -3.0), vec2(8.0, 3.0), vec2(4.0, 0.4), vec2(-1.0, 3.6)], craie)); avec(en(4.8, -23.6), || { ovale(0.0, 0.0, 3.0, 0.5, craie); arrondi(-1.8, -2.2, 3.4, 2.2, 0.8, craie); });
    });
}
/// Elle suit la balle, de gauche à droite.
pub fn mouette(m: &Monde) -> Option<Bete> {
    let q = m.gag(Gag::PingPong)?; let (n, k) = echange(q); let s = if q > fin() { 0.0 } else if n % 2 == 0 { k } else { 1.0 - k };
    Some(Bete { sens: -1.0, corps: 0.05, tete: 0.3 - 0.75 * lisse(s), tasse: 0.0 })
}

// ------------------------------------------------------------------ Le cerf-volant

/// La vieille chemise, manches au vent, sur deux bouts de bois. Et sa queue.
fn chemise(l: &Lumiere, t: f32, penche: f32) {
    let b = |k: f32| (t * 11.0 + k).sin() * 1.4;
    let v: Vec<(Vec2, f32)> = (0..=20).map(|i| { let u = i as f32 / 20.0; (vec2(4.0 + u * 13.0 + (t * 5.0 - u * 6.0).sin() * 3.0 * u, 13.0 + u * 24.0), 0.6) }).collect();
    avec(rot(penche), || {
        for s in [-1.0, 1.0] { poly(&[vec2(s * 7.0, -11.0), vec2(s * 17.0, -7.0 + b(s)), vec2(s * 16.0, -1.6 + b(s)), vec2(s * 7.4, -4.4)], if s < 0.0 { l.c(0xf6f2ea) } else { l.o(0xdcd8d0) }); for k in 0..3 { let x = s * (9.0 + 2.6 * k as f32); let y = -10.0 + 1.2 * k as f32 + b(s) * (k as f32 / 3.0); ligne(x, y + 0.4, x - s * 0.4, y + 5.0, 1.0, l.c(0x4a78b0)); } }
        poly(&[vec2(-8.0, -12.0), vec2(8.0, -12.0), vec2(8.6, 11.6 + b(1.0)), vec2(0.0, 13.4 + b(2.0)), vec2(-8.6, 11.6 + b(3.0))], l.c(0xfaf6ee));
        for k in 0..5 { let y = -8.6 + k as f32 * 4.2; rect(-8.2, y, 16.4, 1.6, l.c(0x4a78b0)); } poly(&[vec2(-3.4, -12.2), vec2(3.4, -12.2), vec2(0.0, -7.6)], l.o(0xc8d0d8));
        rect(2.6, 1.6, 4.6, 5.0, l.c(0xe8604c)); for (x, y) in [(3.4, 2.4), (6.2, 5.6)] { ligne(x - 0.6, y, x + 0.6, y, 0.4, l.c(0xfffaec)); }
        trait_(vec2(-12.0, -9.0), vec2(12.0, -9.0), 1.0, l.o(0x8a5c40)); trait_(vec2(0.0, -14.0), vec2(0.0, 13.0), 1.0, l.o(0x8a5c40));
        ruban(&v, l.o(0x8a7058)); for (i, (p, _)) in v.iter().enumerate().skip(4).step_by(4) { let c = [0xf7a03c, 0xe8604c, 0x58b8b0][i / 4 % 3]; for s in [-1.0, 1.0] { poly(&[*p, *p + vec2(s * 3.4, -1.8), *p + vec2(s * 3.4, 1.8)], l.c(c)); } }
    });
}
/// La main qui tient le fil.
fn main(m: &Monde) -> Vec2 { let h = &m.heros; let f = if h.gauche { -1.0 } else { 1.0 }; match h.pose { Pose::Suspendu => vec2(h.x + 0.4, h.y - 41.0), Pose::Salue | Pose::Mouais | Pose::Croise => vec2(h.x + 5.0 * f, h.y - 20.0), _ => vec2(h.x + 12.4 * f, h.y - 28.0) } }
/// Le fil, qui pend un peu.
fn fil(l: &Lumiere, a: Vec2, b: Vec2, mou: f32) { let c = (a + b) * 0.5 + vec2(3.0, mou); courbe(a, c, b, 0.55, 0.45, l.c(0xfff6e0)); }
/// Où est le cerf-volant, selon l'heure. Il monte, puis la rafale raccourcit tout.
fn en_l_air(m: &Monde, q: f32) -> (Vec2, f32) {
    let a = main(m); let monte = lisse(q / 3.6); let tour = m.gag(Gag::Tourbillon).map_or(0.0, |r| lisse(r / 0.7)); let long = (12.0 + 96.0 * monte) * (1.0 - tour) + 72.0 * tour;
    let s = (m.t * 1.7).sin() * 0.12 + (m.t * 0.9).sin() * 0.08; let u = vec2(-0.62, -0.78).lerp(vec2(-0.3, -0.95), tour).normalize(); let u = Vec2::from_angle(s).rotate(u);
    (a + u * long, -0.35 + s * 2.0)
}
/// Il passe derrière le phare : on ne le voit plus, on le devine.
pub fn derriere_le_phare(m: &Monde) -> bool { m.gag(Gag::Tourbillon).is_some() && m.heros.pose == Pose::Suspendu && m.heros.gauche && m.heros.y < 190.0 && m.heros.x > 262.0 && m.heros.suit.is_none() }
fn cerf_volant(m: &Monde, l: &Lumiere, q: f32) {
    let (k, p) = en_l_air(m, q); fil(l, main(m), k, 9.0 * (1.0 - m.air.vent * 0.5)); avec(en(k.x, k.y) * ech(1.15, 1.15), || chemise(l, m.t, p));
    // La mouette tient le fil dans son bec.
    if let (Some(o), Some(_)) = (m.objets.get(&Objet::Goeland), m.heros.suit) { let b = vec2(o.x + if o.gauche { -8.4 } else { 8.4 }, o.y - 0.6); trait_(b, main(m), 0.6, l.c(0xfff6e0)); }
}
/// Le fil fait trois tours du phare, puis un quatrième, avec lui dedans.
const TOUR: f32 = 0.95;
fn enroule(m: &Monde, l: &Lumiere, q: f32) {
    let demi = |y: f32| 11.6 + (y - 92.0) * 0.062; let n = (q / TOUR).min(3.0); let y_de = |u: f32| 112.0 + u * 19.0;
    // Un trait par tour passé devant.
    for i in 0..3 { let k = ((n - i as f32) * 2.0).clamp(0.0, 1.0); if k > 0.0 { let y = y_de(i as f32); let w = demi(y) + 0.8; for d in [0.0, 3.4] { let v: Vec<(Vec2, f32)> = (0..=10).map(|j| { let u = j as f32 / 10.0 * k; (vec2(PHARE_X - w + 2.0 * w * u, y + d + 5.0 * u + (u * PI).sin() * 3.0), 1.0) }).collect(); ruban(&v, l.c(0xfff6e0)); } } }
    if q < TOUR * 3.0 {
        let a = (n.fract() * 2.0 * PI) - PI / 2.0; let devant = n.fract() < 0.5; let y = y_de(n); let ray = 58.0 - 12.0 * n; let k = vec2(PHARE_X + a.sin() * ray, y - 18.0 + if devant { 7.0 } else { -7.0 }); let bord = vec2(PHARE_X + if a.sin() > 0.0 { demi(y) } else { -demi(y) }, y);
        if devant || (k.x - PHARE_X).abs() > 26.0 { fil(l, bord, k, 2.0); let e = 1.1 + if devant { 0.1 } else { -0.15 }; avec(en(k.x, k.y) * ech(e, e), || chemise(l, m.t, a.cos() * 0.6)); }
        if (m.heros.y - 204.0).abs() < 4.0 { fil(l, main(m), vec2(PHARE_X - demi(150.0), 118.0 + 12.0 * n), 6.0); }
    } else {
        // Lui aussi, contre le mur. Et le cerf-volant pour finir.
        let r = q - TOUR * 3.0; let tours = (r / 0.16).min(5.0) as i32; let h = &m.heros; if h.x > PHARE_X - 12.0 { for i in 0..tours { let y = h.y - 12.0 - i as f32 * 4.2; for (d, c) in [(0.7, l.o(0xb89c78)), (0.0, l.c(0xfff0d0))] { courbe(vec2(PHARE_X - 17.6, y - 1.6 + d), vec2(PHARE_X, y + 3.4 + d), vec2(PHARE_X + 17.6, y - 2.4 + d), 1.4, 1.4, c); } } }
        let k = ((r - 0.8) / 0.5).clamp(0.0, 1.0); let p = vec2(PHARE_X + 34.0 - 34.0 * k, 70.0 + 82.0 * k * k); avec(en(p.x, p.y + 1.6 * (r * 20.0).sin() * (1.0 - lisse((r - 1.3) / 0.4)) * k) * ech(1.1, 1.1) * rot(3.14 + 0.24 - 2.0 * (1.0 - k)), || chemise(l, m.t * 0.4, 0.0));
    }
}

// ------------------------------------------------------------------ Où ça se dessine

/// Sous le gardien.
pub fn dessous(m: &Monde, l: &Lumiere) { if m.gag(Gag::Balance).is_some() { balance(m, l); } }
/// Derrière le phare, avec lui au bout.
pub fn derriere(m: &Monde, l: &Lumiere) { if let (Some(q), true) = (m.gag(Gag::CerfVolant), derriere_le_phare(m)) { cerf_volant(m, l, q); } }
pub fn sur_l_ile(m: &Monde, l: &Lumiere) {
    if let Some(q) = m.gag(Gag::Volee) { volee(m, l, q); }
    if let Some(q) = m.gag(Gag::Galet) { rebonds(l, &ALLER, q, m.t); }
    if let Some(q) = m.gag(Gag::GaletRetour) { retour(l, q, m.t); }
    if let Some(q) = m.gag(Gag::PingPong) { ping_pong(m, l, q); }
    if let Some(q) = m.gag(Gag::Enroule) { enroule(m, l, q); } else if let (Some(q), false) = (m.gag(Gag::CerfVolant), derriere_le_phare(m)) { cerf_volant(m, l, q); }
}
/// La poêle, qui fait très bien la raquette. Un trou au milieu, à la fin.
pub fn poele(l: &Lumiere, troue: bool) { trait_(vec2(0.0, 0.6), vec2(0.0, -7.0), 1.8, l.o(0x5c4038)); rond(0.0, -12.0, 6.0, l.o(0x3c3c48)); rond(-0.4, -12.2, 4.8, l.c(0x5c5c6c)); if troue { rond(0.4, -12.0, 2.4, l.c(0x7cb0c4)); for i in 0..6 { let u = Vec2::from_angle(i as f32 * 1.05); poly(&[vec2(0.4, -12.0) + u * 3.6, vec2(0.4, -12.0) + Vec2::from_angle(i as f32 * 1.05 + 0.3) * 2.2, vec2(0.4, -12.0) + Vec2::from_angle(i as f32 * 1.05 - 0.3) * 2.2], l.o(0x2c2c38)); } } }
