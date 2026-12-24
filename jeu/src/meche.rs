//! Le feu d'artifice. Un fil pend le long du phare. Il tire dessus. C'était une mèche.
use crate::decor::{pivot, tour};
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// L'allumeur, sur le mur : c'est de lui que pend le fil. Hauteurs comptées depuis la galerie.
const ALLUMEUR: f32 = 55.0; const FENETRE: f32 = 36.0;
/// Le fil : sa longueur avec l'anneau, et de combien il s'allonge quand il cède.
const LONG: f32 = 30.0; const JEU: f32 = 7.0;
/// Quand le fil cède, quand la flamme part, quand elle entre par la fenêtre.
const CEDE: f32 = 5.0; const PART: f32 = 5.3; const ENTRE: f32 = 8.9;

/// Le fil pend déjà quand il arrive : le film, lui, commence quand il a le nez dessus.
fn film(m: &Monde) -> Option<f32> { if m.phare.panne.is_some() { None } else { m.gag(Gag::Meche).or(m.gag(Gag::Fil).map(|_| -1.0)) } }
/// Un point de la mèche, de k = 0 (l'allumeur) à 1 (la fenêtre). Elle fait le tour du phare. Le deuxième dit de quel côté du phare on est.
fn point(k: f32) -> (Vec2, f32) { let a = -1.25 + k * (1.25 + std::f32::consts::TAU); let y = ALLUMEUR + (FENETRE - ALLUMEUR) * k; (vec2(PHARE_X + a.sin() * (tour(y) + 0.5), GALERIE_Y + y + 2.0 * a.cos()), a.cos()) }
/// Où il tire : le fil part de là.
pub fn attache(m: &Monde) -> Option<Vec2> { film(m).map(|_| pivot(m).transform_point2(point(0.0).0 + vec2(-1.6, 2.0))) }
/// L'avancée de la flamme.
fn feu(q: f32) -> f32 { ((q - PART) / (ENTRE - PART)).clamp(0.0, 1.0) }

/// L'anneau au bout du fil.
fn anneau(l: &Lumiere, p: Vec2) { for i in 0..12 { let (a, b) = (Vec2::from_angle(i as f32 * 0.5236), Vec2::from_angle((i + 1) as f32 * 0.5236)); trait_(p + a * 2.5, p + b * 2.5, 1.2, l.c(0xe8483c)); } }

/// Sur le phare, derrière lui : la mèche, l'allumeur, le fil qui pend, la flamme.
pub fn sur_le_phare(m: &Monde, l: &Lumiere) {
    let Some(q) = film(m) else { return }; let k = feu(q); const N: i32 = 90;
    // Devant la flamme, une mèche toute neuve. Derrière elle, une trace noire.
    let mut suite: Vec<(Vec2, f32)> = vec![]; let mut brulee = false;
    for i in 0..=N {
        let u = i as f32 / N as f32; let (p, devant) = point(u); let b = u < k && q > PART;
        if (devant < 0.0 || b != brulee) && !suite.is_empty() { if devant >= 0.0 { suite.push((p, 1.0)); } troncon(l, &suite, brulee); suite.clear(); }
        brulee = b; if devant >= 0.0 { suite.push((p, 1.0)); }
    }
    troncon(l, &suite, brulee);
    let a = point(0.0).0; avec(en(a.x, a.y), || { arrondi(-3.4, -3.0, 5.0, 6.4, 1.0, l.c(0xe8483c)); rect(-3.4, -0.6, 5.0, 1.2, l.c(0xfff3de)); });
    // Le fil pend, avec son anneau rouge. Quand il le lâche, il se balance.
    if m.heros.pose != Pose::Tire {
        let o = a + vec2(-1.6, 3.0); let libre = q - CEDE; let long = LONG - 5.0 + JEU * lisse(libre / 0.1);
        let s = if libre > 0.0 { (libre * 7.0).sin() * 0.5 * (-libre * 0.9).exp() } else if (0.0..1.6).contains(&q) { (q * 9.0).sin() * 0.24 * (-q * 1.6).exp() } else { 0.0 } + (m.t * 1.3).sin() * 0.03;
        let b = o + vec2(-s.sin(), s.cos()) * long; courbe(o, (o + b) * 0.5 + vec2(s * 3.0, 0.0), b, 0.9, 0.9, l.c(0xf4e2b8)); anneau(l, b + vec2(0.0, 2.4));
    }
    // Elle est entrée : une fenêtre s'allume, puis l'autre, puis la lampe. Et puis plus rien.
    let dedans = q - ENTRE;
    if dedans > 0.0 { for (i, y) in [30.0, 66.0, -8.0].into_iter().enumerate() { let u = dedans - 0.15 - i as f32 * 0.55; if (0.0..0.6).contains(&u) { let f = (u / 0.6 * 3.1416).sin(); lueur(PHARE_X, GALERIE_Y + y, 24.0 * f, 22.0 * f, hex(0xffa040), 0.95); eclat(PHARE_X, GALERIE_Y + y, 6.0 * f, hex(0xfff2c0)); } } }
}
fn troncon(l: &Lumiere, v: &[(Vec2, f32)], brulee: bool) {
    if v.len() < 2 { return; }
    if brulee { ruban(v, alpha(l.o(0x3a3444), 0.75)); return; }
    let large: Vec<(Vec2, f32)> = v.iter().map(|p| (p.0, 1.9)).collect(); ruban(&large, l.o(0x7a4a3c)); ruban(v, l.c(0xf0b868));
}
/// Devant tout le monde : la flamme, ses étincelles, sa fumée.
pub fn devant(m: &Monde, l: &Lumiere) {
    let Some(q) = film(m) else { return }; if !(CEDE..ENTRE + 0.9).contains(&q) { return; }
    let w = pivot(m); let ou = |u: f32| { let (p, d) = point(u.clamp(0.0, 1.0)); (w.transform_point2(p), d) };
    // La fumée reste là où la flamme est passée.
    for i in 0..26 { let u = i as f32 / 26.0; let ne = PART + u * (ENTRE - PART); let v = (q - ne) / 1.3; if (0.0..1.0).contains(&v) { let (p, d) = ou(u); if d > -0.3 { rond(p.x + (v * 5.0 + i as f32).sin() * 1.6 + 5.0 * m.air.vent * v, p.y - 9.0 * v, 0.9 + 2.6 * v, alpha(l.c(0xe4dcd8), 0.55 * (1.0 - v))); } } }
    if q > ENTRE { return; }
    let (p, d) = ou(feu(q)); let f = 0.85 + 0.15 * (m.t * 37.0).sin(); let part = lisse((q - CEDE) / 0.15);
    // Derrière la tour, on ne voit plus que sa lueur, qui dépasse.
    if d < 0.0 { lueur(p.x, p.y, 20.0 * f, 16.0 * f, hex(0xffa040), 0.45); return; }
    lueur(p.x, p.y, 26.0 * f * part, 24.0 * f * part, hex(0xffa040), 0.9); eclat(p.x, p.y, (4.4 + 1.6 * f) * part, hex(0xffd860)); rond(p.x, p.y, 1.7 * part, WHITE);
    for i in 0..14 { let n = (m.t * 9.0 + i as f32 * 0.37).floor() as i32 * 31 + i; let u = (m.t * 9.0 + i as f32 * 0.37).fract(); let a = Vec2::from_angle(hasard(n) * 6.283) * (3.0 + 10.0 * hasard(n + 7)); let o = p + a * u + vec2(0.0, 7.0 * u * u); trait_(o, o + a * 0.16, 1.0 * (1.0 - u) + 0.2, if i % 2 == 0 { hex(0xfff0a0) } else { hex(0xff9040) }); }
}
