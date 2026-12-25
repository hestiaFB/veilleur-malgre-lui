//! Sa vie de tous les jours : l'établi et la radio, le hamac, le chevalet, le gâteau, le château de sable.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Le milieu de l'établi. Il travaille à sa droite, tourné vers la gauche.
pub const ETABLI_X: f32 = 124.0;

/// Deux rondins, une planche, et des outils. La radio y grandit, une pièce après l'autre.
pub fn etabli(m: &Monde, l: &Lumiere) {
    let (x, y) = (ETABLI_X, sol(ETABLI_X) + 1.0);
    ovale(x + 1.0, y + 0.6, 14.0, 1.8, alpha(l.o(0x4c5040), 0.4));
    for (d, h) in [(-8.0, 0.8), (7.0, -0.8)] { arrondi(x + d - 2.6, y - 11.0 + h, 5.2, 11.0, 0.8, l.o(0x8a5c40)); rect(x + d - 2.4, y - 10.0 + h, 1.6, 9.6, l.c(0xa8704c)); }
    ligne(x - 7.0, y - 2.0, x + 7.0, y - 8.0, 1.2, l.o(0x8a5c40));
    arrondi(x - 12.5, y - 13.0, 25.0, 2.6, 0.7, l.c(0xd8a468)); rect(x - 12.0, y - 11.2, 24.0, 0.8, l.o(0xb07c48)); ligne(x - 9.0, y - 12.2, x + 4.0, y - 12.0, 0.3, l.o(0xb07c48));
    // Un étau et un pot de vis.
    arrondi(x - 11.6, y - 17.0, 3.6, 4.0, 0.5, l.c(0x9cc8a8)); rect(x - 11.8, y - 17.4, 4.0, 1.0, l.o(0x59606e)); for i in 0..3 { rond(x - 10.9 + i as f32 * 1.1, y - 17.6, 0.5, l.c(0xc8d0dc)); }
    let g = crate::numeros::enflure(m); avec(en(x + 0.6, y - 13.0) * ech(g, g), || poste(m, l, m.radio, m.scene().is_some_and(|s| s.radio == Some(4)) || m.radio == 4));
    if let Some(q) = m.effet(Effet::PosteSaute) {
        // Un éclair, de la fumée, et chaque pièce part de son côté.
        let o = vec2(x + 0.6, y - 18.0); let k = lisse(q / 0.12) * (1.0 - lisse((q - 0.12) / 0.4)); lueur(o.x, o.y, 34.0, 34.0, hex(0xffe08a), k);
        if q < 0.35 { eclat(o.x, o.y, 15.0 * k, hex(0xfffce0)); }
        for i in 0..9 { let a = -2.9 + hasard(i) * 2.7; let v = 34.0 + hasard(i + 9) * 34.0; let p = o + vec2(a.cos() * v * q, a.sin() * v * q + 62.0 * q * q); if p.y < y + 6.0 { avec(en(p.x, p.y) * rot(q * 9.0 + i as f32), || arrondi(-1.4, -0.8, 2.8, 1.6, 0.4, l.c([0xd8584c, 0xc8d0dc, 0xf0c860, 0x8a5c40][i as usize % 4]))); } }
        for i in 0..10 { let u = ((q - i as f32 * 0.05) / 1.7).clamp(0.0, 1.0); if u > 0.0 { rond(o.x + (hasard(i + 30) - 0.5) * 20.0 * (0.4 + u), o.y - u * (16.0 + hasard(i + 40) * 22.0), 2.6 + u * 5.0, alpha(l.c(0x6a6878), 0.6 * (1.0 - u))); } }
    }
}

/// La radio, à chaque étape. Posée sur (0, 0).
pub fn poste(m: &Monde, l: &Lumiere, etape: u8, marche: bool) {
    let t = m.t; if etape == 0 { return; }
    // L'antenne est une canne à pêche, avec une fourchette au bout.
    if etape >= 4 && m.gag(Gag::Girouette).is_none() { ligne(5.4, -8.0, 8.6, -30.0, 0.7, l.c(0xb8825a)); for i in -1..=1 { let i = i as f32; ligne(8.6, -30.0, 9.0 + i * 1.3, -33.6, 0.4, l.c(0xc8d0dc)); } courbe(vec2(5.4, -8.0), vec2(10.0, -18.0), vec2(8.4, -28.0), 0.3, 0.3, l.o(0xd8584c)); }
    arrondi(-7.4, -9.4, 14.8, 9.4, 1.0, l.c(0xb8704c)); rect(4.2, -9.0, 3.0, 8.8, l.o(0x9c5c40)); rect(-6.6, -8.4, 13.2, 0.6, l.c(0xd08c64));
    // Le haut-parleur est une passoire.
    if etape >= 2 { rond(-3.4, -4.4, 3.0, l.o(0x59606e)); rond(-3.4, -4.4, 2.5, l.c(0xd8c8a0)); for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (0.0, 0.0)] { rond(-3.4 + x, -4.4 + y, 0.36, l.o(0x59606e)); } } else { arrondi(-6.2, -7.2, 5.4, 5.4, 0.4, l.o(0x4a3038)); }
    if etape >= 3 {
        let vif = if marche { 1.0 } else { 0.0 };
        arrondi(0.4, -7.4, 5.8, 3.0, 0.5, mix(l.c(0xe8dcc0), hex(0xffe08a), 0.7 * vif)); let x = 1.0 + 2.3 * (1.0 + (t * 0.8).sin()); ligne(x, -7.2, x, -4.6, 0.4, l.o(0xd8584c));
        rond(1.8, -2.4, 1.1, l.c(0xf0c860)); rond(4.8, -2.4, 1.1, l.c(0xf0c860));
        // Deux lampes à vide, et le fil qui dépasse.
        for x in [-4.0, -0.6] { arrondi(x - 1.1, -13.0, 2.2, 3.8, 1.0, alpha(l.c(0xd4ecf8), 0.75)); ligne(x, -9.6, x, -11.6, 0.6, if marche { hex(0xffa040) } else { l.o(0x8a6448) }); if marche { lueur(x, -11.2, 6.0, 6.0, hex(0xffa850), 0.5 + 0.1 * (t * 7.0 + x).sin()); } }
        courbe(vec2(2.4, -9.4), vec2(4.0, -13.4), vec2(6.0, -9.0), 0.5, 0.5, l.c(0xd8584c));
    }
    // Quand elle parle, elle tremble un peu.
    if marche && matches!(m.bulle, Some((Some(Objet::Poste), _))) { for i in 0..3 { let q = (t * 1.6 + i as f32 / 3.0).fract(); let r = 3.0 + q * 8.0; let v: Vec<(Vec2, f32)> = (0..=8).map(|k| { let a = 2.4 + k as f32 * 0.19; (vec2(-3.4 + a.cos() * r, -4.4 + a.sin() * r), 0.6) }).collect(); ruban(&v, alpha(l.c(0xffffff), 0.8 * (1.0 - q))); } }
}

/// Le hamac tourne sur lui-même : de combien, en radians.
pub fn tour(m: &Monde) -> f32 { m.effet(Effet::Tonneau).map_or((m.t * 1.3).sin() * 0.04, |q| lisse(q / 0.75) * std::f32::consts::TAU) }

pub fn poulet(l: &Lumiere) {
    // Très ressemblant, selon lui.
    ovale(0.4, 1.6, 4.6, 3.8, l.c(0xfff3de)); trace("M4 0C7 -1 7.400 -4 6.600 -5.400C5 -4 3.600 -3 3 -1Z", l.c(0xf0d0a0)); rond(-3.4, -2.8, 2.2, l.c(0xfff3de));
    for x in [-4.4, -3.2, -2.0] { rond(x, -5.0, 0.9, l.c(0xe8483c)); } trace("M-5.400 -3L-7.600 -2.200L-5.400 -1.600Z", l.c(0xf7a03c)); rond(-5.0, -0.8, 0.8, l.c(0xe8483c));
    rond(-3.8, -3.2, 0.5, l.o(0x20202c)); for x in [-0.8, 1.6] { ligne(x, 5.0, x, 7.6, 0.5, l.c(0xf7a03c)); ligne(x - 1.0, 7.6, x + 0.8, 7.6, 0.5, l.c(0xf7a03c)); }
}

pub fn objet(m: &Monde, l: &Lumiere, o: Objet, a: &Acteur) {
    let t = m.t; let f = if a.gauche { -1.0 } else { 1.0 }; let bois = l.c(0xb8825a);
    match o {
        Objet::Poste => {}
        Objet::PosteVole => avec(en(a.x, a.y) * rot(if a.arrive() { 0.0 } else { t * 5.0 }), || poste(m, l, 4, true)),
        Objet::Talkie => avec(en(a.x - 9.0 * f, a.y - 4.0) * rot(-0.25), || { ligne(1.0, -3.0, 1.6, -8.0, 0.5, l.o(0x59606e)); arrondi(-1.6, -3.4, 3.4, 6.4, 0.6, l.c(0xf0b83c)); arrondi(-1.0, -2.6, 2.2, 1.8, 0.3, l.o(0x59606e)); for i in 0..2 { rect(-0.9, 0.2 + i as f32, 2.0, 0.4, l.o(0xb88424)); } }),
        // La bobine de cuivre pend sous la mouette.
        Objet::Fil => avec(en(a.x, a.y), || { let v: Vec<(Vec2, f32)> = (0..=40).map(|i| { let k = i as f32 / 40.0; let q = k * 22.0 + t * 3.0; (vec2(q.cos() * 3.2 + k * 2.0, -8.0 + k * 11.0 + q.sin() * 1.2), 0.7) }).collect(); ruban(&v, l.c(0xe8864c)); }),
        Objet::Vis => avec(en(a.x, a.y) * rot(if a.arrive() { 0.4 } else { t * 12.0 }), || { arrondi(-2.4, -2.6, 4.8, 1.8, 0.7, l.c(0xc8d0dc)); rect(-1.6, -2.0, 3.2, 0.5, l.o(0x59606e)); trace("M-1.100 -0.900L1.100 -0.900L0 5Z", l.c(0xa8b4c4)); if a.arrive() { eclat(2.4, -3.4, 2.4 + (t * 4.0).sin(), l.c(0xffffff)); } }),
        Objet::Hamac => {
            let y = a.y; for (x, d) in [(-26.0, -1.0), (26.0, 1.0)] { ovale(a.x + x + d, y + 1.0, 5.0, 1.0, alpha(l.o(0x4c5040), 0.35)); ligne(a.x + x - d * 1.6, y - 25.0, a.x + x + d * 1.6, y + 1.0, 1.8, bois); ligne(a.x + x + d * 1.2, y - 25.0, a.x + x - d * 2.4, y + 1.0, 1.5, l.o(0x9c6c48)); }
            // La toile : plate quand il n'y a personne, et le ventre en l'air quand elle se retourne.
            let plein = m.heros.pose == Pose::Hamac; let c = tour(m).cos(); let creux = if plein { 11.0 * c } else { 5.0 }; let (g, d) = (vec2(a.x - 25.0, y - 23.0), vec2(a.x + 25.0, y - 23.0));
            let p = |k: f32, e: f32| { let u = k * 2.0 - 1.0; g.lerp(d, k) + vec2(0.0, (1.0 - u * u) * (creux + e)) };
            for s in [0.0, 1.0] { let b = if s == 0.0 { g } else { d }; for e in [-1.5, 1.0, 3.5] { trait_(b, p(if s == 0.0 { 0.16 } else { 0.84 }, e), 0.4, l.c(0xf0dcb8)); } }
            // Il ronfle, et ça monte tout droit.
            if plein && c > 0.9 { for i in 0..3 { let q = (t * 0.4 + i as f32 / 3.0).fract(); let s = 0.8 + q; let b = alpha(mix(l.c(0xffffff), WHITE, 0.6), (1.0 - q) * lisse(q / 0.15)); avec(en(a.x - 15.0 + q * 7.0 + (q * 7.0).sin(), y - 29.0 - q * 15.0) * ech(s, s), || { ligne(-1.6, -1.8, 1.6, -1.8, 0.8, b); ligne(1.6, -1.8, -1.6, 1.8, 0.8, b); ligne(-1.6, 1.8, 1.6, 1.8, 0.8, b); }); } }
            for i in 0..8 { let (k0, k1) = (0.14 + i as f32 * 0.09, 0.14 + (i + 1) as f32 * 0.09); let e = if plein { 5.0 } else { 2.6 }; poly(&[p(k0, -e * 0.4), p(k1, -e * 0.4), p(k1, e), p(k0, e)], l.c(if i % 2 == 0 { 0xe8604c } else { 0xfff3de })); }
        }
        Objet::Chevalet => avec(en(a.x, a.y + 1.0), || {
            // De profil : la toile, on ne la voit pas encore.
            ovale(0.0, 0.0, 8.0, 1.2, alpha(l.o(0x4c5040), 0.4)); ligne(-3.4, 0.0, 1.4, -31.0, 1.3, bois); ligne(7.0, 0.0, 1.4, -29.0, 1.2, l.o(0x9c6c48)); ligne(-4.6, -12.0, 0.6, -11.2, 1.3, bois);
            poly(&[vec2(-3.6, -12.6), vec2(-2.0, -12.4), vec2(0.8, -29.4), vec2(-0.8, -29.8)], l.c(0xfffdf4)); ligne(-1.8, -12.4, 1.0, -29.4, 0.5, l.o(0xb0a898));
        }),
        Objet::Tableau => avec(en(a.x, a.y + 1.0) * rot(if a.arrive() { 0.0 } else { t * 7.0 }), || {
            if a.arrive() { ovale(0.0, 0.0, 9.0, 1.2, alpha(l.o(0x4c5040), 0.4)); ligne(-6.4, 0.0, -1.0, -32.0, 1.3, bois); ligne(6.4, 0.0, 1.0, -32.0, 1.3, bois); }
            arrondi(-10.0, -29.0, 20.0, 18.0, 0.8, l.o(0xb07c48)); rect(-8.8, -27.8, 17.6, 15.6, P::V(-27.8, l.c(0xb8dcec), -12.2, l.c(0xdcecc8))); avec(en(0.6, -20.0), || crate::gags::portrait(m, l, || poulet(l)));
        }),
        Objet::Miroir => avec(en(a.x, a.y) * rot((t * 2.0).sin() * 0.05), || { trait_(vec2(-1.0, 3.0), vec2(-3.0, 10.0), 1.4, bois); ovale(0.0, 0.0, 4.6, 5.8, bois); ovale(0.3, 0.0, 3.7, 4.9, l.c(0xbfe4f0)); ligne(-1.0, 2.4, 1.8, -2.6, 0.7, alpha(WHITE, 0.8)); }),
        Objet::Chateau => {
            // Un phare de sable, bien droit, lui. Il monte en six secondes.
            let k = lisse(a.age / 6.0); let (s, o) = (l.c(0xf0d49c), l.o(0xd0ac70)); let h = 20.0 * k;
            avec(en(a.x, a.y + 1.4), || {
                trace("M-13 0C-9 -3.600 -5 -4.400 0 -4.400C5 -4.400 9 -3.600 13 0Z", s); trace("M3 -4.300C7 -4 10 -3 13 0L5 0Z", o);
                poly(&[vec2(-4.4, -3.4), vec2(4.4, -3.4), vec2(3.0, -3.4 - h), vec2(-3.0, -3.4 - h)], s); poly(&[vec2(1.4, -3.4), vec2(4.4, -3.4), vec2(3.0, -3.4 - h), vec2(1.0, -3.4 - h)], o);
                if k > 0.5 { for i in 0..2 { let y = -7.0 - i as f32 * 7.0; rect(-3.9 + i as f32 * 0.5, y - 2.0, 7.8 - i as f32, 2.2, alpha(o, 0.8)); } }
                if k > 0.95 {
                    arrondi(-4.2, -24.6, 8.4, 1.6, 0.6, o); rect(-2.2, -28.4, 4.4, 4.0, s); trace("M-3.400 -28L0 -33L3.400 -28Z", o); ligne(0.0, -32.6, 0.0, -38.0, 0.4, bois); poly(&[vec2(0.0, -38.0), vec2(4.6, -36.6 + (t * 4.0).sin() * 0.6), vec2(0.0, -35.0)], l.c(0xe8604c));
                    // Une vraie luciole pour lampe.
                    lueur(0.0, -26.4, 9.0, 9.0, hex(0xffe48a), 0.35 + 0.5 * l.nuit); rond(0.0, -26.4, 1.1, hex(0xfff2b0));
                    for (x, c) in [(-8.0, 0xf7b0c0), (8.6, 0xfffdf4)] { trace_coquille(x, -1.6, l.c(c)); }
                }
            });
        }
        Objet::PetitTentacule => {
            let base = vec2(a.x - 7.0, 238.0); if a.y > 234.0 { return; } let bout = vec2(a.x + (t * 9.0).sin() * 1.2, a.y); let mil = vec2(base.x - 7.0 + (t * 2.0).sin() * 2.0, a.y - 9.0);
            let v = |e: f32| -> Vec<(Vec2, f32)> { (0..=20).map(|i| { let k = i as f32 / 20.0; (base * (1.0 - k) * (1.0 - k) + mil * 2.0 * k * (1.0 - k) + bout * k * k, (5.4 - k * 3.6) * e) }).collect() };
            ruban(&v(1.0), l.o(0xa866a8)); ruban(&v(0.6), l.c(0xc484bc)); for i in 1..6 { let k = i as f32 / 6.0; let p = base * (1.0 - k) * (1.0 - k) + mil * 2.0 * k * (1.0 - k) + bout * k * k; rond(p.x + 1.0, p.y + 0.4, 0.75 - k * 0.3, l.c(0xf4d0e4)); }
            crate::visiteurs::ecume(m, l, base.x, 236.4, 13.0);
        }
        Objet::Gateau => {
            let y = a.y + 1.0; ovale(a.x + 1.0, y, 9.0, 1.4, alpha(l.o(0x4c5040), 0.4)); arrondi(a.x - 5.6, y - 8.0, 11.2, 8.0, 1.0, l.o(0x8a5c40)); ovale(a.x, y - 8.0, 5.6, 1.7, l.c(0xc89468));
            ovale(a.x, y - 9.2, 7.4, 1.5, l.c(0xffffff)); 
            // Sa part manque, de son côté.
            let w = if m.heros.pose == Pose::Mange(Plat::Gateau) { 7.8 } else { 11.6 };
            arrondi(a.x - 5.8, y - 15.6, w, 6.6, 1.2, l.c(0xe8b070)); arrondi(a.x - 5.8, y - 16.4, w, 2.8, 1.2, l.c(0xffe4ec)); for i in 0..if w < 9.0 { 3 } else { 5 } { rond(a.x - 4.8 + i as f32 * 2.4, y - 13.6 + (i % 2) as f32 * 0.8, 1.2, l.c(0xffe4ec)); } rect(a.x - 5.8, y - 12.2, w, 0.7, l.c(0xd8584c));
            rect(a.x - 0.6, y - 21.0, 1.2, 4.8, l.c(0x8cc8e0));
            match m.effet(Effet::Soufflee) {
                None => { let b = (t * 11.0).sin() * 0.3; lueur(a.x, y - 23.0, 20.0, 20.0, hex(0xffc860), 0.3 + 0.5 * l.nuit); avec(en(a.x + b * 0.4, y - 21.0), || { trace("M0 -5C1.800 -2.600 1.700 0 0 0.300C-1.700 0 -1.800 -2.600 0 -5Z", hex(0xffb040)); ovale(0.0, -1.0, 0.7, 1.2, hex(0xfff4b0)); }); }
                Some(q) => for i in 0..5 { let u = ((q - i as f32 * 0.2) / 2.0).clamp(0.0, 1.0); if u > 0.0 { rond(a.x + (u * 6.0 + i as f32).sin() * 2.4, y - 22.0 - u * 18.0, 0.8 + u * 2.0, alpha(l.c(0xdcdce4), 0.7 * (1.0 - u))); } },
            }
        }
        _ => {}
    }
}
fn trace_coquille(x: f32, y: f32, c: Color) { avec(en(x, y), || trace("M-2.200 1.200C-2.600 -1.800 2.600 -1.800 2.200 1.200L0 1.800Z", c)); }

/// Où en est le poisson d'étoiles : son milieu, depuis quand il s'en va, son écart, et sa queue. La mouette pendue à sa queue, il se débat d'abord.
fn nage(m: &Monde) -> Option<(f32, f32, f32, f32, f32)> {
    let t = m.effet(Effet::Constellation)?;
    // Du côté du ciel où la lune n'est pas.
    let ox = if (110.0..258.0).contains(&crate::decor::astre(m).0) { 92.0 } else { 196.0 };
    if let Some(q) = m.gag(Gag::Mord) { let lutte = lisse((q - MORD) / 0.2); let part = (q - TIRE).max(0.0); return Some((ox, part, -part * part * 30.0 + lutte * (m.t * 13.0).sin() * 2.6, lutte * (m.t * 9.0).sin() * 2.4 + (part * 5.0).sin() * 3.0, lutte * (m.t * 17.0).sin() * 0.3)); }
    let part = (t - 6.4).max(0.0); Some((ox, part, -part * part * 26.0, (part * 5.0).sin() * 3.0, (part * 9.0).sin() * 0.45))
}
/// Elle arrive, elle mord, puis il démarre.
const MORD: f32 = 1.1; const TIRE: f32 = 3.0;
/// Le bec dans les étoiles, impossible de lâcher : elle part avec.
pub fn mordue(m: &Monde) -> Option<Vec2> {
    let q = m.gag(Gag::Mord)?; let (ox, part, dx, dy, b) = nage(m)?;
    let queue = vec2(ox + dx + 18.0, 60.0 + dy) + Vec2::from_angle(b).rotate(vec2(13.0, 1.0)); let k = lisse(q / MORD);
    // Elle bat des ailes en arrière de toutes ses forces, puis elle flotte derrière lui comme un drapeau.
    let recule = if part > 0.0 { 1.0 + (m.t * 15.0).sin() * 0.6 } else { (m.t * 21.0).sin() * 1.1 }; let but = queue + vec2(8.6 + recule * lisse((q - MORD) / 0.1), 0.8);
    Some(vec2(PERCHOIR.0, PERCHOIR.1).lerp(but, k) - vec2(0.0, 14.0 * (k * 3.1416).sin()))
}
/// La constellation du poisson. Elle n'est sur aucune carte : au bout de six secondes, elle s'en va.
pub fn constellation(m: &Monde) {
    let Some(t) = m.effet(Effet::Constellation) else { return }; let Some((ox, part, dx, dy, b)) = nage(m) else { return };
    let p: Vec<Vec2> = [(-34.0, 0.0), (-20.0, -11.0), (0.0, -14.0), (18.0, -5.0), (34.0, -14.0), (31.0, 1.0), (35.0, 13.0), (18.0, 5.0), (0.0, 12.0), (-20.0, 10.0)].iter().map(|&(x, y)| { let q = if x > 20.0 { vec2(18.0, 0.0) + Vec2::from_angle(b).rotate(vec2(x - 18.0, y)) } else { vec2(x, y) }; vec2(ox + dx, 60.0 + dy) + q }).collect();
    let fin = if m.gag(Gag::Mord).is_some() { 1.0 } else { 1.0 - lisse((part - 2.2) / 0.8) }; let n = p.len();
    // Son doigt relie les étoiles, une par une.
    for i in 0..n { let k = lisse((t - 0.5 - i as f32 * 0.28) / 0.28); if k > 0.0 { let (a, c) = (p[i], p[(i + 1) % n]); trait_(a, a.lerp(c, k), 0.8, alpha(hex(0xcfe0ff), 0.7 * fin)); } }
    for (i, q) in p.iter().enumerate() { let k = lisse((t - i as f32 * 0.05) / 0.4); eclat(q.x, q.y, (4.0 + (m.t * 3.0 + i as f32).sin()) * k, alpha(hex(0xffffff), fin)); lueur(q.x, q.y, 6.0, 6.0, hex(0xbfd4ff), 0.5 * k * fin); }
    // Elle a mordu dedans : ça fait des étincelles.
    if let Some(q) = m.gag(Gag::Mord).filter(|q| *q > MORD) { let o = vec2(ox + dx + 31.0, 61.0 + dy); for i in 0..10 { let u = (q * 1.7 + hasard(i)).fract(); let d = Vec2::from_angle(i as f32 * 0.628 + 0.3) * (3.0 + 13.0 * u) + vec2(0.0, 12.0 * u * u); eclat(o.x + d.x, o.y + d.y, 2.6 * (1.0 - u), hex(if i % 2 == 0 { 0xffe48a } else { 0xffffff })); } }
    if t > 3.6 { let clin = (4.9..5.3).contains(&t) || m.gag(Gag::Mord).is_some_and(|q| (MORD..TIRE).contains(&q) && (q * 7.0).fract() < 0.5); let o = vec2(ox - 22.0 + dx, 58.0 + dy); if clin { ligne(o.x - 2.0, o.y, o.x + 2.0, o.y, 0.9, alpha(WHITE, fin)); } else { eclat(o.x, o.y, 3.4, alpha(hex(0xffe48a), fin)); } }
}
