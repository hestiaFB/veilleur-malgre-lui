//! Les nouveaux ennuis : ce qui arrive par avion, par la mer, ou par les airs.
use crate::decor::HORIZON;
use crate::decor::Vue;
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use crate::visiteurs::{ecume, voile_parachute};
use macroquad::prelude::*;

/// Le milieu de la lampe, phare droit.
const LAMPE: Vec2 = Vec2::new(PHARE_X, GALERIE_Y - 8.0);

/// Le vieux coucou de la poste. Il ne se pose jamais.
fn avion(m: &Monde, l: &Lumiere, a: &Acteur) {
    let t = m.t; let f = if a.gauche { -1.0 } else { 1.0 };
    avec(en(a.x, a.y + (t * 2.3).sin() * 1.4) * ech(f * 1.25, 1.25) * rot((t * 1.7).sin() * 0.03), || {
        trace("M-24 -2L-29 -11L-23.500 -11L-17 -3Z", l.c(0xf0c04c)); trace("M-27 -2L-14 -4L-14 1L-26 0.500Z", l.o(0xc84c40));
        trace("M-26 -3C-14 -6 2 -8 12 -6.500C17 -5.500 19.500 -3 19.500 0C19.500 3.500 15 5.500 8 5.500C-4 5.500 -18 2 -26 -1Z", l.c(0xe8604c)); trace("M19.500 0C19.500 3.500 15 5.500 8 5.500C-4 5.500 -18 2 -26 -1C-14 1 6 2 19.500 0Z", l.o(0xc84c40));
        // Le pilote, son écharpe, et la porte ouverte.
        rond(3.0, -9.4, 3.0, l.c(0xf4ccb0)); trace("M-0.200 -9.600C-0.400 -14 6 -14 6.200 -9.600Z", l.c(0x8a5c40)); arrondi(3.6, -10.6, 3.4, 2.0, 0.9, l.c(0xa8dcf0));
        let s = (t * 9.0).sin(); courbe(vec2(1.0, -6.8), vec2(-5.0, -8.0 + s), vec2(-10.0, -8.4 - s * 1.6), 1.6, 0.8, l.c(0xfff3de));
        arrondi(-7.0, -2.4, 6.4, 6.0, 0.6, l.o(0x4a3038)); avec(en(-14.0, -1.6), || { arrondi(-3.4, -2.0, 6.8, 4.2, 0.4, l.c(0xfff3de)); poly(&[vec2(-3.0, -1.8), vec2(3.0, -1.8), vec2(0.0, 0.8)], l.o(0xe0d4bc)); });
        // Les deux ailes, et l'hélice.
        for x in [-1.0, 9.0] { ligne(x, -13.5, x, 3.0, 0.7, l.o(0x59606e)); } arrondi(-6.0, -15.0, 21.0, 2.6, 1.2, l.c(0xf0c04c)); arrondi(-6.0, 2.6, 21.0, 2.6, 1.2, l.o(0xe0a840));
        ovale(20.6, -0.6, 1.4, 11.0, alpha(l.c(0xffffff), 0.35)); let h = (t * 23.0).sin() * 10.6; ligne(20.6, -0.6 - h, 20.6, -0.6 + h, 1.2, l.o(0x6a5450)); rond(20.6, -0.6, 1.5, l.c(0xf0c04c));
        for x in [3.0, 9.0] { rond(x, 8.4, 2.2, l.o(0x3a3448)); } ligne(3.0, 5.0, 3.0, 8.0, 0.6, l.o(0x59606e)); ligne(9.0, 5.0, 9.0, 8.0, 0.6, l.o(0x59606e));
    });
}

/// Une girafe livrée par erreur. Elle mange l'ampoule, et on la voit descendre.
fn girafe(m: &Monde, l: &Lumiere, a: &Acteur) {
    let t = m.t; let vol = a.y < 198.0; let part = !a.arrive() && !vol;
    let f = if part && a.gauche { -1.0 } else { 1.0 };
    let y = if vol { a.y } else if a.x > 116.0 { sol(a.x) + 1.0 } else { sol(116.0) + (116.0 - a.x) * 0.8 }.min(262.0);
    let bal = if vol { (t * 1.7).cos() * 0.07 } else { 0.0 };
    let mange = m.effet(Effet::Cou).map_or(0.0, |q| lisse(q / 0.8)) * if part { 0.0 } else { 1.0 };
    let (b, s, tache) = (l.c(0xf0c484), l.o(0xd8a468), l.o(0xb0744c));
    if !vol && a.x > 116.0 { ovale(a.x, y + 0.4, 24.0, 2.2, alpha(l.o(0x4c5040), 0.4)); }
    coupe(if a.x < 112.0 { 231.0 } else { 1e4 }, || avec(en(a.x, y) * rot(bal) * ech(f, 1.0), || {
        if vol { for x in [-26.0, -9.0, 9.0, 26.0] { ligne(x * 1.5, -108.0, x * 0.4, -56.0, 0.5, l.o(0x6a5870)); } avec(en(0.0, -57.0) * ech(1.5, 1.5), || voile_parachute(l, 0xe8604c, 0xfff3de, 1.0)); }
        let pas = |i: f32| if part { (t * 9.0 + i * 1.7).sin() * 6.0 } else if vol { (t * 5.0 + i * 1.3).sin() * 2.6 } else { 0.0 };
        for (i, (x, c)) in [(-11.0, s), (12.0, s), (-15.0, b), (8.0, b)].into_iter().enumerate() { let p = pas(i as f32); courbe(vec2(x, -40.0), vec2(x + p * 0.3 + 1.0, -20.0), vec2(x + p, 0.0), 4.4, 2.8, c); arrondi(x + p - 2.0, -3.0, 4.2, 3.4, 0.8, l.o(0x6a4c40)); }
        // Le corps, la queue, puis le cou, qui s'étire vers la lampe.
        courbe(vec2(-19.0, -55.0), vec2(-26.0, -48.0), vec2(-24.0 + (t * 3.0).sin() * 1.6, -36.0), 1.6, 1.0, s); rond(-24.0 + (t * 3.0).sin() * 1.6, -35.0, 1.8, l.o(0x6a4c40));
        trace("M-20 -44C-21 -58 -8 -62 6 -61C16 -61 20 -54 18 -44C14 -34 -14 -34 -20 -44Z", b); trace("M-20 -44C-12 -40 8 -40 18 -46C16 -34 -14 -34 -20 -44Z", s);
        let e = vec2(12.0, -52.0); let tete = if vol { vec2(24.0, -92.0 + (t * 2.0).sin() * 2.0) } else { vec2(22.0, -104.0).lerp(vec2(29.0, -122.0), mange) + if mange > 0.9 && m.phare.panne.is_none() { vec2((t * 13.0).sin() * 1.4, 0.0) } else { vec2(0.0, (t * 1.6).sin()) } };
        let c = (e + tete) * 0.5 + vec2(-5.0, 2.0); let q = |k: f32| e * (1.0 - k) * (1.0 - k) + c * 2.0 * k * (1.0 - k) + tete * k * k;
        courbe(e, c, tete, 12.0, 6.6, b); for k in 0..9 { let p = q(k as f32 / 9.0); ligne(p.x - 4.6 + k as f32 * 0.24, p.y, p.x - 7.0 + k as f32 * 0.3, p.y - 1.6, 2.0, l.o(0x9c5c3c)); }
        for (x, y, r) in [(-13.0, -52.0, 3.4), (-4.0, -55.0, 3.8), (6.0, -51.0, 3.2), (-9.0, -44.0, 3.0), (1.0, -46.0, 2.6), (12.0, -46.0, 2.4)] { rond(x, y, r, tache); } for (k, d) in [(0.16, 1.4), (0.34, -1.0), (0.52, 1.0), (0.7, -0.6), (0.86, 0.6)] { let p = q(k); rond(p.x + d, p.y, 2.3 - k, tache); }
        avec(en(tete.x, tete.y) * rot(0.12 - 0.3 * mange), || {
            for x in [-2.6, 1.0] { ligne(x, -3.6, x - 0.4, -8.6, 1.2, s); rond(x - 0.4, -9.2, 1.5, l.o(0x6a4c40)); } trait_(vec2(-3.0, -2.0), vec2(-7.4, -3.6), 2.6, s);
            trace("M-5 -3.600C-3 -5.600 3 -5.200 6 -2.600C10 -1.600 13.500 0.200 13 2.400C12.500 4.400 8 4.400 3 3.600C-2 4 -6 1 -5 -3.600Z", b); ovale(10.6, 1.6, 3.2, 2.6, l.c(0xf8dcb0)); rond(11.8, 0.6, 0.5, tache);
            ovale(1.6, -1.8, 1.5, 1.8, WHITE); rond(2.0, -1.6, 0.9, l.o(0x20202c)); ligne(0.2, -3.6, 3.2, -3.8, 0.8, tache); courbe(vec2(7.6, 3.6), vec2(10.0, 4.2), vec2(12.6, 2.8), 0.5, 0.5, tache);
        });
        // L'ampoule brille à travers elle, de la bouche au ventre.
        if m.phare.panne == Some(Panne::Ampoule) { let k = lisse((m.phare.depuis - 0.35) / 1.5); let p = if k < 0.86 { q(1.0 - k / 0.86) } else { e.lerp(vec2(0.0, -48.0), (k - 0.86) / 0.14) }; let r = if k < 1.0 { 10.0 } else { 14.0 + (t * 3.0).sin() }; lueur(p.x, p.y, r * 2.2, r * 2.2, hex(0xffe48a), 0.9); rond(p.x, p.y, 3.6, alpha(hex(0xfff4b8), 0.85)); }
        // L'étiquette de la poste.
        let p = q(0.3); avec(en(p.x + 5.0, p.y + 2.0) * rot(0.25 + (t * 2.1).sin() * 0.15), || { ligne(-4.0, -2.0, 0.0, 0.0, 0.4, l.c(0xd8584c)); arrondi(-1.0, -0.6, 8.6, 6.2, 0.6, l.c(0xfff6e4)); rect(4.6, 0.2, 2.2, 2.4, l.c(0xe8604c)); for y in [1.0, 2.6, 4.0] { ligne(0.2, y, 3.8, y, 0.4, l.o(0x8a94b4)); } });
    }));
    if a.x < 112.0 && part { ecume(m, l, a.x, 231.0, 46.0); }
}

/// Il livre. Il ne repart pas sans une signature.
fn drone(m: &Monde, l: &Lumiere, a: &Acteur) {
    let t = m.t; let pris = m.objets.contains_key(&Objet::Toit); let force = !pris && a.y < 80.0;
    let s = if pris || force { 0.12 * (t * 14.0).sin() } else { (t * 2.6).sin() * 0.05 + if a.arrive() { 0.0 } else if a.gauche { -0.16 } else { 0.16 } };
    avec(en(a.x, a.y + (t * 3.1).sin() * 1.3) * rot(s), || {
        for x in [-13.0, 13.0] { ligne(x * 0.4, -2.0, x, -4.6, 1.6, l.o(0x59606e)); arrondi(x - 1.4, -7.0, 2.8, 4.0, 0.8, l.o(0x3a3448)); ovale(x, -7.4, 8.6, 1.3, alpha(l.c(0xffffff), 0.45)); let w = (t * 26.0 + x).sin() * 8.4; ligne(x - w, -7.4, x + w, -7.4, 0.8, l.o(0x59606e)); }
        arrondi(-7.4, -5.6, 14.8, 7.0, 3.0, l.c(0xf4f6fa)); arrondi(-7.4, -1.6, 14.8, 3.0, 1.4, l.o(0xc4ccd8)); rond(0.0, -2.2, 2.4, l.o(0x20202c)); let d = if m.heros.x < a.x { -0.8 } else { 0.8 }; rond(d, -1.8, 1.1, hex(0x8cd8ff)); rond(-5.6, -3.6, 0.7, hex(if (t * 1.6).fract() < 0.5 { 0xff6a5c } else { 0x8a4c4c }));
        for x in [-4.0, 4.0] { ligne(x, 1.0, x, 4.0, 0.6, l.o(0x59606e)); }
        if !pris { arrondi(-6.0, 3.6, 12.0, 9.0, 0.5, l.c(0xdcb27a)); rect(-1.2, 3.6, 2.4, 9.0, l.c(0xf4e6d0)); rect(2.6, 3.6, 3.4, 9.0, alpha(l.o(0xb8885c), 0.5)); }
    });
}

/// Un pivert, persuadé que c'est un arbre.
fn pivert(m: &Monde, l: &Lumiere, a: &Acteur) {
    let t = m.t;
    let tete = |f: f32| avec(ech(f, 1.0), || { rond(0.0, 0.0, 2.7, l.c(0xfff8ec)); trace("M-2.600 0.400C-3.600 -4.600 -0.400 -4.600 2.200 -1.400Z", l.c(0xe8483c)); trace("M-2 -2.400L-5 -3.600L-2.200 -0.600Z", l.c(0xe8483c)); trace("M2.200 -1L8 0.200L2.200 1.200Z", l.o(0x59606e)); rond(1.0, -0.4, 0.55, l.o(0x20202c)); ligne(1.4, 1.4, -2.0, 1.8, 0.7, l.o(0x2c2838)); });
    // Chez lui.
    if m.phare.panne == Some(Panne::Trou) && a.arrive() && a.x > 300.0 && a.y > 120.0 { let k = lisse((m.phare.depuis - 0.7) / 0.25); if k > 0.0 { avec(en(a.x - 1.6, a.y + 5.0 - 4.0 * k) * rot((t * 1.8).sin() * 0.1), || { ovale(0.0, 2.6, 2.6, 2.4, l.c(0xfff8ec)); tete(if (t * 0.6).fract() < 0.6 { -1.0 } else { 1.0 }); }); } return; }
    if !a.arrive() { let b = (t * 17.0).sin(); avec(en(a.x, a.y) * ech(if a.gauche { -1.0 } else { 1.0 }, 1.0), || { trait_(vec2(-3.0, 0.6), vec2(-8.0, 1.6), 1.8, l.o(0x2c2838)); ovale(0.0, 0.0, 4.6, 2.6, l.o(0x2c2838)); ovale(0.6, 1.0, 3.6, 1.6, l.c(0xfff8ec)); courbe(vec2(0.0, -0.6), vec2(-2.0, -4.0 - b * 3.0), vec2(-6.0, -1.0 - b * 6.0), 3.0, 0.8, l.o(0x40384c)); avec(en(4.6, -2.0), || tete(1.0)); }); return; }
    // Accroché à la tour, il tape par rafales.
    let q = (a.age * 0.95).fract(); let tape = q > 0.25 && q < 0.8; let k = if tape { (t * 40.0).sin() * 0.5 + 0.5 } else { 0.0 };
    avec(en(a.x, a.y), || {
        trait_(vec2(-2.6, 5.0), vec2(0.6, 11.0), 1.8, l.o(0x2c2838)); avec(rot(-0.25), || { ovale(-1.6, 1.0, 3.0, 5.6, l.o(0x2c2838)); ovale(-0.4, 0.6, 1.8, 4.6, l.c(0xfff8ec)); trace("M-4.200 -2C-5.600 2 -4 6 -2 7.400C-1.600 3 -2 0 -4.200 -2Z", l.o(0x40384c)); for y in [0.6, 2.8, 5.0] { ligne(-4.4, y, -2.6, y + 0.4, 0.6, l.c(0xfff8ec)); } });
        for y in [3.0, 4.6] { ligne(0.0, y, 3.0, y - 0.6, 0.5, l.o(0x59606e)); } avec(en(-2.4 + k * 2.6, -5.0) * rot(-0.2 + k * 0.3), || tete(1.0));
        if tape { for i in 0..7 { let u = (t * 2.4 + i as f32 / 7.0).fract(); let (vx, vy) = (-10.0 + hasard(i) * 26.0, -10.0 - hasard(i + 9) * 14.0); rond(6.0 + vx * u, -4.0 + vy * u + 40.0 * u * u, 0.9 * (1.0 - u * 0.5), l.c(if i % 2 == 0 { 0xfff3de } else { 0xd08e6c })); } }
    });
}

/// Le rayon de l'enveloppe à la hauteur `y` : une demi-boule en haut, puis des côtés presque droits jusqu'à la bouche, à `y` = 0.
const VOLUME: f32 = 16.0; const FLANC: f32 = 2.16; const HAUT: f32 = VOLUME * 2.42;
fn rayon(k: f32) -> (f32, f32) {
    // De la couronne (0) à la bouche (1), des pas égaux le long de la toile.
    let long = k * (FLANC + 1.08);
    if long < FLANC { (long.sin() * VOLUME, (1.0 - long.cos()) * VOLUME - HAUT) }
    else { let d = long - FLANC; let creux = 1.0 - 0.05 * (d / 1.08 * 3.1416).sin(); ((FLANC.sin() + FLANC.cos() * d) * VOLUME * creux, (1.0 - FLANC.cos() + FLANC.sin() * d) * VOLUME - HAUT) }
}
/// Une montgolfière, posée sur le fond de sa nacelle. Elle tourne lentement sur elle-même, et sa toile s'éclaire quand le brûleur souffle.
pub fn grande_montgolfiere(l: &Lumiere, t: f32, passager: impl FnOnce()) {
    const FUSEAUX: i32 = 16; const RANGS: usize = 18; const BOUCHE: f32 = -17.5;
    let souffle = { let q = (t * 0.32).fract(); lisse(q / 0.06) * (1.0 - lisse((q - 0.3) / 0.08)) };
    let tour = t * 0.09; let pas = std::f32::consts::TAU / FUSEAUX as f32; let bord = std::f32::consts::FRAC_PI_2;
    avec(en(0.0, BOUCHE), || {
        let rangs: Vec<(f32, f32)> = (0..=RANGS).map(|j| rayon(j as f32 / RANGS as f32)).collect();
        // Le fond de la bouche, qu'on voit d'en bas.
        let (rb, yb) = rangs[RANGS]; ovale(0.0, yb, rb, 1.5, mix(l.o(0x7c3a34), hex(0xffc860), 0.85 * souffle));
        let premier = ((-bord - tour) / pas).floor() as i32;
        for i in premier..=premier + FUSEAUX / 2 {
            let (a, b) = ((i as f32 * pas + tour).max(-bord), ((i + 1) as f32 * pas + tour).min(bord)); if b <= a { continue; }
            let (sa, sb) = (a.sin(), b.sin()); let ombre = lisse(((sa + sb) * 0.5 - 0.12) / 0.8);
            // Vue d'en bas, chaque ligne ronde monte un peu devant nous.
            let (ca, cb) = (a.cos() * 0.11, b.cos() * 0.11);
            let toile = [0xe8604c, 0xfff3de, 0xf0b048, 0xfff3de][i.rem_euclid(4) as usize];
            for j in 0..RANGS {
                let ((r0, y0), (r1, y1)) = (rangs[j], rangs[j + 1]);
                // La couronne, une large ceinture bleue bordée de crème, et la jupe.
                let c = match j { 0 => 0xc84c40, 9 | 11 => 0xfff3de, 10 | 17 => 0x2f6496, _ => toile };
                let bas = j as f32 / RANGS as f32; let n = (ombre * 0.8 + 0.2 * (bas - 0.5).max(0.0)).min(1.0);
                let c = mix(mix(l.c(c), l.o(c), n), hex(0xffd890), souffle * (0.12 + 0.42 * bas * bas));
                poly(&[vec2(r0 * sa, y0 - r0 * ca), vec2(r0 * sb, y0 - r0 * cb), vec2(r1 * sb, y1 - r1 * cb + 0.05), vec2(r1 * sa, y1 - r1 * ca + 0.05)], c);
            }
            // La couture entre deux fuseaux.
            if a > -bord { let v: Vec<(Vec2, f32)> = rangs.iter().map(|&(r, y)| (vec2(r * sa, y - r * ca), 0.46)).collect(); ruban(&v, alpha(l.o(0x7c4c48), 0.4)); }
        }
        ovale(-7.4, -28.0, 2.6, 5.2, alpha(l.c(0xffffff), 0.2));
    });
    // Les câbles, le brûleur et sa flamme.
    let corde = l.o(0x6a5870); let (rb, _) = rayon(1.0);
    for k in [-1.0, -0.36, 0.36, 1.0] { ligne(rb * k, BOUCHE + 0.4, 4.4 * k, -8.6, 0.5, corde); }
    if souffle > 0.02 { let h = 5.4 * souffle + (t * 23.0).sin() * 0.5; lueur(0.0, BOUCHE, 13.0, 15.0, hex(0xffb850), 0.75 * souffle); forme(&[vec2(-1.3, -14.4), vec2(-0.9, -16.0), vec2((t * 17.0).sin() * 0.4, -14.6 - h), vec2(0.9, -16.0), vec2(1.3, -14.4)], hex(0xffc850)); forme(&[vec2(-0.6, -14.4), vec2(0.0, -14.4 - h * 0.55), vec2(0.6, -14.4)], hex(0xfff6d8)); }
    ligne(-3.0, -13.2, 3.0, -13.2, 0.5, l.o(0x59606e)); arrondi(-1.5, -14.6, 3.0, 1.7, 0.4, l.o(0x59606e));
    passager();
    // La nacelle en osier.
    trace("M-5.200 -8L5.200 -8L4.500 0L-4.500 0Z", l.c(0xc88c54)); trace("M1.600 -8L5.200 -8L4.500 0L1.400 0Z", l.o(0xb87c44));
    for (i, y) in [-6.0, -4.2, -2.4].into_iter().enumerate() { ligne(-4.9 + i as f32 * 0.15, y, 4.9 - i as f32 * 0.15, y, 0.55, l.o(0x9c683c)); }
    for x in [-2.8, 0.0, 2.8] { ligne(x * 1.05, -7.0, x * 0.95, -0.6, 0.5, l.o(0x9c683c)); }
    arrondi(-5.7, -8.8, 11.4, 1.6, 0.8, l.c(0x8c5434)); arrondi(-4.8, -0.8, 9.6, 1.2, 0.5, l.o(0x8c5434));
}
/// Trop basse. Le passager cherche son chemin.
fn montgolfiere(m: &Monde, l: &Lumiere, a: &Acteur) {
    let t = m.t;
    avec(en(a.x + (t * 0.9).sin(), a.y) * rot((t * 1.1).sin() * 0.03) * ech(0.92, 0.92), || grande_montgolfiere(l, t, || {
        // Le passager et sa carte, tenue à l'envers.
        rond(-1.4, -10.8, 2.4, l.c(0xf4ccb0)); trace("M-4 -11.200C-4 -14.800 1.200 -14.800 1.200 -11.200Z", l.c(0x5c7ca8)); arrondi(-4.8, -11.8, 6.6, 1.0, 0.5, l.o(0x4a6490)); rond(-2.3, -10.6, 0.4, l.o(0x20202c)); courbe(vec2(-3.4, -9.4), vec2(-2.3, -9.0), vec2(-1.2, -9.6), 0.7, 0.5, l.c(0xc8743c));
        avec(en(2.6, -9.4) * rot(0.2 + (t * 2.0).sin() * 0.06), || { arrondi(-2.6, -2.0, 5.8, 4.0, 0.3, l.c(0xfff6e4)); courbe(vec2(-1.7, 0.8), vec2(0.4, -1.8), vec2(2.4, 0.4), 0.4, 0.4, l.c(0xe8604c)); });
    }));
}

/// L'autre phare, sur l'horizon. Il clignote plus vite, et il le sait.
fn phare_loin(m: &Monde, l: &Lumiere, a: &Acteur) {
    let y = HORIZON + 3.0; let mort = m.phare.panne.is_some();
    avec(en(a.x, y) * ech(1.25, 1.25), || {
        ovale(0.0, 0.4, 15.0, 3.0, l.o(0x8a7c84)); trace("M-3.200 0L-2 -17L2 -17L3.200 0Z", l.c(0xfff3de)); for (y, w) in [(-5.0, 2.9), (-12.0, 2.4)] { rect(-w, y, w * 2.0, 3.4, l.c(0x5c8cc0)); } rect(-2.0, -20.6, 4.0, 3.6, l.o(0x4c5468)); trace("M-3 -20.400L0 -24L3 -20.400Z", l.c(0x4a78ac)); rect(-3.0, -17.4, 6.0, 0.9, l.c(0xf0e2c8));
        let on = match m.effet(Effet::Duel) { Some(q) => !mort && duel(q) >= 0.5, None => !mort && (a.age * 0.8).fract() < 0.5 };
        if on { lueur(0.0, -18.8, 40.0, 26.0, hex(0xd4ecff), 0.9); rond(0.0, -18.8, 2.2, WHITE); for s in [-1.0, 1.0] { poly(&[vec2(0.0, -19.4), vec2(s * 90.0, -25.0), vec2(s * 90.0, -12.0), vec2(0.0, -18.2)], P::H(0.0, alpha(hex(0xd4ecff), 0.6), s * 90.0, alpha(hex(0xd4ecff), 0.0))); } }
        if mort { for i in 0..5 { let k = (m.t * 0.45 + i as f32 / 5.0).fract(); rond((k * 6.0 + i as f32).sin() * 2.0, -20.0 - k * 22.0, 1.4 + k * 4.0, alpha(l.o(0x5a5666), 0.65 * (1.0 - k))); } }
    });
    ecume(m, l, a.x, y + 3.0, 34.0);
}
/// Le duel : chacun son tour, de plus en plus vite, mais jamais au point de fatiguer les yeux (deux fois par seconde au plus).
fn duel(t: f32) -> f32 { (0.7 * t + 0.14 * t * t).fract() }
pub fn ma_lampe(m: &Monde) -> Option<f32> { m.effet(Effet::Duel).map(|t| if duel(t) < 0.5 { 1.0 } else { 0.1 }) }

/// Un nid, dans la lanterne. C'est sa coiffure qui sert de fond.
fn nid(m: &Monde, l: &Lumiere, a: &Acteur) {
    avec(en(a.x, a.y - 3.0) * ech(1.0, -1.0) * en(0.0, 4.0), || crate::heros::coiffe_du_jour(m, l));
    for i in 0..26 { let x = a.x - 7.5 + hasard(i) * 15.0; let y = a.y - 3.4 - hasard(i + 40) * 3.6; let r = (hasard(i + 80) - 0.5) * 1.1; avec(en(x, y) * rot(r), || ligne(-3.6, 0.0, 3.6, 0.0, 0.6, l.c([0xb8885c, 0x9c6c48, 0xd8b078][i as usize % 3]))); }
}

/// Le bernard-l'ermite, et la maison du moment : rien, le seau, la casserole, la coiffure du gardien.
fn bernard(m: &Monde, l: &Lumiere, a: &Acteur, n: u8) {
    bernard_en(m, l, a.x, a.y, a.gauche, !a.arrive(), n);
}
pub fn bernard_en(m: &Monde, l: &Lumiere, x: f32, y: f32, gauche: bool, marche: bool, n: u8) {
    let t = m.t; let f = if gauche { -1.0 } else { 1.0 }; let v = if marche { (t * 15.0).sin() } else { 0.0 };
    avec(en(x, y + 1.0) * ech(f * 1.2, 1.2), || {
        ovale(-1.0, 0.0, 8.0, 1.2, alpha(l.o(0x4c5040), 0.35));
        if n == 0 { ruban(&[(vec2(0.0, -3.0), 4.6), (vec2(-3.6, -3.4), 4.0), (vec2(-6.4, -5.0), 3.0), (vec2(-7.0, -7.6), 2.0), (vec2(-5.4, -8.6), 1.0)], l.c(0xf8c4b4)); }
        let tangue = rot(v * 0.05 - 0.12);
        match n {
            1 => avec(en(-2.0, 0.0) * tangue, || seau(l)),
            2 => avec(en(-2.0, -5.0) * tangue * ech(1.0, -1.0), || crate::visiteurs::casserole(l)),
            3 => avec(en(-2.0, -1.0) * tangue, || crate::heros::coiffe_du_jour(m, l)),
            _ => {}
        }
        for i in 0..3 { let x = 2.0 + i as f32 * 1.8; courbe(vec2(x - 1.0, -2.4), vec2(x + 1.4, -3.4), vec2(x + 2.0 + v * 0.7 * if i % 2 == 0 { 1.0 } else { -1.0 }, 0.0), 1.0, 0.5, l.o(0xd8684c)); }
        ovale(3.0, -3.0, 3.2, 2.3, l.c(0xf0805c)); for (x, h) in [(3.6, 4.0), (5.2, 3.4)] { ligne(x, -4.2, x + 0.6, -4.2 - h, 0.6, l.o(0xd8684c)); rond(x + 0.7, -4.4 - h, 1.0, WHITE); rond(x + 1.0, -4.4 - h, 0.5, l.o(0x20202c)); }
        avec(en(6.6, -2.6) * rot((t * 2.4).sin() * 0.2), || trace("M-1 0.600C0.500 -2.600 3.600 -2.800 4.600 -1.600L2.400 -0.900L4.600 0.600C3 1.800 0 1.800 -1 0.600Z", l.c(0xf0805c)));
    });
}
/// Un seau retourné.
fn seau(l: &Lumiere) { trace("M-5.600 0L-4.200 -10.400L4.200 -10.400L5.600 0Z", l.c(0x6cb0c8)); trace("M1.800 0L1.400 -10.400L4.200 -10.400L5.600 0Z", l.o(0x5494ac)); arrondi(-6.2, -1.6, 12.4, 1.8, 0.8, l.c(0x90ccdc)); courbe(vec2(-4.8, -2.0), vec2(-9.0, -6.0), vec2(-4.4, -8.6), 0.5, 0.5, l.o(0x59606e)); }

pub fn objet(m: &Monde, l: &Lumiere, o: Objet, a: &Acteur) {
    match o {
        Objet::Avion => avion(m, l, a), Objet::GirafeColis => girafe(m, l, a), Objet::Drone => drone(m, l, a), Objet::Pivert => pivert(m, l, a), Objet::Montgolfiere => montgolfiere(m, l, a),
        Objet::PhareLoin => phare_loin(m, l, a), Objet::Nid => nid(m, l, a), Objet::Bernard(n) => bernard(m, l, a, n),
        // Ses affaires, posées devant le feu. Celle que le crabe porte n'y est plus.
        Objet::Affaires => {
            let porte = |n| m.objets.contains_key(&Objet::Bernard(n));
            if !porte(1) { avec(en(a.x, sol(a.x) + 1.4), || seau(l)); }
            if !porte(2) && m.effet(Effet::Casque).is_none() { avec(en(a.x - 30.0, sol(a.x - 30.0) - 4.6), || crate::visiteurs::casserole(l)); }
        }
        _ => {}
    }
}

/// Des papillons de nuit, des mouches, des moucherons. D'abord trois, puis tous.
pub fn insecte(l: &Lumiere, p: Vec2, i: i32, t: f32) {
    let b = (t * 19.0 + i as f32).sin();
    match i.rem_euclid(5) {
        0 => { let c = l.pres(0.5).c([0xf4e4c4, 0xd8c0a0, 0xe8d0b8][i as usize / 5 % 3]); let w = 1.1 + b.abs() * 2.1; for s in [-1.0, 1.0] { poly(&[p, p + vec2(s * w, -2.6), p + vec2(s * w * 0.9, 1.0)], c); } ligne(p.x, p.y - 1.4, p.x, p.y + 1.4, 0.8, l.o(0x6a5450)); }
        1 => { rond(p.x, p.y, 1.1, l.o(0x20202c)); for s in [-1.0, 1.0] { ligne(p.x, p.y - 0.4, p.x + s * 1.9, p.y - 1.4 - b * 0.7, 0.8, alpha(l.c(0xffffff), 0.55)); } }
        2 => { ovale(p.x, p.y, 1.4, 1.1, l.o(0x4a6a3c)); ligne(p.x, p.y - 1.0, p.x, p.y + 1.0, 0.3, l.o(0x20202c)); }
        _ => rond(p.x, p.y, 0.6, l.o(0x20202c)),
    }
}
fn essaim(m: &Monde, l: &Lumiere, t: f32) {
    let max = 300; let tard = 3.4;
    for i in 0..max {
        // Le nombre double sans cesse.
        let ne = tard * ((i as f32 + 1.0) / 3.0).max(1.0).ln() / (max as f32 / 3.0).ln(); let q = t - ne; if q < 0.0 { continue; }
        let r = 6.0 + hasard(i * 3) * (46.0 - 14.0 * lisse(t / tard)); let v = (1.4 + hasard(i * 3 + 1) * 2.4) * if i % 2 == 0 { 1.0 } else { -1.0 };
        let a = hasard(i * 3 + 2) * 6.28 + m.t * v; let o = LAMPE + vec2(a.cos() * r + (m.t * 7.0 + i as f32).sin() * 2.0, a.sin() * r * 0.8 + (m.t * 9.0 + i as f32 * 2.0).cos() * 2.0);
        let loin = LAMPE + Vec2::from_angle(hasard(i + 500) * 6.28) * 190.0; insecte(l, loin.lerp(o, lisse(q / 1.1)), i, m.t);
    }
}
/// Sur les vitres, il y en a encore plus.
pub fn sur_les_vitres(m: &Monde, l: &Lumiere, k: f32) {
    rect(-6.8, -17.0, 13.6, 17.0, alpha(l.o(0x3a3430), 0.75 * k));
    for i in 0..90 { let q = (m.t * (0.3 + hasard(i)) + i as f32).sin(); insecte(l, vec2(-7.4 + hasard(i * 7) * 14.8 + q, -18.0 + hasard(i * 7 + 1) * 18.0), i + 1, if i % 5 == 4 { m.t } else { i as f32 }); }
    for i in 0..26 { let a = m.t * (0.9 + hasard(i) * 1.6) + i as f32; let r = 10.0 + hasard(i + 9) * 15.0; insecte(l, vec2(a.cos() * r, -9.0 + a.sin() * r * 0.8), i * 3, m.t); }
}

/// Ce qui se dessine devant tout le monde.
pub fn devant(m: &Monde, l: &Lumiere, v: &Vue) {
    if let Some(t) = m.effet(Effet::Insectes) { essaim(m, l, t); }
    // Tout le paquebot photographie en même temps. Un seul grand éclair, qui s'éteint doucement.
    if let Some(t) = m.effet(Effet::Flash) {
        let k = (1.0 - t / 1.1).max(0.0);
        rect(v.x0 - 8.0, v.y0 - 8.0, v.x1 - v.x0 + 16.0, v.y1 - v.y0 + 16.0, alpha(hex(0xfffdf4), 0.86 * k * k));
        if let Some(a) = m.objets.get(&Objet::Croisiere) { for i in 0..26 { let (x, y) = (a.x - 84.0 + hasard(i) * 160.0, a.y - 62.0 + hasard(i + 40) * 40.0); lueur(x, y, 20.0 * k, 20.0 * k, WHITE, k); eclat(x, y, 9.0 * k, WHITE); } }
    }
}
