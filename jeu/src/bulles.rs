//! Les bulles de pensée et leurs pictogrammes.
use crate::decor::Vue;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use crate::visiteurs;
use macroquad::prelude::*;

/// Dessine un pictogramme centré en (0, 0), et renvoie sa demi-largeur.
fn largeur(i: Icone) -> f32 { match i { Icone::UneEtoile => 17.0, Icone::Juron => 16.0, Icone::Points => 7.5, Icone::Exclamation => 3.6, Icone::Question => 5.0, Icone::Telephone => 5.0, Icone::Larme => 5.0, _ => 8.0 } }
fn etoile5(x: f32, y: f32, r: f32, c: Color) { let v: Vec<Vec2> = (0..10).map(|k| { let a = k as f32 * 0.62832 - 1.5708; let r = if k % 2 == 0 { r } else { r * 0.46 }; vec2(x + a.cos() * r, y + a.sin() * r) }).collect(); forme(&v, c); }
pub fn dessin(i: Icone, t: f32) {
    let (n, r, j, b) = (hex(0x34405c), hex(0xe8604c), hex(0xffc840), hex(0x5c94cc));
    match i {
        Icone::Coeur => avec(ech(1.0 + (t * 6.0).sin() * 0.06, 1.0 + (t * 6.0).sin() * 0.06), || { trace("M0 6C-9 0 -8 -6 -4 -6C-1.500 -6 0 -4 0 -3C0 -4 1.500 -6 4 -6C8 -6 9 0 0 6Z", r); ovale(-3.6, -3.0, 1.4, 1.1, alpha(WHITE, 0.55)); }),
        Icone::Exclamation => { trace("M-2 -7C-2 -8.300 2 -8.300 2 -7L1.200 2L-1.200 2Z", r); rond(0.0, 5.0, 1.7, r); }
        Icone::Question => { ruban(&[(vec2(-3.4, -3.6), 2.2), (vec2(-2.4, -6.0), 2.2), (vec2(0.4, -6.8), 2.2), (vec2(3.0, -5.2), 2.2), (vec2(3.0, -2.6), 2.2), (vec2(0.4, -0.4), 2.2), (vec2(0.0, 2.0), 2.2)], b); rond(0.0, 5.4, 1.5, b); }
        Icone::Points => for k in 0..3 { let y = (t * 5.0 - k as f32 * 0.9).sin().max(0.0) * -1.6; rond(-5.0 + k as f32 * 5.0, y, 1.7, n); },
        Icone::Zzz => for (x, y, s) in [(-4.4, 2.6, 1.3), (1.0, -1.0, 1.0), (5.0, -4.4, 0.75)] { avec(en(x, y) * ech(s, s), || { ligne(-2.2, -2.4, 2.2, -2.4, 1.2, b); ligne(2.2, -2.4, -2.2, 2.4, 1.2, b); ligne(-2.2, 2.4, 2.2, 2.4, 1.2, b); }); },
        Icone::Note => { ligne(-3.0, 4.0, -3.0, -5.6, 1.1, n); ligne(5.0, 2.6, 5.0, -7.0, 1.1, n); ligne(-3.0, -5.4, 5.0, -6.8, 2.2, n); for (x, y) in [(-4.8, 4.2), (3.2, 2.8)] { avec(en(x, y) * rot(-0.3), || ovale(0.0, 0.0, 2.5, 1.8, n)); } }
        Icone::Idee => { lueur(0.0, -1.5, 11.0, 11.0, j, 0.5); trace("M-2.400 3C-2.600 1 -5 0 -5 -3C-5 -9 5 -9 5 -3C5 0 2.600 1 2.400 3Z", j); rect(-2.2, 3.6, 4.4, 1.2, n); rect(-1.7, 5.4, 3.4, 1.2, n); ligne(-1.4, 2.4, -1.4, -2.0, 0.6, hex(0xd8902c)); ligne(1.4, 2.4, 1.4, -2.0, 0.6, hex(0xd8902c)); }
        Icone::Bateau => { trace("M-7.500 2L7.500 2C6.500 5.500 4 6.500 3 6.500L-4 6.500C-5.500 6.500 -7 5 -7.500 2Z", r); ligne(-0.4, 2.0, -0.4, -8.0, 0.8, n); trace("M0.600 -7.500C5 -4 6 -1 6 1L0.600 1Z", b); trace("M-1.400 -5C-4 -2.500 -5 -0.500 -5.200 1L-1.400 1Z", hex(0x9cc8e8)); }
        Icone::Cafe => { trace("M-6 -2.500L3.500 -2.500L3 4.500C2.500 6.500 -5 6.500 -5.500 4.500Z", r); ovale(4.4, 0.8, 2.4, 2.4, r); ovale(4.4, 0.8, 1.1, 1.1, WHITE); for (k, x) in [-3.4, 0.0].into_iter().enumerate() { let s = (t * 3.0 + k as f32).sin() * 0.8; courbe(vec2(x, -4.0), vec2(x + s + 1.0, -5.8), vec2(x, -8.0), 0.9, 0.5, n); } }
        Icone::Soleil => { for k in 0..8 { let a = k as f32 * 0.785 + t * 0.4; ligne(a.cos() * 5.4, a.sin() * 5.4, a.cos() * 7.6, a.sin() * 7.6, 1.3, j); } rond(0.0, 0.0, 4.0, j); }
        Icone::Etoile => etoile5(0.0, 0.0, 7.6, j),
        Icone::UneEtoile => for k in 0..5 { etoile5(-13.2 + k as f32 * 6.6, 0.0, 3.5, if k == 0 { j } else { hex(0xd4d8e0) }); },
        Icone::Juron => {
            // Spirale, éclair, tête de mort, étoile : ça tremble de rage.
            let q = |i: f32| ((t * 31.0 + i * 2.0).sin() * 0.5, (t * 27.0 + i * 3.0).cos() * 0.5);
            let (x, y) = q(0.0); let v: Vec<(Vec2, f32)> = (0..=24).map(|k| { let u = k as f32 / 24.0; let a = u * 14.0; (vec2(-12.6 + x + a.cos() * u * 4.2, y + a.sin() * u * 4.2), 1.1) }).collect(); ruban(&v, n);
            let (x, y) = q(1.0); avec(en(-4.2 + x, y), || trace("M1.500 -6.500L-3 0.800L-0.200 0.800L-1.800 6.500L3.400 -1.400L0.600 -1.400L3 -6.500Z", j));
            let (x, y) = q(2.0); avec(en(4.4 + x, y), || { ovale(0.0, -1.2, 4.0, 3.8, n); arrondi(-2.2, 1.0, 4.4, 4.0, 0.8, n); for d in [-1.5, 1.5] { rond(d, -1.0, 1.1, WHITE); } for d in [-0.9, 0.9] { ligne(d, 3.0, d, 5.0, 0.5, WHITE); } });
            let (x, y) = q(3.0); etoile5(12.6 + x, y, 4.4, r);
        }
        Icone::Clap => { arrondi(-7.4, -2.6, 14.8, 10.0, 1.0, n); for y in [1.6, 4.4] { ligne(-5.4, y, 5.4, y, 0.7, WHITE); } avec(en(-7.0, -3.4) * rot(-0.3 * (0.5 + 0.5 * (t * 5.0).sin())), || { arrondi(-0.4, -2.8, 14.8, 3.2, 0.6, n); for i in 0..4 { let x = 1.0 + i as f32 * 3.6; poly(&[vec2(x, -2.4), vec2(x + 1.7, -2.4), vec2(x + 0.7, 0.0), vec2(x - 1.0, 0.0)], WHITE); } }); }
        Icone::Larme => { trace("M0 -7C3 -2 5 0 5 2.500C5 8 -5 8 -5 2.500C-5 0 -3 -2 0 -7Z", b); ovale(-2.0, 2.6, 1.0, 1.7, alpha(WHITE, 0.6)); }
        Icone::Colere => for k in 0..4 { avec(rot(k as f32 * 1.5708 + 0.1), || courbe(vec2(1.6, -6.4), vec2(1.8, -1.8), vec2(6.4, -1.6), 1.9, 1.9, r)); },
        Icone::Telephone => { arrondi(-4.0, -7.0, 8.0, 14.0, 1.6, n); arrondi(-3.0, -5.2, 6.0, 9.4, 0.5, hex(0xa8dcf0)); rond(0.0, 5.6, 0.7, WHITE); }
        Icone::Radio => { ligne(3.0, -4.0, 6.0, -9.0, 0.9, n); rond(6.0, -9.0, 1.0, r); arrondi(-7.0, -4.4, 14.0, 10.0, 1.4, hex(0xb8704c)); rond(-2.6, 0.6, 3.2, n); rond(-2.6, 0.6, 2.4, hex(0xd8c8a0)); arrondi(1.8, -2.6, 4.0, 2.4, 0.4, j); rond(2.8, 2.6, 0.9, j); rond(5.0, 2.6, 0.9, j); }
        Icone::Planche => for (y, a) in [(-3.2, 0.1), (3.2, -0.08)] { avec(en(0.0, y) * rot(a), || { arrondi(-7.6, -2.0, 15.2, 4.0, 0.6, hex(0xd8a468)); ligne(-4.0, 0.0, 3.0, 0.2, 0.5, hex(0xb07c48)); for x in [-6.2, 6.2] { rond(x, 0.0, 0.6, n); } }); },
        Icone::Pinceau => avec(rot(0.7), || { arrondi(-1.1, -0.5, 2.2, 8.5, 1.0, hex(0xd8a468)); rect(-1.8, -2.4, 3.6, 2.4, hex(0xa8b4c4)); trace("M-1.900 -2.400L1.900 -2.400C2.400 -5 1 -7 0 -8.500C-1 -7 -2.400 -5 -1.900 -2.400Z", r); }),
        Icone::Brique => for (x, y) in [(-4.2, 3.0), (3.6, 3.0), (-0.3, -1.4), (-7.0, -1.4), (6.4f32, -1.4)] { let w = if x.abs() > 6.0 { 3.0 } else { 7.0 }; arrondi(x - w / 2.0, y - 1.8, w, 3.6, 0.6, hex(0xd87c58)); }
        Icone::Eponge => { arrondi(-6.5, -2.0, 13.0, 7.6, 2.4, j); for (x, y, r) in [(-3.6, 1.0, 1.1), (1.0, 2.6, 0.9), (3.8, 0.2, 1.0)] { rond(x, y, r, hex(0xe09a2c)); } for (x, y, r) in [(-4.0, -4.4, 2.4), (0.0, -5.4, 2.8), (3.8, -4.0, 2.0)] { rond(x, y, r, hex(0xbfe4f4)); rond(x - r * 0.3, y - r * 0.3, r * 0.3, WHITE); } }
        Icone::Phare => { trace("M-2.200 -4L2.200 -4L3.800 7.500L-3.800 7.500Z", hex(0xfff3de)); for (y, w) in [(-1.6, 2.6), (3.0, 3.2)] { rect(-w, y, w * 2.0, 2.2, r); } rect(-2.0, -6.6, 4.0, 2.6, j); trace("M-3 -6.400L0 -9.400L3 -6.400Z", r); for s in [-1.0, 1.0] { poly(&[vec2(s * 2.2, -5.6), vec2(s * 8.0, -8.0), vec2(s * 8.0, -3.0)], alpha(j, 0.65)); } ligne(-3.8, 7.5, 3.8, 7.5, 1.2, n); }
        Icone::Pizza => { trace("M-6.500 -4.500C-3 -7 3 -7 6.500 -4.500L5.800 -2.600L0.300 7.500L-5.800 -2.600Z", hex(0xffd060)); ruban(&[(vec2(-6.0, -4.2), 2.4), (vec2(-2.0, -5.7), 2.4), (vec2(2.0, -5.7), 2.4), (vec2(6.0, -4.2), 2.4)], hex(0xd08a4c)); for (x, y) in [(-2.0, -1.0), (2.2, -0.6), (0.2, 3.0)] { rond(x, y, 1.3, r); } }
        Icone::Poisson => { trace("M-8 0C-4.500 -5 1.500 -4.600 3.500 -0.700L7.600 -4L7 0.300L7.600 4.400L3.500 1.200C1.500 4.800 -4.500 5 -8 0Z", b); rond(-4.6, -1.0, 1.0, WHITE); rond(-4.7, -1.0, 0.5, n); }
        Icone::Botte => { trace("M-4 -7L1 -7L1 0C2 1.500 7 1 7 4.500L-4 4.500Z", hex(0xa8704c)); rect(-4.0, 4.0, 11.0, 2.0, n); arrondi(-4.6, -7.6, 6.2, 2.4, 0.8, hex(0xd8a878)); }
    }
}

pub fn bulle(m: &Monde, v: &Vue) {
    let Some((qui, i)) = m.bulle else { return };
    let (bx, by) = match qui.and_then(|o| m.objets.get(&o).map(|a| (o, a))) {
        // Le réalisateur est au premier plan, en bas de l'image.
        Some((Objet::Realisateur, _)) => (146.0, v.y1 - 62.0),
        Some((o, a)) => { let (dx, dy) = visiteurs::bouche(o); let p = vec2(a.x + dx, a.y + dy); if visiteurs::DERRIERE.contains(&o) { (p.x, p.y) } else { crate::fins::ile(m).transform_point2(p).into() } }
        None => (crate::fins::ile(m).transform_point2(vec2(m.heros.x, m.heros.y)).x + 3.0, m.heros.y - match m.attitude() { Pose::Dort => 15.0, Pose::Trepigne | Pose::Poing | Pose::Colere => 46.0, Pose::Assis | Pose::Peche | Pose::Boit | Pose::Lit | Pose::Tricote | Pose::Mange(_) => 36.0, Pose::Hamac | Pose::BainPieds => 30.0, _ => 38.0 }),
    };
    let k = m.age_bulle();
    // Petit rebond à l'apparition.
    let e = if k < 0.3 { let u = k / 0.3; lisse(u) * (1.0 + (u * 3.1416).sin() * 0.18) } else { 1.0 };
    let (w, h) = (largeur(i) + 5.0, 12.5);
    // La bulle reste toujours dans l'écran.
    // Elle passe de l'autre côté quand elle cacherait sa tête.
    let cote = if qui.is_some() && (-4.0..w * 1.72 + 13.0).contains(&(m.heros.x - bx)) && (-2.0..h * 2.0 + 16.0).contains(&(by - m.heros.y + 40.0)) { -1.0 } else { 1.0 };
    let x = (bx + cote * (w * 0.72 + 5.0)).clamp(v.x0 + w + 4.0, v.x1 - w - 4.0);
    let y = (by - h - 3.0).max(v.y0 + h + 4.0) + (m.t * 2.2).sin() * 0.5;
    let forme = |g: f32, c: Color| {
        arrondi(x - w - g, y - h - g, (w + g) * 2.0, (h + g) * 2.0, 10.0 + g, c);
        avec(en(bx, by), || { let d = vec2(x - cote * w * 0.5 - bx, y + h - by); rond(d.x * 0.62, d.y * 0.62 + 1.0, 2.1 + g, c); rond(d.x * 0.25, d.y * 0.25 + 1.0, 1.3 + g, c); });
    };
    avec(en(bx, by) * ech(e, e) * en(-bx, -by), || {
        avec(en(0.8, 1.6), || forme(0.6, Color::new(0.08, 0.08, 0.2, 0.2)));
        forme(0.0, hex(0xfffdf6));
        avec(en(x, y), || dessin(i, m.t));
    });
}
