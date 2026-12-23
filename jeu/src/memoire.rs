//! Ce dont l'île se souvient : les traces des catastrophes, les histoires à suivre, et l'humeur de la mouette.
use crate::decor::*;
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use crate::visiteurs::{bouteille, botte, ecume};
use macroquad::prelude::*;

fn a(m: &Monde, t: Trace) -> bool { m.traces.contains(&t) }

/// Ce qui est resté sur l'eau ou au loin. À dessiner avant l'île.
pub fn traces_loin(m: &Monde, l: &Lumiere) {
    if a(m, Trace::Girafe) && crate::effets::vidange(m) == 0.0 {
        // Elle s'est trouvé une île à elle. Elle mâche.
        let (x, y) = (424.0, HORIZON + 16.0); let (c, o) = (l.c(0xf4c878), l.o(0xb87840));
        let q = m.t * 0.35; let baisse = lisse(((q.sin() - 0.5) * 3.0).clamp(0.0, 1.0));
        ovale(x, y + 0.6, 17.0, 3.4, l.o(0xb89c80)); ovale(x, y - 0.6, 14.0, 2.4, l.c(0x9cb878));
        for i in 0..4 { let p = x - 3.6 + i as f32 * 2.3; ligne(p, y - 7.0, p, y - 0.6, 1.0, if i % 2 == 0 { o } else { c }); }
        ovale(x, y - 8.4, 5.4, 2.8, c); for (dx, dy) in [(-2.6, -8.8), (0.4, -9.4), (2.6, -7.8)] { rond(x + dx, y + dy, 0.8, o); }
        let e = vec2(x - 4.0, y - 9.4); let h = e + vec2(-3.6 - 3.0 * baisse, -13.0 + 9.0 * baisse);
        trait_(e, h, 2.0, c); for k in [0.3, 0.6] { let p = e.lerp(h, k); rond(p.x, p.y, 0.5, o); }
        let mache = (m.t * 6.0).sin() * 0.25; ovale(h.x - 1.4, h.y, 2.4, 1.3, c); ovale(h.x - 3.0, h.y + 0.5 + mache, 1.1, 0.7, l.c(0xfce4b8)); for d in [-0.2, 1.0] { ligne(h.x + d, h.y - 1.0, h.x + d, h.y - 2.6, 0.4, o); } rond(h.x - 1.2, h.y - 0.4, 0.35, l.o(0x20202c));
        ligne(x + 5.2, y - 9.0, x + 6.8, y - 5.4 + (m.t * 1.6).sin(), 0.5, o);
        ecume(m, l, x, y + 3.0, 36.0);
    }
}
/// Ce qui flotte au pied du rocher.
pub fn traces_eau(m: &Monde, l: &Lumiere) {
    if crate::effets::vidange(m) > 0.0 { return; }
    if a(m, Trace::Epave) {
        let y = 234.0 + (m.t * 1.4).sin() * 1.1;
        // Un conteneur à moitié coulé, et une bouée.
        avec(en(398.0, y) * rot(-0.34 + (m.t * 1.1).sin() * 0.04) * ech(1.35, 1.35), || crate::effets::conteneur(l, 0x5c94b8));
        ecume(m, l, 399.0, y + 5.4, 26.0); rect(384.0, y + 6.4, 30.0, 8.0, alpha(l.mer[2], 0.75)); ecume(m, l, 399.0, y + 6.6, 28.0);
        let (x, y) = (424.0, 226.0 + (m.t * 1.8 + 1.0).sin() * 0.9);
        ovale(x, y, 5.4, 2.6, l.c(0xf4705c)); ovale(x, y, 2.4, 1.0, l.mer[1]); for d in [-4.0, 4.0] { rect(x + d - 0.8, y - 1.4, 1.6, 2.6, l.c(0xffffff)); } ecume(m, l, x, y + 2.6, 14.0);
    }
    if a(m, Trace::Bouteilles) { for (i, (x, y)) in [(112.0, 232.0), (121.0, 238.5), (102.0, 226.0)].into_iter().enumerate() { let b = (m.t * 1.6 + i as f32 * 2.0).sin(); avec(en(x, y + b * 0.8) * rot(-0.9 + i as f32 * 0.8 + b * 0.1), || bouteille(l)); } }
}
/// Ce qui est resté sur l'île, derrière lui.
pub fn traces(m: &Monde, l: &Lumiere) {
    if a(m, Trace::Fusee) && m.effet(Effet::PinTombe).is_none() {
        // Une fusée qui n'est pas partie très loin. Elle fume encore.
        let (x, y) = (150.0 + (m.t * 0.7).sin() * 0.8, 149.0);
        avec(en(x, y) * rot(2.5), || { ligne(0.0, 0.0, 0.0, 15.0, 0.8, l.o(0xb8885c)); arrondi(-2.0, -8.0, 4.0, 10.0, 0.6, l.c(0xe85a50)); for y in [-6.0, -2.4] { rect(-2.0, y, 4.0, 1.4, l.c(0xfff3de)); } trace("M-2.800 -8L0 -12.600L2.800 -8Z", l.c(0x5c84c8)); });
        for i in 0..3 { let k = (m.t * 0.3 + i as f32 / 3.0).fract(); rond(x - 7.0 + (k * 7.0 + i as f32).sin() * 1.6, y - 12.0 - k * 14.0, 0.8 + k * 2.0, alpha(l.c(0xe8e8f0), 0.5 * (1.0 - k))); }
    }
    if a(m, Trace::Fauteuil) {
        let (x, y) = (217.0, sol(217.0));
        for (p, q) in [(-5.4, 5.4), (5.4, -5.4)] { ligne(x + p, y, x + q, y - 8.0, 1.1, l.o(0xb8825a)); } arrondi(x - 6.0, y - 9.0, 12.0, 1.8, 0.6, l.o(0xc84c44)); arrondi(x - 6.6, y - 17.0, 13.2, 5.0, 0.8, l.c(0xd8584c)); for d in [-6.0, 6.0] { ligne(x + d, y - 18.0, x + d, y - 8.0, 1.1, l.c(0xc8966a)); } eclat(x, y - 14.5, 2.0, l.c(0xffe08a));
    }
    if a(m, Trace::Domino) && !m.objets.contains_key(&Objet::Dominos) {
        avec(en(256.0, sol(256.0) + 0.6) * rot(0.2), || { arrondi(-4.4, -17.0, 8.8, 17.0, 1.2, l.o(0xc8c0bc)); arrondi(-4.4, -17.0, 7.8, 17.0, 1.2, l.c(0xfffaf0)); ligne(-3.6, -8.5, 2.6, -8.5, 0.5, l.o(0x34344a)); for j in [-14.6, -12.4, -10.2, -6.6, -4.4, -2.2] { for i in [-2.2, 1.2] { rond(i, j, 0.75, l.o(0x34344a)); } } });
    }
    if a(m, Trace::Botte) {
        // Pêchée, rejetée, pêchée encore. Il a fini par y planter une fleur.
        let (x, y) = (289.0, sol(289.0) - 4.0); let b = (m.t * 1.1).sin() * 0.6;
        courbe(vec2(x - 1.0, y - 5.0), vec2(x - 2.0, y - 10.0), vec2(x - 1.0 + b, y - 14.0), 0.8, 0.6, l.o(0x6a9458)); ovale(x + 0.6, y - 9.4, 1.8, 0.7, l.c(0x8cb870));
        for i in 0..6 { let t = i as f32 * 1.047; rond(x - 1.0 + b + t.cos() * 2.0, y - 14.6 + t.sin() * 2.0, 1.3, l.c(0xf48ca8)); } rond(x - 1.0 + b, y - 14.6, 1.3, l.c(0xffd860)); avec(en(x, y), || botte(l));
    }
    if a(m, Trace::Boulet) {
        let (x, y) = (357.0, sol(357.0) + 0.6);
        ovale(x, y, 12.0, 2.4, alpha(l.o(0x4c4040), 0.6)); coupe(y, || { rond(x, y - 4.4, 9.0, P::V(-13.0 + y, l.c(0x6a6e84), y, l.o(0x34364a))); ovale(x - 3.4, y - 8.6, 2.2, 1.6, alpha(l.c(0xffffff), 0.5)); });
        rond(x, y - 14.0, 1.7, l.o(0x59606e)); for i in 0..4 { ovale(x + 3.4 + i as f32 * 2.6, y - 13.0 + (i * i) as f32 * 0.8, 1.5, 0.9, l.o(0x74788e)); }
        for (d, h) in [(-10.0, 3.0), (-6.0, 1.8), (9.0, 2.6), (12.0, 1.4)] { ovale(x + d, y + 0.8, h, h * 0.7, l.o(0xb89c84)); }
    }
    if a(m, Trace::Bernard) {
        // Il a gardé la casserole, et il fait le tour du propriétaire.
        let q = (m.t * 0.018).fract(); let va = q < 0.5; let k = if va { q * 2.0 } else { 2.0 - q * 2.0 };
        let marche = (m.t * 0.21).sin() > -0.2; let x = 312.0 + lisse(k) * 40.0;
        crate::ennuis::bernard_en(m, l, x, sol(x), !va, marche, 2);
    }
    couvee(m, l);
}
/// Les étiquettes oubliées par l'huissier, par-dessus le reste.
pub fn traces_devant(m: &Monde, l: &Lumiere) {
    if !a(m, Trace::Etiquettes) { return; }
    for (x, y, r) in [(334.0, 189.0, 0.1), (271.0, 184.0, -0.14), (142.0, 184.0, 0.08), (163.0, 183.0, -0.06)] { if x == 163.0 && m.enleves.contains(&Decor::Tente) || x == 271.0 && m.phare.panne == Some(Panne::TombeG) || x == 334.0 && m.enleves.contains(&Decor::Maison) { continue; } crate::fins::etiquette(l, x, y, r + (m.t * 2.0 + x).sin() * 0.03 * (1.0 + m.air.vent * 3.0), 1.0); }
}

// ---------------------------------------------------------------- L'œuf, et ce qui en sort.
/// Le nid au sol. 0 : l'œuf ; 1 : l'œuf et son bonnet ; 2 : fêlé, il bouge ; 3 : vide.
fn nid_au_sol(m: &Monde, l: &Lumiere, x: f32, y: f32, n: u8) {
    let paille = |d: i32, bas: bool| for i in 0..22 { let k = i as f32 / 21.0; let px = x - 9.0 + k * 18.0; let py = y - if bas { 1.6 } else { 3.6 } - hasard(i + d) * 2.0; avec(en(px, py) * rot((hasard(i + d + 30) - 0.5) * 1.0), || ligne(-3.4, 0.0, 3.4, 0.0, 0.7, l.c([0xc89c68, 0xa87850, 0xe0bc80][i as usize % 3]))); };
    ovale(x, y, 11.0, 1.8, alpha(l.o(0x4c5040), 0.4)); paille(0, false);
    if n < 3 {
        let b = if n == 2 { (m.t * 19.0).sin() * 0.16 * (m.t * 2.3).sin().max(0.0) } else { 0.0 };
        avec(en(x, y - 2.0) * rot(b), || {
            trace("M-4.600 -3C-4.600 -8 -2 -11.400 0 -11.400C2 -11.400 4.600 -8 4.600 -3C4.600 1.400 -4.600 1.400 -4.600 -3Z", l.c(0xf4ece0)); trace("M1 -11.200C2.800 -10.600 4.600 -7.600 4.600 -3C4.600 0 1.600 0.600 0.200 0.300C3 -3 3 -8 1 -11.200Z", l.o(0xe4d4c4));
            for (dx, dy, r) in [(-2.4, -4.0, 0.7), (0.6, -7.4, 0.6), (2.0, -3.0, 0.8), (-1.6, -8.0, 0.5)] { rond(dx, dy, r, l.o(0xb09c90)); }
            if n == 1 || n == 2 { trace("M-3.700 -8C-3.600 -13.600 3.600 -13.600 3.700 -8Z", l.c(0xd8584c)); arrondi(-4.4, -8.8, 8.8, 2.0, 1.0, l.c(0xfff3de)); rond(0.0, -12.8, 1.5, l.c(0xfff3de)); }
            if n == 2 { let v: Vec<(Vec2, f32)> = (0..7).map(|i| (vec2(-4.2 + i as f32 * 1.4, -4.6 + if i % 2 == 0 { -0.9 } else { 0.9 }), 0.5)).collect(); ruban(&v, l.o(0x59485c)); }
        });
    } else { for (dx, r) in [(-4.0, -0.3), (4.4, 0.5)] { avec(en(x + dx, y - 3.0) * rot(r), || trace("M-3.400 0L-3.200 -3L-1.600 -1.600L0 -3.400L1.600 -1.600L3.200 -3L3.400 0C2 2.400 -2 2.400 -3.400 0Z", l.c(0xf4ece0))); } }
    paille(60, true);
}
/// Une boule de duvet, avec des pattes.
pub fn poussin(m: &Monde, l: &Lumiere, x: f32, y: f32, gauche: bool, marche: bool, vole: bool) {
    let t = m.t; let s = if marche { (t * 16.0).sin() } else { 0.0 }; let y = y - if marche { s.abs() * 1.6 } else { 0.0 };
    avec(en(x, y) * ech(if gauche { -1.25 } else { 1.25 }, 1.25), || {
        if vole { let b = (t * 26.0).sin(); for d in [-1.0, 1.0] { courbe(vec2(-0.6 * d, -4.4), vec2(-3.0, -5.0 - b * 3.0 * d.abs()), vec2(-5.4, -4.0 - b * 5.0), 1.8, 0.5, if d < 0.0 { l.o(0xb8b0ac) } else { l.c(0xd8d0c8) }); } }
        for (i, d) in [-1.0, 1.0].into_iter().enumerate() { let p = if marche { s * if i == 0 { 1.4 } else { -1.4 } } else { 0.0 }; ligne(d, -1.6, d + p, 0.0, 0.5, l.c(0xf7a03c)); ligne(d + p, 0.0, d + p + 1.2, 0.0, 0.5, l.c(0xf7a03c)); }
        ovale(-0.4, -3.8, 3.8, 3.0, l.c(0xd8d0c8)); trace("M-3.800 -4L-6 -5L-4 -2.800Z", l.c(0xd8d0c8)); ovale(-0.8, -2.8, 2.8, 1.8, l.c(0xf0e8e0)); for (dx, dy) in [(-1.6, -5.2), (0.2, -4.6), (-2.4, -3.6)] { rond(dx, dy, 0.5, l.o(0x8c8480)); }
        rond(1.8, -7.0, 2.5, l.c(0xe0d8d0)); for (dx, dy) in [(0.6, -8.4), (1.4, -8.8)] { rond(dx, dy, 0.45, l.o(0x8c8480)); } ligne(1.4, -9.2, 0.8, -11.0, 0.4, l.c(0xe0d8d0)); ligne(1.9, -9.2, 2.2, -11.0, 0.4, l.c(0xe0d8d0));
        trace("M3.800 -7.600L6.200 -6.700L3.800 -6Z", l.o(0x4c4a5c)); rond(2.6, -7.4, 0.65, l.o(0x20202c)); rond(2.8, -7.6, 0.22, WHITE);
    });
}
/// Entre deux épisodes, le nid et le petit restent là.
fn couvee(m: &Monde, l: &Lumiere) {
    if m.scene().is_some_and(|s| s.histoire.is_some_and(|h| h.0 == 1)) { return; }
    let x = 226.0;
    match m.couvee { 1 => nid_au_sol(m, l, x, sol(x), 0), 2 => nid_au_sol(m, l, x, sol(x), 1), 3 => {
        // Il suit sa mère du regard, et fait trois pas de temps en temps.
        let q = (m.t * 0.11).fract(); let marche = q > 0.8 || (0.4..0.5).contains(&q); let x = 252.0 + (m.t * 0.35).sin() * if marche { 6.0 } else { 6.0 }; poussin(m, l, x, sol(x) + 1.0, (m.t * 0.35).cos() < 0.0, marche, false);
    } _ => {} }
}

// ---------------------------------------------------------------- La correspondante.
/// La gardienne de l'autre phare : ciré bleu, chignon, et le même caractère.
fn gardienne(m: &Monde, l: &Lumiere, a: &Acteur) {
    let t = m.t; let marche = !a.arrive() && a.y < 215.0; let w = t * 10.0; let barque = a.y > 215.0; let f = if a.gauche { -1.0 } else { 1.0 };
    let rit = matches!(m.bulle, Some((Some(Objet::Gardienne), Icone::Coeur | Icone::Note)));
    avec(en(a.x, a.y + if barque { 4.0 } else { 0.0 }) * ech(f, 1.0), || {
        if !barque { ovale(1.0, 0.6, 6.0, 1.2, alpha(l.o(0x4c5040), 0.4)); }
        for (i, c) in [l.o(0x6a5a78), l.c(0x6a5a78)].into_iter().enumerate() { let q = if marche { (w + i as f32 * 3.1416).sin() * 4.4 } else { i as f32 * 3.0 - 1.5 }; trait_(vec2(0.0, -11.0), vec2(q, -2.0), 3.2, c); arrondi(q - 1.8, -3.4, 5.2, 3.8, 1.2, l.c(0xe8604c)); }
        // Le ciré.
        trace("M-4.200 -23.400C-4 -25.600 3.600 -25.600 4 -23.400L6.200 -7.600C2 -6.200 -3 -6.200 -6.400 -7.600Z", l.c(0x4c94b4)); trace("M1.600 -25C3.200 -24.800 4 -24.400 4 -23.400L6.200 -7.600C5 -7.200 3.400 -6.900 2.200 -6.800C3 -13 2.800 -20 1.600 -25Z", l.o(0x3c80a0));
        for y in [-20.0, -16.0, -12.0] { rond(1.8, y, 0.6, l.c(0xffe48a)); } arrondi(-4.6, -26.0, 9.0, 3.0, 1.4, l.c(0xf4a8b8));
        let main = if rit { vec2(7.4, -24.0 + (t * 7.0).sin()) } else if marche { vec2(4.0 + (w).sin() * 3.0, -13.0) } else { vec2(3.6, -17.6) };
        // La tête : un chignon, des taches de rousseur, et un regard qui en a vu d'autres.
        avec(en(0.6, -31.0) * rot(if rit { -0.12 } else { (t * 0.8).sin() * 0.03 }), || {
            rond(-6.4, -1.0, 3.0, l.o(0xb4b0bc)); rond(-6.8, -1.4, 2.2, l.c(0xd4d0da)); ovale(-1.2, -0.6, 5.0, 5.4, l.c(0xd4d0da)); ovale(0.6, 0.4, 4.4, 4.8, l.c(0xf6cca8)); trace("M-4.400 -1C-4 -4.600 2 -5.600 5 -2.600C2 -3 -1 -2.400 -2.400 0.600C-3 1.600 -4.400 1 -4.400 -1Z", l.c(0xd4d0da));
            ovale(4.6, 1.0, 1.7, 1.3, l.c(0xf0a88c)); for (x, y) in [(1.2, 1.8), (2.2, 2.3), (0.4, 2.4)] { rond(x, y, 0.25, l.o(0xc87c5c)); } ovale(0.6, 2.0, 1.3, 0.8, alpha(l.c(0xf08a78), 0.45));
            if rit { for x in [1.0, 3.6] { courbe(vec2(x - 0.9, -0.2), vec2(x, -1.2), vec2(x + 0.9, -0.2), 0.5, 0.5, l.o(0x2a2436)); } trace("M1 3L4.600 2.700C4.400 5 1.800 5.400 1 3Z", l.o(0x74323c)); }
            else { for x in [1.0, 3.6] { ovale(x, -0.5, 1.1, 1.0, l.c(0xffffff)); rond(x + 0.3, -0.4, 0.55, l.o(0x2a2436)); ligne(x - 1.2, -1.2, x + 1.2, -1.2, 0.5, l.o(0x8c7888)); } ligne(0.2, -2.6, 1.8, -2.2, 0.7, l.c(0xb4b0bc)); ligne(3.0, -2.2, 4.6, -2.7, 0.7, l.c(0xb4b0bc)); courbe(vec2(1.6, 3.8), vec2(3.0, 3.1), vec2(4.4, 3.8), 0.5, 0.5, l.o(0x74323c)); }
            // Le suroît, rouge.
            trace("M-6 -2.400C-5.400 -8.600 5 -9 5.400 -3.200Z", l.c(0xe8604c)); trace("M2 -7.400C4.200 -6.600 5.300 -5 5.400 -3.200L2.600 -3Z", l.o(0xc84c40)); trace("M-9.600 0.200C-7.400 -3.600 4 -4.800 8.200 -2.800C4 -2.800 -4 -1.800 -9.600 0.200Z", l.c(0xf0705c));
        });
        let e = vec2(0.6, -22.6); courbe(e, (e + main) * 0.5 + vec2(-1.4, 2.0), main, 3.8, 3.0, l.c(0x5ca4c4)); rond(main.x, main.y, 1.6, l.c(0xf6cca8));
    });
}

// ---------------------------------------------------------------- L'humeur de la mouette.
/// Contente, elle rougit. Vexée, elle tourne le dos : renvoie vrai.
pub fn elle_boude(m: &Monde) -> bool { m.sauvegarde.humeur <= -3 && !m.scene().is_some_and(|s| s.etapes.iter().any(|e| matches!(e, Etape::Parler(Objet::Goeland, Icone::Coeur, _)))) }
pub fn humeur(m: &Monde, l: &Lumiere, x: f32, y: f32) {
    let t = m.t;
    if elle_boude(m) {
        // Un petit nuage noir au-dessus d'elle.
        let v: Vec<(Vec2, f32)> = (0..=26).map(|i| { let k = i as f32 / 26.0; let a = k * 17.0 + t * 1.4; (vec2(x + a.cos() * (1.6 + k * 2.2), y - 20.0 + a.sin() * (1.0 + k * 1.2)), 0.7) }).collect(); ruban(&v, alpha(l.o(0x4a4860), 0.85));
    } else if m.sauvegarde.humeur >= 3 {
        let q = (t * 0.16).fract() * 4.0; if q < 1.0 { avec(en(x + (q * 6.0).sin() * 1.6, y - 16.0 - q * 13.0) * ech(0.36, 0.36), || trace("M0 6C-9 0 -8 -6 -4 -6C-1.500 -6 0 -4 0 -3C0 -4 1.500 -6 4 -6C8 -6 9 0 0 6Z", alpha(hex(0xf0708c), 1.0 - q))); }
    }
}
/// Le chiffon qu'elle tient dans son bec quand elle l'aide.
fn chiffon(m: &Monde, l: &Lumiere, a: &Acteur) { let b = (m.t * 11.0).sin(); avec(en(a.x, a.y) * rot(b * 0.3), || { trace("M-5 -5C-2 -6.400 2 -4 5 -5.400L6 4.600C3 3 0 6 -2 4.200C-4 5.600 -5.400 4 -6 4.400Z", l.c(0xf4f0e8)); for d in [-2.4, 2.0] { ligne(d, -4.6, d - 0.6, 3.6, 0.8, l.c(0xe8705c)); } }); if a.y < 100.0 { eclat(a.x + 7.0, a.y - 4.0 + b, 2.4, WHITE); } }

pub fn objet(m: &Monde, l: &Lumiere, o: Objet, a: &Acteur) {
    match o {
        Objet::Gardienne => gardienne(m, l, a), Objet::NidAuSol(n) => nid_au_sol(m, l, a.x, a.y, n), Objet::Poussin => poussin(m, l, a.x, a.y, a.gauche, !a.arrive() && a.y > 196.0, a.y < 196.0 && !a.arrive()), Objet::Chiffon => chiffon(m, l, a),
        _ => {}
    }
}
