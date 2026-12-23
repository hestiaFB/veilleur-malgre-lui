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
/// Ce qui est au bout du fil.
fn prise(m: &Monde) -> Option<(Objet, &Acteur)> {
    if m.heros.haut || m.heros.pose != Pose::Tire || m.heros.x > 130.0 { return None; }
    [Objet::Bouchon, Objet::Poisson, Objet::Botte].into_iter().find_map(|o| m.objets.get(&o).map(|a| (o, a)))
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
