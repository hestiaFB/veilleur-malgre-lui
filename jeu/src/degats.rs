//! Les pannes et les réparations : ce qui casse autrement, et ce qu'il en fait. Un gag par fonction, ou par bloc.
use crate::decor::{tour, Vue};
use crate::gags::passage;
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

// ------------------------------------------------------------------ Ce que le phare en pense

/// Ce que la panne ajoute à sa pente : les coups des canetons, le bras de fer, ou un coup d'épaule de trop.
pub fn penche(m: &Monde) -> f32 {
    let a = m.gag(Gag::Canetons).map_or(0.0, |q| { let coups: f32 = (0..4).map(|i| lisse((q - choc(i)) / 0.12)).sum(); 0.05 * coups * (1.0 - lisse((q - 9.4) / 1.4)) });
    let b = m.gag(Gag::BrasDeFer).map_or(0.0, |q| passage(q, 7.0) * (0.15 * (q * 1.9).sin() + 0.02 * (m.t * 21.0).sin()));
    let c = m.gag(Gag::PencheTrop).map_or(0.0, |q| -0.34 * lisse(q / 0.5) * (1.0 - lisse((q - 3.0) / 0.9)) + 0.01 * (m.t * 17.0).sin() * passage(q, 4.0));
    a + b + c
}
/// Sous le parapluie gonflé, le phare quitte le sol.
pub fn souleve(m: &Monde) -> f32 { m.gag(Gag::Souleve).map_or(0.0, |q| -52.0 * passage_long(q, 6.4) + if q > 0.8 && q < 5.8 { (m.t * 2.6).sin() * 4.0 } else { 0.0 }) }
fn passage_long(q: f32, d: f32) -> f32 { lisse(q / 1.1) * (1.0 - lisse((q - d + 0.8) / 0.8)) }
/// Il s'accroche en bas, et il monte avec.
pub fn accroche(m: &Monde) -> Option<(f32, f32)> { m.gag(Gag::Souleve)?; let dy = souleve(m); Some((PHARE_X - 6.0 + (m.t * 1.9).sin() * 1.6, (GALERIE_Y + 113.0 + dy + 43.0).min(sol(PHARE_X)))) }
/// La mouette fait tourner le phare. L'angle, tout autour de lui.
pub fn tourne(m: &Monde) -> Option<f32> { m.gag(Gag::Tourne).map(|q| q * 2.4 * lisse(q / 0.8)) }
/// Où tombe une fenêtre quand il tourne : son décalage, et sa largeur.
pub fn facade(m: &Monde, y: f32, depart: f32) -> Option<(f32, f32)> { let Some(a) = tourne(m) else { return Some((0.0, 1.0)) }; let a = a + depart; (a.cos() > 0.08).then(|| (a.sin() * tour(y) * 0.92, a.cos())) }
/// Le coup de pied a rallumé la lampe, et éteint tout le reste.
pub fn noir_partout(m: &Monde) -> f32 { m.gag(Gag::NoirPartout).map_or(0.0, |q| passage(q, 60.0).min(1.0)) }
/// Ma lampe, et celle d'en face : la conversation, ou les étincelles d'un éternuement.
pub fn ma_lampe(m: &Monde) -> Option<f32> {
    if m.gag(Gag::Reponse).is_some() { return Some(if tour_de_parole(m) == 0 { 1.0 } else { 0.1 }); }
    m.gag(Gag::Etincelles).map(|q| if (q * 14.0).sin() > 0.0 { 1.0 } else { 0.1 })
}
fn tour_de_parole(m: &Monde) -> usize { let q = (m.gag(Gag::Reponse).unwrap_or(0.0) / 2.8).fract(); if q < 0.36 { 0 } else if (0.5..0.86).contains(&q) { 1 } else { 2 } }
pub fn sa_lampe(m: &Monde) -> Option<bool> { m.gag(Gag::Reponse).map(|_| tour_de_parole(m) == 1) }
/// La corne de brume couche tout ce qui dépasse.
pub fn corne(m: &Monde) -> f32 { m.gag(Gag::Corne).map_or(0.0, |q| passage(q, 2.4)) }
/// Quelqu'un frappe, derrière les planches.
pub fn frappe(m: &Monde) -> f32 { m.gag(Gag::Frappe).map_or(0.0, |q| { let k = (q * 1.1).fract(); if k < 0.5 { (k * 44.0).sin().max(0.0) } else { 0.0 } }) }
/// Le parapluie s'est refermé sur elle.
pub fn avalee(m: &Monde) -> bool { m.gag(Gag::ParapluieFerme).is_some_and(|q| q > 0.12) }

// ------------------------------------------------------------------ Chez les autres, dans leur repère

/// La baleine a le nez rouge, et une goutte au bout.
pub fn enrhumee(m: &Monde, l: &Lumiere) {
    let Some(q) = m.gag(Gag::Enrhume) else { return }; let b = 1.0 + 0.12 * (m.t * 5.0).sin();
    rond(-31.0, 5.0, 4.0 * b, l.c(0xf0503c)); ovale(-32.4, 3.6, 1.2, 0.9, l.c(0xffb4a0)); let g = (q * 0.7).fract(); ovale(-32.0, 9.0 + g * 5.0, 1.3 + g * 0.5, 1.8 + g, l.c(0xc4ecfa));
    trait_(vec2(-22.6, 1.4), vec2(-17.4, 2.8), 1.0, l.o(0x40587c));
}
/// Le parapluie refermé, avec quelqu'un dedans.
pub fn parapluie_ferme(m: &Monde, l: &Lumiere) -> bool {
    let Some(q) = m.gag(Gag::ParapluieFerme) else { return false }; let b = (m.t * 24.0).sin() * 0.07 * passage(q - 0.3, 3.4); ligne(0.0, -17.0, 0.0, -44.0, 0.8, l.o(0x59606e));
    avec(en(0.0, -18.0) * rot(b), || {
        let g = 1.0 + 0.1 * (m.t * 19.0).sin() * passage(q - 0.3, 3.4);
        for s in [-1.0, 1.0] { let p = (m.t * 21.0 + s).sin(); trait_(vec2(s * 2.0, -2.0), vec2(s * 3.4 + p, 4.6), 0.8, l.c(0xf7a03c)); trait_(vec2(s * 3.4 + p, 4.6), vec2(s * 3.4 + p + 2.0, 4.6), 0.9, l.c(0xf7a03c)); }
        forme(&[vec2(-5.4 * g, -1.0), vec2(-6.4 * g, -9.0), vec2(-3.4, -17.0), vec2(0.0, -26.0), vec2(3.4, -17.0), vec2(6.4 * g, -9.0), vec2(5.4 * g, -1.0)], l.c(0x6ca4d0)); forme(&[vec2(1.0, -1.0), vec2(2.0, -10.0), vec2(0.0, -26.0), vec2(3.4, -17.0), vec2(6.4 * g, -9.0), vec2(5.4 * g, -1.0)], l.o(0x5a90bc));
        for i in 0..4 { let x = -5.0 + i as f32 * 3.0; trace_dent(l, x * g); } poly(&[vec2(5.0, -8.0), vec2(12.0, -6.6 + b * 20.0), vec2(5.0, -5.4)], l.c(0xf7a03c));
    });
    true
}
fn trace_dent(l: &Lumiere, x: f32) { poly(&[vec2(x, -1.6), vec2(x + 3.0, -1.6), vec2(x + 1.5, 1.4)], l.c(0x9cc8e8)); }

// ------------------------------------------------------------------ Dans le repère du phare : la galerie à l'origine

pub fn sur_le_phare(m: &Monde, l: &Lumiere) {
    let t = m.t;
    // L'encre lui a fait une moustache. Elle est très réussie.
    if let Some(q) = m.gag(Gag::MoustachePhare) {
        let k = lisse(q / 0.35) * (1.0 - lisse((q - 24.0) / 3.0)); let c = l.c(0x2c2048);
        for s in [-1.0, 1.0] { let v: Vec<(Vec2, f32)> = (0..=20).map(|i| { let u = i as f32 / 20.0; (vec2(s * u * 23.0 * k, 24.0 + 5.4 * (u * 3.1).sin() - 7.0 * u * u * u), (6.6 * (1.0 - u).powf(0.6) + 0.6) * k) }).collect(); ruban(&v, c); }
        for i in 0..4 { let x = -8.0 + i as f32 * 5.2; let h = (q * 1.4 * (0.6 + hasard(i))).min(7.0 + 5.0 * hasard(i + 4)); trait_(vec2(x, 27.0), vec2(x, 27.0 + h * k), 1.5 * k, c); rond(x, 27.0 + h * k, 1.1 * k, c); }
    }
    // Son manteau, cloué par la manche.
    if let Some(q) = m.gag(Gag::ManteauCloue) {
        let k = lisse(q / 0.2); let b = |u: f32| (t * 3.4 + u * 3.0).sin() * 2.2 * u + 3.0 * u * (0.3 + m.air.vent); let o = vec2(-10.0, -18.0);
        let bord = |u: f32, w: f32| vec2(o.x + w + b(u), o.y + 1.0 + u * 21.0 * k); let v: Vec<Vec2> = (0..=6).map(|i| { let u = i as f32 / 6.0; bord(u, -2.6 - 4.4 * u) }).chain((0..=6).rev().map(|i| { let u = i as f32 / 6.0; bord(u, 2.6 + 3.4 * u) })).collect(); poly(&v, l.c(0xf4b83c));
        for u in [0.3, 0.52, 0.74] { let p = bord(u, 0.2); rond(p.x, p.y, 0.7, l.o(0x8a6030)); } courbe(bord(0.16, 2.6), bord(0.4, 8.6), bord(0.62, 8.0), 3.0, 2.4, l.o(0xe0a430)); trait_(o, o + vec2(4.0, -2.0), 2.8, l.c(0xf4b83c)); rond(o.x + 3.6, o.y - 1.8, 1.2, l.o(0x59606e)); rond(o.x + 3.3, o.y - 2.1, 0.5, WHITE);
    }
    if let Some(q) = m.gag(Gag::Souleve) { let k = passage(q, 6.2); for i in 0..5 { let u = (t * 1.6 + i as f32 * 0.2).fract(); let x = -10.0 + i as f32 * 5.0; ligne(x, 122.0 + u * 26.0, x, 130.0 + u * 26.0, 0.9, alpha(l.c(0xffffff), 0.7 * k * (1.0 - u))); } }
}

// ------------------------------------------------------------------ Sur l'île

/// Une fiente, bien visible.
fn goutte(l: &Lumiere, p: Vec2) { ovale(p.x + 0.4, p.y + 0.5, 3.0, 4.0, l.o(0x9aa4b4)); ovale(p.x, p.y, 2.7, 3.7, l.c(0xffffff)); rond(p.x + 0.4, p.y + 1.0, 0.8, l.o(0x7a8494)); }
/// Quand chaque caneton touche le phare.
fn choc(i: i32) -> f32 { 1.9 + i as f32 * 1.5 }

pub fn sur_l_ile(m: &Monde, l: &Lumiere) {
    let t = m.t; let h = &m.heros; let f = if h.gauche { -1.0 } else { 1.0 }; let tete = vec2(h.x + f * 1.0, h.y - 39.0);
    let place = |o: Objet| m.objets.get(&o).map(|a| vec2(a.x, a.y));
    // Elle tire : sur la lampe, sur lui, ou sur elle-même.
    if let Some(q) = m.gag(Gag::Tir) { let k = (q / 0.4).min(1.0); if k < 1.0 { goutte(l, vec2(304.0, 48.0 + 34.0 * k * k)); } }
    if let Some(q) = m.gag(Gag::TirRate) {
        let k = (q / 0.75).min(1.0); if k < 1.0 { goutte(l, vec2(304.0, 48.0).lerp(tete, k) + vec2(0.0, -24.0 * (k * 3.1416).sin())); }
        else { let c = (q - 0.75).min(3.0); for (dx, w, long) in [(-4.4, 2.2, 5.0), (-1.4, 2.6, 8.0), (2.2, 2.4, 4.0), (4.8, 1.8, 7.0)] { trait_(tete + vec2(dx, 1.0), tete + vec2(dx, 2.0 + (c * 4.0).min(long)), w, l.c(0xffffff)); } ovale(tete.x, tete.y, 6.4, 2.9, l.c(0xffffff)); ovale(tete.x + 0.8, tete.y - 0.8, 1.3, 0.8, l.o(0x7a8494)); if c < 0.3 { for i in 0..9 { let u = Vec2::from_angle(-3.0 + i as f32 * 0.35); rond(tete.x + u.x * c * 50.0, tete.y + u.y * c * 50.0, 1.3, l.c(0xffffff)); } } }
    }
    if let Some(q) = m.gag(Gag::TirRetour) { if let Some(g) = place(Objet::Goeland) {
        let k = q / 1.1; let bas = vec2(306.0, 72.0); let p = if k < 0.35 { vec2(304.0, 50.0).lerp(bas, k / 0.35) } else { bas.lerp(g, lisse((k - 0.35) / 0.65)) + vec2(24.0 * ((k - 0.35) / 0.65 * 3.1416).sin(), 0.0) };
        if k < 1.0 { goutte(l, p); } else if q < 3.6 { let s = g + vec2(0.0, 0.0); for (x, y, r) in [(5.0, -5.0, 3.4), (8.6, -3.0, 2.0), (2.0, -3.0, 2.4), (4.0, -8.4, 2.0)] { ovale(s.x + x, s.y + y, r + 0.7, r * 0.9 + 0.7, l.o(0x8a94a8)); } for (x, y, r) in [(5.0, -5.0, 3.4), (8.6, -3.0, 2.0), (2.0, -3.0, 2.4), (4.0, -8.4, 2.0)] { ovale(s.x + x, s.y + y, r, r * 0.9, l.c(0xf4f6f0)); } for (x, h) in [(3.0, 4.0), (6.4, 6.0)] { trait_(s + vec2(x, -3.0), s + vec2(x, -3.0 + h * lisse(q - 1.1)), 1.4, l.c(0xf4f6f0)); } }
    } }
    // Elle souffle sur sa patte, comme sur un canon.
    if let Some(q) = m.gag(Gag::Fumette) { if let Some(g) = place(Objet::Goeland) { let k = passage(q, 2.0); for i in 0..5 { let u = (q * 0.9 + i as f32 / 5.0).fract(); let s = if m.heros.x < g.x { -1.0 } else { 1.0 }; rond(g.x + s * (9.0 + u * 7.0), g.y - 1.0 - u * 15.0 + (u * 7.0 + i as f32).sin(), 1.0 + u * 2.8, alpha(l.c(0xd8dce8), 0.85 * k * (1.0 - u))); } } }
    // La corne : on la voit.
    if m.gag(Gag::Corne).is_some() { let n = place(Objet::Navire).unwrap_or(vec2(20.0, 150.0)); {
        let k = corne(m); let o = n + vec2(8.0, -26.0); for i in 0..6 { let u = (t * 1.1 + i as f32 / 6.0).fract(); let r = 10.0 + u * 330.0; let v: Vec<(Vec2, f32)> = (0..=18).map(|j| { let a = -0.42 + 0.9 * j as f32 / 18.0; (o + Vec2::from_angle(a) * r, 2.6 * (1.0 - 0.6 * u)) }).collect(); ruban(&v, alpha(l.c(0xffffff), 0.75 * k * (1.0 - u))); }
        for i in 0..9 { let u = (t * 2.6 + hasard(i)).fract(); let y = 132.0 + hasard(i + 9) * 68.0; let x = 110.0 + u * 250.0; ligne(x, y, x + 26.0, y + 1.0, 0.9, alpha(l.c(0xffffff), 0.6 * k * (u * 3.1416).sin())); }
        lueur(PHARE_X, GALERIE_Y - 8.0, 34.0, 34.0, hex(0xfff0a0), 0.6 * k * (0.5 + 0.5 * (t * 50.0).sin()));
    } }
    if m.gag(Gag::CrabePhare).is_some() { if let Some(c) = place(Objet::Crabe) { if (t * 2.6).fract() < 0.5 { let o = c - vec2(0.0, 5.0); lueur(o.x, o.y, 46.0, 40.0, hex(0xffeb90), 0.95); for s in [-1.0, 1.0] { poly(&[o + vec2(0.0, -1.0), o + vec2(s * 58.0, -9.0), o + vec2(s * 58.0, 9.0), o + vec2(0.0, 1.0)], P::H(o.x, alpha(hex(0xfff0a8), 0.85), o.x + s * 58.0, alpha(hex(0xfff0a8), 0.0))); } } for i in 0..4 { let a = t * 9.0 + i as f32 * 1.7; let u = Vec2::from_angle(a); trait_(c + u * 6.0 - vec2(0.0, 5.0), c + u * 9.6 - vec2(0.0, 5.0), 0.7, hex(0xfff6b0)); } } }
    if m.gag(Gag::BoutCable).is_some() { if let Some(c) = place(Objet::Crabe) { let o = c + vec2(-6.0, -9.0); courbe(o, o + vec2(-5.0, -6.0), o + vec2(-12.0, -2.0 + (t * 5.0).sin()), 1.8, 1.8, l.o(0x2c2838)); rond(o.x - 12.0, o.y - 2.0 + (t * 5.0).sin(), 1.2, l.c(0xd8884c)); if (t * 7.0).sin() > 0.4 { eclat(o.x - 13.0, o.y - 2.0, 4.0, hex(0xfff6b0)); } } }
    // Une petite pluie, rien que pour lui.
    if let Some(q) = m.gag(Gag::PluiePerso) { if let Some(n) = place(Objet::NuagePerso) { let k = lisse(q / 0.4); for i in 0..24 { let u = (t * 1.9 + hasard(i)).fract(); let x = n.x - 14.0 + hasard(i + 30) * 28.0; let y0 = n.y + 6.0; let y = y0 + u * (sol(x) - y0); ligne(x, y, x - 0.4, y + 5.0, 1.0, alpha(l.c(0xc4e8fa), 0.95 * k)); } for i in 0..5 { let u = (t * 2.4 + hasard(i + 60)).fract(); let x = n.x - 14.0 + hasard(i + 70) * 28.0; ovale(x, sol(x) + 1.0, 3.4 * u, 0.9 * u, alpha(l.c(0xf0faff), 1.0 - u)); } } }
    // L'éternuement gèle en l'air, puis tout tombe.
    if let Some(q) = m.gag(Gag::EternueGele) {
        let p = |u: f32| vec2(408.0 - 158.0 * u, 184.0 - 96.0 * (u * 2.6).sin().max(0.0) + 4.0 * u);
        for i in 0..22 { let u = i as f32 / 21.0; if q < u * 0.5 { continue; } let tombe = (q - 1.7 - hasard(i) * 0.35).max(0.0); let o = p(u); let bas = if o.x > 372.0 { 226.0 } else { sol(o.x) }; let y = (o.y + 260.0 * tombe * tombe).min(bas); let pose = y >= bas; let fin = 1.0 - lisse((q - 4.6) / 0.8); let w = 2.6 + 2.0 * hasard(i + 5); let long = (8.0 + 9.0 * hasard(i + 9)) * fin; let c = l.c(0xd4f0fc);
            if pose && i % 3 == 0 { avec(en(o.x, y) * rot(1.4), || poly(&[vec2(-w, -long * 0.5), vec2(w, -long * 0.5), vec2(0.0, long)], c)); } else { let y = if pose { y - long * 0.8 } else { y }; poly(&[vec2(o.x - w, y - 3.0), vec2(o.x + w, y - 3.0), vec2(o.x, y + long)], c); ligne(o.x - w * 0.3, y - 2.0, o.x - 0.2, y + long * 0.6, 0.7, l.c(0xffffff)); rond(o.x, y - 3.4, w * 0.9, c); }
            if !pose && (t * 0.9 + hasard(i + 20)).fract() < 0.2 { eclat(o.x, y, 3.0, WHITE); } }
    }
    // Ils suivent leur mère. Chacun donne son coup.
    if let Some(q) = m.gag(Gag::Canetons) { for i in (0..4).rev() {
        let c = choc(i); let x = if q < c { 326.0 + (c - q) * 74.0 } else { 326.0 + (q - c) * 60.0 }; if x > 520.0 { continue; } let y = 209.0 + (t * 3.0 + i as f32).sin() * 0.8; let g = if q < c { 0.0 } else { -0.3 * passage(q - c, 0.6) };
        avec(en(x, y) * rot(g) * ech(if q < c + 0.4 { 0.27 } else { -0.27 }, 0.27), || crate::visiteurs::canard_nu(m, l)); if (0.0..0.35).contains(&(q - c)) { eclat(309.0, 190.0, 11.0 * (1.0 - (q - c) / 0.35), WHITE); }
    } }
    // Un papillon a choisi son nez.
    if let Some(q) = m.gag(Gag::PapillonNez) {
        let nez = vec2(h.x + f * 7.4, h.y - 32.6); let k = lisse(q / 1.7); let part = ((q - 6.4) / 1.2).clamp(0.0, 1.0); let p = vec2(300.0, 88.0).lerp(nez, k) + vec2((q * 5.0).sin() * 9.0, (q * 7.0).cos() * 7.0) * (1.0 - k) + vec2(60.0 * part, -70.0 * part);
        let bat = if k < 1.0 || part > 0.0 { (t * 22.0).sin() } else { 0.55 + 0.4 * (t * 1.6).sin() };
        for s in [-1.0, 1.0] { avec(en(p.x, p.y) * rot(s * 0.25), || { ovale(s * 2.7 * bat.abs().max(0.25), -1.8, 2.7 * bat.abs().max(0.25), 2.9, l.pres(0.4).c(0xe8c898)); ovale(s * 2.4 * bat.abs().max(0.25), 1.2, 1.9 * bat.abs().max(0.25), 2.0, l.pres(0.4).c(0xd0a068)); rond(s * 2.8 * bat.abs().max(0.25), -2.0, 0.8, l.o(0x6a4438)); }); } ovale(p.x, p.y, 0.9, 2.5, l.o(0x5c4038)); for s in [-1.0, 1.0] { courbe(p - vec2(0.0, 2.0), p + vec2(s * 1.0, -4.0), p + vec2(s * 2.2, -4.8), 0.35, 0.35, l.o(0x5c4038)); }
    }
    // Sa moustache a pris le jus : elle s'ouvre comme un parapluie.
    if let Some(q) = m.gag(Gag::BrosseParapluie) {
        let k = passage(q, 7.0); let o = tete - vec2(0.0, 2.0); let r = 24.0 * k; if r > 1.0 { for i in 0..31 { let a = -3.3 + i as f32 * 0.118; let u = Vec2::from_angle(a); courbe(o + vec2(0.0, 7.0), o + u * r * 0.6, o + u * (r + (i % 3) as f32 * 1.8) + vec2(0.0, 3.0), 2.6, 0.9, if i % 2 == 0 { l.c(0x8a6656) } else { l.o(0x9a7464) }); }
            for i in 0..16 { let u = (t * 1.5 + hasard(i)).fract(); let a = -2.9 + hasard(i + 9) * 2.7; let b = o + Vec2::from_angle(a) * (r + 3.0); let s = if a < -1.57 { -1.0 } else { 1.0 }; let p = b + vec2(s * 11.0 * u, -8.0 * (u * 3.1416).sin() + 6.0 * u); ovale(p.x, p.y, 0.9, 1.1, alpha(l.c(0xe4f8ff), 1.0 - u)); } }
    }
    // Il éternue des étincelles.
    if let Some(q) = m.gag(Gag::Etincelles) { let o = vec2(h.x + f * 8.0, h.y - 30.0); for i in 0..18 { let u = q / (0.45 + 0.5 * hasard(i)); if u >= 1.0 { continue; } let a = (hasard(i + 9) - 0.5) * 1.3; let d = vec2(f * a.cos(), a.sin()) * (12.0 + 34.0 * hasard(i + 20)) * u + vec2(0.0, 16.0 * u * u); trait_(o + d * 0.78, o + d, 1.5 * (1.0 - u), hex([0xfff6c0, 0xffd050, 0xff9a3c][i as usize % 3])); } lueur(o.x + f * 8.0, o.y, 44.0, 44.0, hex(0xffe080), 0.9 * (1.0 - lisse(q / 0.5))); }
    // Il frotte avec ce qu'il a.
    if let Some(q) = m.gag(Gag::FrotteMoustache) {
        let k = passage(q, 4.0); let o = vec2(h.x + f * 5.6, h.y - 30.6); let b = (t * 8.0).sin(); for s in [-1.0, 1.0] { let e = o + vec2(f * 6.0 + b * 1.4, s * 6.0 + b * 3.4) * k; courbe(o, o + vec2(f * 4.6, s * 1.4) * k, e, 3.4, 1.4, l.c(0x8a6656)); for d in 0..3 { let v = e + vec2(-1.0 + d as f32, 0.0); ligne(v.x, v.y, v.x + f * 1.6, v.y + s * 1.6, 0.6, l.o(0x8a6656)); } }
        for i in 0..7 { let u = (t * 1.2 + i as f32 / 7.0).fract(); rond(o.x + f * (7.0 + 4.0 * hasard(i)) + u * 2.0, o.y - 7.0 + 14.0 * hasard(i + 5) - u * 9.0, 1.7 * (1.0 - 0.5 * u), alpha(l.c(0xeaf8ff), 0.9 * k * (1.0 - u))); }
    }
    // Le scotch : il en a partout, ou il en a trop mis.
    let c = vec2(328.0, 206.0);
    if m.gag(Gag::ScotchEtire).is_some() { let main = vec2(h.x + f * 3.0, h.y - 13.0); let d = (main - c).length(); let w = (150.0 / (d + 24.0)).clamp(1.0, 5.0); let b = (t * 31.0).sin() * (d / 90.0).min(1.0); courbe(c, (c + main) * 0.5 + vec2(0.0, b * 2.4), main, w, w, l.c(0xe8604c)); courbe(c, (c + main) * 0.5 + vec2(0.0, b * 2.4), main, w * 0.3, w * 0.3, l.c(0xf8a898)); rond(main.x, main.y, 3.4, l.c(0xe8604c)); }
    if let Some(q) = m.gag(Gag::BouleScotch) { let r = 13.0 * lisse(q / 3.6) + 0.2; let o = vec2(328.0, 208.0 - r); ovale(328.0, 208.4, r * 0.8, 1.6, alpha(l.o(0x4c5040), 0.4)); rond(o.x, o.y, r, l.o(0xd8503c)); rond(o.x - r * 0.08, o.y - r * 0.08, r * 0.92, l.c(0xe8604c)); coupe(1e4, || for i in 0..5 { let a = i as f32 * 0.63 + 0.3; let u = Vec2::from_angle(a); let n = vec2(-u.y, u.x); courbe(o - u * r * 0.86, o + n * r * 0.5 * if i % 2 == 0 { 1.0 } else { -1.0 }, o + u * r * 0.86, r * 0.1, r * 0.1, l.c(0xf49080)); }); if q > 0.6 { trait_(o + vec2(r * 0.7, -r * 0.6), o + vec2(r + 3.0, -r - 1.0 + (t * 4.0).sin()), 2.0, l.c(0xf08070)); } }
    // Toc, toc.
    if m.gag(Gag::Frappe).is_some() { let k = frappe(m); if k > 0.3 { for i in 0..7 { let u = Vec2::from_angle(i as f32 * 0.9 - 0.3); trait_(vec2(303.0, 142.0) + u * 13.0, vec2(303.0, 142.0) + u * (13.0 + 6.0 * k), 1.3, l.c(0xfffdf4)); } } }
}

// ------------------------------------------------------------------ Derrière l'île

pub fn derriere(m: &Monde, l: &Lumiere, v: &Vue) {
    // Un mur de tôle. C'est tout ce qu'on voit du bateau.
    if let Some(q) = m.gag(Gag::Tole) {
        let long = 760.0; let x1 = v.x0 - 60.0 + (v.x1 - v.x0 + long + 120.0) * (q / 9.0); let x0 = x1 - long; let (haut, eau) = (v.y0 - 10.0, 214.0); let bas = v.y1.min(236.0);
        poly(&[vec2(x0, haut), vec2(x1 + 30.0, haut), vec2(x1, eau - 60.0), vec2(x1 - 16.0, bas), vec2(x0, bas)], P::V(haut, l.o(0x4a5a78), eau, l.o(0x34425c))); poly(&[vec2(x0, eau - 24.0), vec2(x1 - 6.0, eau - 24.0), vec2(x1 - 16.0, bas), vec2(x0, bas)], l.o(0xa84838)); rect(x0, eau - 28.0, long - 6.0, 4.0, l.o(0xd8d8d0));
        let mut x = x0 + 18.0; let mut i = 0; while x < x1 - 20.0 { if x > v.x0 - 20.0 && x < v.x1 + 20.0 { ligne(x, haut, x, eau - 28.0, 0.8, alpha(l.o(0x202c44), 0.7)); for j in 0..13 { rond(x + 3.0, 4.0 + j as f32 * 14.0, 0.9, alpha(l.c(0x7a8cac), 0.8)); } if i % 3 == 1 { rond(x + 20.0, 74.0, 7.0, l.o(0x26324a)); rond(x + 20.0, 74.0, 5.2, hex(0xffe49a)); lueur(x + 20.0, 74.0, 24.0, 24.0, hex(0xffe49a), 0.4); } if i % 5 == 3 { trait_(vec2(x + 6.0, 130.0), vec2(x + 6.0, 152.0), 2.4, alpha(l.o(0x9a5a44), 0.6)); } } x += 42.0; i += 1; }
        for i in 0..6 { crate::decor::chiffres(12 - i * 2, x1 - 62.0, 120.0 + i as f32 * 12.0, 6.0, |p, _| rond(p.x, p.y, 0.8, l.c(0xf4f4ec))); }
        crate::visiteurs::ecume(m, l, x1 - 14.0, bas - 4.0, 60.0);
    }
    // Le toit fait le tour de l'horizon.
    if let Some(q) = m.gag(Gag::ToitHorizon) { let k = q / 3.6; let x = v.x0 - 20.0 + (v.x1 - v.x0 + 40.0) * k; let y = 128.0 - 22.0 * (k * 3.1416).sin() + (t(m) * 4.0).sin() * 2.0; avec(en(x, y) * rot(t(m) * 5.0) * ech(0.42, 0.42) * en(0.0, 22.0), || crate::decor::dome(l, m.phare.toit_perdu)); for i in 0..3 { ligne(x - 9.0 - i as f32 * 8.0, y - 2.0 + i as f32 * 2.0, x - 15.0 - i as f32 * 9.0, y - 2.0 + i as f32 * 2.0, 0.7, alpha(l.c(0xffffff), 0.7)); } }
    // Sa moustache, en grand, dans le ciel.
    if let Some(q) = m.gag(Gag::MoustacheCiel) {
        let fin = 1.0 - lisse((q - 5.2) / 1.4); for s in [-1.0, 1.0] { for i in 0..24 { for j in 0..3 {
            let u = (i as f32 + 0.5) / 24.0; let w = 11.0 * (1.0 - u).powf(0.6); let p = vec2(190.0 + s * (5.0 + u * 92.0), 62.0 + 17.0 * (u * 3.1).sin() - 34.0 * u * u * u + (j as f32 - 1.0) * w); let q = q - 0.2 - u * 0.9 - 0.15 * hasard(i * 3 + j); if q < 0.0 { continue; } let b = lisse(q / 0.15); let sc = 0.65 + 0.35 * (t(m) * 9.0 + (i * 5 + j) as f32).sin(); let c = hex([0xffd870, 0xffb040, 0xfff0b8][j as usize]); let chute = 10.0 * (1.0 - fin);
            lueur(p.x, p.y + chute, 13.0 * b, 13.0 * b, c, 0.6 * fin * sc); eclat(p.x, p.y + chute, 4.6 * b * sc, alpha(c, fin)); if q < 0.4 { let r = q / 0.4; for a in 0..5 { let d = Vec2::from_angle(a as f32 * 1.256 + i as f32); trait_(p + d * 9.0 * r, p + d * 13.0 * r, 0.9, alpha(c, 1.0 - r)); } }
        } } }
    }
}
fn t(m: &Monde) -> f32 { m.t }

// ------------------------------------------------------------------ Tout près de nous

pub fn devant(m: &Monde, l: &Lumiere, v: &Vue) {
    if let Some(q) = m.gag(Gag::VoileGeante) { voile(m, l, q); }
    // La photo de groupe : elle est passée juste devant.
    if let Some(q) = m.gag(Gag::MouettePhoto) {
        let k = passage(q, 4.6); let x = (v.x0 + v.x1) * 0.5 - 14.0;
        avec(en(x, 106.0 + 60.0 * (1.0 - k)) * rot(-0.07 + 0.3 * (1.0 - k)) * ech(k, k), || {
            arrondi(-59.0, -59.0, 122.0, 130.0, 2.0, alpha(hex(0x1c1828), 0.3)); arrondi(-61.0, -62.0, 122.0, 130.0, 2.0, hex(0xfffdf6)); rect(-54.0, -55.0, 108.0, 98.0, P::V(-55.0, hex(0x2c3458), 43.0, hex(0x5a5c84)));
            coupe(1e4, || {
                // De lui, on voit la casquette et une main.
                trace("M18 -32C18 -46 46 -46 47 -30L52 -27L18 -26Z", hex(0x4f78a8)); rect(18.0, -29.0, 30.0, 4.0, hex(0x2c4468)); trait_(vec2(49.0, 34.0), vec2(48.0, 6.0), 6.0, hex(0xf4b83c)); rond(48.0, 2.0, 4.6, hex(0xf4ccb0));
                poly(&[vec2(-42.0, 43.0), vec2(-38.0, 12.0), vec2(26.0, 12.0), vec2(36.0, 43.0)], hex(0xf4f6f8)); rond(-6.0, -6.0, 33.0, hex(0xffffff)); poly(&[vec2(-38.0, -4.0), vec2(28.0, -4.0), vec2(30.0, 43.0), vec2(-40.0, 43.0)], hex(0xffffff));
                for (x, r) in [(-20.0, 7.4), (8.0, 9.0)] { rond(x, -12.0, r, hex(0x2a2436)); rond(x - r * 0.3, -12.0 - r * 0.35, r * 0.36, WHITE); } forme(&[vec2(-17.0, 0.0), vec2(-6.0, -6.0), vec2(6.0, 0.0), vec2(4.0, 16.0), vec2(-6.0, 28.0), vec2(-16.0, 16.0)], hex(0xf7a03c)); trait_(vec2(-15.0, 10.0), vec2(4.0, 10.0), 1.4, hex(0xc87828));
            });
            poly(&[vec2(-54.0, -55.0), vec2(-10.0, -55.0), vec2(-46.0, 43.0), vec2(-54.0, 43.0)], alpha(WHITE, 0.14));
        });
    }
}
/// Le parachute s'ouvre. Un peu tard, et sur toute l'île.
fn voile(m: &Monde, l: &Lumiere, q: f32) {
    let t = m.t; let h = &m.heros; let tombe = lisse(q / 1.3); let part = lisse((q - 7.0) / 1.1);
    // Ce qu'il y a dessous dessine des bosses.
    let bosse = |x: f32, c: f32, w: f32, haut: f32| haut * (1.0 - ((x - c) / w).powi(2)).max(0.0).powf(0.7);
    let dessus = |x: f32| { let b = [bosse(x, 164.0, 36.0, 34.0), bosse(x, 340.0, 34.0, 44.0), bosse(x, 150.0, 40.0, 24.0), { let d = (x - PHARE_X).abs(); if d < 15.0 { 136.0 } else { 136.0 * (1.0 - (d - 15.0) / 46.0).max(0.0).powf(2.2) } }, bosse(x, 268.0, 18.0, 36.0), bosse(x, h.x, 19.0, 48.0 + 2.0 * (t * 9.0).sin()), bosse(x, 228.0, 74.0, 34.0), 8.0]; 206.0 - b.iter().map(|b| (b / 5.0).exp()).sum::<f32>().ln() * 5.0 };
    let (x0, x1) = (108.0, 372.0); let n = 88; let dx = 330.0 * part; let vole = -150.0 * (1.0 - tombe);
    let y = |x: f32, plat: f32| { let u = (x - x0) / (x1 - x0); let gonfle = 40.0 - 70.0 * (u * 3.1416).sin(); dessus(x) * (1.0 - plat) + (gonfle + (u * 14.0 + t * 5.0).sin() * 4.0) * plat };
    let plat = 1.0 - tombe; let bas = |x: f32| (224.0 + 3.0 * (x * 0.13).sin()) * (1.0 - plat) + (60.0 + (x * 0.09 + t * 4.0).sin() * 5.0) * plat;
    let w = (x1 - x0) / n as f32;
    for i in 0..n { let (a, b) = (x0 + i as f32 * w, x0 + (i + 1) as f32 * w + 0.3); let raye = (i / 8) % 2 == 0; let pli = 0.5 + 0.5 * (a * 0.31).sin(); let k = |c: u32| mix(l.c(c), l.o(c), 0.7 * pli); let c = if raye { k(0xe8604c) } else { k(0xfff3de) }; let f = |x: f32| vec2(x + dx, vole * 0.6); poly(&[f(a) + vec2(0.0, y(a, plat)), f(b) + vec2(0.0, y(b, plat)), f(b) + vec2(0.0, bas(b)), f(a) + vec2(0.0, bas(a))], c); }
    let bord: Vec<(Vec2, f32)> = (0..=n).map(|i| { let x = x0 + i as f32 * w; (vec2(x + dx, bas(x) + vole * 0.6), 2.2) }).collect(); ruban(&bord, l.o(0xc84a3c));
}
