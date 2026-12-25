//! La corde à sauter attrape la mouette au passage. La mouette panique : elle fait le tour du phare, puis le tour de lui.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

/// Elle est dans la corde, elle tourne autour du phare, elle tourne autour de lui.
const PRISE: f32 = 0.6; const PHARE: f32 = 1.2; const TOUR: f32 = 0.95; const TOURS: f32 = 2.0;
const LUI: f32 = 3.6; const TOUR_LUI: f32 = 0.42; const TOURS_LUI: f32 = 5.5;
/// La corde se tend, puis elle le tire d'un coup jusqu'au phare. Elle finit les nœuds, et se pose.
const TENDUE: f32 = LUI + TOUR_LUI * TOURS_LUI; const CEDE: f32 = 6.8; const NOEUDS: f32 = 7.05; const TOUR_NOEUD: f32 = 0.34; const POSEE: f32 = 8.55;

/// Ici, c'est nous qui dessinons la mouette.
pub fn mouette_prise(m: &Monde) -> bool { m.gag(Gag::Cordage).is_some_and(|q| q < POSEE) }
fn demi(y: f32) -> f32 { 11.6 + (y - 92.0) * 0.062 }

/// Devant tout, derrière le phare, ou derrière lui.
#[derive(Clone, Copy, PartialEq)]
pub enum Plan { Devant, DerrierePhare, DerriereLui }
/// Où elle est, dans quel plan, et de quel côté elle regarde.
fn vol(m: &Monde, q: f32) -> (Vec2, Plan, f32) {
    let h = &m.heros; let t = m.t; let cou = vec2(h.x + 4.0, h.y - 36.0);
    if q < PRISE { let k = q / PRISE; return (vec2(PERCHOIR.0, PERCHOIR.1 - 4.0).lerp(cou, k) - vec2(0.0, (k * PI).sin() * 12.0), Plan::Devant, -1.0); }
    if q < PHARE { let k = (q - PRISE) / (PHARE - PRISE); let c = vec2(h.x - 26.0, 140.0); let b = vec2(PHARE_X - 38.0, 136.0); let p = cou * (1.0 - k) * (1.0 - k) + c * 2.0 * k * (1.0 - k) + b * k * k; return (p, Plan::Devant, if k < 0.35 { -1.0 } else { 1.0 }); }
    let fin = PHARE + TOUR * TOURS;
    if q < fin { let n = (q - PHARE) / TOUR; let a = n * TAU - PI / 2.0; let d = a.cos() > 0.0; return (vec2(PHARE_X + a.sin() * 38.0, 136.0 - n * 8.0 + a.cos() * 5.0), if d { Plan::Devant } else { Plan::DerrierePhare }, if d { 1.0 } else { -1.0 }); }
    if q < LUI { let k = (q - fin) / (LUI - fin); return (vec2(PHARE_X - 38.0, 120.0).lerp(vec2(h.x + 23.0, h.y - 10.0), k * k * (3.0 - 2.0 * k)), Plan::Devant, -1.0); }
    if q < TENDUE { let n = (q - LUI) / TOUR_LUI; let b = PI / 2.0 + n * TAU; let d = b.cos() > 0.0; return (vec2(h.x + b.sin() * 23.0, h.y - 10.0 - n * 3.2 + b.cos() * 3.4), if d { Plan::Devant } else { Plan::DerriereLui }, if d { 1.0 } else { -1.0 }); }
    if q < CEDE { let k = lisse((q - TENDUE) / 0.3); return (vec2(h.x - 23.0 - 15.0 * k + (t * 31.0).sin() * 0.8 * k, h.y - 27.6 - 9.0 * k + (t * 23.0).sin() * 0.8 * k), Plan::Devant, -1.0); }
    if q < NOEUDS { let k = (q - CEDE) / (NOEUDS - CEDE); return (vec2(206.0, 167.0).lerp(vec2(PHARE_X - 34.0, 194.0), k), Plan::Devant, 1.0); }
    let fin = NOEUDS + 3.0 * TOUR_NOEUD;
    if q < fin { let n = (q - NOEUDS) / TOUR_NOEUD; let a = n * TAU - PI / 2.0; let d = a.cos() > 0.0; return (vec2(PHARE_X + a.sin() * 34.0, 194.0 - n * 5.4 + a.cos() * 4.0), if d { Plan::Devant } else { Plan::DerrierePhare }, if d { 1.0 } else { -1.0 }); }
    let k = lisse((q - fin) / (POSEE - fin)); (vec2(PHARE_X - 34.0, 178.0).lerp(vec2(h.x, h.y - 45.0), k) - vec2(0.0, (k * PI).sin() * 12.0), Plan::Devant, 1.0)
}
/// Un bout de corde : deux brins de rouge, et le mou.
fn brin(l: &Lumiere, a: Vec2, b: Vec2, mou: f32) { let c = (a + b) * 0.5 + vec2(0.0, mou); courbe(a + vec2(0.0, 0.5), c + vec2(0.0, 0.5), b + vec2(0.0, 0.5), 1.2, 1.2, l.o(0xa83c34)); courbe(a, c, b, 1.0, 1.0, l.c(0xec6450)); }
/// Un tour de corde, vu de face, qui se pose de gauche à droite.
fn anneau(l: &Lumiere, x: f32, y: f32, w: f32, k: f32, creux: f32) {
    if k <= 0.0 { return; }
    let v = |d: f32| -> Vec<(Vec2, f32)> { (0..=12).map(|i| { let u = i as f32 / 12.0 * k.min(1.0); (vec2(x - w + 2.0 * w * u, y + d - 1.4 * u + (u * PI).sin() * creux), 1.3) }).collect() };
    ruban(&v(0.6), l.o(0xa83c34)); ruban(&v(0.0), l.c(0xec6450));
}
/// À Noël, la guirlande du phare est venue avec. Elle marche très bien.
fn loupiotes(m: &Monde, l: &Lumiere, x: f32, y: f32, w: f32, creux: f32, s: i32) {
    if !m.temps.noel() { return; }
    for i in 0..4 { let u = (i as f32 + 0.5) / 4.0; let p = vec2(x - w + 2.0 * w * u, y - 1.4 * u + (u * PI).sin() * creux + 1.0); let c = hex([0xff6a5c, 0x7fe08a, 0xffd860, 0x78b4ff][(i + s) as usize % 4]); let on = 0.35 + 0.65 * lisse(0.5 + 0.8 * (m.t * 5.0 + (i + s) as f32 * 2.1).sin()); lueur(p.x, p.y, 6.0, 6.0, c, 0.5 * on * (0.3 + 0.7 * l.nuit)); ovale(p.x, p.y, 1.1, 1.5, mix(l.c(0x908080), c, on)); }
}
/// La main qui tenait la corde.
fn main(m: &Monde) -> Vec2 { let h = &m.heros; match h.pose { Pose::Tire => vec2(h.x - 0.4, h.y - 19.0), Pose::Ligote => vec2(h.x + 6.0, h.y - 14.0), _ => vec2(h.x + 7.0, h.y - 23.0) } }
const ACCROCHE: f32 = 133.0;
fn mouette(m: &Monde, l: &Lumiere, q: f32) { let (p, _, s) = vol(m, q); let peur = if q < PRISE { 0.0 } else { 1.0 }; avec(en(p.x, p.y) * ech(1.15 * s, 1.15) * rot(-0.12 - 0.1 * peur * (m.t * 17.0).sin()), || crate::visiteurs::goeland(l, m.t * (1.0 + 1.1 * peur))); if q > PRISE { for i in 0..2 { let u = (m.t * 1.6 + i as f32 * 0.5).fract(); let d = p + vec2(-s * (4.0 + u * 5.0), -2.0 + u * 13.0 + (u * 9.0).sin()); ovale(d.x, d.y, 1.4, 0.6, alpha(l.c(0xffffff), 1.0 - u)); } } }
/// La corde, du dernier nœud jusqu'à elle.
fn traine(m: &Monde, l: &Lumiere, q: f32) {
    let (p, _, s) = vol(m, q); let patte = p + vec2(-s * 1.0, 2.4); let h = &m.heros; let mou = if q > TENDUE && q < CEDE { 0.0 } else { 3.0 };
    let de = if q < PHARE { main(m) }
        else if q < LUI { let n = ((q - PHARE) / TOUR).min(TOURS); let y = ACCROCHE - 6.0 * n; vec2(PHARE_X + demi(y) * (p.x - PHARE_X).signum(), y) }
        else if q < NOEUDS { let n = (q - LUI) / TOUR_LUI; vec2(h.x + 6.6 * (p.x - h.x).signum(), h.y - 6.0 - 3.2 * n.min(TOURS_LUI)) }
        else { let n = ((q - NOEUDS) / TOUR_NOEUD).min(3.0); let y = 194.0 - 5.4 * n; vec2(PHARE_X + (demi(y) + 0.6) * (p.x - PHARE_X).signum(), y) };
    brin(l, de, patte, mou);
}
fn couche(m: &Monde, l: &Lumiere, plan: Plan) { if let Some(q) = m.gag(Gag::Cordage).filter(|q| *q < POSEE) { if vol(m, q).1 == plan { if q > PRISE { traine(m, l, q); } mouette(m, l, q); } } }
pub fn derriere_phare(m: &Monde, l: &Lumiere) { couche(m, l, Plan::DerrierePhare); }
pub fn derriere_lui(m: &Monde, l: &Lumiere) { couche(m, l, Plan::DerriereLui); }
/// Devant : les tours déjà faits, puis elle.
pub fn sur_l_ile(m: &Monde, l: &Lumiere) {
    let h = &m.heros;
    if let Some(q) = m.gag(Gag::Cordage) {
        if q > PRISE {
            for i in 0..2 { let y = ACCROCHE - 6.0 * i as f32; let k = ((q - PHARE) / TOUR - i as f32) * 2.0; anneau(l, PHARE_X, y, demi(y) + 0.7, k, 3.4); if k > 1.0 { loupiotes(m, l, PHARE_X, y, demi(y), 3.4, i); } }
            // Le bout qu'il tient, puis le bout qui le tire.
            if q > PHARE && q < NOEUDS - 0.05 { let mou = 13.0 * (1.0 - lisse((q - PHARE) / 1.0)).max(lisse((q - LUI) / 0.3) * (1.0 - lisse((q - TENDUE + 0.2) / 0.3)) * 0.5); let vib = if q > TENDUE && q < CEDE { (m.t * 60.0).sin() * 1.0 } else { 0.0 }; brin(l, main(m), vec2(PHARE_X - demi(ACCROCHE), ACCROCHE), mou + vib); }
        }
        if q > LUI && h.pose == Pose::Ligote { let n = (q - LUI) / TOUR_LUI; for i in 0..5 { let k = (n - 0.25 - i as f32) * 2.0 - 0.5; let y = h.y - 7.0 - 3.6 * i as f32; let w = 7.0 - 0.35 * i as f32; anneau(l, h.x, y, w, k, 1.7); if k > 1.0 && i % 2 == 0 { loupiotes(m, l, h.x, y, w, 1.7, i); } } }
        if q > NOEUDS { let n = (q - NOEUDS) / TOUR_NOEUD; for i in 0..3 { let y = 194.0 - 5.4 * i as f32; let k = (n - i as f32) * 2.0; anneau(l, PHARE_X, y, 18.6, k, 4.2); if k > 1.0 { loupiotes(m, l, PHARE_X, y, 18.0, 4.2, i + 1); } } }
        couche(m, l, Plan::Devant);
        if q > CEDE && q < NOEUDS + 0.5 { let k = (q - CEDE) / (NOEUDS + 0.5 - CEDE); for i in 0..5 { let y = h.y - 4.0 - i as f32 * 7.0; ligne(h.x - 16.0 - i as f32 * 3.0, y, h.x - 34.0 - i as f32 * 5.0, y, 0.9, alpha(l.c(0xffffff), 0.7 * (1.0 - k))); } }
    }
    // Elle tire sur le bon bout : tout se déroule, et lui avec.
    if let Some(q) = m.gag(Gag::Deroule) {
        const D: f32 = 1.5; let k = (q / D).min(1.0);
        for i in 0..2 { let y = ACCROCHE - 6.0 * i as f32; let r = 1.0 - (k * 2.0 - i as f32).clamp(0.0, 1.0); anneau(l, PHARE_X, y, demi(y) + 0.7, r, 3.4); }
        if h.pose == Pose::Toupie { for i in 0..5 { if (i as f32) < 5.0 * (1.0 - k) { let y = h.y - 7.0 - 3.6 * i as f32; anneau(l, h.x, y, 6.0, 1.0, 1.7); } } }
        let o = m.objets.get(&Objet::Goeland).map_or(vec2(PERCHOIR.0, PERCHOIR.1), |a| vec2(a.x, a.y)); let libre = lisse((q - D) / 0.4);
        if libre < 1.0 { let bec = o + vec2(0.0, -1.0); let a = vec2(h.x + 5.0, h.y - 14.0).lerp(vec2(h.x + 13.0, h.y), libre); brin(l, a, bec.lerp(vec2(h.x + 15.0, h.y), libre), 4.0 + 10.0 * libre); }
        // Un petit tas, à ses pieds.
        if libre > 0.0 { let (x, y) = (258.0, sol(258.0) + 1.4); for i in 0..4 { let w = (7.4 - i as f32 * 1.1) * libre; let v: Vec<(Vec2, f32)> = (0..=20).map(|j| { let a = j as f32 * TAU / 20.0; (vec2(x + (i % 2) as f32 + a.cos() * w, y - i as f32 * 1.2 + a.sin() * w * 0.26), 1.2) }).collect(); ruban(&v, if i % 2 == 0 { l.o(0xb8443a) } else { l.c(0xec6450) }); } }
    }
}
