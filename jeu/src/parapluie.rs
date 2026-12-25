//! Le parapluie, posé juste au-dessus d'une ampoule brûlante. Ce n'était pas une bonne idée.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Il fume, il prend feu, il ne reste que les baleines, puis plus rien.
const FUME: f32 = 0.5; const FEU: f32 = 1.4; const NU: f32 = 2.8; const CENDRE: f32 = 3.5;
const HAUT: f32 = -33.0;
fn dome(u: f32) -> f32 { HAUT + 15.0 * (1.0 - (1.0 - u * u).max(0.0).powf(0.62)) }
fn bord(u: f32) -> f32 { -18.0 - 2.2 * ((u * 2.0 + 2.0).fract() * 3.1416).sin() }
/// La toile est mangée du bord vers la pointe, de travers.
fn front(m: &Monde, q: f32, u: f32) -> f32 { let k = ((q - FEU) / (NU - FEU)).clamp(0.0, 1.0); -17.0 - 19.0 * k * k * (3.0 - 2.0 * k) + k.min(0.12) * 12.0 * ((u * 9.0).sin() + (u * 21.0 + m.t * 2.0).sin() * 0.5) }
/// Dans le repère du phare, sur le trou du toit.
pub fn sur_le_toit(m: &Monde, l: &Lumiere) {
    let Some(q) = m.gag(Gag::ParapluieBrule).filter(|_| m.phare.toit == 2) else { return }; let t = m.t; let noir = l.o(0x3a3440); let tombe = lisse((q - CENDRE) / 0.5);
    // L'ampoule chauffe, juste dessous.
    let chaud = lisse(q / FEU) * (1.0 - lisse((q - NU) / 0.8)); lueur(0.0, -16.0, 22.0, 16.0, hex(0xff8c30), 0.7 * chaud);
    if tombe < 1.0 {
        let mat = mix(l.o(0x59606e), noir, lisse((q - FEU) / 1.0)); ligne(0.0, -16.0, 0.0, HAUT - 1.6 + 16.0 * tombe, 0.9, mat);
        for i in 0..5 { let u = i as f32 / 2.0 - 1.0; let a = 6.0 * tombe * (i % 2) as f32; if q > FEU { courbe(vec2(0.0, HAUT + 14.0 * tombe), vec2(u * 9.0, HAUT + 1.0 + 14.0 * tombe), vec2(u * 15.0, -18.0 + a * 0.3), 0.6, 0.5, mix(hex(0xff7a28), noir, lisse((q - NU + 0.5) / 0.7))); } }
        const N: usize = 36;
        for i in 0..N { let (u0, u1) = (i as f32 / N as f32 * 2.0 - 1.0, (i + 1) as f32 / N as f32 * 2.0 - 1.0); let u = (u0 + u1) * 0.5; let f = |u: f32| front(m, q, u).min(bord(u)); let (a0, a1) = (dome(u0), dome(u1)); let (b0, b1) = (f(u0), f(u1)); if b0 <= a0 && b1 <= a1 { continue; }
            let c = if (-0.5..0.0).contains(&u) { l.c(0xffe6c4) } else if u >= 0.0 { l.o(0xe88640) } else { l.c(0xf79a4c) };
            // La tache brune, puis noire, juste au-dessus de l'ampoule.
            let r = lisse((q - FUME) / (FEU - FUME + 0.6)); let brun = |y: f32| { let d = ((u * 15.0).powi(2) + (y + 20.0).powi(2)).sqrt(); lisse((r * 17.0 - d) / 6.0) };
            let teinte = |y: f32| { let b = brun(y); mix(mix(c, l.o(0x9c6434), b.min(0.5) * 2.0), l.o(0x2c2430), (b - 0.5).max(0.0) * 2.0) }; let (h, b) = (a0.min(a1), b0.max(b1).max(a0.min(a1) + 0.1));
            poly(&[vec2(u0 * 15.0 - 0.06, a0), vec2(u1 * 15.0 + 0.06, a1), vec2(u1 * 15.0 + 0.06, b1.max(a1)), vec2(u0 * 15.0 - 0.06, b0.max(a0))], P::V(h, teinte(h), b, teinte(b)));
            if q > FEU { trait_(vec2(u0 * 15.0, b0.max(a0)), vec2(u1 * 15.0, b1.max(a1)), 1.1, hex(0xffb040)); } }
        // Les flammes suivent la toile.
        let feu = lisse((q - FEU) / 0.4) * (1.0 - lisse((q - NU + 0.1) / 0.5)); if feu > 0.0 { for (u, k) in [(-0.8, 1.0), (-0.42, 1.5), (0.0, 1.9), (0.4, 1.6), (0.78, 1.1)] { let y = (front(m, q, u) + 1.0).max(dome(u) + 1.0); crate::greffes::flammes(u * 15.0, y, k * feu * (0.95 + 0.1 * (t * 9.0 + u * 5.0).sin()), t + u); } }
        if q > FUME { let n = lisse((q - FUME) / 0.8); for i in 0..8 { let u = (t * 0.62 + i as f32 / 8.0).fract(); let x = (u * 5.0 + i as f32).sin() * 3.0 * (0.4 + u) + u * 9.0 * (0.4 + m.air.vent); rond(x, HAUT - 3.0 - u * 34.0 * n, (1.6 + u * 5.0) * (0.5 + 0.5 * n), alpha(l.o(0x5c5864), 0.5 * n * (1.0 - u))); } }
    }
    // La cendre tombe en flocons, et fait un petit tas sur le trou.
    if q > FEU + 0.8 { let k = lisse((q - FEU - 0.8) / 0.8) * (1.0 - lisse((q - CENDRE - 1.6) / 1.0)); for i in 0..16 { let u = (t * 0.4 + hasard(i)).fract(); let x = (hasard(i + 30) - 0.5) * 40.0 + (u * 8.0 + i as f32).sin() * 3.0; ovale(x, -30.0 + u * 34.0, 1.0, 0.6, alpha(l.o(0x4c4854), k * (1.0 - u * 0.6))); } }
    if tombe > 0.0 { trace_tas(l, tombe); if q < CENDRE + 2.4 { let u = (t * 0.7).fract(); rond(1.0 + u * 4.0, -21.0 - u * 14.0, 1.0 + u * 2.4, alpha(l.c(0x9a96a4), 0.6 * (1.0 - u))); } }
}
fn trace_tas(l: &Lumiere, k: f32) { avec(en(0.0, -17.0) * ech(1.0, k), || { trace("M-8 0.400C-5 -1.400 -3 -4.400 0 -4.800C3 -4.400 5 -1.600 8 0.400Z", l.o(0x5c5864)); trace("M-5 0C-3 -1.600 -2 -3.400 0 -3.800C1 -3 0 -1 -1 0Z", l.c(0x8c8896)); }); trait_(vec2(0.6, -20.0), vec2(4.0, -20.0 - 5.0 * k), 0.8, l.o(0x3a3440)); }
/// Il a tout reçu. Dans le repère de la tête.
pub fn suie(m: &Monde, l: &Lumiere) { let Some(q) = m.gag(Gag::ParapluieBrule) else { return }; let k = lisse((q - CENDRE - 0.1) / 0.5); if k <= 0.0 { return; } for (x, y, r) in [(-1.4, 1.6, 2.0), (3.4, 2.4, 1.3), (1.0, -2.0, 1.5), (-3.0, -1.4, 1.2)] { ovale(x, y, r * k, r * 0.7 * k, alpha(l.o(0x3a3440), 0.72)); } trace_petit(l, k); }
/// Un petit tas sur la casquette aussi.
fn trace_petit(l: &Lumiere, k: f32) { avec(en(0.4, -9.6) * ech(0.62, 0.62 * k), || { trace("M-8 0.400C-5 -1.400 -3 -4.400 0 -4.800C3 -4.400 5 -1.600 8 0.400Z", l.o(0x5c5864)); trace("M-5 0C-3 -1.600 -2 -3.400 0 -3.800C1 -3 0 -1 -1 0Z", l.c(0x8c8896)); }); }
