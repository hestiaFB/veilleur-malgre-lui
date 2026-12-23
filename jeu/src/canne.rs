//! Sa canne à pêche. Il n'y en a qu'une : elle attend au bout de l'île, contre son banc, il la prend pour pêcher et il la repose.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Le moulinet, la poignée et la canne, de la main au bout. `plie` : le point qui la courbe.
fn trace(l: &Lumiere, g: Vec2, plie: Vec2, bout: Vec2) {
    let u = (plie - g).normalize_or_zero(); let n = vec2(-u.y, u.x);
    courbe(g - u * 4.8, plie, bout, 1.2, 0.4, l.c(0xb8825a));
    trait_(g - u * 5.0, g + u * 2.4, 1.7, l.o(0x7a4c44));
    let r = g + u * 4.2 + n * 1.5; rond(r.x, r.y, 1.5, l.o(0x59606e)); rond(r.x, r.y, 0.7, l.c(0xc8d2de));
}
fn flotteur(l: &Lumiere, x: f32, y: f32) { rond(x, y, 1.5, l.c(0xfff6ea)); avec(en(x, y), || crate::pinceau::trace("M-1.500 0C-1.500 -2 1.500 -2 1.500 0Z", l.c(0xe8604c))); }
fn fil(l: &Lumiere, a: Vec2, c: Vec2, b: Vec2) { courbe(a, c, b, 0.24, 0.24, alpha(l.c(0xffffff), 0.8)); }

/// Il tire : un poisson, une botte, ou quelque chose de beaucoup trop gros pour lui.
pub fn combat(m: &Monde) -> bool { prise(m).is_some() }
/// Tout ce qui peut mordre.
const PRISES: [Objet; 8] = [Objet::Bouchon, Objet::Poisson, Objet::Botte, Objet::Conserve, Objet::Pneu, Objet::Reveil, Objet::Calecon, Objet::PecheInterdite];
/// Ce qui est au bout du fil.
fn prise(m: &Monde) -> Option<(Objet, &Acteur)> {
    if m.heros.haut || m.heros.pose != Pose::Tire || m.heros.x > 130.0 { return None; }
    PRISES.into_iter().find_map(|o| m.objets.get(&o).map(|a| (o, a)))
}
pub fn au_bout(m: &Monde, o: Objet) -> bool { prise(m).is_some_and(|(p, _)| p == o) }
/// Encore sous l'eau : on ne voit que le remous, qui part d'un côté puis de l'autre.
pub fn sous_l_eau(a: &Acteur) -> bool { a.y > 226.0 }
pub fn remous(m: &Monde, a: &Acteur) -> f32 { a.x + (m.t * 5.3).sin() * 5.0 + (m.t * 13.0).sin() * 1.4 }
/// Il la tient : il pêche, il sursaute parce que ça mord, ou il tire.
fn peche(m: &Monde) -> bool { !m.heros.haut && (m.heros.pose == Pose::Peche || m.heros.pose == Pose::Surprise && m.heros.avant == Pose::Peche && m.heros.x < 130.0) }

/// Posée contre le banc, le fil enroulé, le flotteur qui se balance.
pub fn posee(m: &Monde, l: &Lumiere) {
    if combat(m) || peche(m) { return; }
    let y = sol(112.0); let b = (m.t * 1.3).sin() * (0.3 + 1.2 * m.air.vent);
    let bout = vec2(97.5 + b * 0.3, y - 35.0);
    trace(l, vec2(111.4, y - 4.4), vec2(107.5, y - 18.0), bout);
    fil(l, bout, bout + vec2(b * 0.4, 4.0), bout + vec2(b, 8.0)); flotteur(l, bout.x + b, bout.y + 8.6);
}

/// Dans ses mains. L'origine et l'échelle sont celles du gardien.
pub fn tenue(m: &Monde, l: &Lumiere, mains: [Vec2; 2], ech_: f32) {
    let (g, t) = (mains[1], m.t);
    if let Some((o, a)) = prise(m) {
        let f = if m.heros.gauche { -1.0 } else { 1.0 };
        let la = match o { Objet::Bouchon => vec2(a.x, a.y - 8.0 - crate::fins::CHAINE), _ if sous_l_eau(a) => vec2(remous(m, a), 229.0), _ => vec2(a.x, a.y - 7.0) }; let b = vec2((la.x - m.heros.x) / (f * ech_), (la.y - m.heros.y) / ech_);
        // Tant que ça résiste, elle plie en deux et elle tremble. Quand ça lâche, elle se redresse d'un coup.
        let q = if sous_l_eau(a) { 1.0 } else { 0.0 }; let v = (t * 31.0).sin() * 0.7 * q + (t * 2.4).sin() * 1.2 * q;
        let bout = g + vec2(17.0, -17.0).lerp(vec2(20.0, 0.5 + v), q);
        trace(l, g, g + vec2(9.0, -9.0).lerp(vec2(13.0, -17.0 + v), q), bout);
        fil(l, bout, (bout + b) * 0.5 + vec2(0.0, 5.0 * (1.0 - q)), b);
    } else if peche(m) {
        let bout = g + vec2(19.0, -15.0);
        trace(l, g, g + vec2(9.0, -6.0), bout);
        // Quand ça mord, le flotteur plonge.
        let b = (223.0 - m.heros.y) / 1.06 + if m.heros.pose == Pose::Surprise { (t * 22.0).sin() * 1.6 + 1.0 } else { (t * 2.0).sin() * 1.1 };
        fil(l, bout, bout + vec2(1.5, (b - bout.y) * 0.5), vec2(bout.x, b)); flotteur(l, bout.x, b);
    }
}

/// Au bout de sa ligne : un remous, puis la prise pendue au fil. Le poisson se débat, le reste se balance.
pub fn pendue(m: &Monde, l: &Lumiere, o: Objet, a: &Acteur) {
    if sous_l_eau(a) { crate::visiteurs::ecume(m, l, remous(m, a), 231.0, 13.0); return; }
    if o == Objet::Poisson { avec(en(a.x, a.y) * rot(1.5708 + (m.t * 17.0).sin() * 0.3), || crate::visiteurs::poisson(l)); return; }
    avec(en(a.x, a.y - 7.0) * rot((m.t * 3.0).sin() * 0.16) * en(0.0, 7.0), || chose(l, o, m.t));
    for i in 0..3 { let q = (m.t * 1.5 + i as f32 / 3.0).fract(); ovale(a.x - 3.0 + i as f32 * 3.0, a.y + 5.0 + q * q * 18.0, 0.5, 0.9, alpha(l.c(0xa8dcf4), 1.0 - q)); }
}
/// Dans ses mains, puis très loin : elle tourne sur elle-même.
pub fn lachee(m: &Monde, l: &Lumiere, o: Objet, a: &Acteur) { avec(en(a.x, a.y) * rot(if !a.arrive() && a.v > 100.0 { m.t * 11.0 } else { 0.0 }), || chose(l, o, m.t)); }

/// Un anneau de rayon `r`, épais de `e`.
fn roue(r: f32, e: f32, c: Color) { for i in 0..20 { let u = |i: i32| Vec2::from_angle(i as f32 * 0.31416) * r; trait_(u(i), u(i + 1), e, c); } }

/// Ce qu'il pêche sans le vouloir, le haut vers (0, -7).
fn chose(l: &Lumiere, o: Objet, t: f32) {
    use crate::pinceau::trace;
    match o {
        Objet::Conserve => {
            trace("M-4 -4L4 -4L4 5C2 6.200 -2 6.200 -4 5Z", l.c(0xc8d2de)); trace("M1.400 -4L4 -4L4 5C3 5.700 2 5.900 1.400 5.900Z", l.o(0x9aa4b4));
            rect(-4.0, -2.0, 8.0, 5.0, l.c(0xe8604c)); trace("M-2.800 0.500C-1.400 -1.400 0.800 -1.200 1.600 0.300L3 -0.900L3 1.900L1.600 0.700C0.800 2.200 -1.400 2.400 -2.800 0.500Z", l.c(0xfff3de));
            ovale(0.0, -4.0, 4.0, 1.2, l.o(0x59606e)); avec(en(3.4, -4.2) * rot(-0.9), || { ovale(0.0, -2.6, 1.1, 3.0, l.c(0xdfe6ee)); });
        }
        Objet::Pneu => {
            roue(6.4, 4.2, l.o(0x34384a)); roue(6.7, 1.1, l.c(0x59606e));
            for i in 0..10 { let a = i as f32 * 0.6283; let u = Vec2::from_angle(a); trait_(u * 7.8, u * 8.7, 1.3, l.o(0x34384a)); }
            // Il est là-dessous depuis longtemps.
            courbe(vec2(-3.0, -5.6), vec2(-6.4, 0.0), vec2(-4.2, 7.0), 1.3, 0.5, l.c(0x6a9c5c)); courbe(vec2(2.0, 5.6), vec2(4.4, 8.0), vec2(3.0, 11.0), 1.2, 0.4, l.c(0x6a9c5c));
        }
        Objet::Reveil => avec(en((t * 61.0).sin() * 0.7, 0.0) * rot((t * 47.0).sin() * 0.09), || {
            for s in [-1.0, 1.0] { trait_(vec2(s * 2.6, 4.0), vec2(s * 4.2, 6.6), 1.2, l.o(0x59606e)); avec(en(s * 3.4, -5.0) * rot(s * 0.6), || trace("M-2.300 1.200C-2.300 -2 2.300 -2 2.300 1.200Z", l.c(0xf0b848))); }
            rond(0.0, 0.0, 5.6, l.o(0xc8483c)); rond(-0.2, -0.2, 5.1, l.c(0xe8604c)); rond(0.0, 0.0, 3.9, l.c(0xfff6e4));
            trait_(Vec2::ZERO, vec2(0.0, -2.9), 0.7, l.o(0x34405c)); trait_(Vec2::ZERO, vec2(1.8, 1.0), 0.8, l.o(0x34405c)); trait_(vec2(0.0, -5.2), vec2((t * 47.0).sin() * 1.6, -7.2), 0.7, l.o(0x59606e));
            for s in [-1.0, 1.0] { for k in 0..2 { let r = 8.0 + k as f32 * 2.2; courbe(vec2(s * r, -4.4), vec2(s * (r + 1.4), -1.8), vec2(s * r, 0.8), 0.6, 0.6, alpha(l.c(0xfff3a8), 0.5 + 0.5 * (t * 30.0 + k as f32 * 2.0).sin())); } }
        }),
        Objet::Calecon => {
            let b = (t * 4.0).sin() * 0.5;
            forme(&[vec2(-5.6, -5.4), vec2(5.6, -5.4), vec2(7.0 + b, 5.4), vec2(1.2 + b, 5.8), vec2(0.0, 0.6), vec2(-1.2 + b, 5.8), vec2(-7.0 + b, 5.4)], P::V(-6.0, l.c(0xfffaf0), 6.0, l.o(0xe4d8dc)));
            arrondi(-5.9, -6.9, 11.8, 2.2, 0.8, l.c(0x5c94cc));
            for (x, y) in [(-3.6, -1.6), (3.4, -1.8), (-4.4, 3.0), (4.4, 2.8), (0.0, -2.6)] { avec(en(x, y) * ech(0.2, 0.2), || trace("M0 6C-9 0 -8 -6 -4 -6C-1.500 -6 0 -4 0 -3C0 -4 1.500 -6 4 -6C8 -6 9 0 0 6Z", l.c(0xe8604c))); }
        }
        Objet::PecheInterdite => {
            rect(-0.9, 2.0, 1.8, 11.0, l.o(0x8a5a44)); rond(0.0, -1.0, 6.6, l.c(0xe04838)); rond(0.0, -1.0, 5.0, l.c(0xfffaf0));
            avec(en(-0.2, -1.0) * ech(0.5, 0.5), || trace("M-6 0C-3 -4 2.500 -3.600 4.500 -0.500L8 -3.200L7.500 0.300L8 3.400L4.500 1C2.500 3.800 -3 4 -6 0Z", l.o(0x34405c)));
            trait_(vec2(-3.7, -4.7), vec2(3.7, 2.7), 1.3, l.c(0xe04838));
        }
        _ => crate::visiteurs::botte(l),
    }
}

/// Les poissons mis à sécher sous la toile de l'abri. Il accroche le nouveau au bout, et pousse les autres.
pub fn seches(m: &Monde, l: &Lumiere) {
    let (n, k) = m.seches; if n == 0 || m.enleves.contains(&Decor::Tente) { return; }
    let y = sol(TENTE_X) - 19.6; let g = lisse(k / 0.5);
    ligne(168.0, y - 0.6, 188.0 + 14.0 * lisse(n as f32 / 3.0), y + 1.6, 0.4, l.o(0xd8c8b0));
    for i in 0..n { let r = (n - 1 - i) as f32 - if i + 1 < n { 1.0 - g } else { 0.0 }; let x = 174.0 + r * 6.4;
        let b = (m.t * 1.7 + i as f32 * 1.3).sin() * (0.05 + 0.2 * m.air.vent) + if i + 1 == n { (k * 14.0).sin() * 0.5 * (1.0 - k / 1.6).max(0.0) } else { 0.0 };
        avec(en(x, y + r * 0.12) * rot(1.5708 + b) * en(6.4, 0.0) * ech(0.86, 0.86), || crate::visiteurs::poisson(l)); arrondi(x - 0.7, y - 1.6, 1.4, 2.8, 0.4, l.c(0xf0b848)); }
}

/// Elle se sert dans le seau : elle plonge la tête, elle prend, elle relève, elle avale tout rond.
pub const PRIS: f32 = 0.42; pub const AVALE: f32 = 1.5;
pub fn mouette(m: &Monde) -> Option<crate::sieste::Bete> {
    let q = m.vol_au_seau()?;
    let plonge = lisse(q / 0.22) * (1.0 - lisse((q - PRIS - 0.06) / 0.2)); let fouille = plonge * (m.t * 30.0).sin() * 0.06;
    let leve = lisse((q - 0.62) / 0.2) * (1.0 - lisse((q - 1.3) / 0.18)); let hop = leve * (m.t * 16.0).sin() * 0.06;
    Some(crate::sieste::Bete { sens: -1.0, corps: 0.62 * plonge - 0.22 * leve + fouille, tete: 1.05 * plonge - 0.7 * leve + hop, tasse: 0.0 })
}
/// Le poisson dans son bec, la tête la première. L'origine est à la tête de la mouette.
pub fn au_bec(m: &Monde, l: &Lumiere) {
    let Some(q) = m.vol_au_seau() else { return }; if !(PRIS..AVALE - 0.1).contains(&q) { return; }
    let k = lisse((q - 0.85) / 0.45);
    avec(en(12.4 - 8.0 * k, -2.6 + 0.6 * k) * rot(-0.25 + (m.t * 24.0).sin() * 0.14 * (1.0 - k)) * ech(0.95 - 0.75 * k, 0.95 - 0.5 * k), || crate::visiteurs::poisson(l));
}

/// Un poisson, de la mer au seau.
pub fn poisson() -> Vec<Etape> {
    let o = Objet::Poisson; let mut v = mord(o, 1.1);
    v.extend([Etape::Pose(Pose::Tire, 0.4), Etape::Pose(Pose::Lance, 0.2), Etape::Aller(o, 121.0, 160.0, 120.0), Etape::Rejoindre(o), Etape::Aller(o, 135.0, 196.0, 120.0), Etape::Rejoindre(o), Etape::AuSeau, Etape::Pose(Pose::Mouais, 1.0)]); v
}
/// Autre chose. Il le regarde, il s'énerve, et ça repart d'où ça vient.
pub fn autre(o: Objet, force: f32, colere: &[Etape]) -> Vec<Etape> {
    let mut v = mord(o, force);
    v.extend([Etape::Pose(Pose::Tire, 0.6), Etape::Aller(o, 112.0, 187.0, 60.0), Etape::Rejoindre(o)]); v.extend_from_slice(colere);
    v.extend([Etape::Pose(Pose::Lance, 0.12), Etape::Aller(o, 66.0, 150.0, 210.0), Etape::Pose(Pose::Lance, 0.2), Etape::Pose(Pose::Poing, 0.0), Etape::Rejoindre(o), Etape::Aller(o, 22.0, 232.0, 230.0), Etape::Rejoindre(o), Etape::Plouf(22.0, 230.0), Etape::Cacher(o), Etape::Pose(Pose::Poing, 0.5)]); v
}
/// Ça mord, il sursaute, il tire, et ça sort de l'eau au bout du fil.
fn mord(o: Objet, force: f32) -> Vec<Etape> {
    vec![Etape::Pose(Pose::Surprise, 0.5), Etape::Montrer(o, 88.0, 234.0), Etape::Pose(Pose::Tire, force), Etape::Plouf(88.0, 230.0), Etape::Aller(o, 98.0, 191.0, 105.0), Etape::Rejoindre(o)]
}
