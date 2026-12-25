//! La pieuvre gonfle les joues, et elle crache son encre : sur lui, puis sur la lampe. Son ciré garde la tache jusqu'au bout de l'histoire.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Elle gonfle, elle crache, et l'encre arrive.
const PART: f32 = 0.8; const VOL: f32 = 0.2; const JET: f32 = 0.42;
pub const ENCRE: u32 = 0x2c2048; const REFLET: u32 = 0x6c54a0;

/// Le crachat en cours, et l'endroit visé.
fn film(m: &Monde) -> Option<(f32, Vec2)> {
    let h = &m.heros;
    [(Gag::CracheHaut, vec2(h.x, h.y - 17.0)), (Gag::CracheTete, vec2(h.x - 2.0, h.y - 30.0)), (Gag::CrachePhare, vec2(PHARE_X - 5.0, GALERIE_Y - 8.0))].into_iter().find_map(|(g, p)| Some((m.gag(g)?, p)))
}
/// De combien elle gonfle les joues, et de combien sa bouche s'ouvre.
pub fn joues(m: &Monde) -> (f32, f32) {
    let Some((q, _)) = film(m) else { return (0.0, 0.0) }; let vide = lisse((q - PART) / JET);
    (lisse(q / 0.65) * (1.0 - vide) - 0.35 * vide * (1.0 - lisse((q - PART - JET) / 0.4)), lisse((q - PART + 0.12) / 0.1) * (1.0 - lisse((q - PART - JET) / 0.25)))
}
/// La bouche de la pieuvre, dans son repère.
pub const BOUCHE: Vec2 = Vec2::new(5.0, 13.0);

fn eclabousse(l: &Lumiere, p: Vec2, u: f32) {
    if !(0.0..1.0).contains(&u) { return; }
    for i in 0..16 { let a = i as f32 * 0.3927 + hasard(i) * 0.4; let d = Vec2::from_angle(a) * (5.0 + hasard(i + 9) * 17.0) * (1.0 - (1.0 - u) * (1.0 - u)); let g = p + d + vec2(0.0, 26.0 * u * u); rond(g.x, g.y, (1.0 + 1.7 * hasard(i + 30)) * (1.0 - u * 0.7), l.c(ENCRE)); }
}
/// Le jet, devant tout le monde.
pub fn devant(m: &Monde, l: &Lumiere) {
    let (Some((q, but)), Some(a)) = (film(m), m.objets.get(&Objet::Poulpe)) else { return };
    let de = vec2(a.x, a.y) + BOUCHE; let (tete, queue) = (((q - PART) / VOL).clamp(0.0, 1.0), ((q - PART - JET) / VOL).clamp(0.0, 1.0));
    let haut = if but.y < 120.0 { 10.0 } else { 15.0 }; let sur = |k: f32| de.lerp(but, k) + vec2(0.0, -4.0 * haut * k * (1.0 - k) + (k * 19.0 - m.t * 44.0).sin() * 1.3 * k);
    if q > PART && queue < 1.0 {
        for (e, d, c) in [(5.6, Vec2::ZERO, l.c(ENCRE)), (1.6, vec2(-0.8, -1.2), l.c(REFLET))] {
            let v: Vec<(Vec2, f32)> = (0..=22).map(|i| { let k = queue + (tete - queue) * i as f32 / 22.0; (sur(k) + d, e * (0.55 + 0.45 * k) * (1.0 + 0.22 * (k * 25.0 - m.t * 50.0).sin()) * if queue > 0.0 { (i as f32 / 8.0).min(1.0) } else { 1.0 }) }).collect(); ruban(&v, c);
        }
        for i in 0..9 { let k = queue + (tete - queue) * hasard(i + (m.t * 14.0) as i32 * 3); let p = sur(k); rond(p.x + (hasard(i + 4) - 0.5) * 9.0, p.y + (hasard(i + 60) - 0.3) * 9.0, 0.7 + hasard(i + 7), l.c(ENCRE)); }
    }
    for d in [0.0, 0.16, 0.32] { eclabousse(l, but, (q - PART - VOL - d) / 0.6); }
}
/// La tache, sur le ciré. Dans le repère du buste, les hanches à l'origine. Elle s'étale, puis elle coule.
pub fn tache(l: &Lumiere, q: f32) {
    let k = lisse(q / 0.14); let c = l.c(ENCRE);
    let v: Vec<Vec2> = (0..36).map(|i| { let a = i as f32 * 0.17453; let r = (1.0 + 0.2 * (a * 5.0 + 1.0).sin() + 0.12 * (a * 9.0).sin()) * k; vec2(0.3 + a.cos() * 4.1 * r, -5.6 + a.sin() * 4.0 * r) }).collect(); forme(&v, c);
    for (i, (x, y, h, e)) in [(-2.6, -3.4, 5.0, 1.5), (-0.2, -2.6, 7.6, 1.8), (2.4, -3.4, 4.0, 1.4)].into_iter().enumerate() { let h = h * (1.0 - (-q * (0.7 + 0.2 * i as f32)).exp()); trait_(vec2(x, y), vec2(x, y + h), e * k, c); rond(x, y + h, e * 0.66 * k, c); }
    for (x, y, r) in [(-3.6, -9.4, 0.8), (3.9, -9.6, 0.7), (4.2, 1.6, 0.8), (-4.4, 2.2, 0.7)] { rond(x, y, r * k, c); }
    courbe(vec2(-1.6, -7.6), vec2(-0.6, -8.6), vec2(1.0, -8.4), 0.7 * k, 0.4 * k, l.c(REFLET));
}
/// Quelques gouttes sur la manche, par-dessus le bras. `ep` : l'épaule.
pub fn manche(l: &Lumiere, ep: Vec2, q: f32) { let k = lisse(q / 0.14); for (x, y, r) in [(1.7, 2.4, 1.5), (2.9, 4.2, 0.9), (0.6, 4.4, 0.7)] { ovale(ep.x + x, ep.y + y, r * k, r * 1.15 * k, l.c(ENCRE)); } }
