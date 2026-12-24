//! Le balai, et le crabe qui n'est pas d'accord. Tout part du bout des poils : c'est là que ça touche, que ça pousse, et que ça s'accroche.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Du haut du manche au bout des poils, dans le repère du gardien. Et la taille du gardien.
const LONG: f32 = 25.0;
const TAILLE: f32 = 1.14;
/// Les moments : la pichenette du bout des poils, la poussée, le grand coup, le crabe qui s'accroche, le lancer, l'eau, et sa nouvelle coiffure.
const TAPE: f32 = 2.6; const POUSSE: (f32, f32) = (3.3, 5.3); const COUP: f32 = 8.3; const PINCE: f32 = 11.2; const LEVE: f32 = 12.9; const TOUR: f32 = 14.7; const LACHE: f32 = 16.3; const EAU: f32 = 17.5; const COIFFE: f32 = 18.6;
/// Avant tout ça, il traverse avec son balai sur l'épaule : il part du milieu, et passe derrière le feu.
const TRAJET: f32 = 1.4; const MILIEU: f32 = 244.0; const DEPART: f32 = 191.0; const ARRIVEE: f32 = 168.0;
fn film(m: &Monde) -> Option<f32> { m.gag(Gag::Balai).map(|q| q - TRAJET) }
const MER: Vec2 = vec2(84.0, 226.0);

/// Le haut du manche, son angle, le dos, la tête, et les poils qui plient.
#[derive(Clone, Copy)]
pub struct Geste { haut: Vec2, a: f32, pub pente: f32, pub cou: f32, pli: f32 }
impl Geste {
    fn dir(&self) -> Vec2 { Vec2::from_angle(self.a) }
    fn bout(&self) -> Vec2 { self.haut + self.dir() * LONG }
    pub fn mains(&self) -> [Vec2; 2] { [self.haut + self.dir() * 8.0, self.haut + self.dir() * 2.5] }
    /// Le balai ne rentre jamais dans le sol.
    fn pose(mut self) -> Self { self.haut.y = self.haut.y.min(-0.4 - LONG * self.a.sin()); self }
}
/// Un coup de balai : les poils poussent loin devant, puis reviennent en l'air.
fn va_et_vient(k: f32) -> Geste {
    let k = k.rem_euclid(1.0);
    let (u, leve, pli) = if k < 0.45 { (lisse(k / 0.45), 0.0, (k / 0.45 * 3.1416).sin()) } else { let v = (k - 0.45) / 0.55; (1.0 - lisse(v), (v * 3.1416).sin() * 3.4, 0.0) };
    let mut g = Geste { haut: vec2(2.4 + 0.8 * u, 0.0), a: 1.3 - 0.5 * u, pente: 0.08 + 0.14 * u, cou: 0.16 + 0.05 * u, pli }.pose(); g.haut.y -= leve; g
}
/// Le film du crabe : (quand, x et y de la main, angle du balai, dos, tête). À y = 0, les poils sont au sol.
const FILM: [(f32, f32, f32, f32, f32, f32); 29] = [
    (2.34, 2.4, 0.0, 1.30, 0.08, 0.16), (TAPE, 3.0, 0.0, 0.88, 0.2, 0.22), (2.95, 2.6, 0.0, 0.95, 0.12, 0.34), (POUSSE.0, 3.0, 0.0, 0.88, 0.26, 0.2), (POUSSE.1, 3.0, 0.0, 0.84, 0.34, 0.12),
    // Voilà. Appuyé sur son balai. Et il est encore là.
    (5.75, 6.4, 0.0, 1.5, 0.0, -0.12), (6.5, 6.4, 0.0, 1.5, 0.0, -0.1), (6.8, 6.4, 0.0, 1.5, 0.06, 0.34), (7.15, 6.0, 0.0, 1.5, 0.05, 0.34),
    // Le grand élan, le coup, et le balai qui file.
    (7.45, 1.0, -17.0, 2.6, -0.02, 0.2), (7.75, 1.6, -20.0, 3.7, -0.2, 0.2), (8.12, 1.2, -20.0, 3.86, -0.26, 0.22), (COUP, 3.0, -19.0, 0.95, 0.26, 0.16), (8.44, 4.6, -19.0, -0.42, 0.2, -0.1), (8.95, 4.4, -18.6, -0.36, 0.14, -0.1),
    (9.4, 6.4, 0.0, 1.5, -0.04, -0.14), (10.35, 6.4, 0.0, 1.5, -0.02, -0.1), (10.65, 2.4, 0.0, 1.3, 0.08, 0.16), (10.95, 3.0, 0.0, 0.8, 0.2, 0.22), (PINCE, 3.0, 0.0, 0.86, 0.16, 0.26),
    // Il tire, il tire encore. Puis il soulève le tout pour voir.
    (11.6, 0.2, 0.0, 0.84, -0.24, 0.2), (12.0, 2.2, 0.0, 0.86, 0.06, 0.24), (12.45, -0.8, 0.0, 0.82, -0.34, 0.16), (LEVE, -0.6, 0.0, 0.84, -0.3, 0.18), (13.45, 2.0, -17.2, -0.1, -0.04, 0.04),
    (TOUR, 2.0, -17.0, -0.12, -0.06, 0.06), (LACHE, 3.6, -16.4, -0.06, -0.2, 0.0), (16.55, 4.4, -19.0, -0.5, 0.12, -0.12), (17.3, 4.4, -19.0, -0.46, 0.08, -0.1),
];
/// La suite, avec un manche tout nu.
const FIN: [(f32, f32, f32, f32, f32, f32); 6] = [(17.3, 4.4, -19.0, -0.46, 0.08, -0.1), (17.8, 6.4, 0.0, 1.5, 0.0, -0.14), (18.6, 6.4, 0.0, 1.5, 0.0, -0.1), (18.9, 2.4, 0.0, 1.3, 0.08, 0.16), (20.55, 2.4, 0.0, 1.3, 0.08, 0.16), (20.95, 1.6, -16.6, -0.24, -0.02, 0.0)];
fn entre(film: &[(f32, f32, f32, f32, f32, f32)], q: f32) -> Geste {
    let i = film.iter().position(|f| f.0 > q).unwrap_or(film.len()); let (a, b) = (film[i.max(1) - 1], film[i.min(film.len() - 1)]);
    let k = if b.0 > a.0 { let k = ((q - a.0) / (b.0 - a.0)).clamp(0.0, 1.0); if b.0 == COUP { k * k * k } else { lisse(k) } } else { 0.0 }; let f = |x: f32, y: f32| x + (y - x) * k;
    let g = |x: (f32, f32, f32, f32, f32, f32)| Geste { haut: vec2(x.1, x.2), a: x.3, pente: x.4, cou: x.5, pli: 0.0 }.pose(); let (a, b) = (g(a), g(b));
    Geste { haut: a.haut.lerp(b.haut, k), a: f(a.a, b.a), pente: f(a.pente, b.pente), cou: f(a.cou, b.cou), pli: 0.0 }.pose()
}
pub fn geste(m: &Monde) -> Geste {
    let Some(q) = film(m) else { return va_et_vient(m.t * 0.95) };
    // Sur l'épaule pour traverser, puis au sol.
    if q < 0.0 { let (a, b) = (Geste { haut: vec2(5.0, -13.0), a: 3.9 + (q * 19.0).sin() * 0.04, pente: 0.1, cou: 0.05, pli: 0.0 }, va_et_vient(0.0)); let k = lisse(1.0 + q / 0.35); let d = if q < -TRAJET + 0.3 { 1.0 - lisse((q + TRAJET) / 0.3) } else { k }; return Geste { haut: a.haut.lerp(b.haut, d), a: a.a + (b.a - a.a) * d, pente: a.pente, cou: a.cou, pli: 0.0 }.pose(); }
    if q < 2.34 { return va_et_vient(q / 0.78); }
    if (18.9..20.55).contains(&q) { return va_et_vient((q - 18.9) / 0.825); }
    let mut g = entre(if q < 17.3 { &FILM } else { &FIN }, q);
    // Contre le crabe, les poils plient. Il pousse par à-coups, et quand ça tire, tout tremble.
    g.pli = if (TAPE - 0.1..POUSSE.1 + 0.2).contains(&q) { 0.9 } else { 0.0 };
    if (POUSSE.0..POUSSE.1).contains(&q) { g.pente += (q * 19.0).sin() * 0.015; }
    if (7.75..8.12).contains(&q) { g.a += (q * 60.0).sin() * 0.03; }
    if (PINCE..LEVE).contains(&q) { g.haut.x += (q * 41.0).sin() * 0.5; g.pente += (q * 37.0).sin() * 0.02; g.pli = -0.7; }
    g
}
/// Où il en est de ses pas, quand il pousse.
fn pousse(q: f32) -> f32 { let u = ((q - POUSSE.0) / (POUSSE.1 - POUSSE.0)).clamp(0.0, 1.0) * 3.0; ((u.floor() + lisse((u.fract() * 1.5).min(1.0))) / 3.0).min(1.0) }
pub fn avance(m: &Monde) -> Option<f32> { let q = film(m)?; if q < 0.0 { return Some(DEPART - (MILIEU - DEPART) * q / TRAJET); } Some(DEPART + (ARRIVEE - DEPART) * pousse(q)) }
/// Ses jambes : (la marche, de 0 à 1,5 foulée ; combien il s'arc-boute).
pub fn jambes(m: &Monde) -> Option<(f32, f32)> {
    let q = film(m)?; if q < 0.0 { return Some(((1.0 + q / TRAJET) * 2.0 + 0.01, 0.0)); }
    Some((if (POUSSE.0..POUSSE.1).contains(&q) { pousse(q) * 1.5 } else { 0.0 }, lisse((q - PINCE) / 0.3) * (1.0 - lisse((q - LEVE) / 0.4)) + lisse((q - TOUR) / 0.3) * (1.0 - lisse((q - LACHE) / 0.3))))
}
/// Trois tours sur lui-même, de plus en plus vite.
fn tour(q: f32) -> f32 { let u = ((q - TOUR) / (LACHE - TOUR)).clamp(0.0, 1.0); (18.8496 * u * u).cos() }
pub fn tourne(m: &Monde) -> f32 { let c = film(m).map_or(1.0, tour); if c.abs() < 0.2 { 0.2 * c.signum() } else { c } }
/// Son humeur du moment.
pub fn humeur(m: &Monde) -> u8 {
    match film(m) { None => 0, Some(q) => if (TAPE..POUSSE.0).contains(&q) || (6.7..7.4).contains(&q) || (13.3..TOUR).contains(&q) || q > 20.9 { 2 } else if (POUSSE.0..POUSSE.1).contains(&q) || (7.4..8.6).contains(&q) || (PINCE..LEVE).contains(&q) || (TOUR..LACHE + 0.3).contains(&q) { 1 } else if (5.5..6.7).contains(&q) || (8.9..10.6).contains(&q) || (17.3..18.8).contains(&q) { 3 } else { 0 } }
}

/// Les poils : une gerbe serrée par un lien rouge, qui plie du côté où ça frotte.
fn poils(l: &Lumiere, pli: f32) {
    let d = pli * 2.6; let c = |x: f32, y: f32| { let k = (y / 7.6).clamp(0.0, 1.0); vec2(x + d * k * k, y - pli.abs() * k * 0.7) };
    forme(&[c(-1.5, -0.4), c(1.5, -0.4), c(3.2, 3.4), c(4.4, 7.2), c(2.6, 7.7), c(0.0, 7.4), c(-2.4, 7.8), c(-4.4, 7.1), c(-3.2, 3.4)], P::V(0.0, l.c(0xf0c868), 7.6, l.c(0xdca548)));
    for (x, y) in [(-2.8, 6.9), (-0.9, 7.2), (1.1, 7.0), (2.9, 6.8)] { courbe(c(x * 0.35, 0.8), c(x * 0.8, 3.6), c(x, y), 0.45, 0.35, l.o(0xb88238)); }
    trait_(c(-2.2, 1.0), c(2.2, 1.0), 1.1, l.c(0xd8584c)); trait_(c(-2.7, 2.7), c(2.7, 2.7), 0.7, l.c(0xd8584c));
}
/// Le balai dans ses mains.
pub fn balai(m: &Monde, l: &Lumiere) {
    let g = geste(m); let u = g.dir(); let nu = film(m).is_some_and(|q| q >= LACHE);
    let fin = g.haut + u * (LONG - if nu { 5.0 } else { 7.2 });
    trait_(g.haut - u * 2.4, fin, 1.5, l.o(0x8a5a3c)); trait_(g.haut - u * 2.4 + vec2(-0.25, -0.2), fin + vec2(-0.25, -0.2), 0.8, l.c(0xc08a5c));
    if nu { for i in -1..=1 { trait_(fin, fin + (u + vec2(-u.y, u.x) * i as f32 * 0.5) * 1.6, 0.45, l.c(0xf0c868)); } }
    else { avec(en(fin.x, fin.y) * rot(g.a - 1.5708), || poils(l, g.pli)); }
}
/// La poussière et les brins qui partent devant lui, au ras du sol, à chaque coup.
fn poussiere(m: &Monde, l: &Lumiere, h: Vec2, f: f32) {
    let q = film(m); if q.is_some_and(|q| q < 0.0 || q >= TAPE) { return; }
    let k = q.map_or(m.t * 0.95, |q| q / 0.78); if q.is_none() && m.depuis < 0.5 { return; }
    let (n, k) = (k.floor() as i32, k.fract()); let b = k / 0.45;
    let x0 = h.x + f * TAILLE * va_et_vient(k.min(0.45)).bout().x;
    if b < 1.0 { for i in 0..5 { let r = hasard(n * 7 + i); let p = vec2(x0 + f * (1.5 + r * 4.0), h.y - 0.6 - (b * 9.0 + r * 6.0).sin().abs() * 1.6); ovale(p.x, p.y, 0.9 + r * 0.7, 0.55, l.c(if i % 2 == 0 { 0xd8a04c } else { 0xb8794a })); } }
    let s = (k - 0.2) / 0.8; if s > 0.0 { for i in 0..6 { let r = hasard(n * 5 + i + 40); rond(x0 + f * (2.0 + s * (6.0 + r * 9.0)), h.y - 0.8 - s * (1.5 + r * 5.0), 1.0 + s * 2.4, alpha(l.c(0xf4e8d0), 0.6 * (1.0 - s))); } }
}

/// Le crabe : où il est, comment il penche, s'il marche, s'il est furieux.
const TOUCHE: f32 = DEPART - 28.0;
struct Crabe { p: Vec2, a: f32, marche: bool, rage: f32 }
fn ou(m: &Monde, q: f32) -> Crabe {
    let h = vec2(m.heros.x, m.heros.y); let f = if m.heros.gauche { -1.0 } else { 1.0 };
    let bout = |q: f32| { let g = geste(m); let b = g.bout(); vec2(h.x + f * TAILLE * tour(q) * b.x, h.y + TAILLE * b.y) };
    let sable = |x: f32| sol(x) + 0.5; let ici = |x: f32| vec2(x, sable(x)); let contre = |q: f32| bout(q).x - 5.2;
    let c = |p: Vec2, a: f32, marche: bool| Crabe { p, a, marche, rage: 0.0 };
    if q < TAPE { let x = 108.0 + (TOUCHE - 108.0) * (q / 2.25).min(1.0); return c(ici(x), 0.0, q < 2.25); }
    if q < POUSSE.0 { let u = ((q - TAPE) / 0.3).min(1.0); return c(ici(TOUCHE - 2.0 * u) - vec2(0.0, (u * 3.1416).sin() * 5.0), -0.35 * (u * 3.1416).sin(), false); }
    // Il freine des huit pattes.
    if q < POUSSE.1 + 0.15 { return c(ici(contre(q)), -0.26 + (q * 33.0).sin() * 0.05, true); }
    if q < COUP { let x0 = ARRIVEE - 27.0; let u = lisse((q - 5.8) / 0.8); return c(ici(x0 + 5.0 * u), 0.0, (5.8..6.6).contains(&q)); }
    if q < 10.0 {
        // Le coup part : il file, il rebondit, il finit sur le dos.
        let u = ((q - COUP) / 1.05).min(1.0); let x = ARRIVEE - 22.0 - 30.0 * (1.0 - (1.0 - u) * (1.0 - u)); let r = u * 2.6; let haut = if u < 1.0 { (r.fract() * 3.1416).sin() * [17.0, 7.0, 2.5][r as usize] } else { 0.0 };
        let dos = 1.0 - (1.0 - u) * (1.0 - u); let a = -15.708 * dos + if u >= 1.0 { (q * 7.0).sin() * 0.16 } else { 0.0 };
        let centre = vec2(0.0, -3.0); let p = ici(x) - vec2(0.0, haut); return c(p + centre - Vec2::from_angle(a).rotate(centre), a, u >= 1.0);
    }
    if q < 10.3 { let u = (q - 10.0) / 0.3; let a = 3.1416 * (1.0 - u); let centre = vec2(0.0, -3.0); return Crabe { p: ici(ARRIVEE - 52.0) + centre - Vec2::from_angle(a).rotate(centre) - vec2(0.0, (u * 3.1416).sin() * 7.0), a, marche: false, rage: u }; }
    if q < PINCE { let u = (q - 10.3) / (PINCE - 10.3); return Crabe { p: ici(ARRIVEE - 52.0 + 23.5 * u), a: 0.12, marche: true, rage: 1.0 }; }
    if q < LEVE { return Crabe { p: ici(bout(q).x - 3.6), a: 0.2 + (q * 41.0).sin() * 0.09, marche: true, rage: 1.0 }; }
    if q < LACHE {
        // Pendu aux poils, puis à l'horizontale quand ça tourne.
        let b = bout(q); let u = lisse((q - LEVE) / 0.5); let v = lisse((q - TOUR) / 0.5); let s = tour(q).signum();
        let pend = vec2(-0.6 + (q * 5.0).sin() * 0.8, 7.4); let file = vec2(-4.6 * s, 1.0);
        let au_sol = vec2(-3.6, 0.8); return Crabe { p: b + au_sol.lerp(pend, u).lerp(file, v), a: (1.0 - u) * 0.2 + (q * 5.0).sin() * 0.16 * u * (1.0 - v) - 0.9 * s * v, marche: q > TOUR, rage: 1.0 - lisse((q - 13.4) / 0.4) * (1.0 - v) };
    }
    let u = ((q - LACHE) / (EAU - LACHE)).min(1.0); let d = vec2(ARRIVEE - 38.0, h.y - 20.0);
    c(vec2(d.x + (MER.x - d.x) * u, d.y + (MER.y - d.y) * u - 58.0 * 4.0 * u * (1.0 - u) * 0.6), -14.0 * u, true)
}
/// Le crabe et tout ce qu'il soulève, devant le gardien.
pub fn devant(m: &Monde, l: &Lumiere) {
    let h = vec2(m.heros.x, m.heros.y); let f = if m.heros.gauche { -1.0 } else { 1.0 };
    if m.heros.pose == Pose::Balaye { poussiere(m, l, h, f); }
    let Some(q) = film(m).filter(|q| *q >= 0.0) else { return }; let t = m.t;
    let nuage = |p: Vec2, d: f32, k: f32, n: i32, r: f32| if (0.0..1.0).contains(&k) { for i in 0..n { let z = hasard(i + n * 9); rond(p.x + d * k * (4.0 + z * 14.0), p.y - k * (1.0 + hasard(i + 60) * 9.0), (0.8 + k * 2.6) * r, alpha(l.c(0xf4e8d0), 0.75 * (1.0 - k))); } };
    // Les sillons dans l'herbe, là où il a freiné.
    if (POUSSE.0..COUP + 1.0).contains(&q) { let k = 1.0 - lisse((q - COUP) / 0.8); let x1 = if q < POUSSE.1 { ou(m, q).p.x } else { ARRIVEE - 28.0 }; for d in [-2.6, 0.0, 2.6] { ligne(TOUCHE + d, sol(TOUCHE) + 1.0 + d.abs() * 0.2, x1 + 3.0 + d, sol(x1) + 1.0 + d.abs() * 0.2, 0.7, alpha(l.o(0x6a5a3c), 0.5 * k)); } }
    if (POUSSE.0..POUSSE.1).contains(&q) { let p = ou(m, q).p; for i in 0..3 { let k = (q * 2.4 + i as f32 / 3.0).fract(); nuage(p + vec2(-5.0, 0.0), -0.7, k, 3, 0.8); } }
    nuage(vec2(TOUCHE, sol(TOUCHE)), -1.0, (q - TAPE) / 0.4, 5, 0.7);
    if q >= COUP { for i in 0..3 { let q0 = COUP + 1.05 / 2.6 * i as f32; let x = ARRIVEE - 22.0 - 30.0 * (1.0 - (1.0 - i as f32 / 2.6).powi(2)); nuage(vec2(x, sol(x)), -1.0, (q - q0) / 0.55, 9 - 2 * i, 1.2 - 0.3 * i as f32); } }
    if (PINCE..LEVE).contains(&q) { let p = ou(m, q).p; for i in 0..3 { let k = (q * 2.0 + i as f32 / 3.0).fract(); nuage(p, if i % 2 == 0 { 1.0 } else { -1.0 }, k, 2, 0.8); } }
    if q < EAU {
        let s = ou(m, q); let ll = l.teinte(0xe02818, 0.22 * s.rage);
        if q >= LACHE { avec(en(s.p.x, s.p.y) * rot(s.a), || avec(en(0.0, -8.0) * rot(3.1416) * en(0.0, -4.0), || poils(l, 0.0))); }
        // Les moulinets et le grand coup laissent leur trace dans l'air.
        if (TOUR + 0.6..LACHE).contains(&q) { let v = lisse((q - TOUR - 0.6) / 0.6); for i in 1..4 { let u = 1.0 - i as f32 * 0.22; let y = h.y - 20.0 + i as f32 * 1.6; courbe(vec2(h.x - 34.0 * u, y), vec2(h.x, y + 5.0), vec2(h.x + 34.0 * u, y), 0.5, 0.9, alpha(l.c(0xffffff), 0.35 * v)); } }
        avec(en(s.p.x, s.p.y) * rot(s.a), || crate::visiteurs::crabe(&ll, if s.marche { t * 1.4 } else { t }, s.marche));
        if s.rage > 0.5 && q < LEVE { for d in [-1.0, 1.0] { for i in 0..2 { let k = (t * 2.0 + i as f32 * 0.5).fract(); rond(s.p.x + d * (2.0 + k * 4.0), s.p.y - 8.0 - k * 6.0, 0.7 + k * 1.5, alpha(l.c(0xffffff), 0.8 * (1.0 - k))); } } }
    }
    for (q0, p, r) in [(TAPE, vec2(TOUCHE + 3.0, sol(TOUCHE) - 4.0), 3.0), (COUP, vec2(ARRIVEE - 18.0, sol(ARRIVEE - 18.0) - 5.0), 8.0), (PINCE, vec2(ARRIVEE - 25.0, sol(ARRIVEE - 25.0) - 5.0), 4.0)] { let k = (q - q0) / 0.24; if (0.0..1.0).contains(&k) { eclat(p.x, p.y, r * (0.6 + 0.4 * k), alpha(l.c(0xfff6c8), 1.0 - k * k)); for i in 0..6 { let u = Vec2::from_angle(i as f32 * 1.047 + 0.3); trait_(p + u * r * (0.8 + k), p + u * r * (1.1 + k * 1.4), 0.6, alpha(l.c(0xffe08a), 1.0 - k)); } } }
    // Il est très content de sa nouvelle coiffure.
    if q >= COIFFE {
        let k = lisse((q - COIFFE) / 0.35) * (1.0 - lisse((q - 22.1) / 0.5)); let x = MER.x - (q - COIFFE) * 1.4; let y = MER.y + 9.0 - 9.0 * k + (t * 2.6).sin() * 0.8;
        coupe(MER.y + 0.6, || avec(en(x, y + 1.0) * rot((t * 2.0).sin() * 0.1), || { crate::visiteurs::crabe(l, t, false); avec(en(0.0, -7.0) * ech(0.8, 0.8) * rot(3.1416), || poils(l, (t * 2.4).sin() * 0.35)); }));
        for i in 0..2 { let u = (t * 0.5 + i as f32 * 0.5).fract(); ovale(x, MER.y + 0.8, 5.0 + u * 7.0, 1.0 + u * 0.8, alpha(l.c(0xffffff), 0.45 * (1.0 - u) * k)); }
    }
}
