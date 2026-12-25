//! Quand il quitte son ciré : la tenue de sport, la chemise à fleurs de la valise, les palmes.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

const PEAU: u32 = 0xf6c6a2;
const PEAU_OMBRE: u32 = 0xd89a78;

pub fn sport(m: &Monde) -> bool { m.porte(Habit::Sport).is_some() }
fn fleurs(m: &Monde) -> bool { m.porte(Habit::Fleurs).is_some() }
/// Les bras nus : la couleur du bras, et celle de son contour.
pub fn bras(m: &Monde) -> Option<(u32, u32)> { (sport(m) || fleurs(m)).then_some((PEAU, PEAU_OMBRE)) }
/// La manche courte de la chemise, par-dessus le bras.
pub fn manche(m: &Monde, l: &Lumiere, ep: Vec2, main: Vec2, fond: bool) {
    if !fleurs(m) { return; }
    let u = (main - ep).normalize_or(vec2(0.0, 1.0)); let c = if fond { l.o(0x2f8f9c) } else { l.c(0x48b4bc) };
    trait_(ep, ep + u * 4.2, 4.8, c); if !fond { rond(ep.x + u.x * 2.2, ep.y + u.y * 2.2, 1.1, l.c(0xffe07a)); }
}
/// Le buste, à la place du ciré. Origine aux hanches, 9.5 de haut.
pub fn torse(m: &Monde, l: &Lumiere, f: f32) -> bool {
    if sport(m) {
        // Le short, puis le débardeur, un peu court pour son ventre.
        trace("M-4.400 -2.400L4.400 -2.400L5.200 2.600C2 3.600 -2 3.600 -5.200 2.600Z", l.c(0x34507c));
        trace("M-3 -10.600C-1.600 -8.600 1.800 -8.600 3 -10.600L4.500 -9.600C3.600 -7.600 4.400 -5 5 -1.800C2 -0.600 -2 -0.600 -4.700 -1.800C-4 -5 -3.800 -7.600 -4.500 -9.600Z", l.c(PEAU));
        trace("M-3.200 -10.800L-1.800 -11C-1 -8.400 1.800 -8.400 2.600 -11L3.800 -10.600C3.400 -8 4.600 -5.600 5 -2.800C2 -1.800 -2 -1.800 -4.700 -2.800C-4.200 -5.600 -3 -8 -3.200 -10.800Z", l.c(0xfffaf0));
        avec(ech(f, 1.0), || trace("M2.600 -11L3.800 -10.600C3.400 -8 4.600 -5.600 5 -2.800C4 -2.400 3 -2.200 2 -2.100C2.900 -5 2.600 -8 2.600 -11Z", l.o(0xd8d4d0)));
        ligne(-4.2, -5.4, 4.6, -5.4, 1.1, l.c(0xe8503c));
        return true;
    }
    if fleurs(m) {
        trace("M-4.300 -1L-4.500 -8C-4.500 -10.600 -2.600 -11 0 -11C2.600 -11 4.500 -10.600 4.500 -8L4.300 -1L4.900 2.400C2 3.400 -2 3.400 -4.900 2.400Z", l.c(0x48b4bc));
        avec(ech(f, 1.0), || trace("M1.600 -11C3.800 -10.800 4.500 -10 4.500 -8L4.300 -1L4.900 2.400C4 2.800 3 3 1.800 3.100C2.700 -1 2.600 -7 1.600 -11Z", l.o(0x2f8f9c)));
        trace("M-1.200 -11.400L2.600 -11.400L1 -6.400Z", l.c(PEAU));
        for (x, y, c) in [(-2.8, -8.0, 0xff8a78), (3.2, -6.4, 0xffe07a), (-1.8, -3.6, 0xffe07a), (2.4, -1.8, 0xff8a78), (-3.4, 0.6, 0xff8a78), (0.4, 0.8, 0xffe07a)] {
            for i in 0..5 { let u = Vec2::from_angle(i as f32 * 1.257); rond(x + u.x * 0.95, y + u.y * 0.95, 0.7, l.c(c)); } rond(x, y, 0.55, l.c(0xfffaf0));
        }
        return true;
    }
    false
}
/// Les jambes nues du sportif : le short jusqu'à mi-cuisse, les chaussettes jusqu'au genou.
pub fn jambe(m: &Monde, l: &Lumiere, i: usize, hanche: Vec2, genou: Vec2, pied: Vec2) {
    if !sport(m) { return; }
    let c = |c: u32| if i == 0 { l.o(c) } else { l.c(c) };
    trait_(hanche, hanche.lerp(genou, 0.5), 5.2, c(0x34507c));
    let h = genou.lerp(pied, 0.3); trait_(h, pied, 3.7, c(0xfffaf0));
    for k in [0.08] { let a = h.lerp(pied, k); let b = h.lerp(pied, k + 0.13); trait_(a, b, 3.8, c(0xe8503c)); }
}
/// Le bandeau rouge, autour de la tête, ses deux bouts au vent. Dans le repère de la tête.
pub fn bandeau(l: &Lumiere, t: f32, k: f32) {
    let b = (t * 9.0).sin();
    for (d, y) in [(0.0, 0.0), (1.2, 1.5)] { courbe(vec2(-4.8, -3.6) * k, vec2(-8.0, -4.4 + d + b * 0.7) * k, vec2(-11.0 + d, -2.6 + y + b * 1.6) * k, 1.6 * k, 1.0 * k, l.o(0xc83c30)); }
    trace_bandeau(l, k); rond(-4.8 * k, -3.6 * k, 1.1 * k, l.c(0xf06450));
}
fn trace_bandeau(l: &Lumiere, k: f32) { avec(ech(k, k), || { trace("M-5.200 -5C-2 -5.900 2.600 -5.900 5.300 -4.900L5.300 -2.500C2.600 -3.500 -2 -3.500 -5.200 -2.500Z", l.c(0xe8503c)); courbe(vec2(-5.2, -3.7), vec2(0.0, -4.7), vec2(5.3, -3.6), 0.7, 0.7, l.c(0xfffaf0)); }); }
/// Une palme au bout du pied.
pub fn palme(m: &Monde, l: &Lumiere, i: usize, p: Vec2) {
    if m.porte(Habit::Palmes).is_none() { return; }
    let c = |c: u32| if i == 0 { l.o(c) } else { l.c(c) };
    avec(en(p.x, p.y), || { trace("M-2.200 -1.200L1.200 -1.400L9.600 1.200C10.400 1.800 10 2.700 9 2.700L-2.300 2.500Z", c(0xf0803c)); ligne(2.0, 0.6, 8.6, 1.9, 0.5, l.o(0xb85020)); });
}
