//! La vague du paquebot : une vraie déferlante. Elle avale l'île, l'eau redescend par la falaise, et lui, il goutte.
use crate::decor::Vue;
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Le pied de la vague, et le temps qu'elle met à traverser l'écran.
const PIED: f32 = 240.0; const TRAVERSE: f32 = 4.0;
/// Le dos, du large jusqu'à la crête, puis le creux, de la lèvre jusqu'au pied : quatre points de Bézier chacun, plusieurs morceaux.
const DOS: [[(f32, f32); 4]; 2] = [[(-210.0, 14.0), (-140.0, 12.0), (-92.0, 0.0), (-62.0, -32.0)], [(-62.0, -32.0), (-40.0, -58.0), (-18.0, -88.0), (18.0, -90.0)]];
const LEVRE: [[(f32, f32); 4]; 1] = [[(18.0, -90.0), (46.0, -92.0), (66.0, -74.0), (66.0, -50.0)]];
const CREUX: [[(f32, f32); 4]; 3] = [[(66.0, -50.0), (58.0, -66.0), (46.0, -72.0), (33.0, -67.0)], [(33.0, -67.0), (13.0, -58.0), (8.0, -30.0), (24.0, -8.0)], [(24.0, -8.0), (38.0, 6.0), (66.0, 13.0), (112.0, 15.0)]];
fn sur(c: &[[(f32, f32); 4]], u: f32) -> Vec2 {
    let u = u.clamp(0.0, 0.9999) * c.len() as f32; let p = c[u as usize].map(|(x, y)| vec2(x, y)); let (k, n) = (u.fract(), 1.0 - u.fract());
    p[0] * n * n * n + p[1] * 3.0 * n * n * k + p[2] * 3.0 * n * k * k + p[3] * k * k * k
}
/// L'abscisse de la crête, `k` secondes après le départ.
fn crete(v: &Vue, k: f32) -> f32 { v.x0 - 110.0 + k * (v.x1 - v.x0 + 260.0) / TRAVERSE }
/// Depuis quand elle est passée en `x`.
fn passee(v: &Vue, k: f32, x: f32) -> f32 { k - (x + 110.0 - v.x0) * TRAVERSE / (v.x1 - v.x0 + 260.0) }

pub fn devant(m: &Monde, l: &Lumiere, v: &Vue) {
    if let Some(k) = m.effet(Effet::Vague) { ruissellement(m, l, v, k); let cx = crete(v, k); if cx < v.x1 + 230.0 { avec(en(cx, PIED), || lame(m, l)); choc(m, l, passee(v, k, PHARE_X - 62.0)); } }
    recrache(m, l);
}
fn lame(m: &Monde, l: &Lumiere) {
    let t = m.t; let (clair, blanc, ombre) = (mix(l.mer[0], l.c(0x8fe0dc), 0.5), l.c(0xffffff), l.o(0xb4d2e4));
    // Une corde qui ondule : le contour n'est jamais tout à fait le même.
    let vit = |p: Vec2, i: f32| p + vec2((t * 5.0 + i * 0.7).sin(), (t * 4.0 + i * 0.9).cos()) * 0.7;
    let mut c: Vec<Vec2> = (0..26).map(|i| sur(&DOS, i as f32 / 26.0)).collect(); c.extend((0..12).map(|i| sur(&LEVRE, i as f32 / 12.0))); c.extend((0..=30).map(|i| sur(&CREUX, i as f32 / 30.0)));
    c.push(vec2(112.0, 34.0)); c.push(vec2(-210.0, 34.0)); forme(&c.iter().enumerate().map(|(i, p)| vit(*p, i as f32)).collect::<Vec<_>>(), P::V(-90.0, clair, 18.0, l.mer[2]));
    // La paroi, plus sombre au creux, et la lumière qui traverse l'eau sous la crête.
    let bande = |a: f32, b: f32, u0: f32, u1: f32| -> Vec<Vec2> { let q = |u: f32, k: f32| sur(&DOS, 0.32 + 0.68 * u).lerp(sur(&CREUX[1..], 1.0 - u * 0.96), k); (0..=18).map(|i| q(u0 + (u1 - u0) * i as f32 / 18.0, a)).chain((0..=18).rev().map(|i| q(u0 + (u1 - u0) * i as f32 / 18.0, b))).collect() };
    forme(&bande(0.66, 1.0, 0.0, 1.0), P::V(-70.0, alpha(l.mer[2], 0.25), 10.0, alpha(l.mer[2], 0.75)));
    forme(&bande(0.2, 0.62, 0.5, 1.0), P::V(-88.0, alpha(mix(clair, WHITE, 0.55), 0.75), -30.0, alpha(clair, 0.0)));
    // L'eau monte le long de la paroi : des filets, jamais d'un seul trait.
    for j in 0..13 {
        let k = 0.06 + j as f32 * 0.075; let vif = 0.8 + 0.5 * hasard(j);
        let v: Vec<(Vec2, f32)> = (0..=26).map(|i| { let u = i as f32 / 26.0; let p = sur(&DOS, 0.32 + 0.68 * u).lerp(sur(&CREUX[1..], 1.0 - u * 0.96), k); let e = ((u * (9.0 + 4.0 * hasard(j + 5)) - t * 5.0 * vif + j as f32 * 1.7).sin() * 0.9 + 0.1).max(0.0) * (u * 3.1416).sin(); (p, 0.05 + 1.5 * e) }).collect();
        ruban(&v, alpha(if j % 3 == 1 { l.mer[2] } else { blanc }, if j % 3 == 1 { 0.35 } else { 0.42 }));
    }
    // La dentelle d'écume, sur le dos.
    for i in 0..26 { let u = (hasard(i) + t * 0.16).fract(); let p = sur(&DOS, 0.2 + 0.74 * u) + vec2(4.0 + 9.0 * hasard(i + 40), 3.0 + 13.0 * hasard(i + 50)); let r = 1.0 + 2.6 * hasard(i + 60); avec(en(p.x, p.y) * rot(-0.7 + 0.5 * u), || ovale(0.0, 0.0, r * 1.9, r * 0.7, alpha(blanc, 0.5 * (u * 3.1416).sin()))); }
    // La lèvre retombe en doigts, puis en gouttes.
    for i in 0..11 {
        let u = 0.34 + i as f32 * 0.064; let p = sur(&LEVRE, u) + vec2(-1.0, 2.0); let long = (7.0 + 13.0 * hasard(i)) * (0.75 + 0.25 * (t * 7.0 + i as f32 * 1.9).sin()); let b = p + vec2(3.0 + 4.0 * u, long);
        courbe(p, p.lerp(b, 0.5) + vec2(2.4, 0.0), b, 5.0, 1.0, if i % 2 == 0 { blanc } else { ombre }); rond(b.x, b.y, 1.3, blanc);
        let q = (t * 1.9 + hasard(i + 9)).fract(); let g = b + vec2(5.0 * q, 34.0 * q * q); rond(g.x, g.y, 1.4 * (1.0 - q * 0.5), alpha(blanc, 1.0 - q));
    }
    // L'écume de la crête, épaisse et bouillonnante : l'ombre d'abord, puis le blanc, par paquets inégaux.
    let bouillon = |passe: i32| for i in 0..54 {
        let u = i as f32 / 53.0; let p = if u < 0.45 { sur(&DOS, 0.62 + 0.38 * u / 0.45) } else { sur(&LEVRE, (u - 0.45) / 0.55) };
        let r = (1.2 + 6.4 * (u * 1.25).min(1.0) * (0.45 + 0.75 * hasard(i))) * (1.0 - 0.45 * ((u - 0.75) / 0.25).max(0.0)); let d = vec2((hasard(i + 70) - 0.5) * 9.0 + (t * 6.0 + i as f32).sin() * 0.8, (hasard(i + 90) - 0.62) * 8.0 + (t * 5.0 + i as f32 * 2.0).cos() * 0.8);
        if passe == 0 { rond(p.x + d.x + 1.2, p.y + d.y + 2.8, r, ombre); } else { rond(p.x + d.x, p.y + d.y, r * 0.94, blanc); }
    };
    bouillon(0); bouillon(1);
    // Les embruns, arrachés par la vitesse, restent en arrière.
    for i in 0..46 { let q = (t * (0.8 + 0.5 * hasard(i)) + hasard(i + 11)).fract(); let o = sur(&LEVRE, hasard(i + 21)) + vec2(0.0, -4.0); let g = o + vec2(-(30.0 + 60.0 * hasard(i + 31)) * q + 12.0 * q, -(18.0 + 26.0 * hasard(i + 41)) * q + 58.0 * q * q); rond(g.x, g.y, (0.7 + 1.5 * hasard(i + 51)) * (1.0 - 0.6 * q), alpha(blanc, 0.95 * (1.0 - q))); }
    // Le pied : l'eau blanche roule devant, et traîne derrière.
    for (passe, c) in [(0, ombre), (1, blanc)] { for i in 0..64 {
        let u = 0.3 + 0.7 * i as f32 / 63.0; let x = -170.0 + 300.0 * u; let gros = (0.2 + 0.8 * lisse((u - 0.3) / 0.3)) * (1.0 - lisse((u - 0.86) / 0.14) * 0.7); let saute = ((t * 9.0 + i as f32 * 2.3).sin() * 0.5 + 0.5) * 4.0 * gros;
        rond(x + (hasard(i + 13) - 0.5) * 9.0, 15.0 - saute - 5.0 * gros * hasard(i + 3) + if passe == 0 { 3.0 } else { 0.0 }, (2.4 + 4.8 * hasard(i + 23)) * gros, c);
    } }
    for i in 0..9 { let y = 11.0 + (i * 5 % 9) as f32 * 1.7; let x = -50.0 - i as f32 * 19.0 + (t * 3.0 + i as f32).sin() * 4.0; ruban(&(0..=8).map(|j| { let u = j as f32 / 8.0; (vec2(x - 34.0 + 68.0 * u, y + (u * 9.0 + t * 4.0 + i as f32).sin() * 0.9), 2.2 * (u * 3.1416).sin()) }).collect::<Vec<_>>(), alpha(blanc, 0.75 - 0.06 * i as f32)); }
}
/// Elle s'écrase contre le phare. `q` : depuis quand.
fn choc(m: &Monde, l: &Lumiere, q: f32) {
    if !(0.0..1.3).contains(&q) { return; } let k = q / 1.3; let blanc = l.c(0xffffff); let o = vec2(PHARE_X - 12.0, 196.0);
    // Une gerbe grimpe le long de la tour, jusqu'à la lampe.
    let h = 118.0 * (1.0 - (1.0 - (k * 1.7).min(1.0)).powi(2)) * (1.0 - 0.75 * lisse((k - 0.5) / 0.5));
    for i in 0..40 { let u = i as f32 / 39.0; let y = o.y - h * u; let w = 13.0 * (1.0 - u * 0.55) * (1.0 - 0.6 * k); rond(o.x + (hasard(i) - 0.62) * 2.0 * w, y, (2.0 + 5.4 * hasard(i + 17)) * (1.0 - 0.7 * u) * (1.0 - k), if i % 4 == 0 { l.o(0xb4d2e4) } else { alpha(blanc, 0.95) }); }
    for i in 0..44 { let a = -2.9 + hasard(i) * 2.5; let v = 60.0 + 110.0 * hasard(i + 30); let p = o + vec2(a.cos() * v * q, a.sin() * v * 1.3 * q + 95.0 * q * q); rond(p.x, p.y, (0.8 + 1.9 * hasard(i + 60)) * (1.0 - 0.6 * k), alpha(blanc, 1.0 - k)); }
    let _ = m;
}
/// L'eau qui retombe de `y0` à `y1` : une nappe qui se déchire en filets, puis en gouttes. `q` : depuis quand, `dure` : pour combien de temps.
pub fn cascade(l: &Lumiere, t: f32, i: i32, x: f32, y0: f32, y1: f32, q: f32, dure: f32, large: f32) {
    let h = y1 - y0; if q < 0.0 || q > dure || h < 3.0 { return; }
    let (blanc, bleu) = (l.c(0xf4fcff), l.c(0xa4d8e8)); let n = i as f32;
    // Le bas arrive en tombant. Le haut se tarit, et tombe à son tour.
    let e = 1.0 - (q / dure).powi(2); let (a, b) = (lisse((q - dure + 0.55) / 0.55).powi(2), (q / 0.4).min(1.0).powi(2)); let large = large * e;
    let bord = |v: f32, s: f32| { let y = y0 + h * v; let onde = (y * 0.32 - t * 13.0 + n * 2.0 + s).sin() * 0.9 + (y * 0.13 - t * 6.0 + n).sin() * 1.3; vec2(x + s * large * 0.5 * (0.72 + 0.4 * v) + onde * (0.3 + v), y) };
    let nappe: Vec<Vec2> = (0..=9).map(|j| bord(a + (b - a) * j as f32 / 9.0, -1.0)).chain((0..=9).rev().map(|j| bord(a + (b - a) * j as f32 / 9.0, 1.0))).collect();
    forme(&nappe, P::V(y0, alpha(bleu, 0.8), y1, alpha(blanc, 0.5)));
    let filets = 1 + (large / 4.0) as i32;
    for j in 0..filets { let s = -0.75 + 1.5 * (j as f32 + 0.5) / filets as f32; let v: Vec<(Vec2, f32)> = (0..=12).map(|k| { let v = a + (b - a) * k as f32 / 12.0; (bord(v, s), (0.3 + 1.6 * hasard(i * 7 + j)) * (v * 9.0 - t * 15.0 + j as f32 * 2.1).sin().max(0.0) + 0.1) }).collect(); ruban(&v, alpha(blanc, 0.85)); }
    // En bas, ça éclabousse.
    if b >= 1.0 { for j in 0..5 { let g = (t * 2.2 + hasard(i * 5 + j)).fract(); rond(x + (hasard(i + j * 9) - 0.5) * (large + 22.0 * g), y1 - 2.0 - (g * 3.1416).sin() * (5.0 + 9.0 * hasard(j + i)), (0.8 + 2.2 * hasard(i + j * 3)) * e * (1.0 - 0.5 * g), alpha(WHITE, 0.85 * (1.0 - g))); } }
}
/// L'eau rend l'île : elle file dans l'herbe, elle tombe de la falaise en filets, et elle laisse des flaques.
fn ruissellement(m: &Monde, l: &Lumiere, v: &Vue, k: f32) {
    let t = m.t; let eau = l.c(0xa8dcec);
    for i in 0..7 { let x = 136.0 + i as f32 * 34.0 + 12.0 * hasard(i); let q = passee(v, k, x) - 0.3; if !(0.0..6.4).contains(&q) { continue; } let g = lisse(q / 0.2) * (1.0 - lisse((q - 2.6) / 3.6)); let w = (9.0 + 9.0 * hasard(i + 5)) * g; ovale(x, sol(x) + 1.6, w, 1.7 * g, alpha(eau, 0.75)); ligne(x - w * 0.4, sol(x) + 1.2, x + w * 0.2, sol(x) + 1.2, 0.6, alpha(WHITE, 0.7 * g)); }
    for i in 0..17 {
        let x = 122.0 + i as f32 * 14.6 + 8.0 * hasard(i); let u = ((x - 240.0) / 136.0).abs().min(1.0);
        cascade(l, t, i, x, 206.0, 248.0 - 13.0 * u.powi(3), passee(v, k, x) - 0.15, 0.9 + 1.1 * hasard(i + 8), 5.0 + 13.0 * hasard(i + 2));
    }
}

// ------------------------------------------------------------------ Lui, après
/// Trempé jusqu'aux os, de la tête aux pieds. Dans son repère : le sol à y = 0, `c` la tête. `k` : depuis quand.
pub fn trempe(l: &Lumiere, c: Vec2, t: f32, k: f32, au_sol: bool) {
    let eau = |a: f32| alpha(l.c(0xb4e2f6), a);
    // La flaque s'étend sous lui.
    if au_sol { let g = lisse(k / 1.6); ovale(0.6, 1.2, 5.0 + 8.0 * g, 0.8 + 0.8 * g, eau(0.8)); ligne(-3.0 - 3.0 * g, 0.9, 1.0, 0.9, 0.4, alpha(WHITE, 0.7 * g)); }
    // La visière, la moustache, les deux manches et le bas du ciré : chacun goutte à son rythme.
    for (i, (x, y)) in [(c.x + 8.4, c.y - 2.6), (c.x - 5.6, c.y - 3.0), (c.x + 6.6, c.y + 7.4), (c.x - 0.4, c.y + 7.4), (-6.2, -12.6), (6.6, -12.4), (-4.4, -9.4), (0.4, -8.8), (4.6, -9.2)].into_iter().enumerate() {
        let q = (t * (0.9 + 0.5 * hasard(i as i32)) + hasard(i as i32 + 7)).fract();
        // Elle gonfle, elle se décroche, elle tombe, et elle s'écrase.
        if q < 0.45 { ovale(x, y + q * 1.4, 0.35 + q, 0.5 + q * 1.9, eau(0.95)); continue; }
        let f = (q - 0.45) / 0.4; if f < 1.0 { let y = y + (0.6 - y) * f * f; trait_(vec2(x, y - 2.2 * f), vec2(x, y), 1.1, eau(0.95)); } else if au_sol { let u = (q - 0.85) / 0.15; for d in [-1.0, 1.0] { rond(x + d * 3.0 * u, 0.4 - 2.4 * u * (1.0 - u) * 4.0 * 0.4, 0.5, eau(1.0 - u)); } }
    }
    // Il s'ébroue, comme un chien.
    let s = ebroue(k); if s > 0.0 { for i in 0..22 { let q = (t * 3.1 + hasard(i)).fract(); let a = i as f32 * 0.2856 + t * 2.0; let p = c + vec2(a.cos() * (7.0 + 15.0 * q), -1.0 + a.sin() * (6.0 + 11.0 * q) + 9.0 * q * q); rond(p.x, p.y, 0.9 * (1.0 - 0.5 * q), eau(s * (1.0 - q))); } }
}
/// Quand il s'ébroue, de 0 à 1.
pub fn ebroue(k: f32) -> f32 { lisse((k - 0.55) / 0.12) * (1.0 - lisse((k - 1.25) / 0.2)) }
/// Des algues plein la casquette, et une étoile de mer qui s'accroche. Dans le repère de la tête.
pub fn algues(l: &Lumiere, t: f32) {
    for (i, (x, h, c)) in [(-6.4, 9.0, 0x5c8c50), (-3.8, 13.0, 0x74a45c), (0.4, 5.0, 0x5c8c50), (5.8, 7.0, 0x74a45c)].into_iter().enumerate() {
        let v: Vec<(Vec2, f32)> = (0..=9).map(|j| { let u = j as f32 / 9.0; (vec2(x * (0.4 + 0.75 * u.sqrt()) + (t * 2.4 + u * 5.0 + i as f32 * 1.6).sin() * 0.9 * u, -8.6 + 2.6 * u + h * u * u), 2.5 - 1.5 * u + 0.5 * (u * 16.0).sin()) }).collect(); ruban(&v, l.c(c));
    }
    avec(en(-1.0, -9.2) * rot(-0.25), || { let r = |k: f32| (0..10).map(|i| { let a = i as f32 * 0.62832 - 1.5708; let e = if i % 2 == 0 { 3.9 } else { 1.8 } * k; vec2(a.cos() * e, a.sin() * e) }).collect::<Vec<_>>(); forme(&r(1.12), l.o(0xc85c40)); forme(&r(0.94), l.c(0xf08858)); for i in 0..5 { let a = i as f32 * 1.25664 - 1.5708; rond(a.cos() * 1.7, a.sin() * 1.7, 0.35, l.c(0xffd8b0)); } });
}
/// Il recrache la mer. Et ce qu'il y avait dedans.
fn recrache(m: &Monde, l: &Lumiere) {
    let Some(q) = m.gag(Gag::Recrache) else { return }; let h = &m.heros; let f = if h.gauche { -1.0 } else { 1.0 }; let o = vec2(h.x + f * 5.6, h.y - 29.0); let t = m.t;
    let arc = |u: f32| o + vec2(f * 27.0 * u, 36.0 * u * u - 7.0 * u);
    let (a, b) = (lisse((q - 1.0) / 0.35), lisse((q - 0.25) / 0.3));
    if a < b { let v: Vec<(Vec2, f32)> = (0..=16).map(|i| { let u = a + (b - a) * i as f32 / 16.0; (arc(u), (2.0 + 1.4 * u) * (1.0 + 0.2 * (u * 20.0 - t * 40.0).sin())) }).collect(); ruban(&v, l.c(0xa8dcec)); ruban(&v.iter().map(|(p, e)| (*p - vec2(0.0, 0.6), e * 0.35)).collect::<Vec<_>>(), l.c(0xffffff)); if b >= 1.0 { let p = arc(1.0); for i in 0..8 { let u = (t * 3.0 + hasard(i)).fract(); rond(p.x + (hasard(i + 5) - 0.5) * 16.0 * u, p.y - 9.0 * u * (1.0 - u) * 2.0, 0.9, alpha(l.c(0xffffff), 1.0 - u)); } } }
    let u = (q - 1.15) / 0.85; if (0.0..1.0).contains(&u) { let p = o.lerp(vec2(h.x + f * 34.0, 250.0), u) + vec2(0.0, -74.0 * u * (1.0 - u)); avec(en(p.x, p.y) * ech(-f, 1.0) * rot(-0.7 + 2.4 * u + (t * 24.0).sin() * 0.25) * ech(0.8, 0.8), || crate::visiteurs::poisson(l)); }
}
