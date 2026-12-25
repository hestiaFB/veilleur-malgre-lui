//! Les goélands voleurs. Quatre tirent le toit par les bords, à grands coups d'ailes. Le cinquième s'est assis dessus : il commande.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Ils sont posés, ils tirent trois fois, et le toit cède. Puis ils traversent, ils paient, ils s'en vont.
const POSES: f32 = 1.7; const HISSE: [f32; 3] = [2.5, 3.2, 3.9]; const CEDE: f32 = 4.6; const PAIE: f32 = 7.9; const PART: f32 = 8.7;
/// L'autre version : le chef éternue, tout le monde lâche, et le toit retombe.
const ATCHOUM: f32 = 7.0; const LACHE: f32 = 7.2; const RETOMBE: f32 = 7.62; const FILE: f32 = 9.3;
const POSE_TOIT: Vec2 = Vec2::new(PHARE_X, GALERIE_Y);
/// Où chacun s'accroche, au bord du toit. Le chef est au sommet.
const PRISES: [Vec2; 5] = [Vec2::new(-9.6, -17.0), Vec2::new(9.6, -17.0), Vec2::new(-6.4, -21.0), Vec2::new(6.4, -21.0), Vec2::new(0.0, -29.5)];

fn film(m: &Monde) -> Option<(f32, bool)> { m.gag(Gag::Rapt).map(|q| (q, true)).or_else(|| m.gag(Gag::RaptRate).map(|q| (q, false))) }
/// Un effort : ça monte d'un coup, et ça retombe.
fn effort(q: f32) -> f32 { HISSE.iter().enumerate().map(|(i, &a)| { let u = ((q - a) / 0.55).clamp(0.0, 1.0); (u * 3.1416).sin() * (2.0 + 1.5 * i as f32) }).sum() }
fn point(film: &[(f32, f32, f32)], q: f32) -> Vec2 { let i = film.iter().position(|f| f.0 > q).unwrap_or(film.len()).max(1); let (a, b) = (film[i - 1], film[i.min(film.len() - 1)]); vec2(a.1, a.2).lerp(vec2(b.1, b.2), if b.0 > a.0 { lisse((q - a.0) / (b.0 - a.0)) } else { 0.0 }) }

/// Où est le toit, et comment il penche. L'origine est celle de la galerie.
fn toit(q: f32, reussi: bool) -> (Vec2, f32) {
    if q < CEDE { let e = effort(q); return (POSE_TOIT - vec2(0.0, e), (q * 47.0).sin() * 0.012 * e + 0.02 * e * if q < HISSE[1] { -1.0 } else { 1.0 }); }
    let u = q - CEDE; let lourd = |k: f32| vec2(0.0, (q * 7.4).sin() * 2.6 * k);
    if reussi {
        // Il part d'un bond, il manque de retomber, puis ça monte et ça traverse.
        let p = if q < PART { point(&[(CEDE, POSE_TOIT.x, POSE_TOIT.y), (CEDE + 0.3, 303.0, 72.0), (CEDE + 0.85, 298.0, 85.0), (CEDE + 1.5, 284.0, 74.0), (CEDE + 2.1, 268.0, 88.0), (CEDE + 2.9, 246.0, 84.0), (PART, 240.0, 82.0)], q) } else { let w = q - PART; vec2(240.0 - 26.0 * w * w.min(3.0), 82.0 - 7.0 * w * w.min(3.0)) };
        return (p + lourd(lisse(u / 0.8)), (q * 3.7).sin() * 0.13 * lisse(u / 0.5) - 0.1 * lisse((q - PART) / 0.6));
    }
    if q < LACHE { let p = point(&[(CEDE, POSE_TOIT.x, POSE_TOIT.y), (CEDE + 0.3, 304.0, 72.0), (CEDE + 0.8, 305.0, 84.0), (CEDE + 1.5, 303.0, 60.0), (LACHE, 304.0, 46.0)], q); return (p + lourd(lisse(u / 0.8) * (1.0 - lisse((q - ATCHOUM) / 0.1))), (q * 3.7).sin() * 0.13 * lisse(u / 0.5)); }
    let k = ((q - LACHE) / (RETOMBE - LACHE)).min(1.0); (vec2(304.0, 46.0 + 46.0 * k * k), 0.3 * k)
}
/// Ce qui bouge le toit tant qu'il tient encore au phare.
pub fn secoue(m: &Monde) -> Affine2 { let Some((q, _)) = film(m).filter(|f| f.0 < CEDE) else { return Affine2::IDENTITY }; let (p, a) = toit(q, true); en(p.x - POSE_TOIT.x, p.y - POSE_TOIT.y) * en(0.0, -17.0) * rot(a) * en(0.0, 17.0) }

/// Une aile en deux morceaux : le bout suit le coude avec du retard. `b` : où elle en est de son battement.
fn aile(b: f32, ampleur: f32, c: Color, bout: Color, recule: f32) {
    let s = vec2(0.4 - recule, -0.8); let (u, v) = (b.sin(), (b - 0.9).sin());
    let e = s + vec2(-2.6 - recule * 0.5, -1.2 - 6.4 * u * ampleur); let p = e + vec2(-4.6 + 1.4 * v.abs(), -0.6 - 7.6 * v * ampleur);
    let v: Vec<(Vec2, f32)> = (0..=14).map(|i| { let k = i as f32 / 14.0; (s * (1.0 - k) * (1.0 - k) + (e * 1.5 - (s + p) * 0.25) * 2.0 * k * (1.0 - k) + p * k * k, 4.6 * (1.0 - k).powf(0.55) + 0.7) }).collect();
    ruban(&v, c); ruban(&v[10..].iter().map(|p| (p.0, p.1 * 0.95)).collect::<Vec<_>>(), bout);
}
/// Il vole, la tête à droite. `tend` : de combien il allonge les pattes vers ce qu'il porte.
fn vole(l: &Lumiere, b: f32, ampleur: f32, tend: f32, crie: f32) {
    aile(b + 0.25, ampleur, l.o(0xb4bece), l.o(0x3c4458), -1.6);
    for x in [-1.6, 0.4] { trait_(vec2(x, 1.6), vec2(x - 2.4 * (1.0 - tend), 2.4 + 3.4 * tend), 0.8, l.c(0xf7a03c)); if tend > 0.5 { ligne(x - 1.0, 5.8, x + 1.3, 5.8, 0.8, l.c(0xf7a03c)); } }
    poly(&[vec2(-6.0, -0.6), vec2(-10.4, -1.6), vec2(-10.0, 0.8), vec2(-5.6, 1.8)], l.c(0xffffff));
    trace("M-7.500 0.200C-5 -3 1 -3.400 4.600 -2C6.600 -0.600 4 3 0.200 3C-3.400 3 -6 2 -7.500 0.200Z", l.c(0xffffff)); trace("M-7.500 0.200C-6 2 -3.400 3 0.200 3C3 3 5 1.200 5.200 -0.400C2 1.600 -4 1.800 -7.500 0.200Z", l.o(0xd8dee8));
    rond(6.0, -2.4, 2.7, l.c(0xffffff)); avec(en(8.0, -2.4), || { avec(rot(-0.3 * crie), || trace("M-0.400 -1.200L4.600 -0.200L3.800 0.700L-0.400 0.500Z", l.c(0xf7a03c))); if crie > 0.0 { avec(rot(0.4 * crie), || trace("M-0.400 0L3.600 0.500L-0.400 1.200Z", l.o(0xe88830))); } });
    rond(6.9, -3.0, 0.6, l.o(0x2a2436)); ligne(5.8, -4.2, 7.9, -3.6, 0.5, l.o(0x59606e));
    aile(b, ampleur, l.c(0xc8d0dc), l.o(0x4c5468), 0.0);
}
/// Posé, les ailes fermées. Les pattes à l'origine.
fn assis(l: &Lumiere, tete: f32, penche: f32, souffle: f32) {
    for x in [-0.8, 1.0] { ligne(x, -2.0, x, 0.0, 0.6, l.c(0xf7a03c)); }
    avec(rot(penche), || {
        trace("M-7.600 -4C-5 -8.600 0 -10 3 -8.400C5.400 -6.600 4.400 -2.600 1 -1.600C-2 -0.900 -5 -2 -7.600 -4Z", l.c(0xffffff)); trace("M-8.400 -4.200C-6 -7.600 -2 -8.200 1.600 -6.800C0.600 -4 -3 -2.800 -8.400 -4.200Z", l.o(0xb4bece)); trait_(vec2(-8.2, -4.2), vec2(-6.0, -4.6), 1.0, l.o(0x4c5468));
        avec(en(3.0, -8.4) * rot(tete), || { rond(0.6, -2.4, 3.1, l.c(0xffffff)); trait_(vec2(0.0, 0.4), vec2(0.5, -1.6), 4.0, l.c(0xffffff)); trace("M3.200 -3L8.600 -1.700L8.200 -0.800L3.200 -0.900Z", l.c(0xf7a03c)); if souffle > 0.0 { ligne(0.9, -3.0, 2.6, -3.0, 0.6, l.o(0x2a2436)); } else { rond(1.7, -3.0, 0.65, l.o(0x2a2436)); } ligne(0.6, -4.3, 2.7, -3.7, 0.5, l.o(0x59606e)); });
    });
}
fn postillons(l: &Lumiere, p: Vec2, u: f32) { if (0.0..1.0).contains(&u) { for i in 0..11 { let a = (hasard(i) - 0.5) * 1.1; let d = 4.0 + u * (12.0 + 14.0 * hasard(i + 20)); rond(p.x - a.cos() * d, p.y + a.sin() * d, 0.7 + 1.4 * u, alpha(l.c(0xffffff), 0.9 * (1.0 - u))); } } }

/// Toute la bande, et ce qu'elle emporte.
pub fn bande_de_voleurs(m: &Monde, l: &Lumiere) {
    let Some((q, reussi)) = film(m) else { return }; let l = &l.pres(0.35 * l.nuit); let (r, a) = toit(q, reussi); let ici = en(r.x, r.y - 17.0) * rot(a) * en(0.0, 17.0);
    let lache = !reussi && q > LACHE;
    // Le toit n'est à eux que lorsqu'il a cédé. Il suit quatre paires de pattes.
    let emporte = m.phare.panne == Some(Panne::Toit) && q >= CEDE - 0.1;
    if emporte { avec(ici, || crate::decor::dome(l, m.phare.toit_perdu)); }
    let force = effort(q) / 5.0;
    for i in 0..5 {
        let chef = i == 4; let d = i as f32; let cote = if PRISES[i].x < 0.0 { -1.0 } else { 1.0 }; let prise = ici.transform_point2(PRISES[i]);
        // Ils arrivent l'un après l'autre, en file, et ils freinent des ailes.
        let retard = [0.0, 0.16, 0.34, 0.5, 0.75][i]; let k = ((q - retard) / (POSES - 0.75)).clamp(0.0, 1.0);
        if k < 1.0 { let f = 1.0 - (1.0 - k) * (1.0 - k); let p = vec2(540.0 + 16.0 * d, -20.0 - 9.0 * d).lerp(prise + vec2(0.0, -5.6), f) + vec2(0.0, -16.0 * (k * 3.1416).sin()); let frein = lisse((k - 0.7) / 0.3); avec(en(p.x, p.y) * ech(-0.9, 0.9) * rot(-0.55 * frein + 0.12), || vole(l, m.t * (11.0 + 7.0 * frein) + d * 1.7, 0.75 + 0.4 * frein, frein, 0.0)); continue; }
        if chef {
            if reussi || q < LACHE {
                // Il commande du bec, à chaque effort. Avant d'éternuer, il recule la tête.
                let bat: f32 = HISSE.iter().map(|&a| { let u = (q - a + 0.12) / 0.3; if (0.0..1.0).contains(&u) { (u * 3.1416).sin() } else { 0.0 } }).sum(); let monte = if reussi { 0.0 } else { lisse((q - ATCHOUM + 0.75) / 0.6) }; let part = if reussi { 0.0 } else { lisse((q - ATCHOUM) / 0.07) };
                avec(en(prise.x, prise.y) * rot(a) * ech(-0.9, 0.9), || assis(l, 0.1 + 0.5 * bat - 0.75 * monte + 1.5 * part, -0.05 - 0.2 * monte + 0.5 * part, monte));
                if reussi && q < PAIE { let p = prise + vec2(-11.0, -10.0); avec(en(p.x, p.y) * rot(1.4 + (m.t * 5.0).sin() * 0.12) * ech(0.8, 0.8), || crate::visiteurs::poisson(l)); }
            } else if q < FILE {
                // Assis de travers sur le toit de travers. Il regarde à gauche, à droite, l'air de rien.
                let p = POSE_TOIT + vec2(3.0, -29.0); let s = if ((q - RETOMBE) * 1.3).fract() < 0.5 { -1.0 } else { 1.0 }; let p = if q < RETOMBE { prise } else { p }; avec(en(p.x, p.y) * rot(0.24) * ech(0.9 * s, 0.9), || assis(l, -0.25, 0.0, 0.0));
            } else { let w = q - FILE; avec(en(307.0 - 90.0 * w * w - 14.0 * w, 58.0 - 26.0 * w + (w * 8.0).sin()) * ech(-0.9, 0.9), || vole(l, m.t * 19.0, 1.0, 0.0, 0.0)); }
            continue;
        }
        if lache {
            // Tout le monde détale, chacun de son côté.
            let w = q - LACHE; let v = [vec2(-150.0, -46.0), vec2(120.0, -62.0), vec2(-110.0, -80.0), vec2(150.0, -30.0)][i]; let p = vec2(304.0, 46.0) + PRISES[i] + vec2(6.0 * cote, -6.0) + v * (w * 0.5 + w * w * 0.75); avec(en(p.x, p.y) * ech(v.x.signum(), 1.0) * rot(-0.2), || vole(l, m.t * 23.0 + d, 1.1, 0.0, 1.0 - lisse(w - 0.5))); continue;
        }
        // En place : posé avant le premier effort, puis il bat de toutes ses forces, les pattes sur la tôle.
        let bat = lisse((q - HISSE[0] + 0.25) / 0.2); let fort = if q < CEDE { 0.45 + force } else { 1.0 + 0.12 * (q * 7.4).cos() };
        let sens = if q > CEDE && reussi { -1.0 } else { cote };
        if bat < 0.5 { let regard = ((q * 1.7 + d * 0.6).sin() * 3.0).clamp(-1.0, 1.0); avec(en(prise.x, prise.y) * ech(if regard > 0.0 { -cote } else { cote }, 1.0), || assis(l, 0.25 * regard.abs(), 0.0, 0.0)); continue; }
        let tire = if q < CEDE { force * 2.0 } else { 2.0 }; let p = prise + vec2(cote * (if i < 2 { 6.0 } else { 5.0 } + tire), if i < 2 { -2.8 } else { -7.0 } - tire * 0.4);
        // Les pattes, jusqu'au bord de la tôle.
        for d in [-1.0, 1.0] { trait_(p + vec2(d, 1.6), prise + vec2(d * 1.2, 0.0), 0.8, l.c(0xf7a03c)); } arrondi(prise.x - 2.2, prise.y - 0.8, 4.4, 1.6, 0.7, l.c(0xf7a03c));
        avec(en(p.x, p.y) * ech(sens * 0.86, 0.86) * rot(-0.25 - 0.12 * force), || vole(l, m.t * (17.0 + 4.0 * hasard(i as i32 + 3)) + d * 1.9, fort.min(1.25), 0.3, if q < CEDE { (force * 1.4).min(1.0) } else { 0.0 }));
        // Il sue à grosses gouttes.
        for j in 0..2 { let u = (m.t * 1.5 + d * 0.31 + j as f32 * 0.5).fract(); if q > HISSE[1] && q < PART + 2.0 { ovale(p.x + sens * 6.0 - sens * u * 5.0, p.y - 5.0 - 5.0 * u + 14.0 * u * u, 0.6, 1.0, alpha(l.c(0xa8dcf4), 1.0 - u)); } }
    }
    // Les rivets sautent à chaque coup, et les plumes volent quand le toit part.
    for (j, a) in HISSE.into_iter().chain([CEDE - 0.05]).enumerate() { let u = (q - a - 0.12) / 0.8; if (0.0..1.0).contains(&u) { for i in 0..3 + 2 * j { let g = (i * 7 + j * 31) as i32; let v = vec2((hasard(g) - 0.5) * 90.0, -26.0 - 34.0 * hasard(g + 1)); let p = POSE_TOIT + vec2((hasard(g + 2) - 0.5) * 16.0, -17.0) + v * u + vec2(0.0, 92.0 * u * u); avec(en(p.x, p.y) * rot(u * 17.0), || { arrondi(-1.3, -0.8, 2.6, 1.6, 0.6, l.o(0x59606e)); rond(-0.9, 0.0, 1.0, l.c(0xc8d0dc)); }); } } }
    let u = (q - if reussi { CEDE } else { LACHE }) / 2.6; if (0.0..1.0).contains(&u) { let o = if reussi { vec2(304.0, 66.0) } else { vec2(304.0, 30.0) }; for i in 0..8 { let x = (hasard(i + 50) - 0.5) * 60.0; avec(en(o.x + x * lisse(u * 2.5) + (u * 13.0 + i as f32).sin() * 4.0, o.y - 8.0 * hasard(i) + 62.0 * u) * rot((u * 9.0 + i as f32).sin() * 0.7), || { ovale(0.0, 0.0, 2.6, 0.9, alpha(l.c(0xffffff), 1.0 - u * u)); }); } }
    if !reussi {
        postillons(l, ici.transform_point2(PRISES[4]) + vec2(-10.0, -11.0), (q - ATCHOUM) / 0.5);
        // Le toit retombe : le choc.
        let u = (q - RETOMBE) / 0.45; if (0.0..1.0).contains(&u) { for i in 0..9 { let w = Vec2::from_angle(-0.2 - i as f32 * 0.34); trait_(POSE_TOIT + vec2(0.0, -16.0) + w * (11.0 + 9.0 * u), POSE_TOIT + vec2(0.0, -16.0) + w * (14.0 + 15.0 * u), 1.5 * (1.0 - u), l.c(0xfff0a0)); } }
    }
}
