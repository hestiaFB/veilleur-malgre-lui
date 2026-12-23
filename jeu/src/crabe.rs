//! Le crabe et le gros orteil. Il arrive, il fait claquer sa pince, il serre. Le gardien met une seconde à comprendre.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Il fait claquer sa pince, pour voir. Puis il serre, et la nouvelle remonte lentement jusqu'à la tête.
const CLACS: [f32; 3] = [0.35, 0.62, 0.89]; const SERRE: f32 = 1.35; const REVEIL: f32 = 2.25;

fn rouge(l: &Lumiere, k: f32) -> Color { let (a, b) = (l.c(PEAU), l.c(0xf0402c)); Color::new(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k, 1.0) }
const PEAU: u32 = 0xf2b08c;

/// Il dort pieds nus, et il le reste tant que l'histoire dure.
pub fn pieds_nus(m: &Monde) -> bool { m.effet(Effet::Orteil).is_some() }
/// Ce que ressent le dormeur : (il grimace, il ouvre les yeux, il rougit).
pub fn dormeur(m: &Monde) -> Option<(bool, bool, f32)> { let q = m.effet(Effet::Pince)?; Some((q > SERRE + 0.35, q > REVEIL, 1.6 * lisse((q - SERRE - 0.3) / (REVEIL - SERRE)))) }

/// Le gros orteil : `k` dit combien il a doublé de volume.
fn orteil(l: &Lumiere, p: Vec2, k: f32, t: f32) {
    let r = 1.5 + (1.9 + (t * 9.0).sin() * 0.35) * k; let u = p - vec2(0.0, r - 1.3);
    rond(u.x, u.y, r, rouge(l, k)); ovale(u.x - r * 0.25, u.y - r * 0.45, r * 0.42, r * 0.34, alpha(l.c(0xfff0e4), 0.85));
    if k > 0.6 { for i in 0..4 { let q = (t * 1.7 + i as f32 / 4.0).fract(); let a = -2.6 + i as f32 * 0.7; let d = Vec2::from_angle(a); trait_(u + d * (r + 1.2 + q * 2.4), u + d * (r + 2.6 + q * 3.2), 0.7 * (1.0 - q) + 0.15, l.c(0xff8a5c)); } }
}
/// Le pied qui dépasse de la couverture. L'origine est celle du gardien couché, la tête vers les x positifs.
pub fn dehors(m: &Monde, l: &Lumiere) {
    let Some(q) = m.effet(Effet::Orteil) else { return };
    let sorti = lisse(q / 0.5) * (1.0 - m.effet(Effet::Rentre).map_or(0.0, |r| lisse(r / 0.14))); if sorti < 0.02 { return; }
    let (t, bande) = (m.t, m.effet(Effet::Pansement).is_some());
    let mal = m.effet(Effet::Pince).map_or(0.0, |q| lisse((q - SERRE) / 0.5)); let pique = m.effet(Effet::Pince).map_or(0.0, |q| lisse((q - SERRE) / 0.08) * (1.0 - lisse((q - SERRE - 0.1) / 0.2)));
    avec(en(-12.6 - 2.6 * sorti, -2.0 - pique) * rot(-0.1 + (t * 1.1).sin() * 0.05 * (1.0 - mal) + mal * (t * 40.0).sin() * 0.04) * ech(sorti, sorti), || {
        trait_(vec2(3.0, -1.4), vec2(0.0, -1.2), 3.6, l.o(PEAU)); trace("M-1.900 0.600C-2.600 -2 -2.200 -6.200 -1.600 -7.400L1 -7.200C1.400 -4 1.800 -1.600 1.600 0.600Z", l.c(PEAU));
        // Les petits remuent, comme quand on rêve de vacances.
        for i in 0..3 { let i = i as f32; rond(0.9 + i * 0.7, -7.4 + i * 0.8 + (t * 3.0 + i).sin() * 0.3, 0.9, l.o(PEAU)); }
        if bande { rond(-0.8, -9.0, 3.1, l.c(0xfffaf0)); for y in [-10.2, -8.6] { ligne(-3.4, y, 1.8, y + 0.7, 0.4, l.o(0xd8ccc0)); } trait_(vec2(1.4, -10.6), vec2(3.6, -12.4), 0.9, l.c(0xfffaf0)); trait_(vec2(1.4, -10.4), vec2(4.2, -10.4), 0.9, l.c(0xfffaf0)); }
        else { orteil(l, vec2(-0.8, -7.8 + (t * 2.2).sin() * 0.3 * (1.0 - mal)), mal, t); }
    });
}

/// Le crabe de cette histoire est plus gros, et il n'a qu'une vraie pince. `ouvre` : son angle. `bras` : où elle est.
fn gros(l: &Lumiere, t: f32, marche: bool, ouvre: f32, bras: Vec2) {
    let a = if marche { (t * 16.0).sin() } else { 0.0 };
    for i in 0..3 { let d = (i as f32 - 1.0) * a * 1.1; for s in [-1.0, 1.0] { courbe(vec2(s * 4.2, -2.8), vec2(s * (7.4 + i as f32 * 1.2), -5.2 + i as f32 * 1.4), vec2(s * (7.8 + i as f32) + d, 0.5), 1.3, 0.7, l.o(0xd05c50)); } }
    courbe(vec2(4.6, -4.0), vec2(8.4, -4.4), vec2(8.2, -7.4), 1.5, 1.2, l.c(0xea6a5a)); avec(en(8.2, -8.8) * ech(1.1, 1.1), || trace("M-0.600 1C-2.400 -0.500 -1.800 -3 0 -3L0.300 -1L1.200 -2.800C2.800 -2 2.400 0.500 0.600 1.200Z", l.c(0xf47c68)));
    ovale(0.0, -3.8, 6.6, 4.2, l.c(0xea6a5a)); trace("M1.500 -7.800C5.500 -7.300 7 -5.200 6.600 -3.300C6.300 -0.900 3.600 0.400 0.900 0.600C4 -1.500 4 -5.500 1.500 -7.800Z", l.o(0xd8584c));
    for s in [-2.0, 2.0] { ligne(s, -6.8, s, -9.8, 0.8, l.o(0xd05c50)); rond(s, -10.4, 1.6, l.c(0xffffff)); rond(s - 0.5, -10.4, 0.75, l.o(0x2a2436)); }
    // Il est ravi.
    courbe(vec2(-2.4, -2.8), vec2(0.0, -0.6), vec2(2.4, -2.8), 0.6, 0.6, l.o(0x74323c));
    courbe(vec2(-4.8, -4.2), vec2(-7.0, -4.0), bras, 1.9, 1.6, l.c(0xea6a5a));
    avec(en(bras.x, bras.y) * rot(-0.5), || for s in [-1.0, 1.0] { avec(rot(s * ouvre) * ech(1.0, s), || { trace("M1 -0.200C-0.500 3.800 -5 4.200 -8 0.300C-5.500 0.900 -3.500 0.500 -2 -0.200Z", l.c(0xf47c68)); trace("M-3 0.500C-4.500 0.900 -6 0.900 -8 0.300C-6 2.800 -4 2 -3 0.500Z", l.o(0xd8584c)); }); });
}
/// Celui-ci, ou l'autre crabe ?
pub fn vedette(m: &Monde) -> bool { pieds_nus(m) }
/// Au sol, puis en l'air. Il est dessiné devant la lavande : c'est lui qu'on regarde.
pub fn crabe(m: &Monde, l: &Lumiere, a: &Acteur) {
    let l = &l.pres(0.55 * l.nuit); let t = m.t;
    if a.v > 100.0 { avec(en(a.x, a.y) * rot(t * 13.0) * en(0.0, 4.0), || gros(l, t, true, 0.5, vec2(-9.0, -8.0))); return; }
    let q = m.effet(Effet::Pince).unwrap_or(0.0); let clac: f32 = CLACS.iter().map(|&c| lisse((q - c + 0.12) / 0.1) * (1.0 - lisse((q - c) / 0.05))).sum();
    let va = lisse((q - SERRE + 0.22) / 0.16); let serre = lisse((q - SERRE) / 0.06);
    let bras = vec2(-8.0, -8.6 - 1.0 * clac).lerp(vec2(-2.2, -13.0), va);
    ovale(a.x, a.y + 0.6, 9.0, 1.4, alpha(l.o(0x4c5040), 0.4));
    avec(en(a.x, a.y + 0.4 - (t * 7.0).sin().abs() * if serre > 0.5 { 0.7 } else { 0.0 }), || gros(l, t, !a.arrive(), 0.14 + 0.5 * clac + 0.6 * va * (1.0 - serre) + 0.12 * serre, bras));
    for c in CLACS { let k = (q - c) / 0.2; if (0.0..1.0).contains(&k) { for i in 0..4 { let u = Vec2::from_angle(-3.6 + i as f32 * 0.6); let o = vec2(a.x - 13.0, a.y - 11.0); trait_(o + u * (3.0 + 3.0 * k), o + u * (5.0 + 5.0 * k), 0.9 * (1.0 - k) + 0.2, l.c(0xffffff)); } } }
    let k = (q - SERRE) / 0.35; if (0.0..1.0).contains(&k) { for i in 0..9 { let u = Vec2::from_angle(i as f32 * 0.698); let o = vec2(182.0, a.y - 14.0); trait_(o + u * (4.0 + 7.0 * k), o + u * (7.0 + 11.0 * k), 1.3 * (1.0 - k) + 0.2, l.c(0xffe06a)); } }
}

/// Sa hauteur au-dessus du sol : un bond immense, puis des petits sauts sur un pied.
pub fn saute(k: f32, bond: bool) -> f32 { if bond && k < BOND { let u = k / BOND; 46.0 * 4.0 * u * (1.0 - u) } else { (k * 7.6).sin().abs() * 4.6 } }
pub const BOND: f32 = 0.85;
/// L'orteil en l'air, et le crabe qui ne lâche pas. `p` est le bout du pied.
pub fn accroche(m: &Monde, l: &Lumiere, p: Vec2, avec_lui: bool) {
    orteil(l, p, 1.0, m.t);
    if avec_lui { avec(en(p.x + 1.0, p.y - 2.0) * rot(1.9 + (m.t * 11.0).sin() * 0.35) * ech(0.8, 0.8) * en(10.6, 12.0), || gros(l, m.t, true, 0.1, vec2(-7.0, -9.6))); }
}
