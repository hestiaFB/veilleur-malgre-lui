//! Le monde autour du héros : ciel, mer, rocher, phare, camp.
use crate::annee;
use crate::effets;
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

pub const HORIZON: f32 = 158.0;
/// La partie du monde visible à l'écran.
#[derive(Clone, Copy)]
pub struct Vue { pub x0: f32, pub y0: f32, pub x1: f32, pub y1: f32 }

/// Un astre à l'écran. De gauche à droite de son lever à son coucher, l'inverse au sud de l'équateur.
/// Sa hauteur est la vraie, un peu étirée vers l'horizon pour que le soleil d'hiver ne disparaisse pas derrière l'île.
fn a_l_ecran(m: &Monde, a: crate::astres::Astre) -> (f32, f32) {
    let k = if a.haut > 0.0 { 1.0 - (-a.haut / 15.0).exp() } else { a.haut / 15.0 };
    let sens = if m.temps.lieu.0 < 0.0 { -1.0 } else { 1.0 };
    (240.0 + sens * a.course.clamp(-1.2, 1.2) * 188.0, HORIZON + 6.0 - k * 113.0)
}
/// Sous cette hauteur, en degrés, tout son disque est derrière l'horizon.
const COUCHE: f32 = -2.2;
/// Sa clarté s'en va avec lui.
fn leve(a: crate::astres::Astre) -> f32 { lisse((a.haut - COUCHE) / 2.0) }
/// Celui des deux qui éclaire : (x, y, est-ce le soleil). Une nuit sans lune, la place qu'elle aurait : les scènes qui en ont besoin l'y trouvent.
pub fn astre(m: &Monde) -> (f32, f32, bool) {
    let (so, lu) = (crate::astres::soleil(&m.temps), crate::astres::lune(&m.temps));
    if so.haut > COUCHE { let (x, y) = a_l_ecran(m, so); return (x, y, true); }
    if lu.haut > COUCHE { let (x, y) = a_l_ecran(m, lu); return (x, y, false); }
    let t = &m.temps; let k = (t.heure - t.coucher).rem_euclid(24.0) / (24.0 - t.coucher + t.lever).max(1.0);
    (52.0 + k.min(1.0) * 376.0, HORIZON - 20.0 - (k * std::f32::consts::PI).sin().max(0.0) * 86.0, false)
}
/// Y a-t-il un astre dans le ciel ? Certaines nuits, la lune n'est pas levée, ou pas encore.
pub fn astre_leve(m: &Monde) -> bool { crate::astres::soleil(&m.temps).haut > COUCHE || crate::astres::lune(&m.temps).haut > COUCHE }

pub fn ciel(m: &Monde, l: &Lumiere, v: &Vue) {
    let ys = [v.y0.min(0.0), 45.0, 92.0, 132.0, HORIZON + 1.0];
    for i in 0..4 { rect(v.x0, ys[i], v.x1 - v.x0, ys[i + 1] - ys[i], P::V(ys[i], l.ciel[i], ys[i + 1], l.ciel[i + 1])); }
    let ouvert = (1.0 - l.gris) * (1.0 - 0.55 * m.air.voile);
    let ouvert = ouvert * (1.0 - crate::degats::noir_partout(m));
    if l.nuit > 0.05 && ouvert > 0.2 {
        for i in 0..150 {
            let x = v.x0 + hasard(i * 3) * (v.x1 - v.x0);
            let y = v.y0 + hasard(i * 3 + 1).powf(1.3) * (138.0 - v.y0);
            let s = (0.6 + 0.4 * (m.t * (0.5 + hasard(i * 3 + 2)) + i as f32).sin()) * crate::geants::etoile(m, i as f32 / 150.0);
            rond(x, y, 0.28 + hasard(i + 900) * 0.42, alpha(hex(0xfffdf0), s * l.nuit * ouvert * (1.0 - (y - v.y0) / (165.0 - v.y0))));
        }
        for (i, (x, y)) in [(92.0, 30.0), (208.0, 46.0), (356.0, 24.0), (440.0, 62.0), (146.0, 74.0)].into_iter().enumerate() {
            eclat(x, y, 2.6 + 0.7 * (m.t * 0.9 + i as f32 * 2.0).sin(), alpha(hex(0xfff6d4), 0.85 * l.nuit * ouvert * crate::geants::etoile(m, 0.1 + i as f32 * 0.2)));
        }
    }
    // L'astre s'efface en douceur derrière la grisaille.
    let (mut x, y, soleil) = astre(m); let (so, lu) = (crate::astres::soleil(&m.temps), crate::astres::lune(&m.temps));
    // Un voile pâlit le soleil. La lune, elle, reste nette.
    let k = m.air.astre() * if soleil { 1.0 - 0.3 * m.air.voile } else { pale(m, l) } * (1.0 - crate::degats::noir_partout(m));
    if k <= 0.02 { return; }
    if let Some(t) = m.effet(Effet::Extinction) {
        // Éteint. Puis quelque chose lâche, là-haut.
        x += crate::geants::balancier(t);
        if t < crate::geants::TOMBE { crate::geants::etincelles(x, y, t); let k = 1.0 - crate::geants::gresille(t); if !soleil { let on = lisse(t / 0.6); lueur(x, y, 44.0, 44.0, l.halo, 0.5 * on * (1.0 - k)); rond(x, y, 15.0, alpha(mix(hex(0xfffcf0), hex(0x6c6a80), k), on)); return; } for (r, a) in [(38.0, 0.1), (15.0, 1.0)] { rond(x, y, r, alpha(mix(if r > 20.0 { l.halo } else { l.orbe[1] }, hex(0x6c6a80), k), a * if r > 20.0 { 1.0 - k } else { 1.0 })); } }
        return;
    }
    // La lune se lève aussi en plein jour : pâle, plus petite, sans halo, et perdue tout près du soleil.
    if lu.haut > COUCHE {
        let (lx, ly) = a_l_ecran(m, lu); let loin = if soleil { lisse(((lx - x).hypot(ly - y) - 30.0) / 20.0) } else { 1.0 };
        let vu = m.air.astre() * (1.0 - crate::degats::noir_partout(m)) * loin * pale(m, l);
        if soleil && vu > 0.02 { lune(m, l, lx, ly, vu); }
    }
    if !astre_leve(m) { return; }
    // Les grands anneaux concentriques autour de l'astre. Une nouvelle lune n'éclaire presque rien.
    let halo = if soleil { k * leve(so) } else { k * leve(lu) * l.nuit * (0.15 + 0.85 * pleine(m)) };
    for (r, a) in [(88.0, 0.05), (62.0, 0.07), (38.0, 0.10)] { rond(x, y, r + (m.t * 0.4 + r).sin() * 1.2, alpha(l.halo, a * halo)); }
    lueur(x, y, 70.0, 70.0, l.halo, 0.32 * halo);
    if soleil { rond(x, y, 15.0, P::V(y - 15.0, alpha(l.orbe[0], k), y + 15.0, alpha(l.orbe[1], k))); } else { lune(m, l, x, y, k); }
}

/// Le ciel voilé : un voile laiteux sur tout le ciel, de très longues traînées, et l'anneau autour de l'astre. Le même dessin que Hestia Weather.
pub fn voile(m: &Monde, l: &Lumiere, v: &Vue) {
    let k = m.air.voile * (1.0 - 0.58 * l.nuit); if k < 0.01 { return; }
    let (w, haut) = (v.x1 - v.x0, v.y0.min(0.0)); let mi = haut + (HORIZON - haut) * 0.45;
    let c = mix(l.ciel[4], WHITE, 0.7 - 0.35 * l.nuit);
    rect(v.x0, haut, w, mi - haut, P::V(haut, alpha(c, 0.12 * k), mi, alpha(c, 0.4 * k)));
    rect(v.x0, mi, w, HORIZON - mi, P::V(mi, alpha(c, 0.4 * k), HORIZON, alpha(c, 0.15 * k)));
    for (i, (x, y, rx, ry)) in [(0.12, 0.16, 0.62, 9.0), (0.62, 0.08, 0.76, 7.5), (0.4, 0.34, 0.84, 12.0), (0.9, 0.42, 0.66, 9.5), (0.2, 0.58, 0.74, 11.0), (0.7, 0.7, 0.8, 9.0)].into_iter().enumerate() {
        let x = v.x0 + x * w + (m.t * 0.02 + i as f32).sin() * 14.0;
        avec(en(x, haut + (HORIZON - haut) * y) * rot(-0.087), || lueur(0.0, 0.0, rx * w, ry, WHITE, 0.4 * k));
    }
    let f = k * m.air.astre(); if f < 0.02 || m.effet(Effet::Extinction).is_some() { return; }
    if !astre_leve(m) { return; }
    let (x, y, soleil) = astre(m); let f = if soleil { f } else { f * l.nuit * (0.3 + 0.7 * pleine(m)) };
    // De l'intérieur vers le dehors : la clarté du centre, le creux, puis l'anneau, un peu chaud en dedans.
    let chaud = mix(l.halo, hex(0xffd9a8), 0.4);
    let bords = [(0.0, WHITE, 0.3), (17.0, WHITE, 0.16), (29.0, WHITE, 0.02), (32.0, chaud, 0.05), (34.4, chaud, 0.44), (36.6, WHITE, 0.42), (40.0, WHITE, 0.0)];
    nappe(72, bords.len() - 1, |i, j| { let (r, c, a) = bords[j]; (vec2(x, y) + Vec2::from_angle(i as f32 / 72.0 * std::f32::consts::TAU) * r, alpha(c, a * f)) });
}

/// De jour, le ciel la délave.
fn pale(m: &Monde, l: &Lumiere) -> f32 { 1.0 - (1.0 - l.nuit) * (0.3 + 0.5 * m.air.voile) }
/// La part éclairée de la lune, de 0 à 1.
fn pleine(m: &Monde) -> f32 { ((1.0 - (m.temps.lune() * std::f32::consts::TAU).cos()) / 2.0).sqrt() }

pub fn lune(m: &Monde, l: &Lumiere, x: f32, y: f32, vu: f32) {
    let jour = 1.0 - l.nuit; let r = 15.0 - 3.0 * jour;
    let p = m.temps.lune();
    let f = (p * std::f32::consts::TAU).cos();
    // En plein jour, son côté sombre a la couleur du ciel : on ne le voit pas.
    rond(x, y, r, alpha(mix(l.ciel[0], l.ciel[2], 0.5), (0.3 + 0.6 * pleine(m)) * vu * l.nuit));
    let n = 26;
    let mut v = Vec::new();
    // Un bord rond et un terminateur en ellipse.
    let s = if p < 0.5 { 1.0 } else { -1.0 };
    // Elle penche : son côté éclairé regarde le soleil, même couché.
    let tour = crate::astres::penche(&m.temps) - if s > 0.0 { 0.0 } else { std::f32::consts::PI };
    avec(en(x, y) * rot(tour), || {
        for i in 0..=n { let a = -1.5708 + i as f32 / n as f32 * 3.1416; v.push(vec2(s * a.cos() * r, a.sin() * r)); }
        for i in 1..n { let a = 1.5708 - i as f32 / n as f32 * 3.1416; v.push(vec2(s * a.cos() * r * f, a.sin() * r)); }
        if (1.0 - f) > 0.03 { forme(&v, { let (a, b) = if annee::lune_rousse(m) { (0xffc470, 0xf08a3c) } else { (0xfffcf0, if jour > 0.5 { 0xf6f4ee } else { 0xe9dfc2 }) }; P::V(-r, alpha(hex(a), vu), r, alpha(hex(b), vu)) }); }
        // Seulement les cratères entiers du côté éclairé.
        if (1.0 - f) / 2.0 > 0.6 { for (dx, dy, q) in [(-4.0, -4.5, 3.0), (5.0, 1.0, 3.8), (-3.0, 5.5, 2.2), (3.5, -8.0, 1.6), (-8.5, 1.5, 1.5)] { let e = r / 15.0; let bord = -f * (225.0_f32 - dy * dy).sqrt(); if q - s * dx < bord { rond(dx * e, dy * e, q * e, alpha(mix(hex(0xc9c0a4), l.ciel[1], jour * 0.7), 0.5 * vu)); } } }
    });
}

/// Une forme de nuage : ses touffes du fond, celles de devant (x, y, rayon), et le ventre qui pend sous la base.
/// Chaque touffe naît dans sa voisine, sinon le contour ferait des marches : un test y veille.
struct Allure { fond: &'static [(f32, f32, f32)], devant: &'static [(f32, f32, f32)], ventre: f32 }
/// Les allures d'un ciel, mélangées pour que deux nuages côte à côte diffèrent.
const ALLURES: [Allure; 8] = [
    // Le dôme.
    Allure { fond: &[(-0.62, -0.05, 0.27), (-0.32, -0.24, 0.36), (0.06, -0.36, 0.44), (0.42, -0.16, 0.34), (0.7, -0.04, 0.22)], devant: &[(-0.54, 0.0, 0.2), (-0.28, -0.1, 0.26), (0.04, -0.12, 0.25), (0.28, 0.0, 0.19)], ventre: 0.04 },
    // Le banc : long et bas, plein de petites bosses.
    Allure { fond: &[(-1.16, 0.0, 0.16), (-0.92, -0.06, 0.24), (-0.6, -0.09, 0.3), (-0.2, -0.16, 0.31), (0.16, -0.08, 0.29), (0.52, -0.14, 0.32), (0.86, -0.05, 0.25), (1.12, 0.0, 0.16)], devant: &[(-0.7, 0.0, 0.17), (-0.46, -0.04, 0.21), (-0.2, 0.0, 0.17), (0.02, 0.0, 0.12), (0.18, 0.0, 0.12), (0.36, 0.0, 0.17), (0.58, -0.03, 0.2), (0.8, 0.0, 0.14)], ventre: 0.05 },
    // La tour : un chou-fleur qui monte.
    Allure { fond: &[(-0.54, 0.0, 0.27), (-0.32, -0.2, 0.31), (-0.16, -0.44, 0.32), (0.06, -0.7, 0.29), (0.26, -0.44, 0.32), (0.42, -0.18, 0.31), (0.6, 0.0, 0.26)], devant: &[(-0.38, 0.0, 0.23), (-0.16, -0.16, 0.27), (0.02, -0.36, 0.25), (0.2, -0.14, 0.27), (0.38, 0.0, 0.2)], ventre: 0.04 },
    // La traîne : une grosse tête, puis de plus en plus petit.
    Allure { fond: &[(-0.72, -0.02, 0.27), (-0.42, -0.26, 0.4), (-0.02, -0.18, 0.34), (0.32, -0.08, 0.27), (0.6, -0.03, 0.21), (0.84, 0.0, 0.16), (1.03, 0.0, 0.1)], devant: &[(-0.6, -0.02, 0.22), (-0.32, -0.12, 0.28), (-0.02, -0.02, 0.22), (0.22, 0.0, 0.15)], ventre: 0.04 },
    // La bouffée : petite et toute ronde, dessous compris.
    Allure { fond: &[(-0.4, -0.05, 0.21), (-0.12, -0.17, 0.29), (0.22, -0.12, 0.27), (0.46, -0.02, 0.18)], devant: &[(-0.24, -0.02, 0.16), (0.0, -0.06, 0.19), (0.2, 0.0, 0.14)], ventre: 0.13 },
    // Les deux bosses, avec un creux entre elles.
    Allure { fond: &[(-0.86, 0.0, 0.23), (-0.56, -0.24, 0.36), (-0.2, -0.04, 0.3), (0.12, -0.06, 0.3), (0.46, -0.34, 0.36), (0.76, -0.1, 0.3), (0.98, 0.0, 0.18)], devant: &[(-0.68, 0.0, 0.22), (-0.42, -0.09, 0.24), (-0.18, 0.0, 0.16), (0.08, 0.0, 0.16), (0.28, -0.02, 0.22), (0.52, -0.15, 0.26), (0.76, 0.0, 0.19)], ventre: 0.04 },
    // Le mouton : bosselé dessus, bosselé dessous.
    Allure { fond: &[(-0.74, -0.04, 0.2), (-0.5, -0.18, 0.27), (-0.17, -0.28, 0.29), (0.18, -0.27, 0.3), (0.49, -0.17, 0.27), (0.74, -0.04, 0.21)], devant: &[(-0.46, -0.04, 0.19), (-0.2, -0.12, 0.22), (0.1, -0.11, 0.22), (0.36, -0.03, 0.18)], ventre: 0.11 },
    // Le filet : très étiré, presque plat.
    Allure { fond: &[(-1.28, 0.0, 0.08), (-1.06, 0.0, 0.14), (-0.74, -0.02, 0.19), (-0.38, -0.05, 0.21), (-0.02, -0.02, 0.2), (0.36, -0.04, 0.21), (0.74, -0.01, 0.18), (1.06, 0.0, 0.13), (1.26, 0.0, 0.07)], devant: &[(-0.56, 0.0, 0.11), (-0.34, -0.01, 0.13), (-0.1, 0.0, 0.12), (0.12, 0.0, 0.1), (0.28, 0.0, 0.09), (0.46, 0.0, 0.1)], ventre: 0.06 },
];
/// Les touffes d'un nuage précis, chacune un peu plus grosse que sur le modèle.
fn garnir(t: &[(f32, f32, f32)], g: i32) -> Vec<(f32, f32, f32)> { t.iter().enumerate().map(|(i, &(x, y, r))| (x, y, r * (1.0 + 0.1 * hasard(g + i as i32)))).collect() }
/// Un nuage : des touffes rondes. Celles du fond plus sombres, celles de devant plus claires. `g` le rend unique : ses touffes, son sens, sa largeur, sa hauteur.
#[allow(clippy::too_many_arguments)]
pub fn nuage(x: f32, y: f32, e: f32, g: i32, allure: usize, haut: Color, bas: Color, fond: Color, a: f32) { for devant in [false, true] { couche(devant, x, y, e, g, allure, haut, bas, fond, a); } }
/// Une seule des deux couches d'un nuage. Dans un rang serré, on pose tous les fonds puis tous les devants : un voisin ne coupe pas les touffes claires.
#[allow(clippy::too_many_arguments)]
fn couche(devant: bool, x: f32, y: f32, e: f32, g: i32, allure: usize, haut: Color, bas: Color, fond: Color, a: f32) {
    let f = &ALLURES[allure % ALLURES.len()]; let sens = if hasard(g + 71) < 0.5 { -1.0 } else { 1.0 };
    let place = (vec2(x, y), vec2(sens * e * (0.92 + 0.26 * hasard(g + 72)), e * (0.88 + 0.24 * hasard(g + 73))));
    if !devant { touffes(&garnir(f.fond, g), place, f.ventre, mix(haut, bas, 0.45), mix(bas, fond, 0.55 - 2.0 * f.ventre), a); }
    else { touffes(&garnir(f.devant, g + 20), place, f.ventre * 0.5, haut, mix(haut, bas, 0.8), a); }
}
/// Des ronds (x, y, rayon) réunis en une seule forme, d'une couleur `c0` au sommet à `c1` en bas, coupée à y = 0 ; `ventre` : de combien son dessous pend, en bosses douces.
/// `place` : où la poser, et son échelle. D'un seul tenant, elle coûte bien moins que des ronds posés les uns sur les autres, et reste belle transparente.
/// Son bord est légèrement fondu : à cette lenteur, un bord net avancerait par petits crans.
fn touffes(ronds: &[(f32, f32, f32)], (ou, ech): (Vec2, Vec2), ventre: f32, c0: Color, c1: Color, a: f32) {
    let bord = contour(ronds); if bord.len() < 3 { return; }
    let (g, d, sommet) = (bord[0].0.x, bord[bord.len() - 1].0.x, bord.iter().map(|b| b.0.y).fold(0.0, f32::min));
    let bosses = ((d - g) / 0.42).round();
    let dessous = |x: f32| { let k = (x - g) / (d - g) * std::f32::consts::PI; ventre * k.sin().max(0.0).sqrt() * (0.6 + 0.4 * (k * bosses).sin().abs()) };
    nappe(bord.len() - 1, 3, |i, j| {
        let (p, n) = bord[i]; let pose = |p: Vec2| ou + p * ech;
        match j {
            0 => { let q = pose(p) + vec2(n.x * ech.x.signum(), n.y) * 0.4; (vec2(q.x, q.y.min(ou.y)), alpha(c0, 0.0)) }
            1 => (pose(p), alpha(mix(c0, c1, 1.0 - p.y / sommet), a)),
            2 => (pose(vec2(p.x, dessous(p.x))), alpha(c1, a)),
            _ => (pose(vec2(p.x, dessous(p.x))) + vec2(0.0, 0.35), alpha(c1, 0.0)),
        }
    });
}
/// Le contour du dessus, de gauche à droite : chaque point avec la direction de son bord.
fn contour(ronds: &[(f32, f32, f32)]) -> Vec<(Vec2, Vec2)> {
    // Le dessus de chaque rond, là où aucun autre ne le dépasse, et le creux exact entre deux ronds.
    let dessus = |(cx, cy, r): (f32, f32, f32), x: f32| { let d = r * r - (x - cx) * (x - cx); (d >= 0.0).then(|| cy - d.sqrt()) };
    let mut bord: Vec<(Vec2, Vec2)> = Vec::with_capacity(80);
    for (i, &(cx, cy, r)) in ronds.iter().enumerate() {
        let mut ajoute = |x: f32, y1: f32| { if y1 <= 0.0 && ronds.iter().enumerate().all(|(j, &q)| j == i || dessus(q, x).is_none_or(|t| t >= y1 - 1e-4)) { let p = vec2(x, y1); bord.push((p, (p - vec2(cx, cy)) / r)); } };
        for k in 0..=20 { let t = k as f32 / 20.0 * std::f32::consts::PI; ajoute(cx - r * t.cos(), cy - r * t.sin()); }
        for &(bx, by, q) in &ronds[i + 1..] {
            let (dx, dy) = (bx - cx, by - cy); let d = dx.hypot(dy); if d >= r + q || d <= (r - q).abs() { continue; }
            let u = (d * d + r * r - q * q) / (2.0 * d); let h = (r * r - u * u).max(0.0).sqrt();
            for s in [-1.0, 1.0] { let (px, py) = (cx + (dx * u - s * dy * h) / d, cy + (dy * u + s * dx * h) / d); if py <= cy.min(by) { ajoute(px, py); } }
        }
    }
    bord.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
    bord
}
pub fn nuages(m: &Monde, l: &Lumiere, v: &Vue) {
    plafond(m, l, v);
    let large = v.x1 - v.x0 + 200.0;
    // Sous un ciel bouché, il n'en faut plus que quelques-uns devant.
    let couvert = m.air.couvert(); let couvert = couvert.min(couvert + (4.0 - couvert) * m.plafond);
    for i in 0..couvert.ceil() as i32 {
        // Deux vitesses, et dans chacune des places bien réparties (le nombre d'or) : jamais tous du même côté.
        let loin = hasard(i * 7 + 5); let (j, vite) = (i / 2, if i % 2 == 0 { 1.4 } else { 2.3 });
        // Calcul en f64 : les pas restent réguliers même après des heures.
        let x = (((j as f32 * 0.618 + (i % 2) as f32 * 0.31 + 0.24).fract() * large) as f64 + m.derive * vite).rem_euclid(large as f64) as f32 + v.x0 - 100.0;
        let y = 40.0 + hasard(i * 7 + 3) * 78.0;
        nuage(x, y, 24.0 + loin * 28.0, i * 13, (i * 3 + 3) as usize, l.nuage[0], l.nuage[1], mix(l.ciel[1], l.ciel[3], (y - 40.0) / 90.0), (couvert - i as f32).min(1.0));
    }
}
/// Ciel couvert : de gros nuages serrés, sur trois rangs, qui se recouvrent et ne laissent plus de trou en haut.
/// Il ne descend pas d'un bloc : chaque nuage se forme à sa place, l'un après l'autre, le fond d'abord.
fn plafond(m: &Monde, l: &Lumiere, v: &Vue) {
    let k = m.plafond; if k <= 0.0 { return; }
    let w = v.x1 - v.x0;
    let (haut, bas) = (l.nuage[0], l.nuage[1]);
    // Derrière eux, un gris qui remplace le ciel bleu et s'éclaircit vers l'horizon. Il a la couleur du bas des nuages du fond, et se fond sur place : aucun bord ne se voit.
    let y0 = v.y0.min(0.0) - 4.0; let (plein, fin) = (62.0, 122.0); let fond = |a: f32| alpha(mix(mix(bas, l.ciel[2], 0.3), mix(l.ciel[1], l.ciel[3], 0.3), 0.5), a * k);
    rect(v.x0, y0, w, plein - y0, fond(1.0)); rect(v.x0, plein, w, fin - plein, P::V(plein, fond(1.0), fin, fond(0.0)));
    // Du fond vers l'avant : plus petits et plus bas en venant vers l'horizon, comme un vrai plafond qui s'éloigne.
    for (rang, (base, taille, pas, vite)) in [(52.0, 78.0, 88.0, 0.9), (78.0, 56.0, 92.0, 1.5), (100.0, 38.0, 104.0, 1.2)].into_iter().enumerate() {
        let n = ((w + 2.0 * taille) / pas).ceil() as i32 + 1; let tour = (n as f32 * pas) as f64;
        for (devant, i) in (0..n).map(|i| (false, i)).chain((0..n).map(|i| (true, i))) {
            let g = rang as i32 * 101 + i * 17 + 300; let e = taille * (0.86 + 0.32 * hasard(g));
            let x = ((i as f32 * pas + (hasard(g + 1) - 0.5) * pas * 0.4) as f64 + m.derive * vite + rang as f64 * 37.0).rem_euclid(tour) as f32 + v.x0 - taille - pas * 0.5;
            let y = base + (hasard(g + 2) - 0.5) * 14.0;
            // Son tour de se former : il gonfle en apparaissant. Sous des averses, les derniers restent plus petits.
            let ne = lisse(k * 3.0 - rang as f32 * 0.3 - hasard(g + 3) * 1.4); if ne <= 0.0 { continue; }
            let f = [0.5, 0.25, 0.1][rang];
            couche(devant, x, y, e * (0.6 + 0.4 * ne), g, (i * 3 + rang as i32 * 2) as usize, mix(haut, l.ciel[1], f), mix(bas, l.ciel[2], f * 0.6), mix(l.ciel[1], l.ciel[3], 0.3), (ne * 2.0).min(1.0));
        }
    }
}

/// Des terres très loin, dans la brume : on voit la côte, mais jamais on ne l'atteint.
pub fn lointain(m: &Monde, l: &Lumiere, v: &Vue) {
    let h = |x: f32, a: f32, b: f32, c: f32| ((x * a).sin() * 0.5 + (x * a * 2.3 + b).sin() * 0.3 + (x * a * 5.1 + c).sin() * 0.12).max(-0.2);
    let bord = |x: f32, c: f32, w: f32| lisse(1.0 - ((x - c).abs() / w));
    let brume = |c: Color, k: f32| mix(c, l.ciel[4], k);
    let a = |x: f32| HORIZON - bord(x, 80.0, 150.0) * (17.0 + h(x, 0.045, 1.0, 2.0) * 13.0);
    bande(v.x0, 232.0, 3.0, a, |_| HORIZON, P::V(130.0, brume(l.loin[0], 0.25), HORIZON, brume(l.loin[0], 0.62)));
    crate::hiver::sommets(m, l, v.x0, 232.0, a);
    let b = |x: f32| HORIZON - bord(x, 440.0, 110.0) * (13.0 + h(x, 0.06, 3.0, 1.0) * 11.0);
    bande(330.0, v.x1.max(481.0), 3.0, b, |_| HORIZON, P::V(134.0, brume(l.loin[0], 0.18), HORIZON, brume(l.loin[1], 0.55)));
    crate::hiver::sommets(m, l, 330.0, v.x1.max(481.0), b);
    let c = |x: f32| HORIZON - bord(x, 30.0, 88.0) * (9.0 + h(x, 0.09, 0.4, 3.0) * 8.0);
    bande(v.x0, 118.0, 2.5, c, |_| HORIZON, P::V(142.0, brume(l.loin[1], 0.1), HORIZON, brume(l.loin[1], 0.5)));
}

/// Un banc de brume qui glisse : une lueur très plate, large et pâle.
fn banc(m: &Monde, v: &Vue, i: i32, y: f32, c: Color, a: f32) {
    let (g, large) = (i * 11, (v.x1 - v.x0 + 380.0) as f64);
    let x = ((hasard(g) as f64) * large + m.cap * (2.0 + hasard(g + 1) as f64 * 4.0)).rem_euclid(large) as f32 + v.x0 - 190.0;
    lueur(x, y + (m.t * 0.2 + i as f32).sin() * 1.5, 110.0 + hasard(g + 2) * 80.0, 9.0 + hasard(g + 3) * 10.0, c, a);
}
/// Les gros bancs de brouillard : ils traversent la scène l'un après l'autre, derrière l'île ou à ses pieds. Entre deux, on voit loin.
fn bancs(m: &Monde, l: &Lumiere, v: &Vue, devant: bool) {
    let c = mix(l.ciel[4], WHITE, 0.35 * (1.0 - l.nuit)); let large = (v.x1 - v.x0 + 420.0) as f64; let n = if devant { 2 } else { 4 };
    for i in 0..n {
        let g = i * 17 + if devant { 300 } else { 200 };
        let x = ((i as f64 + hasard(g) as f64 * 0.4) / n as f64 * large + m.cap * if devant { 7.0 } else { 3.0 + hasard(g + 1) as f64 * 2.0 }).rem_euclid(large) as f32 + v.x0 - 210.0;
        let y = if devant { 219.0 + i as f32 * 12.0 } else { [150.0, 166.0, 139.0, 181.0][i as usize] }; let e = if devant { 1.15 } else { 0.8 + hasard(g + 2) * 0.4 };
        // Le corps du banc, puis ses bosses.
        for (dx, dy, rx, ry, a) in [(0.0, 5.0, 165.0, 19.0, 1.0), (0.0, 5.0, 130.0, 16.0, 0.8), (-62.0, 0.0, 58.0, 21.0, 0.85), (-14.0, -8.0, 66.0, 28.0, 0.9), (44.0, -4.0, 60.0, 23.0, 0.85), (94.0, 2.0, 50.0, 15.0, 0.7)] {
            let s = (m.t * 0.16 + dx * 0.05 + i as f32).sin(); lueur(x + dx * e + s * 3.0, y + dy * e + s, rx * e, ry * e * if devant { 0.75 } else { 1.0 }, c, a * m.air.bancs);
        }
    }
}
/// La brume derrière l'île : elle avale l'horizon, puis la mer.
pub fn brume(m: &Monde, l: &Lumiere, v: &Vue) {
    let b = m.air.brume.min(1.0) * crate::numeros::trouee(m);
    if m.air.bancs > 0.0 { bancs(m, l, v, false); }
    if b <= 0.0 { return; }
    let c = mix(l.ciel[4], l.nuage[0], 0.4);
    let (w, z) = (v.x1 - v.x0, alpha(c, 0.0));
    rect(v.x0, 70.0, w, HORIZON - 70.0, P::V(70.0, z, HORIZON, alpha(c, 0.92 * b)));
    rect(v.x0, HORIZON, w, 58.0, P::V(HORIZON, alpha(c, 0.92 * b), HORIZON + 58.0, alpha(c, 0.4 * b)));
    rect(v.x0, HORIZON + 58.0, w, v.y1.max(270.0) - HORIZON - 58.0, alpha(c, 0.4 * b));
    for i in 0..9 { banc(m, v, i, 118.0 + i as f32 * 13.0, c, 0.42 * b); }
}
/// Et devant : quelques bancs au ras du rocher, assez légers pour qu'on voie toujours le gardien.
pub fn brume_devant(m: &Monde, l: &Lumiere, v: &Vue) {
    let leve = crate::numeros::trouee(m); let b = m.air.brume.min(1.0) * leve;
    if m.air.bancs > 0.0 { bancs(m, l, v, true); }
    if b <= 0.0 { return; }
    let c = mix(l.ciel[4], l.nuage[0], 0.5);
    // Au-delà de 1, le brouillard dense : le phare et le gardien ne sont plus que des silhouettes.
    rect(v.x0, v.y0, v.x1 - v.x0, v.y1 - v.y0, alpha(c, 0.16 * b + 0.76 * leve * (m.air.brume - 1.0).max(0.0)));
    for i in 0..7 { banc(m, v, i + 20, 206.0 + (i % 4) as f32 * 13.0, c, 0.34 * b); }
}

/// Un petit voilier très loin, qui met plusieurs minutes à traverser. Lui, il va quelque part.
pub fn voilier(m: &Monde, l: &Lumiere, v: &Vue) {
    let large = (v.x1 - v.x0 + 160.0) as f64;
    let x = (m.cap * 1.6 + 210.0).rem_euclid(large) as f32 + v.x0 - 80.0;
    let c = |k: u32| mix(l.c(k), l.ciel[4], 0.4);
    avec(en(x, HORIZON + 1.2) * rot((m.t * 0.9).sin() * 0.04), || { trace("M-4 0L4.400 0L3 1.800L-3 1.800Z", c(0x7a5444)); poly(&[vec2(0.2, -0.4), vec2(0.2, -8.6), vec2(4.0, -0.8)], c(0xfff8ec)); poly(&[vec2(-0.4, -0.6), vec2(-0.4, -7.0), vec2(-3.2, -0.8)], c(0xe8a08c)); });
}
pub fn mer(m: &Monde, l: &Lumiere, v: &Vue) {
    let vide = effets::vidange(m);
    if vide > 0.0 { effets::baignoire(m, l, v, vide); return; }
    let (w, bas) = (v.x1 - v.x0, v.y1.max(270.0));
    rect(v.x0, HORIZON, w, 26.0, P::V(HORIZON, l.mer[0], HORIZON + 26.0, l.mer[1]));
    rect(v.x0, HORIZON + 26.0, w, bas - HORIZON - 26.0, P::V(HORIZON + 26.0, l.mer[1], 262.0, l.mer[2]));
    let ag = 1.0 + 1.6 * m.air.vent;
    // De longues houles en aplats.
    for (i, (y, h, f)) in [(170.0, 0.7, 0.05), (184.0, 1.1, 0.036), (201.0, 1.6, 0.028), (222.0, 2.2, 0.021), (246.0, 2.8, 0.017)].into_iter().enumerate() {
        let s = if i % 2 == 0 { 1.0 } else { -1.0 };
        let q = move |x: f32| y + ((x * f + m.t * 0.5 * s + i as f32 * 2.0).sin() * h + (x * f * 2.7 - m.t * 0.8 + i as f32).sin() * h * 0.45) * ag;
        bande(v.x0, v.x1, 5.0, q, |x| q(x) + 7.0 + i as f32 * 3.0, P::V(y, alpha(l.mer[0], 0.28 - i as f32 * 0.03), y + 7.0 + i as f32 * 3.0, alpha(l.mer[0], 0.0)));
    }
    for i in 0..64 {
        let k = hasard(i * 5).powf(1.3);
        let y = HORIZON + 4.0 + k * 106.0;
        let l0 = 3.0 + k * 17.0;
        let x = (hasard(i * 5 + 1) * (w + 40.0) + m.houle * (1.5 + k * 5.0) * if i % 2 == 0 { 1.0 } else { -0.6 }).rem_euclid(w + 40.0) + v.x0 - 20.0;
        let s = (m.t * (0.5 + hasard(i * 5 + 2) * 0.6) + i as f32).sin();
        if s > 0.0 { ligne(x - l0 * s / 2.0, y, x + l0 * s / 2.0, y, 0.35 + k * 0.7, alpha(mix(l.mer[0], l.ciel[4], 0.55), 0.55 * s)); }
    }
    // Le chemin de lumière sous l'astre.
    let net = lisse((0.6 - l.gris) / 0.3) * m.air.astre();
    if net <= 0.0 { return; }
    if !astre_leve(m) { return; }
    let (x, y, soleil) = astre(m); let net = net * leve(if soleil { crate::astres::soleil(&m.temps) } else { crate::astres::lune(&m.temps) });
    let bas = ((y - 40.0) / 110.0).clamp(0.0, 1.0);
    let f = net * if soleil { 0.25 + 0.65 * bas } else { 0.5 * l.nuit * m.temps.eclairee() };
    lueur(x, HORIZON + 8.0, 46.0, 16.0, l.halo, 0.4 * f);
    for j in 0..19 {
        let k = j as f32 / 18.0;
        let y = HORIZON + 2.5 + k * k * 104.0;
        let w = 15.0 - k * 5.0 + (m.t * 1.1 + j as f32 * 1.9).sin() * 6.0 + (j % 3) as f32 * 3.0;
        let dx = (m.t * 0.7 + j as f32 * 2.3).sin() * 3.0;
        ligne(x + dx - w / 2.0, y, x + dx + w / 2.0, y, 0.7 + k * 1.1, alpha(l.orbe[1], f * (1.0 - k * 0.75)));
    }
}

const BASE: [(f32, f32); 12] = [(109.0, 214.0), (105.0, 226.0), (120.0, 234.0), (139.0, 238.0), (162.0, 244.0), (192.0, 247.0), (227.0, 250.0), (268.0, 249.0), (302.0, 244.0), (331.0, 242.0), (350.0, 236.0), (367.0, 232.0)];
pub fn rocher(m: &Monde, l: &Lumiere) {
    let vide = effets::vidange(m) > 0.0 || crate::immenses::au_sec(m);
    if !vide {
        ovale(240.0, 240.0, 146.0, 19.0, alpha(l.mer[2], 0.5));
        // Anneaux d'écume qui respirent.
        for k in 0..2 {
            let r = (m.t * 0.16 + k as f32 * 0.5).fract();
            ovale(240.0, 231.0, 139.0 + r * 15.0, 19.0 + r * 8.0, alpha(l.c(0xffffff), 0.16 * (1.0 - r)));
        }
    }
    let (c, o) = (l.c(0xe3cba4), l.o(0xc9ab96));
    trace("M109 214L114 208L366 208L371 214L375 223L367 232L350 236L331 242L302 244L268 249L227 250L192 247L162 244L139 238L120 234L105 226Z", P::V(206.0, c, 250.0, mix(c, o, 0.75)));
    for d in ["M131 206L147 206L153 224L141 238.5L125 235L136 221Z", "M170 206L191 206L184 223L196 247L175 245.500L167 229Z", "M213 206L240 206L250 227L238 249.600L221 249.500L228 229Z", "M269 206L289 206L281 225L291 246L267 249L261 231Z", "M311 206L369 206L371 214L375 223L367 232L350 236L331 242L322 226Z"] {
        trace(d, P::V(206.0, l.o(0xdabfa4), 250.0, l.o(0x9d8286)));
    }
    for d in ["M191 206L213 206L217 224L204 247.700L196 247L184 223Z", "M289 206L311 206L322 226L313 243.500L302 244L291 246L281 225Z", "M114 208L131 206L136 221L125 235L120 234L105 226L109 214Z"] {
        trace(d, P::V(206.0, l.c(0xf3dfba), 250.0, l.c(0xc9a88a)));
    }
    for d in ["M325 206L346 206L340 219L349 236L336 240L332 222Z", "M228 229L235 218L240 228L232 240Z", "M141 238.500L146 226L153 224L158 236L162 244Z"] { trace(d, alpha(l.o(0x8d7480), 0.55)); }
    // Ligne humide et écume au ras de l'eau.
    if !vide {
        let bord = |d: f32, e: f32| -> Vec<(Vec2, f32)> {
            let mut p: Vec<(Vec2, f32)> = vec![];
            let pts: Vec<Vec2> = BASE[1..].iter().chain([(376.0, 224.0)].iter()).map(|p| vec2(p.0, p.1)).collect();
            for w in pts.windows(2) { for j in 0..5 { let q = w[0].lerp(w[1], j as f32 / 5.0); p.push((vec2(q.x, q.y + d + (m.t * 1.3 + q.x * 0.13).sin() * 0.9), e + (m.t * 0.9 + q.x * 0.21).sin() * e * 0.3)); } }
            p
        };
        ruban(&bord(-2.2, 2.6), alpha(l.o(0x6f5f70), 0.5));
        ruban(&bord(0.6, 2.4), alpha(l.c(0xffffff), 0.92));
        ruban(&bord(4.4, 0.8), alpha(l.c(0xffffff), 0.42));
    }
    // Le sol : herbe rase et garrigue.
    let franc = |x: f32| sol(x) + 6.0 + (x * 0.31).sin() * 1.6 + (x * 0.83).sin() * 1.2;
    let eb = |x: f32| lisse((x - 109.0) / 9.0) * lisse((371.0 - x) / 9.0);
    bande(109.0, 371.0, 2.0, |x| sol(x) - 4.0 * eb(x), |x| sol(x) + (franc(x) - sol(x)) * eb(x) + 1.0, P::V(200.0, l.c(0xb9bd78), 212.0, l.c(0x86965a)));
    bande(112.0, 368.0, 2.0, |x| sol(x) - 4.0 * eb(x), |x| sol(x) - 1.6 * eb(x) + (x * 0.2).sin() * 0.6, alpha(l.c(0xe0d596), 0.75));
    let b = m.neige_au_sol();
    // Le chemin dégagé à la pelle, avec un petit talus de chaque côté.
    let nu = |x: f32| m.degage.map_or(0.0, |(a, c, k)| k * lisse((x - a) / 3.0 + 1.0) * lisse((c - x) / 3.0 + 1.0));
    if b > 0.0 { bande(112.0, 368.0, 2.0, |x| sol(x) - (4.0 + 0.6 * b * (1.0 - nu(x))) * eb(x), |x| sol(x) - (4.0 - 8.4 * b * (1.0 - nu(x))) * eb(x) + (x * 0.24).sin() * 1.5 * b * (1.0 - nu(x)), alpha(l.c(0xfbfdff), (b * 4.0).min(1.0))); }
    // Le sentier usé entre le camp et le phare.
    bande(178.0, 316.0, 3.0, |x| sol(x) - 0.8 + (x * 0.17).sin() * 0.4, |x| sol(x) + 2.4 + (x * 0.23).sin() * 0.7, alpha(l.c(0xe9d3a4), 0.8));
}

/// Lavande, herbes et fleurs, en bordure du sol.
pub fn plantes(m: &Monde, l: &Lumiere) {
    let vent = |x: f32| (m.t * 1.3 + x * 0.05).sin() * (0.7 + 1.9 * m.air.vent);
    // L'hiver, la lavande est sèche et givrée.
    let [tige, tige2, herbe, fleur, fleur2] = if crate::hiver::est(m) { [0xb0b4a4, 0xc4ccc0, 0x9aa49c, 0xe4eef4, 0xb8c4d0] } else { [0x7f9455, 0x9fae69, 0x7b8f5c, 0x9a86cc, 0x7f6db6] };
    for (i, x) in [122.0, 143.0, 187.0, 219.0, 258.0, 281.0, 326.0, 355.0].into_iter().enumerate() {
        let y = sol(x) + 5.0;
        let (belle, plate) = crate::seau::lavande(m, x);
        let teinte = |sec: u32, vif: u32| mix(l.c(sec), l.c(vif), belle);
        for k in 0..7 {
            let d = (k as f32 - 3.0) * 1.3;
            let h = (5.5 - d.abs() * 0.5 + hasard(i as i32 * 9 + k) * 1.8) * (1.0 + 0.9 * belle) * (1.0 - 0.72 * plate);
            let b = vec2(x + d * (1.6 + 1.6 * plate) + vent(x), y - h);
            if i % 3 == 1 { courbe(vec2(x + d * 0.4, y), vec2(x + d, y - h * 0.5), b, 0.9, 0.2, l.c(if k % 2 == 0 { tige } else { tige2 })); continue; }
            courbe(vec2(x + d * 0.4, y), vec2(x + d * 0.8, y - h * 0.5), b, 0.45, 0.35, teinte(herbe, 0x7b9f4c));
            trait_(b, b + vec2(vent(x) * 0.25, 2.5 + 2.2 * belle * (1.0 - plate)), 1.15 + 0.7 * belle, if k % 2 == 0 { teinte(fleur, 0xa078e8) } else { teinte(fleur2, 0x7c54d0) });
        }
    }
}

/// L'ardoise, et ce que les grandes scènes écrivent par-dessus.
fn ardoise(m: &Monde, l: &Lumiere) {
    crate::ardoise::dessiner(m, l);
    crate::belles::sur_l_ardoise(m, l); crate::visites::sur_l_ardoise(m, l); crate::jeux::sur_l_ardoise(m, l);
}
/// Éclats quand ça casse, lumière quand ça repart.
pub fn eclats(m: &Monde, l: &Lumiere) {
    let p = &m.phare;
    if m.eclaire() && p.repare < 0.9 {
        let k = p.repare / 0.9;
        let c = pivot(m).transform_point2(vec2(PHARE_X, GALERIE_Y - 8.0));
        lueur(c.x, c.y, 60.0 + k * 50.0, 60.0 + k * 50.0, hex(0xfff2b8), 0.9 * (1.0 - k));
        for i in 0..8 { let a = i as f32 * 0.785 + 0.3; let u = vec2(a.cos(), a.sin()); let (a, b) = (c + u * (12.0 + k * 20.0), c + u * (17.0 + k * 26.0)); trait_(a, b, 1.2 * (1.0 - k), alpha(hex(0xffe68c), 1.0 - k)); }
    }
    let k = p.depuis;
    if m.gag(Gag::ParapluieBrule).is_some() { return; }
    let (y, n, c) = match p.panne { Some(Panne::Ampoule) => (GALERIE_Y - 8.0, 12, 0xfff6d0), Some(Panne::Trou) => (GALERIE_Y + 52.0, 18, 0xf0e4cc), Some(Panne::Toit) => (GALERIE_Y - 20.0, 10, 0xe0705c), Some(Panne::Vitres) => (GALERIE_Y - 8.0, 14, match p.salete { Salete::Fiente => 0xffffff, Salete::Pizza => 0xffc040, Salete::Encre => 0x5c4080, Salete::Insectes => 0x3a3430, Salete::Poisson => 0xc8ecfc, Salete::Algues => 0x7ca068 }), _ => return };
    if k > 0.9 { return; }
    for i in 0..n { let (vx, vy) = ((hasard(i) - 0.5) * 80.0, -hasard(i + 30) * 55.0); avec(en(PHARE_X + vx * k, y + vy * k + 90.0 * k * k) * rot(k * 9.0 + i as f32), || arrondi(-1.4, -0.9, 2.8, 1.8, 0.5, alpha(l.c(c), 1.0 - k))); }
}

/// Le brouillard givrant, ou la pluie qui gèle : chaque aiguille du pin a son petit manteau blanc.
fn givre(m: &Monde, l: &Lumiere) {
    let k = (m.air.gel * lisse((m.air.brume - 0.3) / 0.4)).max(0.6 * m.air.verglas); if k < 0.02 { return; }
    for i in 0..150 {
        let a = hasard(i * 3 + 900) * 6.2832; let r = hasard(i * 3 + 901).sqrt(); let (x, y) = (a.cos() * r * 29.0, -4.0 + a.sin() * r * 8.6 * (1.0 - (a.cos() * r).powi(2) * 0.45));
        let u = Vec2::from_angle(-1.57 + x * 0.03 + (hasard(i + 40) - 0.5) * 1.6) * (1.6 + hasard(i + 80) * 1.8); trait_(vec2(x, y), vec2(x, y) + u, 0.55, alpha(l.c(0xf4fbff), 0.85 * k));
    }
    for (dx, dy, rx, ry) in [(-19.0, -4.4, 7.4, 1.9), (-7.0, -9.4, 9.6, 2.4), (7.5, -11.2, 10.0, 2.5), (19.0, -5.6, 6.8, 1.8)] { ovale(dx, dy, rx, ry, alpha(l.c(0xf0f9ff), 0.6 * k)); }
}
/// Le pin parasol, derrière la tente.
pub fn pin(m: &Monde, l: &Lumiere) {
    let v = (m.t * 0.7).sin() * (0.8 + 2.2 * m.air.vent);
    let (x, y) = (142.0, 203.0);
    let t = l.o(0x9c6c58);
    avec(en(x, y) * rot(crate::fins::pin_couche(m)) * en(-x, -y), || {
    courbe(vec2(x, y), vec2(x + 5.0, y - 22.0), vec2(x - 3.0 + v * 0.5, y - 45.0), 4.2, 2.4, t);
    courbe(vec2(x + 2.4, y - 24.0), vec2(x + 5.0, y - 34.0), vec2(x + 13.0 + v * 0.6, y - 45.0), 2.2, 1.2, t);
    courbe(vec2(x + 1.0, y - 30.0), vec2(x - 6.0, y - 38.0), vec2(x - 15.0 + v * 0.6, y - 46.0), 1.8, 1.0, t);
    courbe(vec2(x - 1.2, y - 1.0), vec2(x + 3.4, y - 22.0), vec2(x - 3.6 + v * 0.5, y - 42.0), 1.2, 0.7, l.c(0xc08a6c));
    let [oh, ob, ch, cb] = annee::feuillage(m);
    avec(en(x - 1.0 + v, y - 48.0), || {
        for (dx, dy, rx, ry) in [(-20.0, -1.0, 11.0, 5.4), (-8.0, -4.0, 14.0, 8.4), (7.0, -5.0, 15.0, 9.2), (20.0, -2.0, 11.0, 5.6), (0.0, 0.6, 19.0, 3.8)] { ovale(dx, dy, rx, ry, P::V(-14.0, l.o(oh), 5.0, l.o(ob))); }
        for (dx, dy, rx, ry) in [(-19.0, -3.2, 8.0, 3.4), (-7.0, -7.6, 10.5, 4.8), (7.5, -9.2, 11.0, 5.0), (19.0, -4.4, 7.4, 3.2), (0.0, -3.4, 8.0, 2.6)] { ovale(dx, dy, rx, ry, P::V(-14.0, l.c(ch), 0.0, l.c(cb))); }
        givre(m, l);
        let b = m.neige_au_sol();
        if b > 0.0 { for (dx, dy, rx, ry) in [(-19.0, -4.6, 7.4, 2.4), (-7.0, -9.8, 9.6, 3.2), (7.5, -11.6, 10.0, 3.3), (19.0, -5.8, 6.8, 2.2)] { ovale(dx, dy, rx, ry, alpha(l.c(0xfbfdff), b)); } }
    });
    });
}

pub fn allume(_: &Monde, l: &Lumiere) -> bool { l.nuit > 0.35 }
pub fn lampe(m: &Monde) -> f32 {
    if let Some(v) = crate::ennuis::ma_lampe(m).or_else(|| crate::bricoles::ma_lampe(m)) { return v; }
    if let Some(v) = crate::degats::ma_lampe(m).filter(|_| m.eclaire()) { return v; }
    if let Some(t) = m.effet(Effet::PhareClignote) { return if (t * 7.0).sin() > -0.2 { 1.0 } else { 0.1 }; }
    // Il hésite une fraction de seconde avant de repartir.
    if m.eclaire() { if m.phare.repare < 0.3 && (m.phare.repare * 22.0).sin() < 0.0 { 0.2 } else { 1.0 } } else { 0.0 }
}
fn couleur_lampe(m: &Monde) -> u32 { match m.phare.teinte { 1 => 0xffb0dc, 2 => 0xb4ffb0, 3 => 0xff9a34, _ => annee::teinte_lampe(m).unwrap_or(0xfff2c0) } }
/// Tout ce que subit le phare en bloc : il penche, décolle, suit la main ou se retrouve sur la tête.
pub fn pivot(m: &Monde) -> Affine2 {
    let bas = GALERIE_Y + 113.0;
    let mut dy = effets::phare_dy(m);
    let mut dx = 0.0;
    let mut oscille = 0.0;
    if let Some((x, y, a, _)) = m.promenade() { (dx, oscille) = (x, a); dy += y; }
    if m.phare.emporte { if let Some(a) = m.objets.get(&Objet::Main) { dy += a.y - 50.0; } }
    if m.phare.panne == Some(Panne::Penche) { oscille += (m.t * 5.0).sin() * 0.02 * (-m.phare.depuis * 1.4).exp(); }
    let t = en(PHARE_X + dx, bas + dy) * rot(m.penchant() + oscille) * crate::chutes::mou(m);
    (if m.phare.retourne { t * en(0.0, -141.0) * ech(1.0, -1.0) } else { t }) * en(-PHARE_X, -bas)
}
/// Demi-largeur de la tour à la hauteur y (0 = galerie, 113 = sol).
pub fn tour(y: f32) -> f32 { 8.6 + 7.0 * (y / 113.0).max(0.0).powf(1.55) }
fn anneau(y0: f32, y1: f32, x0: f32, x1: f32, p: impl Into<P>) {
    // Tranche de tour : les bords suivent l'arrondi du cylindre.
    let arc = |y: f32, u: f32| vec2(u * tour(y), y + 2.0 * (1.0 - u * u));
    let mut v: Vec<Vec2> = (0..=10).map(|i| arc(y0, x0 + (x1 - x0) * i as f32 / 10.0)).collect();
    v.extend((0..=10).map(|i| arc(y1, x1 - (x1 - x0) * i as f32 / 10.0)));
    forme(&v, p);
}

pub fn phare(m: &Monde, l: &Lumiere) {
    let p = &m.phare;
    let dy = effets::phare_dy(m);
    effets::sous_le_phare(m, l, dy);
    let t = p.depuis;
    let ecroule = p.panne == Some(Panne::Ecroule);
    if parti(m) { trou_de_phare(l); }
    if p.panne == Some(Panne::Explose) { explose(m, l); return; }
    if let Some(q) = p.panne.filter(|q| q.envole()) { crate::fins::phare(m, l, q); return; }
    if p.panne.is_some_and(|c| c.tombe()) { bascule(m, l); return; }
    if let Some((x, y, _, pas)) = m.promenade() { jambes(l, x, y, pas); }
    if dy == 0.0 && !p.emporte && !parti(m) { ovale(PHARE_X + 5.0, sol(PHARE_X) + 1.5, if ecroule { 34.0 } else { 23.0 }, 3.4, alpha(l.o(0x4c5040), 0.4)); }
    if ecroule {
        // Il s'enfonce dans sa propre poussière, puis il ne reste qu'un tas.
        let k = (t / 1.15).min(1.0);
        gravats(l, lisse((t - 0.45) / 0.6));
        if k < 1.0 { coupe(GALERIE_Y + 114.0, || avec(en(PHARE_X + (m.t * 60.0).sin() * 1.2, GALERIE_Y + k * k * 150.0) * rot((m.t * 31.0).sin() * 0.02), || { fut(m, l, 0, 6); lanterne(m, l, 0.0); })); }
        return;
    }
    let casse = p.panne == Some(Panne::Casse);
    // Quand il marche dans la mer, l'eau le cache peu à peu.
    let eau = if m.promenade().is_some_and(|q| q.0 < -186.0) { NIVEAU } else { 1e4 };
    coupe(eau, || avec(pivot(m) * en(PHARE_X, GALERIE_Y), || {
        if p.etai { for (a, b, c) in [(-30.0, 113.0, 0xd8ac74), (-24.0, 113.5, 0xc89a60)] { trait_(vec2(a, b), vec2(-10.0, 58.0), 2.4, l.c(c)); } arrondi(-32.0, 111.0, 10.0, 2.6, 0.8, l.o(0x8a6048)); }
        fut(m, l, if casse || p.pansement { 3 } else { 0 }, 6);
        if casse { arrachement(l, 56.7); }
        if let Some((dx, large)) = crate::degats::facade(m, 105.0, 0.0) { avec(en(dx, 0.0) * ech(large, 1.0), || porte(l)); }
        clou(m, l);
        if casse { return; }
        if !p.pansement { fut(m, l, 0, 3); lanterne(m, l, lampe(m)); }
        else {
            // Le haut est revenu, à peu près au même endroit.
            avec(en(2.2, 0.0) * en(0.0, 56.7) * rot(0.05) * en(0.0, -56.7), || { fut(m, l, 0, 3); lanterne(m, l, lampe(m)); });
            pansement(l);
        }
        if p.trou > 0 || p.panne == Some(Panne::Trou) { trou(m, l); }
        if m.temps.noel() && !p.pansement { guirlande(m, l); }
        crate::hiver::echarpe(m, l, tour);
        marques(m, l);
        crate::greffes::sur_le_phare(m, l);
        if m.promenade().is_some() { bras(m, l); }
    }));
    if let Some((x, ..)) = m.promenade() { if x < -186.0 { crate::visiteurs::ecume(m, l, PHARE_X + x, NIVEAU, 40.0); } }
    if casse {
        // Le haut bascule vers la gauche et s'allonge par terre.
        let k = (t / 0.75).min(1.0);
        let a = 1.5708 * k * k + if t > 0.75 { (t * 24.0).sin() * 0.05 * (-(t - 0.75) * 5.0).exp() } else { 0.0 };
        let tombe = lisse((t - 0.3) / 0.45) * 55.6;
        let w = tour(56.7);
        avec(pivot(m) * en(PHARE_X, GALERIE_Y) * en(-w - 4.0 * k, 56.7 + tombe) * rot(-a) * en(w, -56.7), || { fut(m, l, 0, 3); lanterne(m, l, 0.0); });
        if (0.7..1.5).contains(&t) { let q = (t - 0.7) / 0.8; for i in 0..18 { let x = 206.0 + i as f32 * 5.2; let r = (2.0 + hasard(i) * 5.0) * (0.5 + q); rond(x + (hasard(i + 9) - 0.5) * q * 20.0, 205.0 - q * 9.0 * hasard(i + 3), r, alpha(l.c(0xf0e4cc), 0.8 * (1.0 - q))); } }
    }
}
/// L'eau, devant l'île.
pub const NIVEAU: f32 = 234.0;
/// Il n'y a plus rien au pied de la lampe : il est parti à pied, ou en vol.
fn parti(m: &Monde) -> bool { m.phare.panne == Some(Panne::Explose) || m.effet(Effet::Depart).is_some_and(|t| t > 1.0) }
fn trou_de_phare(l: &Lumiere) {
    let (x, y) = (PHARE_X, sol(PHARE_X) + 1.6);
    ovale(x, y, 18.0, 3.6, l.o(0x5c4c50)); ovale(x + 0.6, y + 0.6, 15.0, 2.5, l.o(0x2c2a38));
    for i in 0..11 { let u = i as f32 / 5.0 - 1.0; let h = 2.0 + hasard(i + 3) * 3.6; avec(en(x + u * 17.0, y + 0.6 - (1.0 - u * u) * 1.4) * rot((hasard(i) - 0.5) * 0.7), || arrondi(-2.0, -h, 4.2, h, 0.6, if i % 3 == 0 { l.c(0xe0705c) } else { l.c(0xf0e4cc) })); }
}
/// Deux grandes jambes sous la tour. Le pied posé ne glisse pas.
fn jambes(l: &Lumiere, dx: f32, dy: f32, pas: f32) {
    let bas = GALERIE_Y + 113.0;
    let sol_ = bas + creux(PHARE_X + dx);
    coupe(if dx < -186.0 { NIVEAU } else { 1e4 }, || for (i, (p, b)) in [(l.o(PANTALON), l.o(0x4c4450)), (l.c(PANTALON), l.c(0x5c5464))].into_iter().enumerate() {
        let u = (pas / 2.0 + i as f32 * 0.5).fract();
        let (rx, leve) = if pas <= 0.0 { (i as f32 * 15.0 - 7.5, 0.0) } else if u < 0.5 { (-13.5 + 54.0 * u, 0.0) } else { let k = lisse((u - 0.5) * 2.0); (13.5 - 27.0 * k, (k * 3.1416).sin() * 9.0) };
        let hanche = vec2(PHARE_X + dx + i as f32 * 11.0 - 5.5, bas + dy - 3.0);
        let pied = vec2(PHARE_X + dx + rx, sol_ - 2.4 - leve);
        // Le genou part vers l'avant, à gauche.
        let genou = (hanche + pied) * 0.5 + vec2(-3.0 - leve * 0.6, 0.0);
        ruban(&[(hanche, 8.6), (genou, 7.4), (pied, 6.4)], p); rond(genou.x, genou.y, 3.7, p);
        if pied.y > NIVEAU - 2.0 { continue; }
        if leve == 0.0 { ovale(pied.x - 1.0, sol_ + 0.8, 10.0, 1.6, alpha(l.o(0x4c5040), 0.4)); }
        avec(en(pied.x, pied.y) * rot(leve * 0.04), || trace("M-10.500 3C-10.500 -1.500 -6 -3 -3.600 -3.400L-3.600 -7L4 -7L4.400 3Z", b));
    });
}
const PANTALON: u32 = 0x4f7396;
/// Son bras, et la valise au bout. En coordonnées de la tour.
fn bras(m: &Monde, l: &Lumiere) {
    let t = m.effet(Effet::Depart).unwrap_or(0.0);
    let k = lisse((t - 1.7) / 0.4);
    if k <= 0.0 { return; }
    let s = m.promenade().map_or(0.0, |q| (q.3 * 3.1416).sin()) * 3.0;
    let (e, h) = (vec2(5.0, 62.0), vec2(5.0 + 12.0 * k + s, 62.0 + 22.0 * k));
    courbe(e, vec2(18.0 * k + 5.0, 66.0), h, 6.4, 5.0, l.c(0xf4b83c)); rond(e.x, e.y, 3.6, l.c(0xf4b83c));
    avec(en(h.x, h.y + 12.0) * rot(s * 0.03) * ech(1.5 * k, 1.5 * k), || crate::visiteurs::valise(l)); rond(h.x, h.y, 3.0, l.c(0xf4ccb0));
}
/// Tout ce qui se lit sur la tour : le clou de trop, les fissures, les coups de tampon, la corde.
fn marques(m: &Monde, l: &Lumiere) {
    let couche = m.phare.panne.is_some_and(|p| p.tombe());
    tampons(m, |y| !couche || y < COUPE);
    if couche || m.phare.panne != Some(Panne::Casse) { fissures(m, l, couche); }
    if m.effet(Effet::Corde).is_some() { let y = 24.0; for d in [0.0, 1.8] { let w = tour(y + d) + 0.7; courbe(vec2(-w, y + d), vec2(0.0, y + d + 4.6), vec2(w, y + d), 1.7, 1.7, l.c(0xe8d0a0)); } }
}
/// Le clou de trop, et la médaille quand il y en a une.
fn clou(m: &Monde, l: &Lumiere) {
    if m.effet(Effet::Clou).is_none() { return; }
    let n = m.effets.iter().filter(|e| e.0 == Effet::Fissure).count();
    let y = 91.0; let x = -tour(y) + 0.6; let d = if n > 0 { 1.4 } else if m.heros.pose == Pose::Marteau { 5.0 } else { 3.4 };
    if m.effet(Effet::Medaille).is_some() { avec(en(x - d + 1.6, y + 9.6) * rot((m.t * 2.2).sin() * 0.1), || crate::fins::medaille(l)); }
    ligne(x + 2.0, y, x - d, y, 1.5, l.o(0x8a94a4)); arrondi(x - d - 1.4, y - 2.8, 1.8, 5.6, 0.5, l.c(0xc8d0dc));
}
fn fissures(m: &Monde, l: &Lumiere, couche: bool) {
    if m.effet(Effet::Clou).is_some() {
        // Une fissure monte d'un bout à l'autre, et lance des branches.
        let but: f32 = m.effets.iter().filter(|e| e.0 == Effet::Fissure).map(|e| lisse(e.1 / 0.22)).sum::<f32>() / 3.0;
        if but > 0.0 {
            // Couché, il ne garde que la fissure de son morceau.
            let p = |k: f32| { let y = if couche { COUPE - 1.0 - k * (COUPE - 4.0) } else { 91.0 - k * 88.0 }; let i = (k * 13.0).floor(); let f = (k * 13.0).fract(); let u = |j: f32| if j < 1.0 { -0.92 } else { -0.55 + 1.05 * hasard(j as i32 * 7 + 2) }; vec2((u(i) + (u(i + 1.0) - u(i)) * f) * tour(y), y) };
            let n = (but * 52.0) as i32;
            let v: Vec<(Vec2, f32)> = (0..=n).map(|i| (p(i as f32 / 52.0), 2.6 * (1.0 - i as f32 / 52.0 * 0.6))).collect();
            if v.len() > 1 { ruban(&v, l.o(0x34303c)); }
            for i in 1..11 { let k = i as f32 / 12.0; if k > but { break; } let a = p(k); let s = if i % 2 == 0 { 1.0 } else { -1.0 }; let b = a + vec2(s * (3.0 + hasard(i) * 3.0), -2.0 - hasard(i + 9) * 4.0); if b.x.abs() < tour(b.y) { ligne(a.x, a.y, b.x, b.y, 0.9, l.o(0x34303c)); } }
        }
    }
}
fn tampons(m: &Monde, ici: impl Fn(f32) -> bool) { for i in 0..m.phare.croix.min(3) as usize { let (x, y, r, a) = [(-5.0, 83.0, 5.4, 0.1), (2.0, 65.0, 5.6, -0.16), (3.4, 86.0, 7.0, 0.05)][i]; if ici(y) { croix(x, y, r, a); } } }
/// Le refus de l'inspecteur : une croix rouge, sans un mot.
pub fn croix(x: f32, y: f32, r: f32, a: f32) {
    let c = hex(0xd83a34);
    avec(en(x, y) * rot(a), || { for i in 0..4 { let b = |k: i32| vec2([-1.0, 1.0, 1.0, -1.0][k as usize % 4], [-1.0, -1.0, 1.0, 1.0][k as usize % 4]) * r; trait_(b(i), b(i + 1), r * 0.2, c); } ligne(-r * 0.62, -r * 0.62, r * 0.62, r * 0.62, r * 0.34, c); ligne(r * 0.62, -r * 0.62, -r * 0.62, r * 0.62, r * 0.34, c); });
}
/// Où la tour se casse quand elle bascule d'un bloc.
const COUPE: f32 = 75.6;
fn bascule(m: &Monde, l: &Lumiere) {
    let p = &m.phare;
    let t = p.depuis;
    let s = if p.panne == Some(Panne::TombeG) { -1.0 } else { 1.0 };
    ovale(PHARE_X + 5.0, sol(PHARE_X) + 1.5, 23.0, 3.4, alpha(l.o(0x4c5040), 0.4));
    // Lent, puis très vite, comme un arbre.
    let k = t.min(1.0);
    let fin = if s < 0.0 { 1.5708 } else { 1.66 };
    let a = p.depart * s + (fin - p.depart * s) * k.powi(3) + if t > 1.0 { (t * 26.0).sin() * 0.05 * (-(t - 1.0) * 5.0).exp() } else { 0.0 };
    let descend = lisse((t - 0.45) / 0.55) * (113.0 - COUPE);
    let w = tour(COUPE);
    let haut = || {
        fut(m, l, 0, 4); lanterne(m, l, 0.0);
        if m.temps.noel() { guirlande(m, l); }
        crate::hiver::echarpe(m, l, tour);
        marques(m, l);
    };
    if t > 0.3 { let (x0, x1) = (PHARE_X + s * 16.0, PHARE_X + s * (16.0 + 108.0 * a.min(1.57).sin())); ovale((x0 + x1) / 2.0, 206.0, (x1 - x0).abs() / 2.0, 2.6, alpha(l.o(0x4c5040), 0.4 * k * (1.0 - lisse((t - 1.5) / 0.3 * if m.gag(Gag::Tortue).is_some() { 1.0 } else { 0.0 })))); }
    if s < 0.0 { socle(l, m); }
    // Sur le dos de la tortue, la moitié du phare dépasse du rocher : il bascule, et il glisse à la mer.
    let d = if m.gag(Gag::Tortue).is_some() { (t - 1.35).max(0.0) } else { 0.0 }; let cm = vec2(PHARE_X + 62.0, 205.0);
    let glisse = en(cm.x + 34.0 * d * d.min(1.2), cm.y + 150.0 * (d - 0.25).max(0.0).powi(2)) * rot(1.1 * d * d.min(1.0)) * en(-cm.x, -cm.y);
    let couche = || avec(glisse * en(PHARE_X, GALERIE_Y) * en(s * (w + 5.0 * k), COUPE + descend) * rot(s * a) * en(-s * w, -COUPE), haut);
    if d > 0.0 { if d < 1.6 { coupe(NIVEAU + 13.0, couche); } } else { couche(); }
    if s > 0.0 { socle(l, m); }
}
/// Le pied du phare, resté debout avec sa porte.
fn socle(l: &Lumiere, m: &Monde) { avec(en(PHARE_X, GALERIE_Y), || { fut(m, l, 4, 6); arrachement(l, COUPE); porte(l); tampons(m, |y| y > COUPE); }); }
/// Chaque morceau de la tour part de son côté. La lanterne monte tout droit, et revient.
fn explose(m: &Monde, l: &Lumiere) {
    let t = m.phare.depuis;
    for (i, (vx, vy, vr)) in [(-74.0, -92.0, -5.0), (96.0, -112.0, 6.5), (-128.0, -70.0, -7.0), (62.0, -58.0, 4.0), (-36.0, -122.0, 3.4), (150.0, -48.0, 8.0)].into_iter().enumerate() {
        let c = GALERIE_Y + (i as f32 + 0.5) * 18.9;
        let y = |t: f32| c + vy * t + 95.0 * t * t;
        // Il s'arrête au sol, ou disparaît dans la mer.
        let mut q = t;
        let x = |q: f32| PHARE_X + vx * q;
        if y(t) > 200.0 && t > 0.3 { let (mut a, mut b) = (0.3, t); for _ in 0..14 { let k = (a + b) / 2.0; if y(k) > 200.0 { b = k; } else { a = k; } } q = a; }
        let ile = (122.0..362.0).contains(&x(q));
        if !ile { q = t; if y(t) > 232.0 { continue; } }
        let mil = (i as f32 + 0.5) * 18.9;
        avec(en(x(q), y(q)) * rot(vr * q) * ech(0.86, 0.86) * en(0.0, -mil), || fut(m, l, i, i + 1));
    }
    let k = t / 2.3;
    let y = if k < 1.0 { GALERIE_Y + (sol(PHARE_X) - GALERIE_Y) * k - (k * 3.1416).sin() * 150.0 } else { sol(PHARE_X) - ((t - 2.3) * 14.0).sin().abs() * 5.0 * (-(t - 2.3) * 4.0).exp() };
    avec(en(PHARE_X - 1.0, y) * rot(if k < 1.0 { k * 12.5664 } else { 0.09 }), || lanterne(m, l, 0.0));
    if t > 0.8 { for i in 0..9 { let k = (t * 0.32 + i as f32 / 9.0).fract(); rond(PHARE_X + (hasard(i) - 0.5) * 22.0 + (k * 5.0 + i as f32).sin() * 4.0, 198.0 - k * 74.0, 3.0 + k * 9.0, alpha(l.o(0x6a6472), 0.5 * (1.0 - k) * lisse(k * 5.0))); } }
}
/// Les bandes de la tour, de a à b (0 en haut, 6 au sol), avec leurs fenêtres.
pub fn fut(m: &Monde, l: &Lumiere, a: usize, b: usize) {
    let p = &m.phare;
    for i in a..b {
        // Remonté dans le désordre : bandes de travers, couleurs mélangées.
        let (dx, r, c) = if p.refait { [(-2.0, 0.05, 0xe0705c), (1.8, -0.06, 0xe0705c), (-1.4, 0.04, 0xfff3de), (2.0, 0.03, 0xc89a68), (-1.6, -0.03, 0xfff3de), (0.4, 0.0, 0xe0705c)][i] } else { (0.0, 0.0, if i % 2 == 1 { 0xe0705c } else { 0xfff3de }) };
        let (y0, y1) = (i as f32 * 18.9 - 0.2, (i + 1) as f32 * 18.9);
        let mil = (y0 + y1) / 2.0;
        avec(en(dx, mil) * rot(r) * en(0.0, -mil), || {
            anneau(y0, y1, -1.0, 1.0, l.c(c)); anneau(y0, y1, 0.22, 1.0, l.o(c));
            if p.refait && i == 3 { for k in 0..4 { let y = y0 + 3.0 + k as f32 * 4.6; ligne(-tour(y) * 0.95, y + 1.0, tour(y) * 0.95, y + 1.0, 0.4, l.o(0x8a6040)); } }
        });
    }
    let on = allume(m, l);
    for (n, y) in [31.0, 66.0].into_iter().enumerate() {
        if !((a as f32 * 18.9)..(b as f32 * 18.9)).contains(&y) || (n == 1 && p.panne == Some(Panne::Ecroule)) { continue; }
        // La fenêtre du haut a été remise à l'envers.
        let Some((dx, large)) = crate::degats::facade(m, y, n as f32 * 2.2) else { continue };
        let t = en(-1.0 * large + dx, y) * ech(large, 1.0) * if p.refait { if n == 0 { rot(3.0) } else { rot(0.22) } } else { rot(0.0) };
        if on { lueur(dx - 1.0, y, 15.0, 15.0, hex(0xffc860), 0.6); }
        avec(t, || {
            trace("M-3.600 5.500L-3.600 -1.500C-3.600 -7 3.600 -7 3.600 -1.500L3.600 5.500Z", l.c(0xfffcec));
            trace("M-2.600 4.600L-2.600 -1.300C-2.600 -5.400 2.600 -5.400 2.600 -1.300L2.600 4.600Z", if on { P::V(-5.0, hex(0xffe89a), 5.0, hex(0xffc658)) } else { P::V(-5.0, l.o(0x8fb4c4), 5.0, l.c(0xb8d4de)) });
            ligne(0.0, -4.0, 0.0, 4.6, 0.6, if on { hex(0xd08a3c) } else { l.c(0xfffcec) }); ligne(-2.6, 0.2, 2.6, 0.2, 0.6, if on { hex(0xd08a3c) } else { l.c(0xfffcec) });
            arrondi(-4.4, 5.0, 8.8, 1.5, 0.5, l.o(0xe8d8bc));
        });
    }
}
pub fn porte(l: &Lumiere) {
    avec(en(-1.0, 113.0), || {
        trace("M-7.500 0L-7.500 -13C-7.500 -23 7.500 -23 7.500 -13L7.500 0Z", l.o(0xe6d4b6));
        trace("M-5.700 0L-5.700 -12.600C-5.700 -20.500 5.700 -20.500 5.700 -12.600L5.700 0Z", P::H(-5.7, l.c(0x6f9db4), 5.7, l.o(0x5c8aa4)));
        for x in [-2.0, 1.8] { ligne(x, -16.6, x, 0.0, 0.35, alpha(l.o(0x2c4456), 0.6)); }
        rond(3.7, -7.0, 0.8, l.c(0xffd878)); arrondi(-8.5, -0.8, 17.0, 2.4, 0.8, l.c(0xefdfc2));
        rond(7.8, -15.5, 1.1, if l.nuit > 0.35 { hex(0xffe9a8) } else { l.c(0xfffcec) }); if l.nuit > 0.35 { lueur(7.8, -15.5, 11.0, 11.0, hex(0xffcf78), 0.65); }
    });
}
/// La maçonnerie à nu, là où le haut est parti.
fn arrachement(l: &Lumiere, y: f32) {
    let w = tour(y);
    avec(en(0.0, y - 56.7), || {
    ovale(0.0, 57.4, w, 2.6, l.o(0x6a5450));
    let v: Vec<Vec2> = [(-1.0, 57.0), (-0.85, 50.5), (-0.55, 55.0), (-0.3, 49.0), (0.0, 54.4), (0.25, 48.2), (0.5, 53.6), (0.8, 51.0), (1.0, 57.0), (0.0, 60.0)].map(|(x, y)| vec2(x * w, y)).to_vec();
    forme(&v, l.o(0xb87c62)); for (x, y) in [(-7.0, 54.6), (-2.6, 53.4), (3.0, 52.6), (7.0, 55.0), (-4.6, 57.0), (0.6, 56.8), (5.0, 57.2)] { arrondi(x - 1.6, y - 0.8, 3.2, 1.6, 0.3, l.c(0xd08e6c)); }
    });
}
fn pansement(l: &Lumiere) {
    let c = l.c(0xf4d8b4);
    for (a, y) in [(-0.28, 53.0), (0.25, 60.0), (-0.05, 56.6)] { avec(en(0.0, y) * rot(a), || { arrondi(-13.4, -2.0, 26.8, 4.0, 1.9, c); arrondi(-13.4, 0.8, 26.8, 1.2, 0.6, l.o(0xdcb890)); }); }
    arrondi(-3.4, 53.4, 6.8, 6.4, 1.2, l.c(0xfff0dc)); for (x, y) in [(-1.6, 55.2), (0.0, 56.6), (1.6, 55.2), (-1.6, 58.0), (1.6, 58.0)] { rond(x, y, 0.35, l.o(0xc89a70)); }
}
fn trou(m: &Monde, l: &Lumiere) {
    avec(en(-1.0, 50.0), || {
        trace("M-6 -5L-2 -7L2.500 -5.500L6.500 -2L5 3L6 6L0.500 7L-4 5.500L-7 2Z", l.c(0xd08e6c)); trace("M-4.600 -3.800L-1.600 -5.200L2 -4L5 -1.400L3.800 2.600L4.400 4.600L0.400 5.400L-3 4.200L-5.400 1.400Z", l.o(0x3c3440));
        match m.phare.trou {
            // La mouette, en peinture. Elle ne se trouve pas ressemblante : elle le retourne.
            n @ (3 | 4) => avec(rot(0.05), || {
                ligne(-5.0, -8.0, 0.0, -12.0, 0.35, l.o(0x6a5450)); ligne(5.0, -8.0, 0.0, -12.0, 0.35, l.o(0x6a5450));
                if n == 3 { arrondi(-8.8, -8.4, 17.6, 17.0, 0.8, l.c(0xe8bc60)); rect(-7.2, -6.8, 14.4, 13.8, l.c(0xb8dcec)); avec(en(-0.4, 0.6) * ech(0.86, 0.86), || crate::vie::poulet(l)); }
                else { arrondi(-8.8, -8.4, 17.6, 17.0, 0.8, l.o(0xb08254)); rect(-7.2, -6.8, 14.4, 13.8, l.c(0xd8bc90)); ligne(-7.2, -6.8, 7.2, 7.0, 1.0, l.o(0xb08254)); ligne(7.2, -6.8, -7.2, 7.0, 1.0, l.o(0xb08254)); }
            }),
            1 => for (y, a) in [(-4.0, 0.2), (0.4, -0.16), (4.6, 0.1)] { avec(en(0.0, y - 1.6 * crate::degats::frappe(m)) * rot(a + 0.12 * crate::degats::frappe(m)), || { arrondi(-9.6, -1.6, 19.2, 3.2, 0.5, l.c(0xd8a870)); rect(-9.6, 0.7, 19.2, 0.8, l.o(0xb08254)); for x in [-7.8, 7.8] { rond(x, 0.0, 0.5, l.o(0x504040)); } }); },
            2 => avec(rot(0.09), || { ligne(-5.0, -7.0, 0.0, -11.0, 0.35, l.o(0x6a5450)); ligne(5.0, -7.0, 0.0, -11.0, 0.35, l.o(0x6a5450)); arrondi(-8.4, -7.4, 16.8, 14.6, 0.8, l.c(0xe8bc60)); arrondi(-6.8, -5.8, 13.6, 11.4, 0.3, l.c(0x9cd0e8)); trace("M-6.800 2C-3 0.500 3 3 6.800 1.500L6.800 5.600L-6.800 5.600Z", l.c(0x5c9ab8)); rect(-1.0, -3.0, 2.4, 5.6, l.c(0xfff3de)); rect(-1.0, -1.4, 2.4, 1.6, l.c(0xe0705c)); rond(3.8, -3.6, 1.2, l.c(0xffd860)); }),
            _ => {}
        }
    });
}
/// Le câble qui alimente la lampe depuis la maisonnette.
fn cable(m: &Monde, l: &Lumiere) {
    let p = &m.phare;
    if effets::phare_dy(m) < -2.0 && crate::bricoles::hauteur(m) == 0.0 || p.emporte || parti(m) || p.panne.is_some_and(Panne::envole) || matches!(p.panne, Some(Panne::Ecroule | Panne::TombeD)) { return; }
    let c = l.o(0x2c2838);
    // Il sort du pied du phare, court dans l'herbe et remonte sur le mur de la maison.
    let brin = |a: Vec2, p: Vec2, q: Vec2, b: Vec2| { let v: Vec<(Vec2, f32)> = (0..=14).map(|i| { let k = i as f32 / 14.0; let u = 1.0 - k; (a * u * u * u + p * 3.0 * u * u * k + q * 3.0 * u * k * k + b * k * k * k, 1.5) }).collect(); ruban(&v, c); };
    arrondi(313.0, 196.0, 3.4, 3.6, 0.6, l.c(0xc8d0dc)); arrondi(341.4, 196.0, 3.4, 3.6, 0.6, l.c(0xc8d0dc));
    let (a, b) = (vec2(314.6, 199.0), vec2(343.0, 199.0));
    if p.panne == Some(Panne::Courant) {
        let s = (m.t * 19.0).sin();
        brin(a, vec2(315.0, 210.0), vec2(322.0, 209.0), vec2(325.0, 203.0 + s * 0.5)); brin(b, vec2(342.0, 210.0), vec2(334.0, 210.0), vec2(330.6 + s * 0.7, 202.0 - s));
        let o = vec2(328.0, 201.5);
        lueur(o.x, o.y, 15.0, 15.0, hex(0xffe060), 0.5 + 0.4 * s);
        for i in 0..7 { let q = (m.t * 2.7 + i as f32 / 7.0).fract(); let a = i as f32 * 1.7 + (m.t * 2.7 + i as f32 / 7.0).floor() * 2.1; let u = vec2(a.cos(), a.sin() * 0.7 - 0.7); let g = vec2(0.0, q * q * 7.0); trait_(o + u * q * 9.0 + g, o + u * (q * 9.0 + 3.2) + g, 0.9, alpha(hex(0xffe88c), 1.0 - q)); }
        if s > 0.2 { eclat(o.x, o.y, 6.5, hex(0xfff6b0)); }
    } else {
        brin(a, vec2(315.0, 211.0), vec2(342.0, 211.0), b);
        if p.scotch { avec(en(328.0, 207.6), || { for (r, d) in [(0.45, -1.0), (-0.45, 1.0)] { avec(rot(r), || arrondi(d * 2.8 - 3.0, -1.7, 6.0, 3.4, 1.4, l.c(0xe8604c))); } rond(0.0, 0.0, 2.1, l.c(0xf08070)); }); }
    }
}
/// Ce qu'il reste du phare quand il ne reste rien.
fn gravats(l: &Lumiere, k: f32) {
    if k <= 0.0 { return; }
    coupe(GALERIE_Y + 115.0, || avec(en(PHARE_X - 1.0, GALERIE_Y + 114.0 + (1.0 - k) * 26.0), || {
        for i in 0..30 {
            let u = (i % 10) as f32 / 9.0 * 2.0 - 1.0; let e = (i / 10) as f32;
            let (x, y) = (u * (31.0 - e * 8.0) + (hasard(i) - 0.5) * 5.0, -2.0 - e * 6.4 - (1.0 - u * u) * 6.0 + hasard(i + 7) * 3.0);
            let c = [0xfff3de, 0xe0705c, 0xc88e70, 0xf0e4cc][(hasard(i + 13) * 3.99) as usize];
            let (w, h) = (5.0 + hasard(i + 21) * 5.0, 4.0 + hasard(i + 33) * 3.0);
            avec(en(x, y) * rot((hasard(i + 51) - 0.5) * 1.6), || { arrondi(-w / 2.0, -h / 2.0, w, h, 0.9, l.c(c)); poly(&[vec2(w * 0.15, -h / 2.0), vec2(w / 2.0, -h / 2.0), vec2(w / 2.0, h / 2.0), vec2(-w * 0.1, h / 2.0)], l.o(c)); });
        }
        // La porte tient encore debout, évidemment. Le toit a glissé à côté.
        avec(en(10.0, -11.0) * rot(0.34), || { trace("M-5.700 8L-5.700 -4.600C-5.700 -12.500 5.700 -12.500 5.700 -4.600L5.700 8Z", P::H(-5.7, l.c(0x6f9db4), 5.7, l.o(0x5c8aa4))); rond(3.7, 1.0, 0.8, l.c(0xffd878)); });
        avec(en(-13.0, -12.0) * rot(-0.5) * en(0.0, 16.0), || dome(l, 0));
    }));
}
/// Le toit, ou ce qui en tient lieu.
pub fn dome(l: &Lumiere, n: u8) {
    match n {
        1 => { trace("M-8.600 -16L-8 -25C-7.600 -27.200 7.600 -27.200 8 -25L8.600 -16Z", l.c(0xb8c4d4)); trace("M2 -16L2.400 -26.600C5 -26.600 7.800 -26.200 8 -25L8.600 -16Z", l.o(0x98a6ba)); arrondi(-9.6, -17.4, 19.2, 1.9, 0.9, l.c(0xd4dce8)); arrondi(7.4, -24.6, 13.0, 2.2, 1.1, l.o(0x3a3448)); ovale(-3.6, -22.0, 1.0, 3.0, alpha(WHITE, 0.6)); }
        2 => { ligne(0.0, -17.0, 0.0, -34.0, 0.8, l.o(0x59606e)); avec(en(0.0, -25.0) * ech(1.15, 1.0), || { trace("M-13 7C-12 -4 -5 -8 0 -8C5 -8 12 -4 13 7C10.500 5 8 5.200 6.500 7C4 5 2 5 0 7C-2 5 -4 5 -6.500 7C-8 5.200 -10.500 5 -13 7Z", l.c(0xf79a4c)); trace("M0 -8C5 -8 12 -4 13 7C10.500 5 8 5.200 6.500 7C6 0 4 -6 0 -8Z", l.o(0xe88640)); trace("M0 -8C-4 -6 -6 0 -6.500 7C-4 5 -2 5 0 7Z", l.c(0xffe6c4)); }); }
        3 => { trace("M-15 -17C-13 -25 -7 -28 0 -28C7 -28 13 -25 15 -17Z", l.c(0xc8764c)); trace("M3 -17C5 -22 4 -26 2 -28C8 -27.600 13 -25 15 -17Z", l.o(0xb06440)); for y in [-19.6, -23.2] { courbe(vec2(-12.0, y + 0.6), vec2(0.0, y - 1.0), vec2(12.0, y + 0.6), 0.4, 0.4, l.o(0x8a4c34)); } arrondi(-16.0, -18.0, 32.0, 1.9, 0.9, l.c(0xf0d0a0)); }
        4 => { trace("M-8.800 -16L-6 -28L6 -28L8.800 -16Z", l.c(0xf0b848)); trace("M2 -16L1.600 -28L6 -28L8.800 -16Z", l.o(0xd89a38)); arrondi(-9.4, -17.4, 18.8, 1.8, 0.8, l.c(0xffd878)); courbe(vec2(-8.0, -17.0), vec2(-15.0, -9.0), vec2(-7.6, -6.0), 0.5, 0.5, l.o(0x59606e)); }
        5 => crate::trucs::toit_de_moulin(l, 0.4),
        6 => avec(en(2.6, -16.5) * rot(0.24) * en(0.0, 16.5), || dome(l, 0)),
        _ => {
            trace("M-9.500 -16.500C-8.500 -21.500 -4.500 -23 -1.500 -28.500L1.500 -28.500C4.500 -23 8.500 -21.500 9.500 -16.500Z", l.c(0xd8604e));
            trace("M2.200 -16.500C3 -21 1.500 -25 0.800 -28.500L1.500 -28.500C4.500 -23 8.500 -21.500 9.500 -16.500Z", l.o(0xc8584c));
            rond(0.0, -29.4, 1.8, l.c(0xf0c860));
        }
    }
}
pub fn lanterne(m: &Monde, l: &Lumiere, v: f32) {
    let p = &m.phare;
    let vif = hex(couleur_lampe(m));
    let nu = p.panne == Some(Panne::Toit) || p.decoiffe;
    let verre = if v > 0.5 { P::V(-17.0, mix(vif, WHITE, 0.4), 0.0, mix(vif, hex(0xffd870), 0.4)) } else { P::V(-17.0, l.o(0x5c6c84), 0.0, l.o(0x3e4a60)) };
    rect(-6.8, -17.0, 13.6, 17.0, verre);
    if m.effet(Effet::Disco).is_none() {
        rect(-1.4, -4.6, 2.8, 4.6, l.o(0xa09078));
        if p.panne == Some(Panne::Ampoule) {
            // Le culot, trois éclats de verre, un filet de fumée.
            trace("M-2.200 -4.600L-2.600 -7L-1.200 -5.800L-0.200 -8L0.900 -5.800L2.400 -7.400L2.200 -4.600Z", l.c(0xf2eed0));
            for i in 0..4 { let k = (m.t * 0.5 + i as f32 / 4.0).fract(); rond((k * 7.0 + i as f32).sin() * 1.4, -8.0 - k * 8.0, 0.8 + k * 1.6, alpha(l.o(0x6a6878), 0.6 * (1.0 - k))); }
        } else { rond(0.0, -7.6, 3.3, if v > 0.5 { WHITE } else { l.c(0xd8d2b8) }); }
    }
    if v <= 0.5 { poly(&[vec2(-5.0, -16.0), vec2(-2.4, -16.0), vec2(-5.8, -3.0), vec2(-6.6, -3.0)], alpha(WHITE, 0.16)); }
    for x in [-6.8, -2.4, 2.4, 6.8] { ligne(x, -17.0, x, 0.0, 0.8, l.o(0x59606e)); }
    if p.panne == Some(Panne::Vitres) { salissure(m, l); }
    // La casserole n'était pas vide.
    if p.teinte == 3 { for (i, (x, h)) in [(-5.6, 12.0), (-3.6, 16.6), (-1.0, 9.0), (1.4, 15.0), (3.8, 11.0), (5.8, 16.0)].into_iter().enumerate() { let h = h * lisse(p.repare / (0.6 + 0.3 * i as f32)); trait_(vec2(x, -17.4), vec2(x, -17.4 + h), 2.8, l.c(0xf08838)); rond(x, -17.4 + h, 1.7, l.c(0xf08838)); } rect(-7.4, -18.2, 14.8, 2.0, l.c(0xf49a48)); }
    if m.gag(Gag::ParapluieBrule).is_some() && p.toit == 2 {} else if !nu { if p.toit == 5 { crate::trucs::toit_de_moulin(l, m.t); } else { avec(crate::ballon::tire(m) * crate::voleurs::secoue(m), || dome(l, p.toit)); } } else { ligne(-7.4, -17.0, 7.4, -17.0, 1.0, l.o(0x59606e)); crate::ballon::toit_tordu(m, l); }
    // La neige du toit, tant qu'elle ne lui est pas tombée dessus.
    if !nu && p.toit == 0 && !m.toit_nu && m.neige_au_sol() > 0.0 {
        trace("M-10.500 -16C-10 -21.500 -5 -24 -2 -29.500L2 -29.500C5 -24 10 -21.500 10.500 -16C8.500 -14.200 7.500 -17.400 5 -16.600C3 -13.800 1.500 -17.600 -1 -16.800C-3.500 -14 -5 -17.600 -7 -16.400C-8.500 -14.600 -9.500 -15 -10.500 -16Z", alpha(l.c(0xfbfdff), m.neige_au_sol()));
    }
    if !nu && p.toit == 0 && !m.objets.contains_key(&Objet::Nid) { avec(crate::ballon::tire(m), || {
        ligne(0.0, -31.0, 0.0, -36.5, 0.6, l.o(0x59606e));
        avec(en(0.0, -34.0) * ech((m.t * 0.35).sin(), 1.0), || { trace("M-4 -0.400L3 -0.400L3 -1.800L6 0L3 1.800L3 0.400L-4 0.400L-5.500 1.600L-5.500 -1.600Z", l.o(0x59606e)); });
    }); }
    arrondi(-14.5, -0.6, 29.0, 2.8, 1.2, l.c(0xf0e2c8)); rect(-14.0, 1.0, 28.0, 1.2, l.o(0xb8a690));
}
fn salissure(m: &Monde, l: &Lumiere) {
    let k = lisse(m.phare.depuis / 0.25);
    let coule = (m.phare.depuis * 1.6).min(5.0);
    let c = match m.phare.salete { Salete::Fiente => 0xfdfbf0, Salete::Pizza => 0xf4b440, Salete::Encre => 0x4a3470, Salete::Poisson => 0x9cc8dc, Salete::Algues => 0x5c8850, Salete::Insectes => { crate::ennuis::sur_les_vitres(m, l, k); return; } };
    let c = l.c(c);
    for (x, y, r) in [(-3.0, -11.0, 5.0), (3.4, -9.0, 4.6), (0.0, -14.0, 4.4), (0.4, -5.6, 4.6)] { ovale(x, y, r * k, r * 0.9 * k, c); }
    for (x, y, h) in [(-5.0, -8.0, 5.0), (-1.4, -4.0, 6.0), (2.6, -5.0, 8.0), (5.8, -7.0, 4.0)] { trait_(vec2(x, y), vec2(x, y + h * 0.4 + coule), 1.9 * k, c); }
    match m.phare.salete {
        Salete::Pizza => { for (x, y) in [(-3.4, -11.4), (2.8, -13.0), (3.6, -7.6), (-1.0, -6.4)] { rond(x, y, 1.5 * k, l.c(0xd8503c)); } trace("M-8 -17C-4 -19 4 -19 8 -17L7 -15.200C3 -16.600 -3 -16.600 -7 -15.200Z", l.c(0xd89a54)); }
        Salete::Poisson => avec(en(0.4, -9.0) * rot(0.5) * ech(1.2, 1.2), || { ovale(0.0, 0.0, 5.0, 2.7, l.c(0x5c94cc)); trace("M4 0L8 -2.800L7.200 0L8 2.800Z", l.c(0x4a7cb0)); rond(-3.0, -0.6, 0.6, WHITE); ligne(-3.4, -1.0, -2.6, -0.2, 0.3, l.o(0x2a2436)); }),
        Salete::Algues => for i in 0..5 { let x = -6.0 + i as f32 * 3.0; courbe(vec2(x, -10.0), vec2(x + 2.0, -4.0), vec2(x - 1.0 + (m.t * 2.0 + i as f32).sin(), 3.0), 1.6, 0.6, l.o(0x6c9a5c)); },
        _ => {}
    }
}
/// Le garde-corps, dessiné par-dessus quand le héros est sur la galerie.
pub fn garde_corps(m: &Monde, l: &Lumiere) {
    // Quand le haut est par terre, le garde-corps y est aussi.
    if m.phare.panne.is_some_and(Panne::envole) || matches!(m.phare.panne, Some(Panne::Casse | Panne::Ecroule | Panne::TombeG | Panne::TombeD | Panne::Explose)) { return; }
    avec(pivot(m) * en(PHARE_X, GALERIE_Y), || {
        let c = l.o(0x59606e);
        for i in 0..=8 { ligne(-14.0 + i as f32 * 3.5, -8.0, -14.0 + i as f32 * 3.5, -0.4, 0.6, c); }
        ligne(-14.4, -8.2, 14.4, -8.2, 1.0, c); ligne(-14.4, -4.4, 14.4, -4.4, 0.5, c);
    });
}
fn guirlande(m: &Monde, l: &Lumiere) {
    let p = |k: f32| { let y = 7.0 + k * 88.0; let u = (k * 17.0).sin(); (vec2(u * tour(y), y + 2.0 * (1.0 - u * u)), (k * 17.0).cos()) };
    let fil: Vec<(Vec2, f32)> = (0..=90).map(|i| (p(i as f32 / 90.0).0, 0.45)).collect();
    ruban(&fil, l.o(0x3c5c48));
    for i in 0..30 {
        let q = p(i as f32 / 29.0).0 + vec2(0.0, 1.0);
        let c = hex([0xff6a5c, 0x7fe08a, 0xffd860, 0x78b4ff][i % 4]);
        let on = (0.35 + 0.65 * lisse(0.5 + 0.8 * (m.t * 1.6 + i as f32 * 2.1).sin())) * (1.0 - crate::degats::noir_partout(m));
        if l.nuit > 0.2 { lueur(q.x, q.y, 6.5, 6.5, c, 0.6 * on * l.nuit); }
        ovale(q.x, q.y, 1.0, 1.3, mix(l.c(0x908080), c, on));
    }
}

/// Un nombre en points de lumière, centré en (x, y). `h` est la hauteur d'un chiffre.
pub fn chiffres(n: i32, x: f32, y: f32, h: f32, point: impl Fn(Vec2, f32)) {
    // Sept segments : haut, haut droit, bas droit, bas, bas gauche, haut gauche, milieu.
    const S: [u8; 10] = [0b0111111, 0b0000110, 0b1011011, 0b1001111, 0b1100110, 0b1101101, 0b1111101, 0b0000111, 0b1111111, 0b1101111];
    let d: Vec<usize> = n.to_string().bytes().map(|b| (b - b'0') as usize).collect();
    let (w, pas) = (h * 0.56, h * 0.98);
    for (i, c) in d.iter().enumerate() {
        let o = vec2(x + (i as f32 - (d.len() as f32 - 1.0) / 2.0) * pas, y);
        let (g, r, t, b) = (-w / 2.0, w / 2.0, -h / 2.0, h / 2.0);
        let s = [(vec2(g, t), vec2(r, t)), (vec2(r, t), vec2(r, 0.0)), (vec2(r, 0.0), vec2(r, b)), (vec2(g, b), vec2(r, b)), (vec2(g, 0.0), vec2(g, b)), (vec2(g, t), vec2(g, 0.0)), (vec2(g, 0.0), vec2(r, 0.0))];
        for (j, (a, b)) in s.into_iter().enumerate() { if S[*c] >> j & 1 == 1 { for k in 0..=4 { point(o + a.lerp(b, k as f32 / 4.0), h * 0.16); } } }
    }
}
/// Le givre : l'herbe pâlit et brille, un peu quand il gèle, beaucoup quand il patine.
pub fn verglas(m: &Monde, l: &Lumiere) {
    let k = (m.air.gel * 0.35).max(m.air.verglas).max(if m.effet(Effet::Verglas).is_some() { 1.0 } else { 0.0 });
    if k < 0.02 { return; }
    ruban(&(0..=46).map(|i| { let x = 128.0 + i as f32 * 4.9; (vec2(x, sol(x) + 1.4), 4.6 * (i as f32 / 46.0 * 3.1416).sin().sqrt().max(0.1)) }).collect::<Vec<_>>(), alpha(l.c(0xc8ecfa), 0.8 * k));
    for i in 0..12 { let x = 140.0 + hasard(i * 3 + 7) * 200.0; let w = 5.0 + hasard(i + 60) * 12.0; ligne(x, sol(x) + 0.6 + hasard(i) * 1.6, x + w, sol(x) + 0.6 + hasard(i) * 1.6, 0.6, alpha(l.c(0xffffff), 0.8 * k)); }
    for i in 0..7 { let s = (m.t * 1.3 + i as f32 * 2.3).sin(); if s > 0.4 { let x = 136.0 + hasard(i * 5 + 1) * 210.0; eclat(x, sol(x) + hasard(i) * 2.0, 2.6 * s, alpha(l.c(0xffffff), k.max(0.6))); } }
}

/// La maisonnette du gardien.
pub fn maison(m: &Monde, l: &Lumiere) { if !m.enleves.contains(&Decor::Maison) { maison_seule(m, l); } }
pub fn maison_seule(m: &Monde, l: &Lumiere) {
    // Quand il est dedans, la fenêtre s'allume et la cheminée fume plus fort.
    let dedans = m.heros.pose == Pose::Cache && (m.heros.x - 340.0).abs() < 4.0 && !m.heros.haut;
    let on = allume(m, l) || dedans;
    let plat = if m.phare.panne == Some(Panne::TombeD) { lisse((m.phare.depuis - 0.86) / 0.12) } else { 0.0 };
    avec(en(334.0, sol(334.0) + 1.5) * ech(1.0 + 0.2 * plat, 1.0 - 0.6 * plat), || {
        poly(&[vec2(-14.0, 0.0), vec2(17.0, 0.0), vec2(22.0, 2.4), vec2(-10.0, 2.4)], alpha(l.o(0x4c5040), 0.4));
        rect(4.6, -28.0, 4.0, 9.0, l.c(0xd5967c)); rect(7.0, -28.0, 1.6, 9.0, l.o(0xd5967c)); arrondi(3.9, -29.0, 5.4, 1.8, 0.4, l.o(0xc8846c));
        rect(-13.0, -13.5, 26.0, 13.5, l.c(0xfef0da)); poly(&[vec2(4.0, -13.5), vec2(13.0, -13.5), vec2(13.0, 0.0), vec2(1.0, 0.0)], l.o(0xf0dfc4));
        trace("M-16 -12.500L-11 -23L11 -23L16 -12.500Z", l.c(0xe1907a)); trace("M4 -23L11 -23L16 -12.500L7 -12.500Z", l.o(0xd88874));
        for (y, w) in [(-15.5, 14.6), (-18.5, 13.1)] { ligne(-w, y, w, y, 0.35, alpha(l.o(0x7c4848), 0.6)); }
        ligne(-11.0, -23.0, 11.0, -23.0, 1.0, l.c(0xf2b49c));
        if on { lueur(-6.0, -6.8, 14.0, 13.0, hex(0xffc860), 0.7); }
        arrondi(-8.7, -9.6, 5.6, 6.0, 0.4, l.c(0xfffcec));
        rect(-8.0, -9.0, 4.2, 4.8, if on { P::V(-9.0, hex(0xffe89a), -4.0, hex(0xffc658)) } else { P::V(-9.0, l.c(0xadcada), -4.0, l.c(0xcfe2e6)) });
        ligne(-5.9, -9.0, -5.9, -4.2, 0.45, if on { hex(0xd08a3c) } else { l.c(0xfffcec) }); ligne(-8.0, -6.6, -3.8, -6.6, 0.45, if on { hex(0xd08a3c) } else { l.c(0xfffcec) });
        for x in [-10.7, -2.9] { arrondi(x, -9.8, 1.9, 6.4, 0.3, l.c(0x7fa7b5)); }
        trace("M2 0L2 -6.500C2 -11 8 -11 8 -6.500L8 0Z", l.o(0x7498a5)); rond(6.8, -4.0, 0.5, l.c(0xffd878));
        rond(-12.0, 0.2, 2.4, l.c(0x8fae72)); rond(-9.4, 0.6, 1.8, l.c(0x7a9a5e)); for (x, y) in [(-12.8, -0.6), (-11.0, -1.2), (-9.6, 0.0)] { rond(x, y, 0.5, l.c(0xf08c9c)); }
        if m.neige_au_sol() > 0.0 { trace("M-16.500 -12.200L-11 -23.600L11 -23.600L16.500 -12.200L13 -14L9 -12.600L5 -14.500L0 -13L-5 -14.600L-10 -12.800Z", alpha(l.c(0xfbfdff), m.neige_au_sol())); }
        if !m.pluie() || dedans { fumee(m, l, 6.6, -30.0, if dedans { 1.7 } else { 0.8 }); }
        // Son ombre va et vient derrière le carreau.
        if dedans { let x = -5.9 + (m.t * 1.3).sin() * 1.6; coupe(sol(334.0) - 2.7, || { ovale(x, -5.2, 1.1, 1.9, alpha(hex(0x5c3c30), 0.7)); rond(x, -7.6, 0.8, alpha(hex(0x5c3c30), 0.7)); }); }
    });
}
pub fn fumee(m: &Monde, l: &Lumiere, x: f32, y: f32, e: f32) {
    for i in 0..6 {
        let k = (m.t * 0.16 + i as f32 / 6.0).fract();
        rond(x + (k * 5.0 + i as f32).sin() * 2.4 * e + k * 9.0 * e, y - k * 24.0 * e, (1.2 + k * 4.4) * e, alpha(l.c(0xffffff), 0.42 * (1.0 - k) * lisse(k * 6.0)));
    }
}

pub fn camp(m: &Monde, l: &Lumiere) {
    cable(m, l);
    ardoise(m, l);
    crate::hiver::tas_de_bois(m, l, 357.0, sol(357.0) + 2.0);
    if m.temps.noel() { sapin(m, l); }
    if m.enleves.contains(&Decor::Tente) { matelas(l); return; }
    abri(m, l, 0.0, sol(TENTE_X) + 1.0);
    crate::bricoles::dessous(m, l);
    crate::visites::dessous(m, l);
    crate::jeux::dessous(m, l);
    crate::cuisine::dessous(m, l);
}
/// La tente, posée au sol `y`, décalée de `dx`. Sans sa paillasse, ce n'est plus la vraie.
pub fn abri(m: &Monde, l: &Lumiere, dx: f32, y: f32) { avec(en(dx, 0.0), || abri_ici(m, l, dx == 0.0, y)); }
fn abri_ici(m: &Monde, l: &Lumiere, vraie: bool, y: f32) {
    let b = |k: f32| (m.t * 1.4 + k * 5.0).sin() * (0.6 + 1.4 * m.air.vent);
    ovale(164.0, y + 1.6, 29.0, 3.2, alpha(l.o(0x4c5040), 0.4));
    // Fond de l'abri, dans l'ombre.
    forme(&[vec2(143.0, y - 27.0), vec2(185.0, y - 20.0), vec2(184.0, y - 1.0), vec2(145.0, y - 1.0)], P::V(y - 26.0, l.o(0xb8623c), y, l.o(0x8c5648)));
    if l.nuit > 0.3 { lueur(161.0, y - 15.0, 24.0, 18.0, hex(0xffb858), 0.65 * l.nuit); }
    if vraie { matelas(l); }
    ligne(142.5, y + 1.0, 143.5, y - 28.0, 1.5, l.c(0xb98a5c)); ligne(186.0, y + 1.0, 185.0, y - 21.0, 1.5, l.o(0xb98a5c));
    ligne(143.0, y - 27.0, 134.0, y + 3.0, 0.4, l.o(0xd8c8b0)); ligne(185.0, y - 20.5, 193.0, y + 2.0, 0.4, l.o(0xd8c8b0));
    // Lanterne suspendue.
    ligne(161.0, y - 24.0, 161.0, y - 18.0, 0.4, l.o(0x4c4450)); arrondi(159.2, y - 18.0, 3.6, 4.6, 0.8, if l.nuit > 0.3 { hex(0xffe49a) } else { l.c(0xe8dcc0) }); arrondi(158.8, y - 18.8, 4.4, 1.2, 0.4, l.o(0x6a5a58));
    // Toile, en lés clairs et foncés, avec un bord festonné.
    let cor = crate::degats::corne(m); let haut = |k: f32| y - 28.0 + k * 7.0 + (k * 3.14).sin() * (3.4 - crate::gags::gonfle(m)) + b(k) - cor * (k * 13.0 + (m.t * 34.0 + k * 9.0).sin() * 2.2 * k);
    for i in 0..8 {
        let (a, c) = (i as f32 / 8.0, (i + 1) as f32 / 8.0);
        let xs = |k: f32| 138.0 + k * (52.0 + 20.0 * cor);
        let mut v: Vec<Vec2> = (0..=4).map(|j| { let k = a + (c - a) * j as f32 / 4.0; vec2(xs(k), haut(k) - 1.0) }).collect();
        v.extend((0..=6).map(|j| { let u = j as f32 / 6.0; let k = c - (c - a) * u; vec2(xs(k), haut(k) + 5.0 + (u * 3.14).sin() * 2.2) }));
        forme(&v, P::V(y - 29.0, l.c(if i % 2 == 0 { 0xf79a4c } else { 0xffe6c4 }), y - 13.0, l.o(if i % 2 == 0 { 0xe88640 } else { 0xf0d0ac })));
    }
    let n = m.neige_au_sol();
    if n > 0.0 { bande(138.0, 190.0, 3.0, |x| haut((x - 138.0) / 52.0) - 1.0 - 1.6 * n, |x| haut((x - 138.0) / 52.0) - 1.0 + (1.4 + (x * 0.5).sin() * 0.7) * n, alpha(l.c(0xfbfdff), (n * 4.0).min(1.0))); }
}
fn matelas(l: &Lumiere) {
    let y = sol(TENTE_X) + 0.8;
    arrondi(149.0, y - 3.6, 29.0, 4.4, 2.0, l.o(0x86b0c4)); arrondi(149.0, y - 4.4, 29.0, 3.4, 1.7, l.c(0x8cbacc)); arrondi(149.5, y - 6.8, 7.5, 3.6, 1.7, l.c(0xfff6e4));
}
fn sapin(m: &Monde, l: &Lumiere) {
    let (x, y) = (229.0, sol(229.0));
    ovale(x + 1.5, y + 1.0, 9.0, 1.8, alpha(l.o(0x4c5040), 0.4));
    arrondi(x - 2.6, y - 3.6, 5.2, 4.6, 0.8, l.c(0xc8745c)); rect(x - 0.9, y - 6.5, 1.8, 3.5, l.o(0x8a6048));
    avec(en(x, y - 5.0), || {
        for (i, (w, h, b)) in [(9.0, 9.5, 0.0), (7.2, 8.5, -5.5), (5.2, 8.0, -10.8)].into_iter().enumerate() {
            let s = (m.t * 0.8 + i as f32).sin() * 0.25;
            forme(&[vec2(-w, b), vec2(-w * 0.45, b - 1.2), vec2(s, b - h), vec2(w * 0.45, b - 1.2), vec2(w, b), vec2(w * 0.4, b + 1.4), vec2(0.0, b + 0.8), vec2(-w * 0.4, b + 1.4)], l.c(0x5f9468));
            forme(&[vec2(s, b - h), vec2(w * 0.45, b - 1.2), vec2(w, b), vec2(w * 0.4, b + 1.4), vec2(0.8, b + 0.9)], l.o(0x4c8060));
        }
        for (i, (dx, dy)) in [(-5.0, -0.6), (0.6, -1.6), (5.6, -0.4), (-3.0, -6.4), (3.4, -6.2), (-0.8, -11.4), (2.0, -12.6)].into_iter().enumerate() {
            let c = hex([0xffd860, 0xff7a68, 0x9cd4ff][i % 3]); let on = (0.5 + 0.5 * (m.t * 1.7 + i as f32 * 1.9).sin()) * (1.0 - crate::degats::noir_partout(m)); let c = mix(c, l.o(0x5c5468), crate::degats::noir_partout(m));
            lueur(dx, dy, 4.0, 4.0, c, 0.5 * on * l.nuit); rond(dx, dy, 0.9, mix(l.c(0xffe0c0), c, 0.4 + on * 0.6));
        }
        lueur(0.0, -20.0, 7.0, 7.0, hex(0xffe490), 0.5 * l.nuit); eclat(0.0, -19.6, 3.2, hex(0xffdf7c));
    });
}

pub fn feu_eteint(m: &Monde) -> bool { m.air.pluie + m.air.grele > 0.3 || m.enleves.contains(&Decor::Feu) || crate::degats::noir_partout(m) > 0.5 }
pub fn halo_feu(m: &Monde, l: &Lumiere) {
    if feu_eteint(m) { return; }
    let s = 1.0 + (m.t * 5.0).sin() * 0.03 + (m.t * 7.7).sin() * 0.02;
    lueur(FEU_X, sol(FEU_X) + 1.0, 58.0 * s, 13.0 * s, hex(0xffa04c), 0.12 + 0.6 * l.nuit);
    lueur(FEU_X, sol(FEU_X) - 9.0, 46.0 * s, 42.0 * s, hex(0xff9a48), 0.08 + 0.34 * l.nuit);
}
pub fn feu(m: &Monde, l: &Lumiere) {
    let (x, y) = (FEU_X, sol(FEU_X) + 1.0);
    let brule = !feu_eteint(m);
    let n = if brule { l.pres(0.5 * l.nuit) } else { l.pres(0.0) };
    for (dx, r) in [(-6.0, 1.7), (-3.4, 1.9), (3.6, 1.9), (6.2, 1.6)] { ovale(x + dx, y - 0.6, r, r * 0.78, n.o(0xa8a4a8)); ovale(x + dx - 0.3, y - 1.0, r * 0.75, r * 0.5, n.c(0xc8c2c0)); }
    trait_(vec2(x - 5.2, y - 0.8), vec2(x + 4.4, y - 4.2), 2.2, n.o(0x9a6c4c)); trait_(vec2(x + 5.2, y - 0.8), vec2(x - 4.4, y - 4.2), 2.2, n.c(0x8a5c40));
    for d in [-1.0, 1.0] { ovale(x + 4.7 * d, y - if d > 0.0 { 4.2 } else { 4.2 }, 0.9, 1.1, n.c(0xe0b888)); }
    if !brule { fumee(m, l, x, y - 5.0, 0.6); return; }
    let flamme = |dx: f32, h: f32, w: f32, p: f32, c0: u32, c1: u32| {
        let s = (m.t * 5.0 + p).sin() * 1.4 + (m.t * 8.3 + p * 2.0).sin() * 0.7;
        let h = h * (0.88 + 0.14 * (m.t * 7.0 + p).sin());
        let mut v = vec![];
        for i in 0..=10 { let k = i as f32 / 10.0; v.push(vec2(x + dx - w * (k * 3.14).sin().powf(0.7) * (1.0 - k * 0.55) + s * k * k, y - 2.6 - h * k)); }
        for i in (0..10).rev() { let k = i as f32 / 10.0; v.push(vec2(x + dx + w * (k * 3.14).sin().powf(0.7) * (1.0 - k * 0.55) + s * k * k, y - 2.6 - h * k)); }
        forme(&v, P::V(y - 2.6 - h, hex(c0), y - 2.6, hex(c1)));
    };
    flamme(-2.4, 9.5, 2.6, 0.0, 0xf07a40, 0xe8553a); flamme(2.5, 10.5, 2.7, 2.0, 0xf07a40, 0xe8553a); flamme(0.0, 15.0, 3.9, 4.0, 0xf58a3c, 0xee6438);
    flamme(0.2, 9.8, 2.5, 5.0, 0xffc04c, 0xf99a40); flamme(0.0, 5.4, 1.5, 7.0, 0xfff0a8, 0xffd868);
    for i in 0..7 { let k = (m.t * 0.42 + i as f32 / 7.0).fract(); rond(x + (k * 6.0 + i as f32 * 2.0).sin() * 4.0, y - 10.0 - k * 34.0, 0.55 * (1.0 - k * 0.6), alpha(hex(0xffc868), (1.0 - k) * 0.9)); }
}

/// Le cône de lumière du phare.
pub fn faisceau(m: &Monde, l: &Lumiere) {
    let v = lampe(m);
    // Même en plein jour, on voit s'il est allumé.
    let f = 0.72 + 0.28 * l.nuit.max(l.gris * 0.55).max(m.air.brume);
    if v < 0.5 || f < 0.03 || m.effet(Effet::Disco).is_some() { return; }
    let c = pivot(m).transform_point2(vec2(PHARE_X, GALERIE_Y - 8.0));
    let (x, y) = (c.x, c.y);
    let vif = hex(couleur_lampe(m));
    // Une crêpe sur la lampe : il ne passe presque plus rien.
    let f = if m.objets.get(&Objet::Crepe).is_some_and(|c| c.y < 90.0) { 0.05 * f } else { f };
    lueur(x, y, 34.0, 34.0, vif, 0.8 * f); lueur(x, y, 78.0, 70.0, vif, (0.22 + 0.3 * (1.0 - l.nuit)) * f); lueur(x, y, 20.0, 20.0, WHITE, 0.7 * (1.0 - l.nuit));
    let a = m.t * 0.42 + crate::bricoles::toupie(m);
    for s in [1.0, -1.0] {
        let c = a.cos() * s;
        let prof = (a.sin() * s + 1.0) / 2.0;
        for (e, o) in [(1.0, 0.26), (0.55, 0.3)] {
            let long = 430.0 * c.abs().max(0.02) * c.signum();
            let w = (13.0 + prof * 30.0) * e;
            let mil = x + long * 0.45;
            let (c0, c1) = (alpha(vif, o * f * c.abs().sqrt()), alpha(vif, o * 0.38 * f * c.abs().sqrt()));
            poly(&[vec2(x, y - 2.0), vec2(mil, y - w * 0.45), vec2(mil, y + w * 0.45), vec2(x, y + 2.0)], P::H(x, c0, mil, c1));
            poly(&[vec2(mil, y - w * 0.45), vec2(x + long, y - w), vec2(x + long, y + w), vec2(mil, y + w * 0.45)], P::H(mil, c1, x + long, alpha(c1, 0.0)));
        }
    }
}

/// Silhouettes sombres au tout premier plan, pour la profondeur.
pub fn devant(m: &Monde, l: &Lumiere, v: &Vue) {
    let d = effets::vidange(m).min(0.25) * 4.0 * 60.0;
    let c = P::V(v.y1 - 30.0, l.devant, v.y1, mix(l.devant, BLACK, 0.25));
    let s = (m.t * 0.9).sin();
    avec(en(v.x0, v.y1 + d), || {
        trace("M-2 2L-2 -31C6 -34 9 -27 17 -26C26 -25 27 -17 37 -15C48 -13 52 -6 66 -4L78 2Z", c);
        for i in 0..11 { let x = 3.0 + i as f32 * 4.6; let y = -28.0 + i as f32 * 2.2; let h = 9.0 + hasard(i * 3 + 5) * 9.0; courbe(vec2(x, y + 6.0), vec2(x + 0.5, y - h * 0.4), vec2(x + (hasard(i + 60) - 0.4) * 9.0 + s * 1.4, y - h), 1.5, 0.2, l.devant); }
    });
    avec(en(v.x1, v.y1 + d), || {
        trace("M2 2L2 -24C-7 -27 -12 -20 -20 -19C-31 -18 -33 -9 -46 -8C-57 -7 -60 -2 -70 2Z", c);
        for i in 0..9 { let x = -3.0 - i as f32 * 4.8; let y = -21.0 + i as f32 * 1.9; let h = 8.0 + hasard(i * 3 + 25) * 8.0; courbe(vec2(x, y + 6.0), vec2(x, y - h * 0.4), vec2(x + (hasard(i + 80) - 0.6) * 9.0 + s * 1.2, y - h), 1.4, 0.2, l.devant); }
    });
    // Une branche de pin entre par le coin.
    avec(en(v.x1, v.y0 - d) * rot(s * 0.012), || {
        courbe(vec2(4.0, -2.0), vec2(-20.0, 8.0), vec2(-56.0, 9.0), 3.4, 0.8, l.devant);
        courbe(vec2(-18.0, 5.0), vec2(-26.0, 14.0), vec2(-40.0, 21.0), 1.8, 0.6, l.devant);
        for (x, y, r) in [(-8.0, 10.0, 10.0), (-24.0, 4.0, 10.0), (-38.0, 6.0, 9.0), (-52.0, 8.0, 7.0), (-34.0, 18.0, 7.5), (-20.0, 14.0, 7.0), (-2.0, 2.0, 12.0)] {
            for k in 0..15 { let a = k as f32 * 0.42 + hasard(x as i32 + 200) + s * 0.03; let r = r * (0.75 + hasard(k + x as i32 + 300) * 0.4); courbe(vec2(x, y), vec2(x + a.cos() * r * 0.5, y + a.sin() * r * 0.5 + 0.6), vec2(x + a.cos() * r, y + a.sin() * r + 1.6), 0.9, 0.15, l.devant); }
        }
    });
}

#[cfg(test)]
mod essais {
    use super::*;
    /// Un nuage n'a pas de marche ni de trou dans son contour, quel que soit son tirage.
    #[test]
    fn des_nuages_bien_ronds() {
        for (n, f) in ALLURES.iter().enumerate() { for g in 0..200 { for t in [garnir(f.fond, g), garnir(f.devant, g)] {
            let b = contour(&t);
            for w in b.windows(2) { let (p, q) = (w[0].0, w[1].0); assert!(q.x - p.x < 0.08 && ((q.y - p.y).abs() < 0.08), "allure {n}, tirage {g} : {p} puis {q}"); }
        } } }
    }
}
