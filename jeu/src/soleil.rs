//! « 1, 2, 3, soleil » : il compte contre le phare, puis il se retourne d'un coup. Celui qui bouge a perdu.
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use crate::sieste::Bete;
use macroquad::prelude::*;

/// Le temps entre deux chiffres, et la taille de ce qui s'écrit en l'air.
const PAS: f32 = 0.5; const TAILLE: f32 = 3.2;

fn chiffre(n: usize) -> &'static [(f32, f32)] {
    match n {
        0 => &[(-1.5, -1.5), (0.3, -3.0), (0.3, 3.0)],
        1 => &[(-1.7, -1.7), (-0.9, -2.8), (0.7, -2.9), (1.6, -1.7), (1.1, -0.2), (-1.7, 3.0), (1.9, 3.0)],
        _ => &[(-1.6, -2.5), (-0.1, -3.0), (1.5, -2.0), (0.9, -0.6), (-0.3, -0.2), (1.1, 0.1), (1.8, 1.4), (0.7, 2.8), (-0.5, 3.0), (-1.7, 2.3)],
    }
}
/// Le même tracé en courbes douces. À chaque angle vif, un nouveau trait commence, pour que la pointe reste pleine.
fn traits(p: &[(f32, f32)]) -> Vec<Vec<Vec2>> {
    let p: Vec<Vec2> = p.iter().map(|&(x, y)| vec2(x, y)).collect(); let n = p.len();
    let coin = |i: usize| i == 0 || i == n - 1 || (p[i] - p[i - 1]).normalize().dot((p[i + 1] - p[i]).normalize()) < 0.1; let tangente = |i: usize| if coin(i) { Vec2::ZERO } else { (p[i + 1] - p[i - 1]) * 0.5 };
    let mut v = vec![];
    for i in 0..n - 1 {
        if coin(i) { v.push(vec![p[i]]); } let u = v.last_mut().unwrap();
        for j in 1..=5 { let k = j as f32 / 5.0; let (a, b) = (k * k, k * k * k); u.push(p[i] * (2.0 * b - 3.0 * a + 1.0) + tangente(i) * (b - 2.0 * a + k) + p[i + 1] * (3.0 * a - 2.0 * b) + tangente(i + 1) * (b - a)); }
    }
    v
}
/// Ce qui arrive d'un coup : un peu trop grand, puis à sa taille.
fn surgit(q: f32) -> f32 { if q <= 0.0 { 0.0 } else { let k = (q / 0.12).min(1.0); k * (1.0 + 0.45 * (1.0 - lisse((q - 0.12) / 0.16))) } }

/// Les chiffres au-dessus de sa tête, puis le soleil quand il se retourne.
pub fn devant(m: &Monde) {
    let (x, y) = (m.heros.x - 13.0, m.heros.y - 66.0); let (bord, or) = (hex(0x34405c), hex(0xffd23c));
    if let Some(q) = m.gag(Gag::Compte) {
        for n in 0..3 {
            let k = surgit(q - n as f32 * PAS) * TAILLE; if k == 0.0 { continue; }
            avec(en(x + (n as f32 - 1.0) * 21.0, y) * rot((n as f32 - 1.0) * 0.1 + (m.t * 7.0 + n as f32).sin() * 0.03) * ech(k, k), || {
                for (e, c) in [(2.6, bord), (1.35, if n == 2 { hex(0xff9a3c) } else { or })] { for u in traits(chiffre(n)) { let v: Vec<(Vec2, f32)> = u.into_iter().map(|p| (p, e)).collect(); ruban(&v, c); } }
            });
        }
    }
    if let Some(q) = m.gag(Gag::Stop) {
        let k = surgit(q) * (1.0 - lisse((q - 1.2) / 0.3)); if k <= 0.0 { return; }
        avec(en(x, y) * ech(k, k), || {
            lueur(0.0, 0.0, 34.0, 34.0, hex(0xffe48a), 0.7);
            for i in 0..10 { let u = Vec2::from_angle(i as f32 * 0.62832 + m.t * 0.8); let b = 19.0 + 1.6 * (m.t * 9.0 + i as f32 * 2.0).sin(); trait_(u * 13.4, u * b, 5.0, bord); }
            rond(0.0, 0.0, 12.4, bord);
            for i in 0..10 { let u = Vec2::from_angle(i as f32 * 0.62832 + m.t * 0.8); let b = 19.0 + 1.6 * (m.t * 9.0 + i as f32 * 2.0).sin(); trait_(u * 13.4, u * b, 2.6, or); }
            rond(0.0, 0.0, 10.4, or);
            // Il regarde vers la gauche, l'œil soupçonneux.
            for d in [-5.4, 1.4] { rond(d, -1.4, 1.5, bord); } for (a, b) in [(-7.8, -3.4), (3.8, -0.6)] { ligne(a, -5.2, b, -4.2, 1.2, bord); }
            courbe(vec2(-5.6, 4.0), vec2(-2.0, 6.8), vec2(1.8, 4.0), 1.3, 1.3, bord);
        });
    }
}

/// Le crabe s'est arrêté net, comme il était : (de combien il penche, une pince en l'air ou l'autre).
pub fn crabe(m: &Monde) -> Option<(f32, f32)> {
    let q = m.gag(Gag::Fige)?; let x = m.objets.get(&Objet::Crabe)?.x; let s = if (x / 13.0) as i32 % 2 == 0 { 1.0 } else { -1.0 };
    // Tenir sur trois pattes, ça tremble au bout d'une seconde.
    Some((s * 0.42 + lisse((q - 0.9) / 0.5) * (m.t * 31.0).sin() * 0.05, s))
}
/// La mouette, arrêtée en plein pas. La dernière fois, elle tient, elle tient, et elle tombe.
pub fn mouette(m: &Monde) -> Option<Bete> {
    let bete = |corps, tete| Some(Bete { sens: 1.0, corps, tete, tasse: 0.0 });
    if let Some(q) = m.gag(Gag::Perd) {
        let tangue = (q * 9.0).sin() * 0.34 * lisse(q / 0.5) * (1.0 - lisse((q - TOMBE) / 0.1)); let k = ((q - TOMBE) / 0.24).clamp(0.0, 1.0);
        let rebond = if q > TOMBE + 0.24 { ((q - TOMBE - 0.24) * 14.0).sin() * 0.16 * (-(q - TOMBE - 0.24) * 6.0).exp() } else { 0.0 };
        return bete(-0.3 + tangue * (1.0 - k) + 1.5 * k * k - rebond, 0.4 - tangue - 0.7 * k);
    }
    let q = m.gag(Gag::Fige)?; let v = lisse((q - 0.9) / 0.5) * (m.t * 27.0).sin() * 0.03;
    if m.objets.get(&Objet::Goeland)?.x < 230.0 { bete(0.42 + v, -0.5) } else { bete(-0.4 + v, 0.55) }
}
/// Quand elle touche le sol.
pub const TOMBE: f32 = 1.1;
/// Un peu de poussière et d'étoiles là où elle est tombée.
pub fn chute(m: &Monde, l: &crate::lumiere::Lumiere) {
    let (Some(q), Some(a)) = (m.gag(Gag::Perd), m.objets.get(&Objet::Goeland)) else { return }; let u = (q - TOMBE - 0.2) / 0.6; if !(0.0..1.0).contains(&u) { return; }
    for i in 0..7 { let d = (i as f32 - 3.0) * (2.0 + 4.0 * u); rond(a.x + 5.0 + d, a.y + 2.0 - u * (3.0 + hasard(i) * 5.0), (1.2 + 1.8 * u) * (1.0 - u), alpha(l.c(0xe8dcc0), 0.9)); }
    for i in 0..3 { let w = Vec2::from_angle(-2.4 + i as f32 * 0.8) * (6.0 + 9.0 * u); eclat(a.x + 9.0 + w.x, a.y - 4.0 + w.y, 2.6 * (1.0 - u), l.c(0xffd860)); }
}
/// Tombée, elle est couchée sur le côté : de combien la remonter pour qu'elle reste sur l'herbe.
pub fn couchee(m: &Monde) -> f32 { m.gag(Gag::Perd).map_or(0.0, |q| 5.5 * lisse((q - TOMBE) / 0.24)) }
