//! Le nid. Sa casquette, elle ne la rendra pas : elle lui donne des coups de bec, et il passe par-dessus la balustrade.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use crate::sieste::Bete;
use macroquad::prelude::*;

/// Les coups de bec : un sur la main, trois sur la tête. Puis elle prend son élan, et c'est le bon.
const COUPS: [f32; 4] = [1.1, 1.95, 2.3, 2.65]; const ELAN: f32 = 2.95; const BON: f32 = 3.6;
/// Combien de temps il tombe, et où.
const CHUTE: f32 = 1.3; const BORD: f32 = 316.0; const EAU: Vec2 = Vec2::new(398.0, 238.0);

fn film(m: &Monde) -> Option<f32> { m.gag(Gag::Becs) }
/// Un coup : la tête part, touche, revient.
fn coup(q: f32, a: f32) -> f32 { lisse((q - a + 0.09) / 0.09) * (1.0 - lisse((q - a - 0.03) / 0.15)) }

/// Où il en est : il recule d'un pas à chaque coup, puis il tombe. Le troisième dit s'il est encore sur la galerie.
pub fn lui(m: &Monde) -> Option<(f32, f32, bool)> {
    let q = film(m)?; let recule: f32 = COUPS.iter().map(|&a| lisse((q - a) / 0.12)).sum();
    if q < BON { return Some((BORD + 0.9 * recule, GALERIE_Y + 1.6 * COUPS.iter().map(|&a| coup(q, a + 0.04)).sum::<f32>(), true)); }
    let k = ((q - BON) / CHUTE).min(1.0); let x = BORD + 3.6; Some((x + (EAU.x - x) * k, GALERIE_Y - 46.0 * k + (EAU.y - GALERIE_Y + 46.0) * k * k, false))
}
/// Il part à la renverse, une pirouette et demie, et il entre dans l'eau la tête la première.
pub fn culbute(m: &Monde) -> Option<f32> { film(m).filter(|&q| q >= BON - 0.1).map(|q| ((q - BON) / CHUTE).clamp(0.0, 1.0) * -9.42) }
/// Elle : elle se penche vers lui, elle cogne, elle recule la tête, elle cogne encore plus fort.
pub fn mouette(m: &Monde) -> Option<Bete> {
    let q = film(m)?; if q > BON + 1.0 { return None; }
    let c: f32 = COUPS.iter().chain([BON].iter()).map(|&a| coup(q, a)).sum(); let elan = lisse((q - ELAN) / 0.3) * (1.0 - lisse((q - BON + 0.09) / 0.07));
    Some(Bete { sens: 1.0, corps: 0.12 + 0.42 * c - 0.5 * elan + 0.03 * elan * (m.t * 40.0).sin(), tete: 0.15 + 0.35 * c - 0.45 * elan, tasse: 0.0 })
}
/// Les étoiles à chaque coup, et quelques cheveux qui volent.
pub fn devant(m: &Monde, l: &Lumiere) {
    let Some(q) = film(m) else { return };
    for (i, &a) in COUPS.iter().chain([BON].iter()).enumerate() {
        let u = (q - a) / 0.4; if !(0.0..1.0).contains(&u) { continue; }
        let o = if i == 0 { vec2(311.0, 62.0) } else { vec2(317.0, 57.0) }; let g = if i == 4 { 1.7 } else { 1.0 };
        if u < 0.45 { eclat(o.x, o.y, (4.0 + 12.0 * u) * g, l.c(0xfff0a0)); }
        for j in 0..5 { let d = Vec2::from_angle(-2.7 + j as f32 * 0.55) * (5.0 + 13.0 * u) * g; let p = o + d + vec2(0.0, 9.0 * u * u); if j % 2 == 0 { eclat(p.x, p.y, 2.6 * g * (1.0 - u), l.c(0xffd860)); } else { courbe(p, p + vec2(1.4, -1.0), p + vec2(2.6, 0.4), 0.7 * (1.0 - u), 0.3, l.c(0x8a6656)); } }
    }
}
