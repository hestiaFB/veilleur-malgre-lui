//! Les dominos : une longue rangée de tout petits dominos, qu'il pose un par un en reculant. Un coup de bec, et le dernier touche le phare. À peine.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

const N: usize = 14;
/// Leur taille, la même pour tous : ils lui arrivent à la cheville.
const H: f32 = 7.0; const L: f32 = 2.5;
const PREMIER: f32 = 232.0; const ECART: f32 = 4.25;
/// Où il se tient pour poser un domino.
const RECUL: f32 = 12.4;
/// Le coin gauche du domino j, compté depuis la mouette. Il commence par le dernier, au pied du phare.
fn place(j: usize) -> f32 { PREMIER + j as f32 * ECART }

/// Le temps qu'il prend pour en poser un : il s'applique, puis il prend le rythme.
fn duree(n: usize) -> f32 { match n { 0 => 0.95, 1 => 0.75, 2 => 0.6, _ => 0.44 } }
/// Celui-là hésite à tomber. Lui, il ne respire plus.
const TREMBLE: usize = 9; const FRAYEUR: f32 = 1.2;
/// Dans un geste : il le prend dans la boîte, il le pose, il lâche, il recule.
const PRIS: f32 = 0.22; const POSE: f32 = 0.6; const LACHE: f32 = 0.74;

/// Où il en est : combien de posés, où en est le geste (0 à 1), et depuis quand il retient son souffle.
fn etat(age: f32) -> (usize, f32, Option<f32>) {
    let mut t = age;
    for n in 0..N {
        if t < duree(n) { return (n, t / duree(n), None); }
        t -= duree(n);
        if n == TREMBLE { if t < FRAYEUR { return (n + 1, 0.0, Some(t)); } t -= FRAYEUR; }
    }
    (N, 0.0, None)
}
fn age(m: &Monde) -> Option<f32> { m.objets.get(&Objet::Dominos).filter(|_| m.heros.pose == Pose::Aligne).map(|a| a.age) }
pub fn souffle_coupe(m: &Monde) -> bool { age(m).is_some_and(|a| etat(a).2.is_some()) }

/// Il recule d'un domino à chaque fois : (sa place, où en est son petit pas).
pub fn recule(m: &Monde) -> Option<(f32, f32)> {
    let (n, q, _) = etat(age(m)?);
    if n == N { return Some((place(0) - RECUL, 0.0)); }
    let j = N - 1 - n; let k = lisse((q - LACHE) / (1.0 - LACHE));
    Some((place(j) - RECUL - if j > 0 { ECART * k } else { 0.0 }, if j > 0 { (k * 3.1416).sin() } else { 0.0 }))
}
/// Le domino qu'il tient, vu du sol de l'île : le haut du domino, et s'il est dans sa main. Rien quand il a la main dans la boîte.
pub fn main_droite(m: &Monde) -> Option<(Vec2, bool)> {
    let (n, q, peur) = etat(age(m)?);
    if peur.is_some() { let x = place(N - n); return Some((vec2(x - 3.4, sol(x) - H - 5.0), false)); }
    if n == N || q < PRIS { return None; }
    let x = place(N - 1 - n); let but = vec2(x + L * 0.5, sol(x) + 1.0 - H); let boite = vec2(m.heros.x + 7.0, m.heros.y - 15.0);
    if q < POSE { let k = lisse((q - PRIS) / (POSE - PRIS)); return Some((boite.lerp(but, k) - vec2(0.0, (k * 3.1416).sin() * 1.6), true)); }
    // Il lâche tout doucement.
    let k = lisse((q - LACHE) / (1.0 - LACHE)); Some((but.lerp(boite - vec2(ECART, 0.0), k), false))
}

/// Un domino debout sur (0, 0), son coin bas gauche. `r` : de combien il penche.
fn domino(l: &Lumiere, x: f32, r: f32) {
    let s = sol(x) + 1.0;
    ovale(x + L * 0.5 + r.max(0.0) * 2.4, s, 2.2 + r.max(0.0) * 1.8, 0.6, alpha(l.o(0x4c5040), 0.4));
    avec(en(x + if r > 0.0 { L } else { 0.0 }, s) * rot(r) * en(if r > 0.0 { -L } else { 0.0 }, 0.0), || trace_domino(l));
}
fn trace_domino(l: &Lumiere) {
    arrondi(0.0, -H, L, H, 0.5, l.o(0xd0c4b0)); arrondi(0.0, -H, L - 0.6, H, 0.45, l.c(0xfffaf0));
    ligne(0.3, -H * 0.5, L - 0.8, -H * 0.5, 0.35, l.o(0x59606e));
    for y in [0.16, 0.34, 0.66, 0.84] { rond((L - 0.6) * 0.5, -H * y, 0.46, l.o(0x20202c)); }
}

/// Le premier part, les autres suivent. Le dernier touche le phare.
const TIC: f32 = 0.13; const CHUTE: f32 = 0.24;
const COUP: f32 = 0.45; pub const TOUCHE: f32 = COUP + (N - 1) as f32 * TIC + CHUTE;
pub fn rangee(m: &Monde, l: &Lumiere, a: &Acteur) {
    let (poses, q, peur) = if m.heros.pose == Pose::Aligne { etat(a.age) } else { (N, 0.0, None) };
    let tombe = m.effet(Effet::Domino);
    // De droite à gauche : chacun s'appuie sur le suivant.
    for n in 0..N {
        let j = N - 1 - n;
        if n > poses || n == poses && q < POSE { break; }
        let k = tombe.map_or(0.0, |t| ((t - COUP - j as f32 * TIC) / CHUTE).clamp(0.0, 1.0));
        let r = if j == N - 1 { 0.16 } else { 0.94 } * k * k;
        let r = match peur { Some(t) if n == TREMBLE => (t * 16.0).sin() * 0.3 * (1.0 - t / 0.9).max(0.0), _ => r };
        domino(l, place(j), r);
    }
    // « Tic. »
    if let Some(k) = tombe.map(|t| (t - TOUCHE) / 0.45).filter(|k| (0.0..1.0).contains(k)) {
        let o = vec2(place(N - 1) + L + 1.4, sol(290.0) - H);
        for i in 0..3 { let v = Vec2::from_angle(-2.5 + i as f32 * 0.6); trait_(o + v * (2.0 + 2.0 * k), o + v * (4.0 + 3.6 * k), 0.8 * (1.0 - k) + 0.1, mix(l.c(0xffffff), WHITE, 0.6)); }
    }
}

/// Dans ses mains : la boîte, et celui qu'il va poser.
pub fn en_main(m: &Monde, l: &Lumiere, mains: [Vec2; 2], f: f32, ech_: f32) {
    let Some(a) = age(m) else { return }; let s = 1.0 / ech_; let reste = N - etat(a).0;
    avec(en(mains[0].x + 0.4, mains[0].y + 0.4) * ech(s, s), || {
        for i in 0..reste.min(4) { arrondi(-2.8 + i as f32 * 1.5, -4.6, 1.2, 4.0, 0.3, l.c(0xfffaf0)); }
        arrondi(-3.6, -2.8, 7.2, 4.4, 0.6, l.c(0xc8885c)); rect(-3.6, -0.2, 7.2, 1.0, l.o(0xa86c48));
    });
    if let Some((p, true)) = main_droite(m) { let p = vec2((p.x - m.heros.x) / (f * ech_), (p.y - m.heros.y) * s); avec(en(p.x - L * 0.5 * s, p.y) * ech(s, s) * en(0.0, H), || trace_domino(l)); }
}

/// La mouette : elle regarde le premier de près, elle donne un coup de bec, puis elle suit la rangée des yeux.
pub fn mouette(m: &Monde) -> Option<crate::sieste::Bete> {
    let q = m.effet(Effet::Domino)?; if m.phare.panne.is_some() { return None; }
    let elan = lisse(q / 0.22) * (1.0 - lisse((q - COUP + 0.1) / 0.08)); let coup = lisse((q - COUP + 0.1) / 0.1) * (1.0 - lisse((q - COUP - 0.1) / 0.25));
    Some(crate::sieste::Bete { sens: 1.0, corps: 0.42 * coup - 0.14 * elan, tete: 0.5 * coup - 0.35 * elan + 0.05, tasse: 0.0 })
}

/// Il en reste quelques-uns dans l'herbe, longtemps après.
pub fn reste(l: &Lumiere) { domino(l, 243.0, 0.94); domino(l, 247.4, 1.4); domino(l, 257.0, 0.0); }

#[cfg(test)]
mod essais {
    use super::*;
    /// La saynète lui laisse le temps de tous les poser.
    #[test]
    fn tous_poses() {
        let t: f32 = (0..N).map(duree).sum::<f32>() + FRAYEUR;
        assert_eq!(etat(t + 0.01).0, N); assert_eq!(etat(0.0).0, 0);
        let s = lire(INTEGREES).unwrap(); let s = s.iter().find(|s| s.nom == "les_dominos").unwrap();
        assert!(s.etapes.iter().any(|e| matches!(e, Etape::Pose(Pose::Aligne, d) if *d > t && *d < t + 0.6)), "il lui faut {t} s");
    }
}
