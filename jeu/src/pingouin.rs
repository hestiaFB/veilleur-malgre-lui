//! Le pingouin de l'iceberg. Il descend, il redresse le phare avec un cric plus grand que sa valise, il se fait payer en poisson, et il repart.
use crate::decor::{pivot, tour};
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

const TAILLE: f32 = 1.2;
/// Où il pose sa valise, où il s'arrête, où il cale le cric, et où il vient se faire payer.
const VALISE: f32 = 242.0; const ARRIVEE: f32 = 256.0; const CRIC: f32 = 284.0; const PAYE: f32 = 236.0;
/// Les moments : le casque, le cric sorti de la valise, posé, le niveau, la pichenette, le rangement, la paye, le poisson avalé.
const CASQUE: f32 = 2.5; const SORT: f32 = 3.5; const POSE: f32 = 5.0; const NIVEAU: f32 = 10.0; const TOC: f32 = 11.3; const RANGE: f32 = 12.1; const DEMANDE: f32 = 15.2; const AVALE: f32 = 16.5;
/// Les coups de pompe : quand ils commencent, quand le manche arrive en bas. Au premier, il ne pèse pas assez lourd.
const COUPS: [(f32, f32); 7] = [(5.3, 7.0), (7.35, 7.7), (7.95, 8.2), (8.4, 8.6), (8.76, 8.94), (9.08, 9.24), (9.38, 9.54)];
/// La pente du phare au départ, et ce qui reste à rattraper à la fin.
const PENTE: f32 = -0.24; const RESTE: f32 = -0.035;

fn film(m: &Monde) -> Option<f32> { m.gag(Gag::Cric) }
/// Il est au travail : c'est ce fichier qui le dessine, et qui le déplace.
pub fn au_travail(m: &Monde) -> bool { film(m).is_some() }
/// Quelque part entre deux moments.
fn vers(q: f32, a: f32, b: f32) -> f32 { lisse((q - a) / (b - a)) }

/// La pente du phare, cran par cran. Il tremble à chaque coup, et la pichenette fait le reste.
pub fn redresse(m: &Monde) -> Option<f32> {
    let q = film(m)?;
    let (mut a, cran) = (PENTE, (RESTE - PENTE) / COUPS.len() as f32);
    for (_, bas) in COUPS { let u = q - bas; if u > -0.06 { a += cran * vers(u, -0.06, 0.07) + if u > 0.0 { 0.022 * (u * 26.0).sin() * (-u * 6.0).exp() } else { 0.0 }; } }
    let u = q - TOC; if u > 0.0 { a += -RESTE * (1.0 - (u * 15.0).cos() * (-u * 6.0).exp()); }
    // Pendant qu'il pend au manche, ça grince.
    if (5.9..COUPS[0].1).contains(&q) { a += 0.005 * (q * 40.0).sin(); }
    Some(a)
}
/// La lampe se rallume dès que la bulle est au milieu.
pub fn droit(m: &Monde) -> bool { film(m).is_some_and(|q| q > TOC + 0.3) }
/// Où il en est de ses allers et retours.
pub fn avance(m: &Monde) -> Option<f32> { film(m).map(ou) }
fn ou(q: f32) -> f32 {
    let pas: [(f32, f32); 10] = [(4.2, ARRIVEE), (4.8, 267.0), (9.7, 263.0), (NIVEAU, 276.0), (RANGE, 276.0), (12.4, 272.0), (13.0, 272.0), (13.4, ARRIVEE), (14.4, ARRIVEE), (DEMANDE, PAYE)];
    let i = pas.iter().position(|p| p.0 > q).unwrap_or(pas.len()); if i == 0 { return ARRIVEE; } if i == pas.len() { return PAYE; }
    let (a, b) = (pas[i - 1], pas[i]); a.1 + (b.1 - a.1) * ((q - a.0) / (b.0 - a.0))
}
/// Le manche du cric : zéro en haut, un en bas.
fn manche(q: f32) -> f32 {
    for (i, (haut, bas)) in COUPS.iter().enumerate() {
        if q < *haut { let avant = if i == 0 { return 0.0 } else { COUPS[i - 1].1 }; return 1.0 - vers(q, avant, *haut); }
        // Le premier résiste, puis il cède d'un coup.
        if q < *bas { return if i == 0 { 0.12 * vers(q, 5.7, 6.0) + 0.1 * vers(q, 6.0, 6.85) + 0.78 * ((q - 6.85) / 0.15).clamp(0.0, 1.0).powi(2) } else { vers(q, *haut, *bas) }; }
    }
    1.0 - 0.6 * vers(q, 9.6, 9.9)
}

// ------------------------------------------------------------------ Lui

/// Son allure : la phase de sa marche, son dos, sa tête, ses deux ailes (la main, dans son repère), et ce qu'il porte.
#[derive(Clone, Copy)]
struct Allure { marche: Option<f32>, pente: f32, tete: f32, ailes: [Option<Vec2>; 2], casque: Option<f32>, valise: bool, oeil: bool, bec: f32, bosse: f32 }
const DEBOUT: Allure = Allure { marche: None, pente: 0.0, tete: 0.0, ailes: [None, None], casque: None, valise: false, oeil: true, bec: 0.0, bosse: 0.0 };

fn aile(l: &Lumiere, epaule: Vec2, main: Vec2, loin: bool) {
    let d = main - epaule; let d = d.clamp_length_max(11.5); let bout = epaule + d; let n = vec2(d.y, -d.x).normalize_or_zero();
    let milieu = epaule + d * 0.5 + n * if d.length() < 10.0 { -2.0 } else { -0.8 };
    courbe(epaule, milieu, bout, 3.4, 1.3, if loin { l.o(0x2c324a) } else { l.o(0x343a56) });
    if !loin { courbe(epaule + n * 0.5, milieu + n * 0.5, bout, 1.0, 0.4, alpha(l.c(0x6a7296), 0.7)); }
}
fn casque(l: &Lumiere) {
    trace("M-4.900 0.400C-5.200 -6.200 4.600 -6.600 4.800 0L7.200 0.500C7.400 1.300 6.800 1.500 6 1.500L-4.900 1.500Z", l.c(0xffc83c)); trace("M-4.900 0.400L4.800 0L7.200 0.500C7.400 1.300 6.800 1.500 6 1.500L-4.900 1.500Z", l.o(0xe0a024));
    courbe(vec2(-1.6, 0.2), vec2(-1.4, -4.2), vec2(0.4, -4.7), 1.1, 1.1, l.c(0xffe28a));
}
fn valise(l: &Lumiere) {
    arrondi(-5.0, -7.4, 10.0, 7.4, 1.0, l.c(0xc07c54)); rect(-5.0, -4.2, 10.0, 0.9, l.o(0x9a5c40)); arrondi(-1.8, -9.2, 3.6, 2.4, 0.8, l.o(0x6a4a42)); rect(-1.1, -8.3, 2.2, 1.6, l.c(0xc07c54));
    // Elle a beaucoup voyagé.
    avec(en(2.4, -5.8) * rot(0.2), || rect(-1.2, -0.8, 2.4, 1.6, l.c(0x8cc4d8))); rond(-2.8, -2.0, 1.1, l.c(0xf0c878)); for x in [-2.9, 2.9] { rect(x - 0.4, -4.6, 0.8, 1.6, l.c(0xf0c878)); }
}
fn dessiner(l: &Lumiere, t: f32, a: Allure) {
    let b = a.marche.map_or(0.0, |p| p.sin());
    // Il se dandine, et le pied qui ne porte pas décolle.
    for (x, s) in [(-2.0, 1.0), (2.2, -1.0)] {
        let leve = if a.marche.is_some() { (b * s).max(0.0) } else { 0.0 }; let y = -leve * 2.2;
        avec(en(x + leve * 1.6, y) * rot(-leve * 0.35), || { trace("M-1.700 0.700C-1.700 -0.900 0.400 -1.300 1.700 -0.600L4 0.300L3 0.500L3.500 1L1.800 0.800L1.700 1.300L0.300 0.900Z", l.c(0xf7a03c)); });
    }
    avec(en(0.0, -0.4 - b.abs() * 0.7) * rot(b * 0.11 + a.pente), || {
        if a.valise { avec(en(-7.4, -0.8) * rot(-b * 0.16), || valise(l)); }
        let repos = vec2(4.6, -4.4 - b * 0.8); if let Some(p) = a.ailes[1] { aile(l, vec2(2.0, -10.2), p, true); } else { aile(l, vec2(2.2, -10.4), repos, true); }
        trace("M-4.200 -2.600L-7 0.200L-2.200 -0.400Z", l.o(0x343a56));
        ovale(0.0, -7.0, 5.6 + a.bosse * 0.6, 7.4, P::V(-14.0, l.c(0x454c6e), 0.0, l.o(0x333955))); ovale(1.2 + a.bosse * 0.5, -6.0, 4.2 + a.bosse * 0.8, 6.0, P::V(-12.0, l.c(0xfffaf0), 0.0, l.c(0xe4e8ee)));
        // Levée, l'aile passe derrière la tête : on voit toujours ses yeux.
        let leve = a.ailes[0].filter(|p| p.y < -12.0); if let Some(p) = leve { aile(l, vec2(-1.6, -10.4), p, false); }
        avec(en(0.2, -12.4) * rot(a.tete), || {
            rond(0.0, -2.0, 4.3, l.o(0x3c4260)); ovale(1.7, -1.3, 2.7, 2.6, l.c(0xfffaf0)); ovale(-1.6, 0.4, 1.1, 1.5, l.c(0xffc860));
            let o = a.bec * 0.62; avec(en(3.2, -1.7) * rot(-o), || trace("M0 -0.900C2 -0.900 3.600 -0.100 4.900 0.700L0 0.700Z", l.c(0xf7a03c))); avec(en(3.2, -1.3) * rot(o * 0.8), || trace("M0 0L4.300 0.300C3 1 1.500 1.100 0 0.900Z", l.o(0xd87c2c)));
            if a.oeil { rond(2.0, -2.6, 0.75, l.o(0x20202c)); rond(2.25, -2.85, 0.24, l.c(0xffffff)); } else { courbe(vec2(1.1, -2.7), vec2(2.0, -2.0), vec2(2.9, -2.7), 0.5, 0.5, l.o(0x20202c)); }
            ligne(0.7, -4.5, 3.1, -3.7, 0.65, l.o(0x20202c));
            if let Some(h) = a.casque { avec(en(-0.4, -4.9 - h) * rot(-0.1 - h * 0.05) * ech(0.94, 0.94), || casque(l)); }
        });
        // Son écharpe rouge, qui remue.
        trace("M-3 -11.400C-1.200 -10 2.600 -10 4.200 -11.200L4.400 -9.600C2.400 -8.600 -1.200 -8.600 -3.400 -9.800Z", l.c(0xe8604c)); courbe(vec2(-2.6, -10.2), vec2(-4.8, -9.0 + b * 0.6), vec2(-6.0, -5.8 + (t * 3.0).sin() * 0.7), 1.9, 1.5, l.c(0xe8604c));
        let repos = if a.valise { vec2(-6.6, -8.6) } else { vec2(-6.0 - b.abs(), -4.0 + b) };
        if leve.is_none() { aile(l, vec2(-2.2, -10.0), a.ailes[0].unwrap_or(repos), false); }
    });
}
/// Sur son iceberg, puis sur l'île, avec sa valise.
pub fn objet(m: &Monde, l: &Lumiere, a: &Acteur) {
    if au_travail(m) { return; }
    // Sur la glace, il ne marche pas : c'est elle qui avance. Il a gagné un casque, et il salue.
    let glace = a.y < 200.0 && m.objets.get(&Objet::Iceberg).is_some_and(|i| !i.arrive() || (i.x - a.x).abs() < 8.0);
    let paye = m.phare.panne.is_none() && a.gauche;
    let salue = glace && paye;
    let bras = salue.then(|| vec2(5.0 + (m.t * 9.0).sin() * 2.2, -19.0));
    avec(en(a.x, a.y + 0.5) * ech(if a.gauche != salue { -TAILLE } else { TAILLE }, TAILLE), || dessiner(l, m.t, Allure { marche: (!glace && !a.arrive()).then_some(m.t * 11.0), valise: true, casque: paye.then_some(0.0), ailes: [None, bras], ..DEBOUT }));
}

// ------------------------------------------------------------------ Ses outils

/// Le cric, de son pied au crochet. Le piston sort à mesure que le phare se redresse.
fn cric(l: &Lumiere, pied: Vec2, haut: Vec2, k: f32) {
    let n = (haut - pied).normalize_or_zero(); let long = (haut - pied).length(); let v = |d: f32| pied + n * d;
    trait_(v(8.0), v(long), 2.6, l.c(0xd4dce6)); trait_(v(8.0) + vec2(-0.7, 0.0), v(long) + vec2(-0.7, 0.0), 0.7, l.c(0xffffff));
    trait_(v(1.0), v(10.4), 6.4, l.c(0xe0503c)); trait_(v(1.0) + vec2(1.9, 0.0), v(10.4) + vec2(1.9, 0.0), 2.0, l.o(0xb83a30)); trait_(v(2.0) + vec2(-1.9, 0.0), v(9.6) + vec2(-1.9, 0.0), 0.8, alpha(l.c(0xffb0a0), 0.8)); trait_(v(9.9), v(11.0), 5.4, l.c(0xaab4c4));
    arrondi(pied.x - 7.0, pied.y - 1.6, 14.0, 2.4, 0.8, l.o(0x59606e));
    // La griffe qui prend sous le mur.
    trait_(v(long) - vec2(2.6, 0.0), v(long) + vec2(3.4, 0.0), 1.8, l.o(0x59606e));
    let (o, b) = levier(pied, k); trait_(o, b, 1.7, l.c(0x9aa4b4)); trait_(b + (o - b) * 0.24, b, 2.6, l.o(0x3a3f50)); rond(o.x, o.y, 1.5, l.o(0x59606e)); rond(o.x, o.y, 0.6, l.c(0xd4dce6));
}
/// Le manche : son axe, et son bout.
fn levier(pied: Vec2, k: f32) -> (Vec2, Vec2) { let o = pied + vec2(-3.4, -8.4); (o, o + Vec2::from_angle(3.1416 + 1.02 - 1.2 * k) * 20.0) }
/// Là où le cric prend le phare.
fn griffe(m: &Monde) -> Vec2 { pivot(m).transform_point2(vec2(PHARE_X - tour(95.0) - 2.0, GALERIE_Y + 95.0)) }
fn niveau(l: &Lumiere, bulle: f32) {
    arrondi(-9.0, -2.6, 18.0, 5.2, 0.9, l.o(0xc88c1c)); arrondi(-9.0, -2.6, 18.0, 4.2, 0.9, l.c(0xffc83c)); arrondi(-4.8, -1.7, 9.6, 2.8, 1.3, l.c(0xc8f49c));
    let x = bulle.clamp(-3.3, 3.3); ovale(x, -0.4, 1.5, 1.0, l.c(0xffffff)); for d in [-1.9, 1.9] { rect(d - 0.2, -1.7, 0.4, 2.8, l.o(0x3c6c44)); }
}

// ------------------------------------------------------------------ La scène

pub fn devant(m: &Monde, l: &Lumiere) {
    let Some(q) = film(m) else { return }; let t = m.t;
    let x = ou(q); let bouge = (ou(q + 0.02) - ou(q - 0.02)).abs() > 0.02;
    let mut p = vec2(x, sol(x) + 0.5); let mut a = Allure { marche: bouge.then_some(q * 13.0), casque: (q >= CASQUE).then(|| 7.0 * (1.0 - vers(q, CASQUE, CASQUE + 0.16))), ..DEBOUT };
    let mut gauche = false; let terre = |x: f32| vec2(x, sol(x) + 0.8);
    let nuage = |p: Vec2, k: f32, n: i32, r: f32| if (0.0..1.0).contains(&k) { for i in 0..n { let z = hasard(i + n * 7); let s = if i % 2 == 0 { 1.0 } else { -1.0 }; rond(p.x + s * k * (3.0 + z * 13.0), p.y - k * (1.0 + hasard(i + 40) * 6.0), (0.8 + k * 2.4) * r, alpha(l.c(0xf4e8d0), 0.75 * (1.0 - k))); } };
    let pied = terre(CRIC); let k = manche(q);
    // Le cric dans les bras : de la valise jusqu'au phare, puis du phare à la valise.
    let monte = vers(q, SORT, SORT + 0.45); let porte = (SORT..POSE).contains(&q) || (12.4..13.6).contains(&q);

    if q < SORT {
        // Il lève la tête. Il penche la tête, comme le phare. Il fait non. Puis il plonge dans sa valise.
        let non = if (1.15..1.65).contains(&q) { (q * 26.0).sin() * 0.16 } else { 0.0 };
        a.tete = -0.55 * vers(q, 0.35, 0.7) * (1.0 - vers(q, 1.6, 1.8)) + non; a.pente = -0.24 * vers(q, 0.75, 1.05) * (1.0 - vers(q, 1.6, 1.8));
        gauche = q > 1.75; let plonge = vers(q, 1.9, 2.1) * (1.0 - vers(q, 2.25, 2.45)) + vers(q, 2.95, 3.2); a.pente += 0.62 * plonge; a.tete += 0.3 * plonge;
        if plonge > 0.1 { a.ailes = [Some(vec2(7.0, -5.0 + (q * 30.0).sin())), Some(vec2(8.0, -4.0))]; }
        else if (2.3..CASQUE + 0.25).contains(&q) { a.ailes = [Some(vec2(1.0, -20.0)), Some(vec2(5.0, -19.0))]; }
    } else if q < POSE {
        gauche = q < 4.15; a.ailes = [Some(vec2(-1.5, -20.5)), Some(vec2(4.5, -20.5))]; a.pente = 0.4 * (1.0 - monte) - 0.05 * (q * 13.0).sin();
        if q > 4.8 { let u = vers(q, 4.8, POSE); a.pente = 0.4 * u; a.ailes = [Some(vec2(6.0, -20.0 + 12.0 * u)), Some(vec2(8.0, -20.0 + 12.0 * u))]; }
    } else if q < 9.7 {
        // Il s'accroche au bout du manche. Tout en haut, il ne touche plus terre.
        let bout = levier(pied, k).1; let saute = vers(q, 5.45, 5.65); let pend = saute * (1.0 - vers(q, 6.85, 6.98));
        p.y += (bout.y + 21.5 - p.y) * pend; let place = 263.0 + (bout.x - 5.0 - 263.0) * if pend > 0.5 { 1.0 } else { 0.45 }; p.x += (place - p.x) * vers(q, POSE, 5.3);
        if pend > 0.5 { a.marche = Some(q * 24.0); a.pente = 0.1 * (q * 11.0).sin(); a.tete = -0.25; a.oeil = (q * 1.4).fract() > 0.4; }
        else { a.pente = -0.06 + 0.5 * k; a.tete = -0.3 * k; if q > 7.0 { p.y -= 2.4 * (1.0 - k) * vers(q, 7.0, 7.2); } }
        let vers_lui = (en(p.x, p.y) * ech(TAILLE, TAILLE) * en(0.0, -0.4) * rot(a.pente)).inverse(); let g = vers_lui.transform_point2(bout.lerp(levier(pied, k).0, 0.14));
        if q > 5.2 { a.ailes = [Some(g + vec2(-0.6, 0.2)), Some(g + vec2(0.8, -0.2))]; }
    } else if q < RANGE {
        // Un œil fermé, l'autre sur la bulle. Et une pichenette.
        a.oeil = !(NIVEAU + 0.2..TOC + 0.5).contains(&q); a.tete = 0.16 * vers(q, NIVEAU, NIVEAU + 0.2); a.pente = 0.1;
        let toc = vers(q, TOC - 0.35, TOC - 0.1) * (1.0 - vers(q, TOC - 0.07, TOC)); a.ailes = [Some(vec2(7.6, -9.6)), Some(vec2(9.0 - 5.0 * toc, -17.0 - 2.0 * toc))];
        if q > TOC + 0.3 { a.tete = 0.22 * (q * 14.0).sin().abs() * (1.0 - vers(q, TOC + 0.7, RANGE)); }
    } else if q < 14.4 {
        // Tout rentre. Il suffit de sauter dessus.
        gauche = q > 13.0; if q < 12.4 { a.pente = 0.4; a.ailes = [Some(vec2(8.0, -8.0)), Some(vec2(9.0, -6.0))]; } else if q < 13.55 { a.ailes = [Some(vec2(-1.5, -20.5)), Some(vec2(4.5, -20.5))]; }
        let s = (q - 13.55) / 0.42; if (0.0..2.0).contains(&s) { let u = s.fract(); p.x += (VALISE - p.x) * if s < 1.0 { lisse(u) } else { 1.0 - lisse(u) }; p.y -= (u * 3.1416).sin() * 11.0 + if s < 1.0 { 8.0 * u } else { 8.0 * (1.0 - u) }; a.ailes = [Some(vec2(-9.0, -14.0)), Some(vec2(9.0, -14.0))]; a.marche = None; }
    } else {
        gauche = true; a.valise = true;
        if q >= DEMANDE {
            a.valise = false; a.tete = -0.32; let d = vers(q, DEMANDE, DEMANDE + 0.2) * (1.0 - vers(q, AVALE - 0.3, AVALE - 0.1)); a.ailes[1] = Some(vec2(4.6 + 4.0 * d, -4.4 - 6.0 * d + if q < AVALE - 0.7 { (q * 16.0).sin() * 1.2 * d } else { 0.0 }));
            // Le bec s'ouvre, le poisson descend, et la bosse avec.
            a.bec = vers(q, AVALE - 0.45, AVALE - 0.25) * (1.0 - vers(q, AVALE + 0.3, AVALE + 0.4)); a.tete -= 0.75 * vers(q, AVALE - 0.4, AVALE - 0.1) * (1.0 - vers(q, AVALE + 0.55, AVALE + 0.75)); a.bosse = vers(q, AVALE + 0.35, AVALE + 0.55) * (1.0 - vers(q, AVALE + 0.9, AVALE + 1.2));
            // Un petit coup de casque.
            let h = vers(q, 17.3, 17.5) * (1.0 - vers(q, 17.8, 18.0)); if h > 0.0 { a.casque = Some(5.0 * h); a.ailes[1] = Some(vec2(6.4, -17.0 - 4.0 * h)); a.pente = 0.12 * h; a.tete = 0.1 * h; }
        }
    }

    // La valise : fermée, ouverte, puis fermée à la force des fesses.
    if q < 14.4 {
        let o = vers(q, 1.95, 2.1) * (1.0 - vers(q, 13.85, 13.95)); let v = terre(VALISE); ovale(v.x, v.y, 8.0, 1.3, alpha(l.o(0x4c5040), 0.35));
        let g = if (13.45..13.97).contains(&q) { ((q * 40.0).sin() * 0.06, 0.45) } else { (0.0, 0.0) };
        avec(en(v.x, v.y) * ech(TAILLE, TAILLE) * rot(g.0), || {
            if o < 0.05 { valise(l); return; }
            avec(en(-5.0, -4.0) * rot(-1.9 * (o - g.1).max(0.1)), || { arrondi(0.0, -3.4, 10.0, 3.4, 0.8, l.o(0x9a5c40)); arrondi(0.8, -2.6, 8.4, 2.2, 0.6, l.c(0xf0d8b0)); });
            if g.1 > 0.0 { trait_(vec2(1.0, -3.0), vec2(8.0, -9.0), 2.4, l.c(0xe0503c)); trait_(vec2(-2.0, -4.0), vec2(-5.0, -11.0), 1.4, l.c(0x9aa4b4)); }
            arrondi(-5.0, -4.2, 10.0, 4.2, 0.9, l.c(0xc07c54)); rect(-5.0, -4.2, 10.0, 0.9, l.o(0x6a4a42)); rond(-2.8, -1.8, 1.0, l.c(0xf0c878));
        });
    } else if q >= DEMANDE { let v = vec2(x + 9.0, sol(x + 9.0) + 0.8); avec(en(v.x, v.y) * ech(-TAILLE, TAILLE), || valise(l)); }
    nuage(terre(VALISE), (q - 13.97) / 0.4, 8, 0.9);

    // Le cric au travail, et le phare qui n'aime pas ça.
    if q >= POSE && q < 12.4 {
        let g = griffe(m); let retire = vers(q, RANGE, 12.3); cric(l, pied, vec2(g.x, g.y) + vec2(-1.0, 5.0) * retire, k);
        for (_, bas) in COUPS { let u = (q - bas) / 0.5; nuage(vec2(PHARE_X - 12.0, sol(PHARE_X) + 1.0), u, 8, 1.1); nuage(vec2(PHARE_X + 16.0, sol(PHARE_X) + 1.0), u, 6, 0.9);
            // Des miettes de peinture tombent de la galerie.
            let u = q - bas; if (0.0..0.8).contains(&u) { for i in 0..5 { let b = pivot(m).transform_point2(vec2(PHARE_X - 14.0 + hasard(i + (bas * 10.0) as i32) * 28.0, GALERIE_Y + 6.0)); let y = b.y + 150.0 * u * u; if y < sol(b.x) { avec(en(b.x, y) * rot(u * 9.0 + i as f32), || rect(-0.8, -0.6, 1.6, 1.2, if i % 2 == 0 { l.c(0xe0584c) } else { l.c(0xfff6e8) })); } } }
            if (0.0..0.22).contains(&u) { eclat(g.x, g.y, 3.0 + 9.0 * u, alpha(l.c(0xfff4b0), 0.9)); }
        }
        // Il a beau tirer, il ne pèse rien : la sueur perle.
        if (5.8..6.9).contains(&q) { for i in 0..3 { let u = (q * 1.8 + i as f32 / 3.0).fract(); rond(p.x - 5.0 - u * 6.0, p.y - 20.0 - (u * 3.1416).sin() * 4.0 + i as f32 * 2.0, 0.9 * (1.0 - u) + 0.2, l.c(0xa8dcf4)); } }
    }
    nuage(pied, (q - POSE) / 0.4, 8, 0.8);

    avec(en(p.x, p.y) * ech(if gauche { -TAILLE } else { TAILLE }, TAILLE), || dessiner(l, t, a));

    if porte {
        // Couché au-dessus de sa tête, il dépasse des deux côtés.
        let (de, a_) = (terre(VALISE) + vec2(0.0, -4.0), p + vec2(1.0, -27.0 + (q * 13.0).sin() * 0.8));
        let (c, r) = if q < POSE { let bas = vers(q, 4.8, POSE); (de.lerp(a_, monte).lerp(pied, bas), -1.5708 * (1.0 - bas) * monte - 0.6 * (1.0 - monte)) } else { let bas = vers(q, 13.3, 13.55); let u = vers(q, 12.4, 12.6); (pied.lerp(a_, u).lerp(de, bas), -1.5708 * u + 0.9 * bas) };
        let t0 = if q < POSE { vers(q, SORT, SORT + 0.2) } else { 1.0 - 0.6 * vers(q, 13.3, 13.55) };
        avec(en(c.x, c.y) * rot(r) * ech(t0, t0) * en(0.0, 7.5 * (r / -1.5708).clamp(0.0, 1.0)), || cric(l, Vec2::ZERO, vec2(0.0, -14.0), 0.0));
    }
    if (NIVEAU..RANGE).contains(&q) {
        // La bulle est de travers tant que le phare l'est.
        let g = pivot(m).transform_point2(vec2(PHARE_X - tour(97.0) - 5.6, GALERIE_Y + 97.0)); let pente = m.phare.angle;
        let z = lisse((q - NIVEAU) / 0.25); avec(en(g.x, g.y) * rot(pente * 1.5) * ech(1.1 * z, 1.1 * z), || niveau(l, -pente * 95.0));
        let u = q - TOC; if (0.0..0.25).contains(&u) { eclat(PHARE_X - 14.0, sol(PHARE_X) - 24.0, 3.0 + 14.0 * u, WHITE); }
        if (0.35..0.8).contains(&u) { eclat(g.x, g.y - 5.0, 3.6 * (1.0 - (u - 0.57).abs() / 0.23).max(0.0), l.c(0xfff4b0)); }
    }
    // Le salaire : un poisson, avalé tout rond.
    if (AVALE - 0.55..AVALE + 0.35).contains(&q) {
        let (de, bec) = (vec2(m.heros.x + 8.0, m.heros.y - 24.0), p + vec2(-6.0, -26.0)); let u = (q - AVALE + 0.55) / 0.55;
        let c = if u < 1.0 { de.lerp(bec, u) - vec2(0.0, (u * 3.1416).sin() * 16.0) } else { bec + vec2(1.6, 9.0) * ((q - AVALE) / 0.35) };
        let f = 1.0 - 0.75 * ((q - AVALE) / 0.35).clamp(0.0, 1.0); coupe(p.y - 18.6, || avec(en(c.x, c.y) * rot(if u < 1.0 { 0.4 - u * 1.9 } else { -1.5 }) * ech(0.72 * f, 0.72 * f), || crate::visiteurs::poisson(l)));
    }
}
