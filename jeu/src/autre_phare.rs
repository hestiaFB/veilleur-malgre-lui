//! L'autre phare clignote plus vite que le sien. Une bouteille bien lancée règle la question, un peu trop bien.
use crate::decor::HORIZON;
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use crate::visiteurs::ecume;
use macroquad::prelude::*;

/// La bouteille part, elle touche, il penche, il coule, et il ne reste que son gardien.
const PART: f32 = 0.12; const TOUCHE: f32 = 1.55; const PENCHE: f32 = 2.3; const COULE: f32 = 3.6; const FINI: f32 = 7.0; const BARQUE: f32 = 5.4;
fn film(m: &Monde) -> Option<f32> { m.gag(Gag::PhareCoule) }
/// Sa taille et le bas de sa tour. Posé plus bas dans l'image, il est plus près, donc plus grand.
fn place(a: &Acteur) -> (f32, f32) { let p = (a.y - 160.0).max(0.0); (HORIZON + 3.0 + p, 1.25 + p * 0.06) }

/// Le petit tremblement quand la bouteille touche, puis quand la mer se referme.
pub fn secousse(m: &Monde) -> f32 { film(m).map_or(0.0, |q| { let coup = |a: f32, f: f32| if q < a { 0.0 } else { f * (1.0 - (q - a) / 0.5).max(0.0).powi(2) }; coup(TOUCHE, 1.6).max(coup(FINI - 0.5, 1.2)) }) }

/// L'autre phare, sur l'horizon. Il clignote plus vite, et il le sait.
pub fn phare(m: &Monde, l: &Lumiere, a: &Acteur) {
    let (y, e) = place(a); let mort = m.phare.panne.is_some(); let q = film(m);
    let pente = q.map_or(0.0, |q| if q < TOUCHE { 0.0 } else { let u = q - TOUCHE; 0.12 * (u * 14.0).sin() * (-u * 3.2).exp() - 0.42 * lisse((q - PENCHE) / 2.6) + 0.02 * lisse((q - PENCHE) / 0.5) * (q * 9.0).sin() });
    let fond = q.map_or(0.0, |q| 34.0 * e * ((q - COULE) / (FINI - COULE)).clamp(0.0, 1.0).powf(1.5));
    let roche = 1.0 - q.map_or(0.0, |q| lisse((q - COULE) / 1.6));
    // Sa lampe : vaillante, puis elle hoquette, puis plus rien.
    let on = match (q, m.effet(Effet::Duel)) {
        (Some(q), _) if q > TOUCHE => { let u = q - TOUCHE; (0.35..0.5).contains(&u) || (0.8..0.88).contains(&u) }
        (_, Some(q)) => !mort && crate::ennuis::duel(q) >= 0.5,
        _ => !mort && (a.age * 0.8).fract() < 0.5,
    };
    if roche > 0.0 { coupe(y + 2.0 * e, || avec(en(a.x, y + 6.0 * e * (1.0 - roche)) * ech(e, e), || { trace("M-15 3L-13 -0.400L-9 -1.800L-5 -1L4 -1.400L9 -3L12.600 -0.800L15 3Z", l.c(0x9c8c90)); trace("M-13 -0.400L-9 -1.800L-7.600 3L-15 3ZM2 -1.200L4 -1.400L9 -3L7 3L1 3Z", l.o(0xb8a49c)); })); }
    if fond < 33.0 * e { coupe(if fond > 0.0 { y + 1.0 } else { 1e4 }, || avec(en(a.x, y + fond) * rot(pente) * ech(e, e), || {
        trace("M-3.200 0L-2 -17L2 -17L3.200 0Z", l.c(0xfff3de)); for (y, w) in [(-5.0, 2.9), (-12.0, 2.4)] { rect(-w, y, w * 2.0, 3.4, l.c(0x5c8cc0)); } rect(-2.0, -20.6, 4.0, 3.6, l.o(0x4c5468)); trace("M-3 -20.400L0 -24L3 -20.400Z", l.c(0x4a78ac)); rect(-3.0, -17.4, 6.0, 0.9, l.c(0xf0e2c8));
        // La vitre cassée, et la fissure qui descend.
        if q.is_some_and(|q| q > TOUCHE) { let k = lisse((q.unwrap() - TOUCHE) / 0.9); for (i, p) in [(-0.4, -17.0), (0.9, -14.4), (-0.7, -11.6), (0.8, -8.2), (-0.5, -4.6), (0.3, -1.0)].windows(2).enumerate() { if k * 5.0 > i as f32 { ligne(p[0].0, p[0].1, p[1].0, p[1].1, 0.42, l.o(0x4c4458)); } } poly(&[vec2(-1.6, -20.4), vec2(-0.2, -18.0), vec2(-1.8, -17.6)], l.c(0xc8ecfa)); poly(&[vec2(1.8, -20.2), vec2(0.8, -17.6), vec2(1.9, -17.6)], l.c(0xc8ecfa)); }
        if on { lueur(0.0, -18.8, 40.0, 26.0, hex(0xd4ecff), 0.9); rond(0.0, -18.8, 2.2, WHITE); if q.is_none_or(|q| q < TOUCHE) { for s in [-1.0, 1.0] { poly(&[vec2(0.0, -19.4), vec2(s * 90.0, -25.0), vec2(s * 90.0, -12.0), vec2(0.0, -18.2)], P::H(0.0, alpha(hex(0xd4ecff), 0.6), s * 90.0, alpha(hex(0xd4ecff), 0.0))); } } }
        if mort && q.is_none() { for i in 0..5 { let k = (m.t * 0.45 + i as f32 / 5.0).fract(); rond((k * 6.0 + i as f32).sin() * 2.0, -20.0 - k * 22.0, 1.4 + k * 4.0, alpha(l.o(0x5a5666), 0.65 * (1.0 - k))); } }
    })); }
    // La brume se lève : il était là depuis toujours.
    if a.y > 160.0 && a.age < 1.6 { let k = 1.0 - lisse(a.age / 1.6); lueur(a.x, y - 14.0 * e, 34.0 * e, 26.0 * e, l.loin[0], k); lueur(a.x, y - 14.0 * e, 26.0 * e, 24.0 * e, l.loin[0], k); }
    if roche > 0.05 { ecume(m, l, a.x, y + 3.0 * e * 0.8, 27.0 * e * roche); }
    let Some(q) = q else { return };
    // Ça bouillonne tout autour, puis la mer se referme dessus.
    if q > COULE && q < FINI + 2.6 {
        let f = lisse((q - COULE) / 0.8) * (1.0 - lisse((q - FINI - 1.0) / 1.6));
        for i in 0..26 { let u = (q * (0.9 + hasard(i) * 0.7) + hasard(i + 30)).fract(); let x = a.x + (hasard(i + 60) - 0.5) * 17.0 * e; rond(x, y + 2.0 - u * 5.0 * hasard(i + 90), (0.6 + 1.9 * hasard(i + 120)) * f * (u * 3.1416).sin(), alpha(l.c(0xf4fcff), 0.85)); }
        for i in 0..2 { let u = (q * 0.5 + i as f32 * 0.5).fract(); let v: Vec<(Vec2, f32)> = (0..=24).map(|j| { let b = j as f32 / 24.0 * 6.2832; (vec2(a.x + b.cos() * (8.0 + 30.0 * u) * e, y + 1.6 + b.sin() * (1.6 + 5.0 * u) * e), 0.9 * (1.0 - u)) }).collect(); ruban(&v, alpha(l.c(0xffffff), 0.6 * f * (1.0 - u))); }
    }
    let u = (q - FINI + 0.5) / 0.9; if (0.0..1.0).contains(&u) { for i in 0..22 { let d = (hasard(i + 200) - 0.5) * 34.0; let h = 16.0 + 26.0 * hasard(i + 230); ovale(a.x + d * u, y - 4.0 * u * (1.0 - u) * h, 1.7 * (1.0 - 0.5 * u), 2.2 * (1.0 - 0.5 * u), alpha(l.c(0xf0fbff), 1.0 - u * u)); } }
    // Son gardien, tout petit, dans sa barque. Il a deux mots à dire.
    if q > BARQUE { let k = lisse((q - BARQUE) / 0.8); let x = a.x + 17.0 * e - (q - BARQUE) * 1.5; let b = (m.t * 2.2).sin(); let poing = (m.t * 13.0).sin();
        avec(en(x, y + 5.0 + b * 0.5 + 4.0 * (1.0 - k)) * rot(b * 0.05) * ech(1.05 * k, 1.05 * k), || {
            trait_(vec2(-0.6, -6.4), vec2(-1.4, -2.0), 3.6, l.c(0x5c8cc0)); rond(-0.4, -9.4, 2.2, l.c(0xf4ccb0)); trace("M-2.800 -10C-2.600 -12.800 2 -12.800 2.200 -10Z", l.c(0x4a78ac)); trace("M-1.400 -8.800C-1 -6.600 2 -6.600 2 -8.800Z", l.c(0xfff6e4));
            let main = vec2(4.2 + poing * 0.7, -11.6 + poing.abs() * -1.6); trait_(vec2(0.0, -6.0), main, 1.4, l.c(0x5c8cc0)); rond(main.x, main.y, 1.1, l.c(0xf4ccb0));
            trace("M-8 -2.600L8 -2.600L5.600 1.600L-5.600 1.600Z", l.c(0xb87850)); rect(-8.0, -3.2, 16.0, 1.1, l.o(0x8a5840));
        });
        ecume(m, l, x, y + 6.8, 17.0 * k); }
}

/// La bouteille en l'air : une grande cloche, et elle rapetisse. Puis les éclats de la vitre.
pub fn devant(m: &Monde, l: &Lumiere) {
    let (Some(q), Some(a)) = (film(m), m.objets.get(&Objet::PhareLoin)) else { return }; let (y, e) = place(a); let but = vec2(a.x, y - 18.8 * e);
    if (PART..TOUCHE).contains(&q) {
        let ou = |k: f32| vec2(119.0, 170.0).lerp(but, k) - vec2(0.0, 4.0 * k * (1.0 - k) * 64.0); let k = (q - PART) / (TOUCHE - PART); let p = ou(k); let t = 1.5 - 0.8 * k;
        for i in 1..7 { let u = k - i as f32 * 0.022; if u > 0.0 { let p = ou(u); rond(p.x, p.y, 1.1 * (1.0 - i as f32 / 7.0) * t, alpha(l.c(0xffffff), 0.35)); } }
        avec(en(p.x, p.y) * rot(-q * 13.0) * ech(t, t), || crate::visiteurs::bouteille(l));
    }
    let u = (q - TOUCHE) / 0.9; if !(0.0..1.0).contains(&u) { return; }
    if u < 0.3 { eclat(but.x, but.y, 8.0 + 40.0 * u, alpha(WHITE, 1.0 - u * 2.0)); }
    for i in 0..20 { let d = Vec2::from_angle(-3.3 + 3.5 * hasard(i + 400)) * (10.0 + 34.0 * hasard(i + 420)); let p = but + d * u + vec2(0.0, 44.0 * u * u); let t = (0.8 + 1.4 * hasard(i + 440)) * (1.0 - u * 0.6); avec(en(p.x, p.y) * rot(u * 12.0 + i as f32), || poly(&[vec2(-t, 0.6 * t), vec2(0.0, -t), vec2(t, 0.5 * t)], if i % 2 == 0 { l.c(0x9ccfa8) } else { l.c(0xd8f2fc) })); }
}
