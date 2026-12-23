//! Après l'huissier : le gardien arrache ses étiquettes, une par scénette. La dernière n'est pas d'accord.
use crate::fins::etiquette;
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Les étiquettes oubliées, de la dernière arrachée à la première : l'ardoise, le pin, la maison, la tente.
const PLACES: [(f32, f32, f32); 4] = [(271.0, 184.0, -0.14), (142.0, 184.0, 0.08), (334.0, 189.0, 0.1), (163.0, 183.0, -0.06)];
/// La moitié de sa largeur. Elle vient d'un coup après RIP, sauf la dernière, qui claque après CLAC.
const DEMI: f32 = 5.6; const RIP: f32 = 1.9; const CLAC: f32 = 3.6;
/// Celle de la tente finit en boule, puis au feu.
const LANCE: f32 = 3.0; const FEU: f32 = 3.5;

fn va(q: f32, a: f32, b: f32) -> f32 { lisse((q - a) / (b - a)) }
/// Il tire, il relâche.
fn coup(q: f32, a: f32, b: f32) -> f32 { va(q, a, (a + b) * 0.5) * (1.0 - va(q, (a + b) * 0.5, b)) }
fn encours(m: &Monde) -> Option<(usize, f32)> { if m.arrache == 0 { None } else { m.effet(Effet::Arrache).map(|q| (m.arrache as usize, q)) } }

/// La dernière est élastique : il recule, elle s'allonge.
pub fn recul(m: &Monde) -> Option<f32> { encours(m).and_then(|(n, q)| if n == 1 && q < CLAC + 0.3 { Some(254.0 - 24.0 * va(q, 1.7, 3.2) - 5.0 * va(q, CLAC, CLAC + 0.2)) } else { None }) }
/// De combien le bord est tiré, sans compter le recul.
fn tire(n: usize, q: f32) -> f32 {
    if n == 1 { 3.0 * coup(q, 0.4, 0.9) + 5.0 * coup(q, 0.9, 1.6) + 4.5 * va(q, 1.6, 2.2) } else { 2.2 * coup(q, 0.4, 0.9) + 5.0 * va(q, 0.9, RIP) }
}
/// Le bord qu'il tient, sur l'île.
fn bord(m: &Monde, n: usize, q: f32) -> Vec2 {
    let (x, y, _) = PLACES[n - 1]; let u = if m.heros.x < x { -1.0 } else { 1.0 };
    let p = tire(n, q) + if n == 1 { 254.0 - m.heros.x } else { 0.0 };
    vec2(x + u * (DEMI - 0.6 + p), y + 0.6 + (m.t * 31.0).sin() * 0.05 * p.min(8.0))
}

/// Le geste : (la main sur l'île, combien il se penche en arrière), ou rien une fois qu'elle est venue.
pub fn geste(m: &Monde) -> Option<(Vec2, f32)> {
    let (n, q) = encours(m)?; if q > if n == 1 { CLAC } else { RIP } { return None; }
    Some((bord(m, n, q), tire(n, q) / 5.0))
}
/// Après : combien de temps depuis qu'elle est venue, et s'il en fait une boule.
pub fn apres(m: &Monde) -> Option<(f32, bool)> { encours(m).map(|(n, q)| (q - if n == 1 { CLAC } else { RIP }, n == 4 && q > RIP + 0.45)) }
/// Elle lui est restée sur le front, jusqu'au fondu.
pub fn au_front(m: &Monde) -> bool { m.arrache == 1 && m.effet(Effet::Arrache).map_or(true, |q| q > CLAC + 0.1) }

fn boule(l: &Lumiere, x: f32, y: f32, a: f32) { avec(en(x, y) * rot(a), || { trace("M-2.200 -0.600L-1.200 -2.200L0.800 -2L2.200 -0.800L1.800 1.200L0.200 2.200L-1.800 1.400Z", l.pres(0.4).c(0xffe048)); trace("M-0.800 -1.200L0.800 -0.600L0.400 0.800L-0.900 0.400Z", l.pres(0.4).c(0xfff6b0)); rond(1.0, 0.4, 0.6, l.pres(0.3).c(0xd83a34)); }); }

/// Ce qu'il a dans les mains, dans son repère à lui.
pub fn en_main(m: &Monde, l: &Lumiere, mains: [Vec2; 2], f: f32) {
    let Some((n, q)) = encours(m) else { return }; let o = (mains[0] + mains[1]) * 0.5;
    if n == 4 && q > RIP && q < LANCE { let k = va(q, RIP + 0.45, RIP + 0.85); if k < 0.6 { avec(en(o.x + 1.0, o.y) * ech(f * (1.0 - k), 1.0 - 0.6 * k) * rot(k * 2.0), || etiquette(l, 0.0, 0.0, 0.1, 1.0)); } else { boule(l, o.x + 0.8, o.y, m.t * 9.0); } }
    if n == 3 && q > RIP && !m.affublee { avec(en(mains[1].x + 2.6, mains[1].y - 1.6) * ech(f, 1.0), || etiquette(l, 0.0, 0.0, 0.12 + (m.t * 8.0).sin() * 0.06, 1.0)); }
}

/// Les étiquettes encore collées : elles font partie du décor, tout le monde passe devant.
pub fn collees(m: &Monde, l: &Lumiere) {
    for (i, (x, y, r)) in PLACES.into_iter().enumerate().take(m.etiquettes as usize) {
        if i == 3 && m.enleves.contains(&Decor::Tente) || i == 0 && m.phare.panne == Some(Panne::TombeG) || i == 2 && m.enleves.contains(&Decor::Maison) { continue; }
        etiquette(l, x, y, r + (m.t * 2.0 + x).sin() * 0.03 * (1.0 + m.air.vent * 3.0), 1.0);
    }
}
/// Celle qu'il arrache, dans ses mains ou dans les airs, et ce qu'elle devient.
pub fn arrachee(m: &Monde, l: &Lumiere) {
    let q = m.effet(Effet::Arrache);
    // Celle du pin tombe comme une feuille, puis s'en va sur l'eau.
    if m.arrache == 2 && q.map_or(true, |q| q > RIP) {
        let q = q.unwrap_or(99.0); let k = ((q - RIP) / 3.4).clamp(0.0, 1.0); let s = (k * 14.0).sin() * (1.0 - k);
        let h = if k < 0.15 { -14.0 * va(k, 0.0, 0.15) } else { -14.0 * (1.0 - (k - 0.15) / 0.85) };
        if k < 1.0 { etiquette(l, 136.0 - 50.0 * k + s * 9.0, 182.0 + 48.0 * k * k + h, s * 0.8, 1.0); }
        else { let y = 230.0 + (m.t * 1.5).sin() * 0.8; avec(en(86.0, y) * ech(1.0, 0.55), || etiquette(l, 0.0, 0.0, (m.t * 1.1).sin() * 0.1, 1.0)); }
    }
    let Some((n, q)) = encours(m) else { return }; let (x, y, r) = PLACES[n - 1]; let fin = if n == 1 { CLAC } else { RIP };
    if q < fin {
        let main = bord(m, n, q); let u = (main.x - x).signum(); let loin = vec2(x - u * DEMI, y);
        let d = (main - loin) * u; let e = d.length() / (2.0 * DEMI); let c = (main + loin) * 0.5;
        avec(en(c.x, c.y) * rot(d.y.atan2(d.x) + r * (1.0 - va(q, 0.2, 0.5))) * ech(e.max(0.95), 1.0 / e.max(1.0).powf(0.35)), || etiquette(l, 0.0, 0.0, 0.0, 1.0));
        // Ses doigts, par-dessus.
        if q > 0.3 { for d in [-1.0, 1.0] { rond(main.x + u * 0.4, main.y + d, 1.3, l.c(0xf4ccb0)); } }
        // Elle grince.
        if e > 1.3 { for i in 0..3 { let p = loin.lerp(main, 0.3 + i as f32 * 0.2) + vec2(0.0, -6.0 - ((m.t * 9.0 + i as f32 * 2.0).sin()).abs() * 1.4); ligne(p.x, p.y, p.x + u * 1.6, p.y - 2.0, 0.6, l.c(0xffffff)); } }
    }
    // Les éclats, quand elle lâche.
    let k = (q - fin) / 0.4; let o = vec2(x, y);
    if (0.0..1.0).contains(&k) { for i in 0..8 { let v = Vec2::from_angle(i as f32 * 0.785 + 0.3); trait_(o + v * (4.0 + 5.0 * k), o + v * (6.0 + 9.0 * k), 1.1 * (1.0 - k) + 0.2, l.c(0xffe48a)); } }
    // La dernière revient plus vite qu'elle n'est partie.
    if n == 1 && q >= CLAC && !au_front(m) { let k = (q - CLAC) / 0.1; let p = o.lerp(vec2(m.heros.x + 3.0, m.heros.y - 33.0), k); etiquette(l, p.x, p.y, k * 2.0, 1.0); }
    if n == 4 && q >= LANCE {
        let k = (q - LANCE) / (FEU - LANCE);
        if k < 1.0 { boule(l, 188.0 + (FEU_X - 188.0) * k, 182.0 + 14.0 * k * k - 34.0 * k * (1.0 - k), q * 14.0); }
        let k = (q - FEU) / 1.3;
        if (0.0..1.0).contains(&k) && !crate::decor::feu_eteint(m) {
            // Elle brûle très bien.
            let h = (1.0 - k) * lisse(k / 0.12); let b = (m.t * 17.0).sin();
            lueur(FEU_X, 188.0, 34.0 * h + 6.0, 34.0 * h + 6.0, hex(0xffb050), 0.55 * h);
            for (d, g, c) in [(0.0, 1.0, 0xff9a48), (0.6, 0.62, 0xffe07a)] { avec(en(FEU_X + d, 200.0) * ech(h * g * 1.5, h * g * (2.1 + 0.15 * b)), || trace("M-4.600 0C-6.400 -6 -2 -8 -1.600 -14C2.400 -11 6.600 -6 4.600 0Z", hex(c))); }
            for i in 0..9 { let a = hasard(i) * 2.0 - 1.0; let p = vec2(FEU_X + a * 13.0 * k + (k * 9.0 + i as f32).sin(), 190.0 - (18.0 + 26.0 * hasard(i + 20)) * k); rond(p.x, p.y, 0.9 * (1.0 - k), hex(0xffd070)); }
        }
    }
}
