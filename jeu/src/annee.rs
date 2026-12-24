//! L'année qui passe sur l'île : le décor de chaque fête, l'allure des saisons, et ce qui passe au loin.
use crate::decor::{chiffres, Vue, HORIZON};
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

fn debout(m: &Monde) -> bool {
    !m.phare.panne.is_some_and(|p| matches!(p, Panne::Casse | Panne::Ecroule | Panne::Explose) || p.tombe() || p.envole()) && m.phare.angle.abs() < 0.02 && m.effet(Effet::Depart).is_none() && m.effet(Effet::Decollage).is_none()
}

/// La couleur que la fête donne à la lampe du phare.
pub fn teinte_lampe(m: &Monde) -> Option<u32> {
    let j = &m.temps;
    if j.est(Fete::Halloween) { Some(0xffb45c) } else if j.est(Fete::SaintValentin) { Some(0xffb0cc) }
    else if j.est(Fete::QuatorzeJuillet) { Some([0x9cc0ff, 0xfffdf0, 0xff9c94][(m.t * 0.2) as usize % 3]) }
    else if j.est(Fete::Musique) { Some([0xffb0dc, 0xb4e4ff, 0xc8ffb0, 0xffe08a][(m.t * 0.5) as usize % 4]) }
    else { None }
}

pub fn coeur(x: f32, y: f32, r: f32, c: Color) { avec(en(x, y) * ech(r / 5.0, r / 5.0), || trace("M0 5C-3 2.600 -5.600 0.600 -5.400 -1.900C-5.200 -4.600 -1.600 -5.400 0 -2.600C1.600 -5.400 5.200 -4.600 5.400 -1.900C5.600 0.600 3 2.600 0 5Z", c)); }
pub fn oeuf_peint(l: &Lumiere, x: f32, y: f32, r: f32, i: usize) {
    let (a, b) = [(0xf49ab0, 0xfff3de), (0x8cc8e8, 0xffe48a), (0xffd45c, 0xf07c68), (0xa8d890, 0xfffdf4), (0xc4a4ec, 0xffe48a)][i % 5];
    avec(en(x, y) * rot((i as f32 * 2.3).sin() * 0.25) * ech(r / 4.0, r / 4.0), || {
        trace("M0 -5.200C2.600 -5.200 4 -1.600 4 0.600C4 3 2.200 4.200 0 4.200C-2.200 4.200 -4 3 -4 0.600C-4 -1.600 -2.600 -5.200 0 -5.200Z", l.c(a));
        trace("M-3.900 -0.600C-1.500 0.500 1.500 0.500 3.900 -0.600L4 1C1.500 2 -1.500 2 -4 1Z", l.c(b));
        for x in [-1.6, 0.0, 1.6] { rond(x, -2.4 - (1.6 - x.abs()) * 0.3, 0.55, l.c(b)); }
        trace("M1.600 -4.700C3.200 -3.600 4 -1.200 4 0.600C4 3 2.200 4.200 0.600 4.200C3 2.600 3 -2 1.600 -4.700Z", alpha(l.o(0x5a4a78), 0.22));
    });
}
/// Le poisson en papier du 1er avril, la tête en haut, pendu à son bout de scotch.
pub fn poisson_papier(l: &Lumiere, r: f32, i: usize) {
    let c = [0xf49a78, 0x8cc8e8, 0xffd45c, 0xa8d890][i % 4];
    avec(ech(r / 5.0, r / 5.0), || {
        trace("M0 -5.600C3.400 -3.400 3.600 1 0.900 3.600L3.400 7.400L0 6.200L-3.400 7.400L-0.900 3.600C-3.600 1 -3.400 -3.400 0 -5.600Z", l.c(c));
        trace("M0 -5.600C3.400 -3.400 3.600 1 0.900 3.600L3.400 7.400L0 6.200Z", alpha(l.o(0x5a4a78), 0.2));
        rond(-1.0, -2.8, 0.8, l.c(0xffffff)); rond(-1.0, -2.9, 0.4, l.o(0x2a2436));
        for y in [-0.6, 1.4] { courbe(vec2(-1.8, y), vec2(0.0, y + 1.0), vec2(1.8, y), 0.4, 0.4, alpha(l.c(0xffffff), 0.8)); }
        rect(-1.4, -6.6, 2.8, 1.6, alpha(l.c(0xfff8e0), 0.9));
    });
}
fn chauve_souris(x: f32, y: f32, r: f32, b: f32, c: Color) {
    avec(en(x, y) * ech(r / 5.0, r / 5.0), || {
        for s in [-1.0, 1.0] { avec(ech(s, 1.0) * rot(-b * 0.5), || trace("M0 -0.800C2 -3.600 5 -4 8 -3C6.600 -2 6.400 -0.600 6.400 0.600C5.200 -0.400 4.200 -0.200 3.600 1.200C2.800 0.200 1.600 0.400 0 1.800Z", c)); }
        ovale(0.0, 0.0, 1.3, 2.0, c); trace("M-1.200 -1L-1.200 -3.200L0 -1.800L1.200 -3.200L1.200 -1Z", c);
    });
}
fn fantomette(l: &Lumiere, x: f32, y: f32) {
    if l.nuit > 0.2 { lueur(x, y + 3.0, 9.0, 9.0, hex(0xdce4ff), 0.4 * l.nuit); }
    avec(en(x, y), || { trace("M-2.600 7C-2.600 2 -2.600 0 0 0C2.600 0 2.600 2 2.600 7L1.300 6L0 7.200L-1.300 6Z", mix(l.c(0xffffff), WHITE, 0.4)); for d in [-0.9, 0.9] { rond(d, 2.6, 0.5, l.o(0x2a2436)); } });
}

/// Du pin jusqu'au phare, une corde et ce que la fête y accroche.
pub fn guirlande_de_fete(m: &Monde, l: &Lumiere) {
    let Some(f) = [Fete::NouvelAn, Fete::SaintValentin, Fete::PremierAvril, Fete::Paques, Fete::Musique, Fete::QuatorzeJuillet, Fete::Halloween].into_iter().find(|f| m.temps.est(*f)) else { return };
    if !debout(m) { return; }
    let (a, b) = (vec2(152.0, 158.0), vec2(294.0, 138.0));
    let p = |k: f32| a.lerp(b, k) + vec2((m.t * 0.9 + k * 3.0).sin() * 0.8 * (k * 3.1416).sin(), 24.0 * (k * 3.1416).sin());
    ruban(&(0..=30).map(|i| (p(i as f32 / 30.0), 0.5)).collect::<Vec<_>>(), l.o(0x4c4458));
    let n = if f == Fete::QuatorzeJuillet { 19 } else { 14 };
    for i in 1..n {
        let q = p(i as f32 / n as f32); let b = (m.t * 1.7 + i as f32 * 1.3).sin() * (0.08 + 0.3 * m.air.vent);
        match f {
            Fete::NouvelAn | Fete::Musique => {
                if f == Fete::NouvelAn && (6..=8).contains(&i) { continue; }
                let c = [0xff7a68, 0xffd45c, 0x7cd8a0, 0x7cb8ff, 0xe898f0][i % 5]; let on = 0.75 + 0.25 * (m.t * if f == Fete::Musique { 5.0 } else { 1.4 } + i as f32 * 1.7).sin();
                if l.nuit > 0.2 { lueur(q.x, q.y + 3.4, 12.0, 12.0, hex(c), 0.55 * on * l.nuit); }
                ovale(q.x, q.y + 3.4, 2.7, 3.1, mix(l.c(c), hex(c), 0.7 * l.nuit)); rect(q.x - 1.2, q.y, 2.4, 0.9, l.o(0x4c4458)); rect(q.x - 1.2, q.y + 5.9, 2.4, 0.8, l.o(0x4c4458));
            }
            Fete::SaintValentin => avec(en(q.x, q.y) * rot(b), || { let c = [0xe85a68, 0xf79ab0, 0xfff3f0][i % 3]; if l.nuit > 0.2 { lueur(0.0, 4.0, 9.0, 9.0, hex(0xff8ca0), 0.35 * l.nuit); } coeur(0.0, 4.2, 4.2, mix(l.c(c), hex(c), 0.35 * l.nuit)); }),
            Fete::PremierAvril => avec(en(q.x, q.y + 5.6) * rot(b), || poisson_papier(l, 4.6, i)),
            Fete::Paques => avec(en(q.x, q.y) * rot(b), || { ligne(0.0, 0.0, 0.0, 2.0, 0.4, l.o(0x4c4458)); oeuf_peint(l, 0.0, 5.4, 3.2, i); }),
            Fete::QuatorzeJuillet => avec(en(q.x, q.y) * rot(b), || trace("M-3.400 0L3.400 0L0 8.400Z", l.c([0x4a70b8, 0xfffdf6, 0xe2584c][i % 3]))),
            _ => match i % 3 {
                0 => fantomette(l, q.x, q.y),
                1 => { if l.nuit > 0.2 { lueur(q.x, q.y + 3.6, 13.0, 13.0, hex(0xff9c3c), 0.6 * l.nuit); } ovale(q.x, q.y + 3.6, 3.2, 2.9, mix(l.c(0xf08c3c), hex(0xffa44c), 0.7 * l.nuit)); ligne(q.x, q.y, q.x, q.y + 1.0, 0.8, l.o(0x5c7c48)); let j = mix(l.o(0x4a2c2c), hex(0xffe890), l.nuit); for d in [-1.1, 1.1] { rond(q.x + d, q.y + 3.0, 0.55, j); } courbe(vec2(q.x - 1.6, q.y + 4.4), vec2(q.x, q.y + 5.6), vec2(q.x + 1.6, q.y + 4.4), 0.6, 0.6, j); }
                _ => chauve_souris(q.x, q.y + 2.6, 3.6, b * 2.0, l.o(0x3a2c50)),
            },
        }
    }
    if f == Fete::NouvelAn {
        let q = p(0.5); avec(en(q.x, q.y + 1.0) * rot(-0.1 + (m.t * 0.9).sin() * 0.02), || {
            arrondi(-15.0, 0.0, 30.0, 11.0, 1.4, l.c(0xc88c58)); arrondi(-14.0, 1.0, 28.0, 9.0, 1.0, l.c(0x3f6a5c));
            chiffres(m.temps.annee(), 0.0, 5.5, 5.0, |p, e| rond(p.x, p.y, e * 0.5, mix(l.c(0xffe9a0), hex(0xffe9a0), 0.7)));
        });
    }
}

/// Une citrouille creusée, avec sa bougie. `g` change sa grimace.
fn citrouille(m: &Monde, l: &Lumiere, x: f32, r: f32, g: usize) {
    let v = 0.55 + 0.12 * (m.t * 7.0 + g as f32 * 2.0).sin() + 0.08 * (m.t * 17.0 + g as f32).sin();
    let lp = l.pres(0.4 * l.nuit);
    ovale(x + 1.0, sol(x) + 1.2, 7.4 * r, 1.4 * r, alpha(l.o(0x4c5040), 0.45));
    avec(en(x, sol(x) + 1.4) * ech(r, r), || {
        for (dx, w) in [(-4.4, 3.8), (4.4, 3.8), (-2.2, 4.2), (2.2, 4.2)] { ovale(dx, -4.8, w, 5.0, lp.c(0xe07c38)); } ovale(0.0, -4.8, 3.8, 5.2, lp.c(0xf2944a));
        courbe(vec2(0.0, -9.4), vec2(0.4, -12.0), vec2(2.4, -12.2), 1.6, 0.9, l.c(0x7a9a5e));
        let j = mix(l.o(0x5a2c24), hex(0xffe48c), (0.25 + l.nuit).min(1.0));
        lueur(0.0, -4.6, 18.0, 15.0, hex(0xffa43c), v * (0.15 + 0.85 * l.nuit));
        match g % 3 {
            0 => { trace("M-4.400 -5.600L-2.600 -8.400L-1 -5.600Z", j); trace("M4.400 -5.600L2.600 -8.400L1 -5.600Z", j); trace("M-4.800 -4L-2.600 -3.200L-1.600 -4L0 -3L1.600 -4L2.600 -3.200L4.800 -4C3.600 -0.400 -3.600 -0.400 -4.800 -4Z", j); }
            1 => { for s in [-2.4, 2.4] { rond(s, -6.4, 1.3, j); } ovale(0.0, -2.8, 1.6, 1.7, j); }
            _ => { trace("M-4.400 -7.600L-1.200 -6.200L-3.800 -5.200Z", j); trace("M4.400 -7.600L1.200 -6.200L3.800 -5.200Z", j); trace("M-4 -2.200C-2 -4.400 2 -4.400 4 -2.200C2 -2.800 -2 -2.800 -4 -2.200Z", j); }
        }
    });
}
fn enceinte(m: &Monde, l: &Lumiere, x: f32) {
    let b = (m.t * 6.3).sin().max(0.0); let y = sol(x) + 1.0;
    ovale(x + 1.0, y + 0.4, 9.0, 1.4, alpha(l.o(0x4c5040), 0.4)); arrondi(x - 7.0, y - 24.0, 14.0, 24.0, 1.2, l.o(0x4a4458)); arrondi(x - 6.0, y - 23.0, 12.0, 22.0, 0.8, l.c(0x5c5670));
    for (dy, r) in [(-7.4, 4.6), (-17.6, 3.0)] { rond(x, y + dy, r * (1.0 + 0.06 * b), l.o(0x2c2838)); rond(x, y + dy, r * (0.72 + 0.1 * b), l.c(0x8a84a0)); rond(x, y + dy, r * 0.28, l.o(0x2c2838)); }
    for i in 0..2 { let q = (m.t * 0.5 + i as f32 * 0.5 + x).fract(); avec(en(x + (q * 7.0).sin() * 3.0, y - 27.0 - q * 20.0) * ech(0.9, 0.9), || { let c = alpha(l.c(0xffffff), 0.8 * (1.0 - q)); ovale(0.0, 0.0, 1.6, 1.2, c); ligne(1.4, 0.0, 1.4, -5.0, 0.6, c); courbe(vec2(1.4, -5.0), vec2(2.6, -4.6), vec2(3.4, -3.0), 0.9, 0.5, c); }); }
}

/// Ce que la fête pose par terre et sur les murs, derrière le gardien.
pub fn decor_de_fete(m: &Monde, l: &Lumiere) {
    let j = &m.temps; let t = m.t;
    if j.est(Fete::Halloween) {
        for (i, (x, r)) in [(130.0, 0.9), (322.0, 1.1), (357.0, 0.75), (190.0, 0.6)].into_iter().enumerate() { citrouille(m, l, x, r, i); }
        // Une toile d'araignée au coin de la tente, et sa propriétaire.
        let o = vec2(143.0, 177.0); let c = alpha(l.c(0xffffff), 0.65);
        let a = |i: usize, d: f32| o + Vec2::from_angle(-0.15 + i as f32 * 0.42) * d;
        for i in 0..5 { trait_(o, a(i, 17.0), 0.35, c); }
        for d in [6.0, 11.0, 16.0] { for i in 0..4 { courbe(a(i, d), (a(i, d) + a(i + 1, d)) * 0.5 + (o - a(i, d)).normalize_or_zero() * 1.4, a(i + 1, d), 0.3, 0.3, c); } }
        let y = o.y + 19.0 + (t * 0.8).sin() * 4.0; ligne(o.x + 12.0, o.y + 7.0, o.x + 12.0, y, 0.3, c); rond(o.x + 12.0, y, 1.4, l.o(0x2a2436)); for s in [-1.0, 1.0] { for k in 0..3 { let k = k as f32; courbe(vec2(o.x + 12.0, y), vec2(o.x + 12.0 + s * 2.4, y - 1.8 + k), vec2(o.x + 12.0 + s * 3.2, y + 0.4 + k), 0.35, 0.3, l.o(0x2a2436)); } }
    }
    if j.est(Fete::SaintValentin) {
        for (i, (dx, dy)) in [(-5.0, -30.0), (1.0, -36.0), (6.0, -29.0)].into_iter().enumerate() {
            let (x, y) = (348.0 + dx + (t * 0.9 + i as f32).sin() * (1.4 + 4.0 * m.air.vent), sol(348.0) + dy + (t * 1.3 + i as f32 * 2.0).sin()); let c = [0xe85a68, 0xf79ab0, 0xd8486c][i];
            courbe(vec2(348.0, sol(348.0)), vec2(348.0 + dx * 0.3, y + 16.0), vec2(x, y + 4.4), 0.35, 0.35, l.o(0x6a5870)); coeur(x, y, 5.6, l.c(c)); ovale(x - 2.4, y - 2.0, 1.0, 1.4, alpha(l.c(0xffffff), 0.6));
        }
    }
    if j.est(Fete::PremierAvril) && debout(m) { avec(en(PHARE_X - 1.0, 160.0) * rot(0.14 + (t * 1.1).sin() * 0.05), || poisson_papier(l, 11.0, 1)); }
    if j.est(Fete::Paques) {
        for (i, x) in [128.0, 153.0, 206.0, 236.0, 283.0, 322.0, 352.0].into_iter().enumerate() { oeuf_peint(l, x, sol(x) - 0.6, 2.7, i); }
        for x in [138.0, 214.0, 250.0, 344.0] { for k in 0..3 { let k = k as f32; let b = vec2(x + (k - 1.0) * 2.8 + (t * 1.3 + x + k).sin() * (0.4 + m.air.vent), sol(x) - 7.0 - (k * 1.7).sin() * 1.6); courbe(vec2(x + (k - 1.0), sol(x) + 2.0), vec2(x + (k - 1.0) * 1.6, sol(x) - 3.0), b, 0.6, 0.5, l.c(0x7f9455)); for a in 0..5 { let u = Vec2::from_angle(a as f32 * 1.257) * 1.3; rond(b.x + u.x, b.y + u.y, 0.95, l.c(0xffe07a)); } rond(b.x, b.y, 0.9, l.c(0xf59a3c)); } }
    }
    if j.est(Fete::Musique) { enceinte(m, l, 222.0); enceinte(m, l, 356.0); }
    if j.est(Fete::QuatorzeJuillet) {
        let (x, y) = (322.0, sol(322.0) - 21.0); ligne(x, y, x, y - 22.0, 1.0, l.c(0xc8966a)); rond(x, y - 22.4, 1.0, l.c(0xffd86c));
        for (i, c) in [0x4a70b8, 0xfffdf6, 0xe2584c].into_iter().enumerate() { let g = |k: f32| (t * (3.0 + 3.0 * m.air.vent) - k * 0.5).sin() * 1.1 * k / 6.0; let x0 = i as f32 * 5.0; bande(x + x0, x + x0 + 5.0, 1.0, |p| y - 21.0 + g(p - x), |p| y - 11.0 + g(p - x), l.c(c)); }
    }
    if j.est(Fete::Chandeleur) {
        let (x, y) = (224.0, sol(224.0) + 1.0); ovale(x + 1.0, y + 0.4, 8.0, 1.3, alpha(l.o(0x4c5040), 0.4)); arrondi(x - 5.0, y - 8.0, 10.0, 8.0, 1.0, l.o(0x8a5c40)); ovale(x, y - 8.0, 5.0, 1.6, l.c(0xe0b888)); ovale(x, y - 9.0, 7.0, 1.5, l.c(0xffffff));
        for i in 0..9 { let d = (i as f32 * 2.1).sin() * 0.7; let h = y - 10.0 - i as f32 * 1.25; ovale(x + d, h + 0.5, 5.6, 1.3, l.o(0xd09448)); ovale(x + d, h, 5.6, 1.3, l.c(0xf4cc78)); } ovale(x + 0.4, y - 21.0, 2.8, 0.6, l.c(0xd89a4c));
        for i in 0..3 { let q = (t * 0.35 + i as f32 / 3.0).fract(); courbe(vec2(x - 2.0 + i as f32 * 2.0, y - 22.0 - q * 8.0), vec2(x + i as f32 * 2.0, y - 24.0 - q * 8.0), vec2(x - 2.0 + i as f32 * 2.0, y - 27.0 - q * 8.0), 0.7, 0.4, alpha(l.c(0xffffff), 0.6 * (1.0 - q))); }
    }
}

/// Ce qui vole devant le ciel, la nuit d'Halloween.
pub fn ciel_de_fete(m: &Monde, l: &Lumiere) {
    if !m.temps.est(Fete::Halloween) || l.nuit < 0.3 { return; }
    for i in 0..7 { let a = m.t * (0.35 + 0.04 * i as f32) + i as f32 * 0.9; let (x, y) = (PHARE_X - 40.0 + a.cos() * (70.0 + 16.0 * i as f32), 62.0 + (a * 2.0).sin() * 16.0 + i as f32 * 5.0); chauve_souris(x, y, 4.0 + 1.8 * hasard(i), (m.t * 13.0 + i as f32 * 2.0).sin(), alpha(l.devant, l.nuit)); }
}
/// La lune d'Halloween est orange.
pub fn lune_rousse(m: &Monde) -> bool { m.temps.est(Fete::Halloween) }

// ---------------------------------------------------------------- Les saisons.
fn sec(m: &Monde) -> bool { m.air.gris() < 0.4 && m.air.pluie + m.air.neige + m.air.grele < 0.05 }
/// Le feuillage du pin : ombre haute, ombre basse, lumière haute, lumière basse.
pub fn feuillage(m: &Monde) -> [u32; 4] {
    match m.temps.saison() { Saison::Printemps => [0x9cc078, 0x64885a, 0xc8dc90, 0x98bc70], Saison::Ete => [0x8fae72, 0x587452, 0xb4cc86, 0x86a566], Saison::Automne => [0xc88448, 0x945238, 0xf0b45c, 0xd88a48], Saison::Hiver => [0x7c9c90, 0x4c6c68, 0xdcecec, 0x98b8ac] }
}
pub fn papillon(l: &Lumiere, x: f32, y: f32, t: f32, c: u32) {
    let b = (t * 11.0).sin().abs() * 0.8 + 0.2;
    avec(en(x, y) * rot(-0.3), || { for s in [-1.0, 1.0] { avec(ech(s * b, 1.0), || { ovale(1.9, -1.2, 1.7, 1.9, l.c(c)); ovale(1.5, 1.3, 1.2, 1.3, l.c(0xfff3de)); }); } ligne(0.0, -1.6, 0.0, 2.0, 0.5, l.o(0x4a3a48)); });
}
fn feuille(l: &Lumiere, x: f32, y: f32, a: f32, i: i32) { avec(en(x, y) * rot(a), || trace("M-2.200 0C-1 -1.500 1 -1.500 2.400 0C1 1.300 -1 1.300 -2.200 0Z", l.c([0xf0a848, 0xd8743c, 0xe8c45c, 0xb85c38][i.rem_euclid(4) as usize]))); }

/// Ce que la saison pose sur l'île.
pub fn saison(m: &Monde, l: &Lumiere) {
    let t = m.t;
    if crate::hiver::est(m) { crate::hiver::decor(m, l); return; }
    // La neige recouvre tout ça.
    if m.neige_au_sol() > 0.2 { return; }
    match m.temps.saison() {
        Saison::Printemps => {
            if m.effet(Effet::Petales).is_none() { for i in 0..22 { let x = 126.0 + hasard(i * 7 + 3) * 236.0; let y = sol(x) + 0.6 + hasard(i + 50) * 2.4; fleur(l, x + (t * 1.3 + x * 0.05).sin() * (0.3 + m.air.vent), y - 2.6, i); ligne(x, y, x, y - 2.0, 0.4, l.c(0x7f9455)); } }
            for i in 0..16 { let (x, y) = (142.0 + (hasard(i * 3) - 0.5) * 52.0 + (t * 0.7).sin() * (0.8 + 2.2 * m.air.vent), 151.0 + hasard(i * 3 + 1) * 8.0 - 4.0 * (1.0 - (hasard(i * 3) - 0.5).abs() * 2.0)); rond(x, y, 1.0 + hasard(i) * 0.5, l.c(if i % 2 == 0 { 0xffd0dc } else { 0xfff0f4 })); }
            if sec(m) && l.nuit < 0.4 { for i in 0..4 { let a = t * 0.31 + i as f32 * 1.9; papillon(l, 238.0 + a.sin() * 96.0 + (t * 1.7 + i as f32).sin() * 6.0, 184.0 + (a * 2.3).cos() * 14.0 + (t * 3.1 + i as f32 * 2.0).sin() * 2.4, t + i as f32, [0xf4b45c, 0x8cb8ec, 0xf49ab0, 0xffe07a][i]); } }
        }
        Saison::Ete => {
            let (x, y) = (357.0, sol(357.0) + 1.0);
            // Le phare de sable prend la place du parasol.
            if !m.objets.contains_key(&Objet::Chateau) {
            arrondi(x - 13.0, y - 0.6, 17.0, 2.0, 0.6, l.c(0xf07c68)); for i in 0..3 { rect(x - 11.0 + i as f32 * 5.0, y - 0.6, 2.2, 2.0, l.c(0xfff3de)); }
            avec(en(x, y) * rot(0.16 + (t * 0.8).sin() * 0.03 * (1.0 + 2.0 * m.air.vent)), || {
                ligne(0.0, 0.0, 0.0, -29.0, 1.2, l.c(0xfff3de));
                for i in 0..6 { let (a, b) = (-3.1416 + i as f32 * 0.5236, -3.1416 + (i + 1) as f32 * 0.5236); let p = |a: f32| vec2(a.cos() * 16.0, -20.0 + a.sin() * 10.0); forme(&[vec2(0.0, -31.0), p(a), p((a + b) / 2.0) + vec2(0.0, -0.8), p(b)].map(|q| vec2(q.x, q.y.min(-20.0))), l.c(if i % 2 == 0 { 0xf7a04c } else { 0xfff3de })); }
                let v: Vec<Vec2> = (0..=6).map(|i| vec2(-16.0 + i as f32 * 5.33, -20.0)).collect(); for w in v.windows(2) { courbe(w[0], (w[0] + w[1]) * 0.5 + vec2(0.0, 2.2), w[1], 1.0, 1.0, l.o(0xe88640)); } rond(0.0, -31.4, 1.1, l.c(0xf07c68));
            });
            }
            avec(en(134.0, sol(134.0) - 2.4) * rot(0.4), || { rond(0.0, 0.0, 3.8, l.c(0xfffdf6)); for i in 0..3 { let a = i as f32 * 2.094; let u = |d: f32| Vec2::from_angle(a + d) * 3.8; forme(&[vec2(0.0, 0.0), u(-0.5), u(-0.17) * 1.03, u(0.17) * 1.03, u(0.5)], l.c([0xf07c68, 0x6cb0e0, 0xffd45c][i])); } });
        }
        Saison::Automne => {
            tas_de_feuilles(l, 142.0, sol(142.0) + 1.6, 0.75);
            for i in 0..26 { let x = 126.0 + hasard(i * 5 + 2) * 236.0; feuille(l, x, sol(x) + 0.8 + hasard(i + 30) * 2.4, hasard(i) * 6.0, i); }
            for i in 0..7 { let q = (t * 0.13 + i as f32 / 7.0).fract(); let x = 122.0 + hasard(i * 11) * 42.0 - q * 60.0 * m.air.vent + (q * 11.0 + i as f32).sin() * 5.0; feuille(l, x, 160.0 + q * (sol(x.max(120.0)) - 158.0), q * 9.0, i); }
            for (x, r) in [(252.0, 1.0), (256.5, 0.7), (331.0, 0.9)] { let y = sol(x) + 1.6; avec(en(x, y) * ech(r, r), || { arrondi(-1.1, -4.0, 2.2, 4.4, 0.8, l.c(0xfff3de)); trace("M-3.800 -3.400C-3.600 -7.400 3.600 -7.400 3.800 -3.400C1.600 -2.800 -1.600 -2.800 -3.800 -3.400Z", l.c(0xd8584c)); for (dx, dy) in [(-1.8, -4.6), (0.6, -5.4), (2.2, -4.2)] { rond(dx, dy, 0.55, l.c(0xffffff)); } }); }
        }
        Saison::Hiver => {}
    }
}
fn fleur(l: &Lumiere, x: f32, y: f32, i: i32) { for a in 0..5 { let u = Vec2::from_angle(a as f32 * 1.257 + i as f32) * 0.95; rond(x + u.x, y + u.y, 0.72, l.c([0xffffff, 0xf49ab0, 0xf07c68, 0xffe07a][i as usize % 4])); } rond(x, y, 0.6, l.c(if i % 4 == 3 { 0xd88a3c } else { 0xffd45c })); }
/// Il gèle : des stalactites au bord de la tente et de la galerie. Bien plus longues quand la pluie gèle, et jusque sous l'ardoise.
pub fn stalactites(m: &Monde, l: &Lumiere) {
    if m.air.gel < 0.05 { return; }
    let c = alpha(l.c(0xdcf2fc), 0.9 * m.air.gel); let g = m.air.verglas; let long = 1.0 + 1.5 * g;
    if g > 0.02 { for i in 0..9 { let d = -12.0 + i as f32 * 3.0; let (x, y) = (271.0 + d, sol(271.0) - 25.4 - 6.0 * (1.0 - d.abs() / 13.0)); courbe(vec2(x, y), vec2(x, y + 1.6), vec2(x, y + (2.4 + hasard(i + 70) * 4.6) * g), 1.2, 0.2, alpha(c, g)); } }
    if !m.enleves.contains(&Decor::Tente) { for i in 0..13 { let k = (i as f32 + 0.5) / 13.0; let y = sol(TENTE_X) + 1.0 - 28.0 + k * 7.0 + (k * 3.14).sin() * 3.4 + 5.6; courbe(vec2(138.0 + k * 52.0, y), vec2(138.0 + k * 52.0, y + 2.0), vec2(138.0 + k * 52.0, y + (3.0 + hasard(i) * 3.6) * long), 1.4, 0.2, c); } }
    if debout(m) { for i in 0..9 { let x = PHARE_X - 13.0 + i as f32 * 3.25; courbe(vec2(x, GALERIE_Y + 2.0), vec2(x, GALERIE_Y + 3.6), vec2(x, GALERIE_Y + 2.0 + (2.6 + hasard(i + 40) * 4.0) * long), 1.3, 0.2, c); } }
}
fn tas_de_feuilles(l: &Lumiere, x: f32, y: f32, r: f32) {
    avec(en(x, y) * ech(r, r), || { trace("M-15 0C-12 -4 -8 -10 -1 -11.600C7 -10.600 11 -4 15 0Z", l.o(0xb0643c)); for i in 0..44 { let k = hasard(i * 3) * 2.0 - 1.0; let h = (1.0 - k * k).max(0.0) * 11.4; feuille(l, k * 13.5, -hasard(i * 3 + 1) * h - 0.6, hasard(i) * 6.0, i); } });
}

fn trace_bonnet(x: f32, c: Color) { avec(en(x, -10.0), || trace("M-1.600 0C-1.600 -2.400 1.600 -2.400 1.600 0Z", c)); }
/// De temps en temps, quelque chose passe au loin : ce n'est pas la même chose selon la saison.
pub fn passage(m: &Monde, l: &Lumiere, v: &Vue) {
    const TOUR: f32 = 80.0;
    let n = (m.t / TOUR) as i32; let q = (m.t - n as f32 * TOUR - 12.0) / 42.0;
    if !(0.0..1.0).contains(&q) || hasard(n * 13 + m.alea) < 0.25 || !sec(m) || crate::effets::vidange(m) > 0.0 { return; }
    let x = v.x1 + 40.0 - q * (v.x1 - v.x0 + 80.0); let t = m.t;
    // Une fois sur deux, quelque chose qu'on voit toute l'année.
    if hasard(n * 17 + m.alea + 5) < 0.5 { crate::rares::au_loin(m, l, v, (hasard(n * 23 + m.alea + 9) * 4.0) as i32, x); return; }
    match (m.temps.saison(), l.nuit < 0.5) {
        // Une cane et ses petits.
        (Saison::Printemps, _) => for i in 0..5 {
            let (r, x) = if i == 0 { (1.0, x) } else { (0.55, x + 6.0 + i as f32 * 7.0) }; let y = HORIZON + 22.0 + (t * 2.2 - i as f32).sin() * 0.7;
            avec(en(x, y) * ech(r, r), || { let c = if i == 0 { 0xb08860 } else { 0xffe07a }; trace("M-6 0C-6 -3 -1 -4 3 -3L7.500 -5C7.500 -1 5 2 0 2C-4 2 -6 1.600 -6 0Z", l.c(c)); rond(-5.0, -4.6, 2.3, l.c(c)); trace("M-7 -5L-9.800 -4.400L-7 -3.600Z", l.c(0xf7a03c)); rond(-5.6, -5.2, 0.45, l.o(0x2a2436)); ligne(-8.0, 2.4, 8.0, 2.4, 0.7, alpha(l.c(0xffffff), 0.7)); });
        },
        // Une montgolfière.
        (Saison::Ete, true) => { let y = 58.0 + (t * 0.3).sin() * 5.0; avec(en(x, y + 14.0) * ech(0.66, 0.66), || {
            crate::ennuis::grande_montgolfiere(l, t, || for (x, c) in [(-1.8, 0x5c7ca8), (1.8, 0xe8604c)] { rond(x, -9.8, 1.5, l.c(0xf4ccb0)); trace_bonnet(x, l.c(c)); });
        }); }
        (Saison::Ete, false) => for i in 0..9 { let a = t * 0.4 + i as f32 * 2.1; let (x, y) = (210.0 + (a * 0.7).sin() * 90.0 + hasard(i) * 20.0, 186.0 + (a * 1.3).cos() * 16.0); let on = (t * 1.1 + i as f32 * 1.7).sin().max(0.0) * lisse(q * 8.0) * lisse((1.0 - q) * 8.0); lueur(x, y, 5.0, 5.0, hex(0xd8ff8a), 0.8 * on); rond(x, y, 0.7, alpha(hex(0xf4ffc0), on)); },
        // Les oies partent en V.
        (Saison::Automne, _) => for i in 0..9 {
            let k = ((i + 1) / 2) as f32; let s = if i % 2 == 0 { 1.0 } else { -1.0 }; let (x, y) = (x + k * 9.0, 44.0 + k * 4.4 * s + (t * 0.8).sin() * 2.0); let b = (t * 5.0 + i as f32 * 0.7).sin() * 2.0; let c = alpha(l.devant, 0.85);
            courbe(vec2(x - 1.0, y - 3.6 - b), vec2(x + 1.4, y - 2.0), vec2(x + 0.6, y), 0.5, 1.2, c); courbe(vec2(x + 0.6, y), vec2(x + 2.4, y + 1.0), vec2(x + 3.4, y + 2.4 - b * 0.6), 1.2, 0.5, c); ligne(x - 3.4, y - 0.4, x + 2.4, y, 1.1, c);
        },
        // Un phoque sur son glaçon.
        (Saison::Hiver, _) => { let y = HORIZON + 26.0 + (t * 1.3).sin() * 0.8; avec(en(x, y) * rot((t * 0.9).sin() * 0.03), || {
            trace("M-17 1L-14 -3L-4 -4.400L9 -3.800L16 -1L14 3L-13 3Z", l.c(0xf4fbff)); trace("M4 -4L9 -3.800L16 -1L14 3L2 3Z", l.o(0xbcdcec));
            trace("M-8 -4.400C-9 -9.600 -5.600 -12.600 -3 -11.600C0 -10.400 3 -6.600 9.400 -5.600L12 -8L12.600 -4.600C8 -3.200 -4 -3.400 -8 -4.400Z", l.c(0x8c94a8)); rond(-6.4, -9.8, 0.55, l.o(0x20202c)); rond(-8.0, -8.6, 0.6, l.o(0x3a3a48)); ligne(-7.6, -8.0, -10.0, -7.4, 0.25, l.c(0xffffff));
        }); }
    }
}

// ---------------------------------------------------------------- Les objets des scènes de l'année.
pub fn objet(m: &Monde, l: &Lumiere, o: Objet, a: &Acteur) {
    let t = m.t; let f = if a.gauche { -1.0 } else { 1.0 }; let marche = !a.arrive();
    match o {
        Objet::OeufPaques(i) => oeuf_peint(l, a.x, a.y - 1.0, 3.6, i as usize),
        Objet::Seau => {
            // Il se remplit quand le crabe passe.
            let n = [128.0, 214.0, 254.0].iter().filter(|x| a.x > **x).count();
            for i in 0..n { oeuf_peint(l, a.x - 2.6 + i as f32 * 2.6, a.y - 6.4, 2.6, i); }
            avec(en(a.x, a.y), || { trace("M-5 -6L5 -6L3.800 1L-3.800 1Z", l.c(0xf0705c)); trace("M1.600 -6L5 -6L3.800 1L1.200 1Z", l.o(0xd4584c)); arrondi(-5.6, -6.8, 11.2, 1.5, 0.7, l.c(0xffd860)); eclat(-0.6, -2.4, 2.0, l.c(0xffd860)); });
        }
        Objet::TableDeux => avec(en(a.x, a.y + 1.0), || {
            ovale(1.0, 0.0, 15.0, 1.6, alpha(l.o(0x4c5040), 0.4)); for s in [-1.0, 1.0] { arrondi(s * 18.0 - 4.0, -7.6, 8.0, 7.6, 0.8, l.o(0xb8845c)); arrondi(s * 18.0 - 4.4, -8.6, 8.8, 1.8, 0.7, l.c(0xe0b080)); }
            ligne(0.0, 0.0, 0.0, -14.0, 2.0, l.o(0x8a5c40)); trace("M-12 -15L12 -15L10 -7L6.600 -9.400L3.400 -7L0 -9.400L-3.400 -7L-6.600 -9.400L-10 -7Z", l.c(0xe85a68)); trace("M3 -15L12 -15L10 -7L6.600 -9.400L3.600 -7.200Z", l.o(0xd04a5c)); ovale(0.0, -15.0, 12.0, 1.8, l.c(0xf4707c));
            for s in [-7.0, 7.0] { ovale(s, -15.4, 3.4, 0.9, l.c(0xffffff)); }
            rect(-0.8, -22.0, 1.6, 6.6, l.c(0xfff8ec)); let k = (t * 11.0).sin() * 0.3; lueur(0.0, -24.0, 22.0, 20.0, hex(0xffc060), 0.5 + 0.1 * k); trace("M0 -26.600C1.400 -24.600 1.200 -22.400 0 -22.200C-1.200 -22.400 -1.400 -24.600 0 -26.600Z", hex(0xffd45c));
        }),
        Objet::Traineau => {
            // Coincé dans le phare, il penche.
            let pris = !marche && a.y < 90.0;
            avec(en(a.x, a.y) * ech(f, 1.0) * rot(if pris { 0.5 + (t * 9.0).sin() * 0.02 } else { -0.06 + (t * 3.0).sin() * 0.03 }), || {
                for i in 0..2 { let x = 30.0 + i as f32 * 17.0; if m.objets.contains_key(&Objet::Renne) && i == 1 { continue; } avec(en(x, -2.0 + (t * 8.0 + i as f32).sin()), || renne(l, t, true)); ligne(12.0, -3.0, x - 6.0, -4.0, 0.5, l.o(0x8a4c3c)); }
                courbe(vec2(-15.0, 6.0), vec2(6.0, 7.4), vec2(17.0, 0.0), 1.3, 1.0, l.c(0xffd86c)); for x in [-8.0, 6.0] { ligne(x, 6.4, x, 1.0, 0.9, l.c(0xf0c050)); }
                trace("M-15 -9C-15 -1 -10 2 -4 2L10 2C13 1 14 -4 13 -7C9 -5 6 -4 0 -4.600C-5 -5 -9 -9 -15 -9Z", l.c(0xd8483c)); trace("M2 -4.400C6 -4 9 -5 13 -7C14 -4 13 1 10 2L4 2C5 0 4 -3 2 -4.400Z", l.o(0xbc3c38));
                trace("M-13 -7C-17 -17 -7 -19 -4 -12C-3 -8 -4 -5 -6 -4Z", l.c(0xb8845c)); rond(-9.0, -15.4, 1.4, l.c(0xf4d070));
                // Le père Noël tient les rênes, et sa hotte.
                ovale(3.0, -8.0, 5.0, 5.4, l.c(0xe85448)); rect(-1.6, -7.4, 9.4, 1.4, l.o(0x3a3448)); rond(4.0, -14.6, 3.2, l.c(0xf4ccb0)); trace("M1.600 -14C2 -9.400 7 -8.600 7.800 -13.600C6 -12.600 4 -13 3.600 -14.400Z", l.c(0xffffff)); trace("M0.800 -16.400C1 -21 5.600 -21.600 7 -16.800L0.800 -15.600Z", l.c(0xe85448)); arrondi(0.4, -17.2, 7.4, 1.8, 0.9, l.c(0xffffff)); rond(-0.6, -19.4, 1.3, l.c(0xffffff)); courbe(vec2(1.6, -19.6), vec2(-0.2, -21.6), vec2(-0.6, -19.8), 2.0, 1.2, l.c(0xe85448)); rond(5.4, -14.8, 0.45, l.o(0x2a2436)); rond(7.2, -13.8, 0.8, l.c(0xf0988c)); trait_(vec2(4.0, -9.6), vec2(10.0, -7.6), 2.2, l.o(0xd04a40)); rond(10.4, -7.4, 1.2, l.o(0x3a3448));
            });
            if !pris && marche { for i in 0..14 { let q = (t * 0.9 + i as f32 / 14.0).fract(); eclat(a.x - f * (18.0 + q * 46.0), a.y + 4.0 + (hasard(i) - 0.5) * 16.0 * q, 2.6 * (1.0 - q), alpha(hex(0xffe8a0), 1.0 - q)); } }
        }
        Objet::Renne => if marche || m.gag(Gag::Attelage).is_some() { avec(en(a.x, a.y - 8.0) * ech(f, 1.0), || renne(l, t, true)); } else {
            avec(en(a.x, a.y + 1.0), || { ovale(1.0, 0.0, 13.0, 1.6, alpha(l.o(0x4c5040), 0.4)); ovale(0.0, -5.0 - (t * 1.4).sin() * 0.3, 10.4, 5.8, mix(l.c(0xd09a6c), hex(0xc08a60), 0.4 * l.nuit)); ovale(-1.0, -1.8, 8.6, 2.4, mix(l.o(0xb07c54), hex(0x8c6048), 0.4 * l.nuit)); ovale(8.6, -4.6, 1.9, 1.5, l.c(0xfff3de)); for x in [-5.0, 3.0] { arrondi(x, -1.6, 7.0, 2.2, 1.0, l.o(0x7c5440)); } avec(en(-9.4, -5.4) * ech(-1.0, 1.0) * rot(0.42), || tete_renne(l, t, true)); });
        },
        Objet::Feuilles => tas_de_feuilles(l, a.x, a.y + 2.0, 0.35 + 0.95 * lisse(a.age / 3.6)),
        Objet::Chaise => avec(en(a.x, a.y + 1.0) * ech(-1.0, 1.0), || {
            ovale(1.0, 0.2, 17.0, 1.6, alpha(l.o(0x4c5040), 0.4)); ligne(-15.0, 0.0, 9.0, -13.0, 1.5, l.o(0xb8845c)); ligne(13.0, 0.0, -9.0, -12.0, 1.5, l.c(0xe0b080)); ligne(9.0, -12.6, 17.0, -27.0, 1.5, l.c(0xe0b080)); ligne(-15.0, -5.0, -9.0, -5.4, 1.4, l.c(0xe0b080));
            for i in 0..5 { let c = l.c(if i % 2 == 0 { 0xe8604c } else { 0xfff8ec }); let d = |k: f32| vec2(-11.0, -9.6).lerp(vec2(8.0, -7.0), k); courbe(d(i as f32 / 5.0), d((i as f32 + 0.5) / 5.0) + vec2(0.0, 1.0), d((i + 1) as f32 / 5.0), 2.8, 2.8, c); let e = |k: f32| vec2(8.0, -7.0).lerp(vec2(16.0, -26.0), k); trait_(e(i as f32 / 5.0), e((i + 1) as f32 / 5.0), 2.8, c); }
        }),
        Objet::Boule => { let bas = a.y > 200.0; ovale(a.x, a.y, if bas { 4.4 } else { 2.8 }, if bas { 1.5 } else { 2.7 }, l.c(0xf79ab0)); ovale(a.x - 0.8, a.y - 0.8, 1.0, 0.6, l.c(0xffd8e0)); }
        Objet::Pendule => {
            let s = m.heros.pose == Pose::CoupDePied || m.decale(); let b = if s { (t * 34.0).sin() * 0.05 } else { 0.0 };
            avec(en(a.x, a.y + 1.0) * rot(b), || {
                ovale(1.0, 0.0, 9.0, 1.5, alpha(l.o(0x4c5040), 0.4)); arrondi(-7.0, -2.6, 14.0, 3.0, 0.6, l.o(0x7c5040)); arrondi(-5.6, -26.0, 11.2, 24.0, 0.6, l.c(0xa8704c)); rect(2.4, -26.0, 3.2, 24.0, l.o(0x8c5c44)); arrondi(-3.4, -23.0, 6.8, 18.0, 0.6, l.o(0x4a3438));
                avec(en(0.0, -23.0) * rot((t * if s { 14.0 } else { 3.2 }).sin() * 0.16), || { ligne(0.0, 0.0, 0.0, 14.0, 0.5, l.c(0xf0c860)); rond(0.0, 14.4, 1.8, l.c(0xffd86c)); });
                trace("M-7.600 -40L0 -45L7.600 -40L7.600 -25.600L-7.600 -25.600Z", l.c(0xb87c54)); rond(0.0, -33.4, 6.2, l.c(0xffd86c)); rond(0.0, -33.4, 5.2, l.c(0xfffdf4));
                for i in 0..12 { let u = Vec2::from_angle(i as f32 * 0.5236); ligne(u.x * 4.2, -33.4 + u.y * 4.2, u.x * 4.8, -33.4 + u.y * 4.8, 0.4, l.o(0x4a4048)); }
                let h = m.temps.heure; for (a, r, e) in [(h / 12.0, 2.8, 0.9), (h.fract(), 4.2, 0.6)] { let u = Vec2::from_angle(a * std::f32::consts::TAU - 1.5708) * r; ligne(0.0, -33.4, u.x, -33.4 + u.y, e, l.o(0x2a2436)); } rond(0.0, -33.4, 0.7, l.c(0xd8584c));
            });
        }
        _ => {}
    }
}
fn tete_renne(l: &Lumiere, t: f32, dort: bool) {
    courbe(vec2(0.0, -2.0), vec2(-3.0, -7.0), vec2(-1.0, -11.0), 0.9, 0.6, l.o(0x8a6448)); courbe(vec2(-1.6, -6.0), vec2(-4.6, -7.0), vec2(-5.0, -10.0), 0.7, 0.5, l.o(0x8a6448)); courbe(vec2(1.0, -2.0), vec2(2.0, -7.0), vec2(5.0, -9.6), 0.9, 0.6, l.c(0xa87c58)); courbe(vec2(1.8, -5.6), vec2(4.6, -5.4), vec2(6.4, -6.6), 0.7, 0.5, l.c(0xa87c58));
    trait_(vec2(-1.0, 0.0), vec2(-3.8, -1.6), 1.4, l.o(0x946444)); trace("M-2.600 -2.400C0 -4 3 -2.600 6.400 0.200C8 1.600 7 3.400 5 3.200C1.600 3.200 -2.600 2.400 -2.600 -2.400Z", mix(l.c(0xb88460), hex(0xb88460), if dort { 0.4 * l.nuit } else { 0.0 }));
    let k = 0.6 + 0.3 * (t * 2.0).sin(); lueur(7.0, 1.2, 6.0, 6.0, hex(0xff5040), k * 0.8); rond(6.8, 1.2, 1.5, hex(0xf04838));
    if dort { ligne(1.2, -0.8, 2.8, -0.4, 0.5, l.o(0x2a2436)); } else { rond(2.0, -0.6, 0.6, l.o(0x2a2436)); }
}
fn renne(l: &Lumiere, t: f32, court: bool) {
    let w = if court { (t * 12.0).sin() } else { 0.0 };
    for (x, s) in [(-4.0, 1.0), (4.0, -1.0), (-6.0, -1.0), (2.6, 1.0)] { trait_(vec2(x, 2.0), vec2(x + s * w * 3.6, 9.0), 1.5, l.o(0x946444)); }
    ovale(-1.0, 0.0, 7.6, 3.8, l.c(0xb07c54)); ovale(-8.4, -1.6, 1.8, 1.4, l.c(0xfff3de)); courbe(vec2(4.6, -1.0), vec2(7.0, -3.0), vec2(8.0, -7.0), 4.2, 3.0, l.c(0xb07c54)); rect(5.0, -5.6, 4.4, 1.3, l.c(0xd8483c)); avec(en(8.4, -8.6), || tete_renne(l, t, false));
}

/// Les effets des scènes de l'année, devant tout le monde.
pub fn effets(m: &Monde, l: &Lumiere) {
    let s = |f: Effet| m.effet(f);
    if let Some(t) = s(Effet::Petales) {
        // Toutes les fleurs de l'île s'en vont d'un coup.
        for i in 0..70 { let k = (t - hasard(i) * 0.25) / 2.4; if (0.0..1.0).contains(&k) { let x = 126.0 + hasard(i * 7 + 3) * 236.0; let d = 1.0 - (1.0 - k).powi(2); fleur(l, x + d * (90.0 + hasard(i + 9) * 150.0), sol(x) - 3.0 - (k * 3.1416 * 0.8).sin() * (24.0 + hasard(i + 5) * 70.0), i); } }
        for i in 0..14 { let k = t / 0.7; if k < 1.0 { let a = (i as f32 / 14.0 - 0.5) * 1.1; let u = Vec2::from_angle(a); let o = vec2(m.heros.x + 6.0, m.heros.y - 26.0); trait_(o + u * (10.0 + 60.0 * k), o + u * (22.0 + 90.0 * k), 1.4, alpha(l.c(0xffffff), 0.8 * (1.0 - k))); } }
    }
    if let Some(t) = s(Effet::Papillons) { for i in 0..9 { let i = i as f32; let a = t * (1.1 + 0.07 * i) + i * 0.7; let k = lisse(t / 3.0); papillon(l, m.heros.x + 4.0 + a.cos() * (12.0 + i * 1.8) * (2.4 - 1.4 * k), m.heros.y - 34.0 + (a * 1.6).sin() * 13.0 - 30.0 * (1.0 - k), t + i, [0xf4b45c, 0x8cb8ec, 0xf49ab0, 0xffe07a][i as usize % 4]); } }
    if let Some(t) = s(Effet::Envol) {
        // La mouette a plongé dans le tas.
        for i in 0..80 { let k = t / (1.6 + hasard(i)); if k < 1.0 { let a = -0.3 - hasard(i * 3) * 2.54; let v = 60.0 + hasard(i * 3 + 1) * 110.0; let (x, y) = (226.0 + a.cos() * v * t * 0.7 - 14.0 * m.air.vent * t, 198.0 + a.sin() * v * t + 78.0 * t * t); if y < 208.0 { feuille(l, x, y, t * 6.0 + i as f32, i); } } }
    }
    if let Some(t) = s(Effet::Bouquet) {
        // Bleu, blanc, rouge, et un peu trop près.
        for i in 0..14 {
            let k = (t - i as f32 * 0.16) / 1.3; if !(0.0..1.0).contains(&k) { continue; }
            let (x, y) = (PHARE_X + (hasard(i * 5) - 0.5) * 150.0, 58.0 + (hasard(i * 5 + 1) - 0.5) * 60.0); let c = hex([0x6c9cff, 0xffffff, 0xff6858][i as usize % 3]);
            let d = 1.0 - (1.0 - k).powi(3); let a = 1.0 - k * k; lueur(x, y, 60.0 * d + 8.0, 60.0 * d + 8.0, c, 0.4 * a);
            for j in 0..26 { let u = Vec2::from_angle(j as f32 * 0.2417) * (0.75 + 0.35 * hasard(i * 40 + j)); let o = vec2(x, y + 14.0 * k * k); trait_(o + u * 40.0 * d * 0.62, o + u * 40.0 * d, 1.7 * a, alpha(c, a)); }
        }
    }
}
