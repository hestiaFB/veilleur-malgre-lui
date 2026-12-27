//! Le gardien : ciré jaune, casquette de marin, gros nez, moustache tombante et humeur assortie. Toujours dessiné tourné vers la droite, puis retourné.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

const PEAU: u32 = 0xf6c6a2;
const GILET: u32 = 0xffcf44;
const MANCHE: u32 = 0xffd65a;
const PANT: u32 = 0x4a6690;
const BOTTES: u32 = 0x3f7a78;
const POIL: u32 = 0x8a6656;

#[derive(Clone, Copy, PartialEq)]
enum Yeux { Las, Fermes, Ronds, Ciel, Plisses }
#[derive(Clone, Copy, PartialEq)]
enum Bouche { Rien, Parle(f32), Crie(f32), Dents, Moue, Sourire }
/// Une expression du visage. Il a surtout des nuances de mauvaise humeur.
#[derive(Clone, Copy)]
struct Mine { yeux: Yeux, bouche: Bouche, rouge: f32, sourcil: f32, haut: f32, chapeau: f32, rase: bool, poil: Option<Habit>, teint: Option<u32>, regard: Vec2 }
/// Son visage au repos : sourcils froncés, paupières lourdes.
const BOUGON: Mine = Mine { yeux: Yeux::Las, bouche: Bouche::Rien, rouge: 0.0, sourcil: 0.5, haut: -0.5, chapeau: 0.0, rase: false, poil: None, teint: None, regard: Vec2::ZERO };
#[derive(Clone, Copy, PartialEq)]
enum Coiffe { Casquette, Noel, Rien, Bonnet, Casserole, Enfoncee, Fete, Sorciere, Lapin, Laine, Seau }

/// Où tombe le coude (ou le genou) entre a et c.
fn pli(a: Vec2, c: Vec2, l1: f32, l2: f32, sens: f32) -> Vec2 {
    let d = c - a;
    let n = d.length().clamp(0.5, l1 + l2 - 0.02);
    let u = d.normalize_or_zero();
    let k = (l1 * l1 - l2 * l2 + n * n) / (2.0 * n);
    a + u * k + vec2(-u.y, u.x) * (l1 * l1 - k * k).max(0.0).sqrt() * sens.signum()
}
/// Membre à deux segments, avec une vraie articulation à peine arrondie.
fn membre(a: Vec2, c: Vec2, l1: f32, l2: f32, sens: f32, e0: f32, e1: f32, p: Color) {
    let o = pli(a, c, l1, l2, sens);
    let (p1, p2) = (o + (a - o) * 0.42, o + (c - o) * 0.42);
    let e = |k: f32| e0 + (e1 - e0) * k;
    let mut v = vec![(a, e(0.0))];
    for i in 0..=6 { let k = i as f32 / 6.0; let q = p1.lerp(o, k).lerp(o.lerp(p2, k), k); v.push((q, e(0.28 + 0.44 * k))); }
    v.push((c, e(1.0)));
    ruban(&v, p);
    rond(a.x, a.y, e0 / 2.0, p); rond(c.x, c.y, e1 / 2.0, p);
}

fn tete(l: &Lumiere, f: f32, e: Mine, o: Coiffe, t: f32) {
    // Au-delà de 1, il est cuit.
    let cuit = |c: Color| mix(c, l.c(0xe23c2c), (e.rouge - 1.0).clamp(0.0, 1.0));
    let peau = cuit(mix(l.c(PEAU), l.c(0xee7a5c), e.rouge.min(1.0)));
    let peau = e.teint.map_or(peau, |c| mix(peau, l.c(c), 0.85));
    let ombre = mix(l.o(PEAU), l.o(0xd86a50), e.rouge);
    let n = l.o(0x2a2436);
    rect(-1.6, 1.8, 3.6, 4.0, ombre);
    trace("M-5 -1C-5.600 2.600 -4 4.600 -1.600 4.200L-0.500 -3L-3 -4.800Z", l.o(POIL));
    ovale(0.0, 0.0, 4.6, 4.9, peau);
    avec(ech(f, 1.0), || trace("M1.600 -4.700C6 -3.600 6 3.600 1.800 4.700C3.300 1.500 3.300 -1.500 1.600 -4.700Z", alpha(ombre, 0.75)));
    // Barbe de trois jours.
    trace("M-3 2.200C-2.400 4.800 0 5.200 1.800 4.700C3.600 4.200 4.300 3 4.500 1.800C3 3.200 -1 3.400 -3 2.200Z", alpha(l.o(POIL), 0.28));
    trace("M-4.900 -2.600C-5 0.800 -4.200 2.200 -3 2.200L-2.600 -1.600L-1 -3.200Z", l.c(POIL));
    ovale(-2.4, 0.5, 1.05, 1.4, peau); ovale(-2.3, 0.6, 0.5, 0.8, l.o(0xe09a80));
    ovale(1.0, 1.4, 1.3, 0.75, alpha(l.c(0xf08a78), 0.35));
    match e.bouche {
        Bouche::Rien => {}
        Bouche::Parle(k) => if k > 0.05 { ovale(2.8, 3.7, 1.3, 1.2 * k, l.o(0x74323c)); },
        // La gueulante : grande bouche carrée, dents du haut.
        Bouche::Crie(k) => { let h = 1.4 + 3.4 * k; arrondi(0.5, 2.9, 4.4, h, 1.3, l.o(0x5c2030)); arrondi(0.9, 3.0, 3.6, 0.95, 0.4, l.c(0xffffff)); if k > 0.4 { ovale(2.7, 2.6 + h * 0.84, 1.3, h * 0.2, l.c(0xe87070)); } }
        Bouche::Dents => { arrondi(0.6, 3.0, 4.0, 1.7, 0.6, n); arrondi(0.9, 3.25, 3.4, 1.15, 0.4, l.c(0xffffff)); for x in [1.9, 3.1] { ligne(x, 3.3, x, 4.3, 0.2, n); } }
        Bouche::Sourire => courbe(vec2(0.6, 4.0), vec2(2.8, 5.9), vec2(4.9, 3.8), 0.7, 0.7, n),
        Bouche::Moue => courbe(vec2(1.4, 4.5), vec2(2.7, 3.5), vec2(4.2, 4.6), 0.6, 0.6, n),
    }
    let cligne = (t * 0.27).fract() < 0.03;
    match e.yeux {
        // Paupière lourde : l'oeil n'est jamais ouvert en grand.
        Yeux::Las | Yeux::Ciel if !cligne => {
            let (dx, dy) = if e.yeux == Yeux::Ciel { (0.1, -0.7) } else { (0.35, 0.1) };
            for x in [0.9, 3.7] { ovale(x, -0.8, 1.25, 1.15, l.c(0xffffff)); rond(x + dx + e.regard.x, -0.7 + dy + e.regard.y, 0.6, n); if e.yeux == Yeux::Las { poly(&[vec2(x - 1.5, -2.2), vec2(x + 1.5, -2.2), vec2(x + 1.5, -1.05), vec2(x - 1.5, -1.05)], peau); ligne(x - 1.25, -1.05, x + 1.25, -1.05, 0.4, n); } courbe(vec2(x - 0.9, 0.7), vec2(x, 1.1), vec2(x + 0.9, 0.7), 0.22, 0.22, alpha(ombre, 0.9)); }
        }
        Yeux::Ronds => for x in [0.9, 3.7] { rond(x, -0.9, 1.4, l.c(0xffffff)); rond(x + 0.2 + e.regard.x, -0.8 + e.regard.y, 0.6, n); },
        Yeux::Plisses => for x in [1.0, 3.7] { ligne(x - 1.0, -0.8, x + 1.0, -0.7, 0.55, n); },
        _ => for x in [1.0, 3.6] { courbe(vec2(x - 0.9, -0.8), vec2(x, -0.3), vec2(x + 0.9, -0.8), 0.45, 0.45, n); },
    }
    // Des sourcils en broussaille : `sourcil` les fronce, `haut` les lève.
    for (x, s) in [(0.8, 1.0), (3.9, -1.0)] { let (y, i) = (-2.5 - e.haut, e.sourcil * s * 0.9); ligne(x - 1.35, y - i, x + 1.35, y + i, 1.05, l.c(POIL)); }
    if e.sourcil > 0.7 { for x in [2.0, 2.7] { ligne(x, -3.6, x, -2.5, 0.22, alpha(l.o(0xb87860), 0.8)); } }
    if let Some(h) = e.poil.filter(|_| !e.rase) { crate::greffes::moustache(l, h, t); }
    else if e.rase { trace("M2.200 2.900C2.400 1.700 4 1.200 5.200 1.800C6.600 2.600 7.400 4.400 6.600 6.600C5.800 4.600 4.200 3.600 2.200 2.900Z", l.c(POIL)); for i in 0..4 { ligne(-0.2 + i as f32 * 0.6, 2.6, -0.3 + i as f32 * 0.6, 3.2, 0.25, l.c(POIL)); } }
    // Un vrai sourire : la moustache remonte. C'est rare.
    else if e.bouche == Bouche::Sourire { trace("M-1.600 1.700C0.200 2.700 1.700 1.200 2.900 1.900C4 1.200 5.500 2.600 7.200 1.400C6.600 4 4.300 4.100 2.900 3.100C1.600 4.200 -0.900 4.100 -1.600 1.700Z", l.c(POIL)); }
    else { trace("M-0.700 4.500C0 1.600 1.800 1.200 2.900 1.800C4 1.200 5.700 1.600 6.300 4.300C5 4 3.900 3.300 2.900 2.700C2 3.400 0.700 4.300 -0.700 4.500Z", l.c(POIL)); }
    ovale(4.5, 0.6, 1.75, 1.5, mix(l.c(0xf0a084), l.c(0xf07860), e.rouge)); ovale(4.2, 0.1, 0.6, 0.45, alpha(l.c(0xffffff), 0.45));
    avec(en(-e.chapeau * 0.1, -e.chapeau), || coiffer(l, o, t));
}
fn coiffer(l: &Lumiere, o: Coiffe, t: f32) {
    match o {
        Coiffe::Casquette => casquette(l),
        Coiffe::Noel => {
            trace("M-4.600 -3C-4.800 -8.500 1 -10.500 1 -10.500C-2 -11.500 -7.500 -11 -9 -5.500C-7.600 -6.800 -6.200 -6.600 -5.400 -5.400Z", l.o(0xd8584c));
            trace("M-4.700 -3C-4.600 -8.200 -1.500 -10.600 1.200 -10.400C3.600 -9.800 4.600 -6.500 4.700 -3Z", l.c(0xea6a5a));
            arrondi(-5.4, -4.4, 11.0, 2.7, 1.3, l.c(0xfff8ec)); rond(-9.2, -4.8 + (t * 3.0).sin() * 0.3, 1.7, l.c(0xfff8ec));
        }
        // La casserole, manche en arrière.
        Coiffe::Casserole | Coiffe::Enfoncee => avec(if matches!(o, Coiffe::Enfoncee) { en(0.6, 5.2) * rot(0.07) } else { en(0.0, 0.0) }, || {
            trait_(vec2(-4.0, -6.0), vec2(-12.0, -7.6), 1.5, l.o(0x3a3448));
            trace("M-5.800 -3.200L-5.200 -10.400L5.400 -10.400L6 -3.200Z", l.c(0xb4bcc8)); trace("M2 -3.200L2.400 -10.400L5.400 -10.400L6 -3.200Z", l.o(0x9aa4b4)); arrondi(-6.6, -4.2, 13.4, 1.8, 0.8, l.c(0xd4dae4)); ligne(-3.6, -9.0, -3.9, -5.0, 0.8, alpha(l.c(0xffffff), 0.7));
            if matches!(o, Coiffe::Enfoncee) { trace("M-3 -10.600L0 -7.200L2.600 -10.600Z", l.o(0x7c8698)); }
        }),
        // Halloween : le chapeau de sorcière, un peu mou.
        Coiffe::Seau => avec(en(0.2, 1.4) * rot(0.09) * ech(1.06, 0.94), || crate::seau::retourne(l)),
        Coiffe::Sorciere => {
            ovale(0.4, -3.8, 9.0, 1.9, l.o(0x40305c)); trace("M-5 -4.200C-4 -10 -3.600 -14 -6.800 -17.600C-1 -17.400 4.600 -10.400 5.400 -4.200Z", l.c(0x5c4880)); trace("M1.600 -4.200C2 -9 -1 -14 -6.800 -17.600C-1 -17.400 4.600 -10.400 5.400 -4.200Z", l.o(0x4a3a68));
            trace("M-5 -4.200L-4.600 -6.400C-1.600 -5.600 2.200 -5.600 5 -6.400L5.400 -4.200C2 -3.200 -2 -3.200 -5 -4.200Z", l.c(0xf79a4c)); rect(-0.4, -6.2, 2.6, 2.2, l.c(0xffe48a)); rect(0.2, -5.6, 1.4, 1.0, l.o(0x4a3a68));
        }
        // Pâques : la casquette, plus deux oreilles.
        Coiffe::Lapin => { for (x, a) in [(-2.2, -0.24), (1.8, 0.16)] { avec(en(x, -7.0) * rot(a + (t * 1.9 + x).sin() * 0.05), || { ovale(0.0, -5.6, 2.0, 6.6, l.c(0xffffff)); ovale(0.2, -5.2, 1.0, 5.0, l.c(0xf7b0c0)); }); } casquette(l); }
        // Le chapeau pointu du Nouvel An, avec son élastique.
        Coiffe::Fete => {
            trace("M-4.400 -3L0.600 -15L5 -3.400Z", l.c(0x6c5cc0)); trace("M2.400 -3.200L0.600 -15L5 -3.400Z", l.o(0x5a4ca8));
            for (x, y) in [(-1.8, -5.0), (1.6, -7.4), (0.0, -10.2), (3.0, -4.8)] { rond(x, y, 0.8, l.c(0xffd860)); }
            for i in 0..7 { let a = i as f32 * 0.9 + t * 0.6; ligne(0.6, -15.0, 0.6 + a.cos() * 2.4, -15.0 + a.sin() * 2.4, 0.7, l.c([0xff8a78, 0xffdc70, 0x90c8ff][i % 3])); }
        }
        // L'hiver : un gros bonnet de laine, à pompon.
        Coiffe::Laine => {
            trace("M-4.900 -3C-5 -9.400 -2.600 -11 0 -11C2.800 -11 5 -9.400 5 -3Z", l.c(0x4c8c9c)); trace("M1.800 -3C2.200 -7 1.600 -10 0.400 -11C2.800 -11 5 -9.400 5 -3Z", l.o(0x40788a));
            for x in [-3.0, 0.0, 3.0] { ligne(x, -4.6, x * 0.7, -9.8, 0.4, alpha(l.c(0xffffff), 0.35)); } courbe(vec2(-4.9, -6.6), vec2(0.0, -5.8), vec2(5.0, -6.6), 1.1, 1.1, l.c(0xfff3de));
            arrondi(-5.6, -4.8, 11.4, 3.0, 1.4, l.c(0x5c9cac)); for i in 0..6 { ligne(-4.4 + i as f32 * 1.8, -4.4, -4.4 + i as f32 * 1.8, -2.2, 0.35, l.o(0x3c7484)); }
            rond(0.2 + (t * 2.2).sin() * 0.3, -12.2, 2.3, l.c(0xfff3de)); rond(0.9 + (t * 2.2).sin() * 0.3, -11.8, 1.4, l.o(0xf0e0c8));
        }
        Coiffe::Bonnet => {
            trace("M-4.700 -2.600C-4.600 -7 -2 -8 0.500 -8C-4 -11 -10 -8 -10.500 0C-9 -2 -7.500 -3 -5.800 -2.600Z", l.o(0x8fb0dc));
            trace("M-4.700 -2.600C-4.600 -8.500 4.600 -8.800 4.700 -2.600Z", l.c(0xa9c8ee)); arrondi(-5.2, -3.9, 10.6, 2.2, 1.1, l.c(0xfff8ec)); rond(-10.4, 1.0, 1.5, l.c(0xfff8ec));
        }
        Coiffe::Rien => for (x, y, r) in [(-3.6, -3.4, 2.0), (-1.6, -4.6, 2.3), (1.0, -4.9, 2.2), (3.2, -3.9, 1.6)] { rond(x, y, r, l.c(POIL)); },
    }
}
/// Sa tête toute seule, pour un reflet ou un gros plan.
pub fn buste(m: &Monde, l: &Lumiere, pose: Pose, k: f32) { tete(l, 1.0, Mine { rase: m.rase, poil: crate::greffes::poil(m), ..mine(m, pose, k) }, coiffe(m), m.t); }
/// Ce qu'il a sur la tête ce jour-là, posé ailleurs : la casquette, ou le bonnet de Noël.
pub fn coiffe_du_jour(m: &Monde, l: &Lumiere) { coiffer(l, coiffe(m), m.t); }
/// Ce que la fête du jour lui met sur la tête.
fn coiffe(m: &Monde) -> Coiffe { let j = &m.temps; if j.est(Fete::NouvelAn) { Coiffe::Fete } else if j.noel() { Coiffe::Noel } else if j.est(Fete::Halloween) { Coiffe::Sorciere } else if j.est(Fete::Paques) && !j.est(Fete::PremierAvril) { Coiffe::Lapin } else if crate::hiver::est(m) { Coiffe::Laine } else { Coiffe::Casquette } }
/// Origine au centre de la tête.
pub fn casquette(l: &Lumiere) {
    trace("M-5.600 -5.200C-6.600 -9.600 -2 -10.600 1 -10.200C4.600 -9.800 6 -8 5 -5Z", l.c(0xfffaf0));
    trace("M1 -10.200C4.600 -9.800 6 -8 5 -5L2.400 -5C3.200 -7 2.600 -9 1 -10.200Z", l.o(0xe4dcd4));
    trace("M-4.900 -2.300L-5.200 -5.400C-2 -6.400 2.600 -6.400 5 -5.200L4.700 -2.300C2 -3.200 -2 -3.200 -4.900 -2.300Z", l.c(0x34507c));
    trace("M1.600 -3.300C5 -3.700 8 -2.900 8.800 -1.300C6.500 -1.800 4 -1.900 1.600 -1.700Z", l.o(0x2a3450));
    // Une ancre dorée.
    let o = l.c(0xffd05c); rond(2.3, -5.9, 0.55, o); ligne(2.3, -5.6, 2.3, -3.6, 0.5, o); courbe(vec2(1.0, -4.6), vec2(2.3, -3.0), vec2(3.6, -4.6), 0.5, 0.5, o);
}

fn torse(m: &Monde, l: &Lumiere, f: f32) {
    if crate::tenue::torse(m, l, f) { return; }
    // Origine aux hanches, 9.5 de haut. Le ciré s'évase sous la taille.
    trace("M-4.300 -1L-4.500 -8C-4.500 -10.600 -2.600 -11 0 -11C2.600 -11 4.500 -10.600 4.500 -8L4.300 -1L5.600 4.200C2 5.200 -2 5.200 -5.600 4.200Z", l.c(GILET));
    avec(ech(f, 1.0), || trace("M1.600 -11C3.800 -10.800 4.500 -10 4.500 -8L4.300 -1L5.600 4.200C4.200 4.600 3 4.800 1.800 4.900C2.700 -1 2.600 -7 1.600 -11Z", l.o(0xf0ac40)));
    // Pull rayé dans l'encolure, col rabattu.
    trace("M-1.400 -11.400L2.800 -11.400L1 -7Z", l.c(0xfff8ec)); ligne(-0.7, -10.2, 2.1, -10.2, 0.6, l.c(0x34507c)); ligne(0.0, -8.9, 1.5, -8.9, 0.6, l.c(0x34507c));
    trace("M-2 -11.600L1 -6.800L-1.600 -7.800L-3.800 -10.600Z", l.c(0xffe07a)); trace("M3.300 -11.400L1 -6.800L3.200 -7.800L4.500 -10Z", l.o(0xffcf5c));
    ligne(1.0, -6.8, 1.0, 4.8, 0.35, l.o(0xd08c34)); for y in [-5.0, -2.4, 0.2, 2.8] { rond(2.2, y, 0.55, l.o(0x5c4a50)); }
    arrondi(-3.6, -1.2, 3.2, 0.9, 0.3, l.o(0xe09a38));
}

pub fn dessiner(m: &Monde, l0: &Lumiere) {
    let h = &m.heros;
    if h.pose == Pose::Cache { return; }
    let t = m.t;
    let f = if h.gauche { -1.0 } else { 1.0 };
    let feu = if crate::decor::feu_eteint(m) || h.haut { 0.0 } else { (1.0 - ((h.x - FEU_X).abs() / 85.0)).max(0.0) };
    // Près du feu il se réchauffe ; la nuit il reste toujours lisible.
    let mut l = l0.pres((0.16 + 0.55 * feu) * l0.nuit);
    if h.pose == Pose::Carbonise { l = l.teinte(0x221e28, 0.86); }
    if h.pose == Pose::Electrise { l = if radio(m.depuis) { l.teinte(0x14143a, 0.97) } else { l.teinte(0xfff29a, 0.55) }; }
    let l = &l;
    let sol_ici = h.haut || (112.0..368.0).contains(&h.x);
    if sol_ici && !matches!(h.pose, Pose::Suspendu | Pose::Vole | Pose::Plat | Pose::Nage | Pose::Rame | Pose::Dort | Pose::Pompes | Pose::Electrise | Pose::Drapeau | Pose::Bronze | Pose::Transat | Pose::Hamac | Pose::BainPieds) && (h.haut || (h.y - sol(h.x)).abs() < 4.0) { ovale(h.x + 1.5, h.y + 0.6, 8.4, 1.5, alpha(l0.o(0x4c5040), 0.42)); }
    let l = if let Some(q) = m.porte(Habit::Rouge) { l.teinte(0xe84a34, 0.72 * lisse(q / 4.0)) } else { l.teinte(0, 0.0) }; let l = &l;
    let coiffe = if crate::greffes::sans_casquette(m) { Coiffe::Rien } else if m.effet(Effet::SeauEnTete).is_some() { Coiffe::Seau } else if [Objet::Casquette, Objet::Nid, Objet::Bernard(3)].iter().any(|o| m.objets.contains_key(o)) { Coiffe::Rien } else if m.effet(Effet::Casque).is_some() { Coiffe::Casserole } else if m.effet(Effet::Mousse).is_some() { Coiffe::Bonnet } else { coiffe(m) };
    let f = if h.pose == Pose::Dort { -1.0 } else { f };
    avec(en(h.x, h.y) * ech(f * ECH, ECH), || match h.pose {
        Pose::Dort => {
            let r = (t * 1.3).sin();
            // Ce que la mouette lui fait, il le sent dans son sommeil.
            let g = crate::sieste::dormeur(m);
            let mine = Mine { yeux: if g.reveil { Yeux::Ronds } else { Yeux::Fermes }, bouche: if g.reveil { Bouche::Moue } else if g.serre { Bouche::Dents } else { Bouche::Parle((r * 1.1).max(0.0)) }, rouge: g.rouge, sourcil: if g.serre { 1.1 } else { BOUGON.sourcil }, ..BOUGON };
            avec(Affine2::from_cols(vec2(0.0, -1.0), vec2(-1.0, 0.0), vec2(9.4, -7.4 - g.leve)) * rot(g.secoue), || { tete(l, 1.0, mine, Coiffe::Bonnet, t); if crate::huissier::au_front(m) { etiquette_au_front(l, 1.0); } });
            let y = -5.5 - r * 0.7;
            forme(&[vec2(-13.0, -1.0), vec2(-14.0, -4.5), vec2(-12.0, -8.0), vec2(-9.0, -7.0), vec2(-3.0, y - 2.4), vec2(3.0, y - 3.0), vec2(5.6, y - 1.0), vec2(6.0, -1.0)], P::V(-9.0, l.c(0xe98a72), 0.0, l.o(0xd07868)));
            for k in 0..3 { let x = -9.0 + k as f32 * 4.6; ligne(x, y - 0.6 - k as f32 * 0.5, x, -1.4, 1.0, l.c(0xffe0b8)); }
            trait_(vec2(3.0, y - 2.7), vec2(5.8, -1.6), 1.6, l.c(0xfff3de));
            crate::crabe::dehors(m, l);
            // Un bras sort de la couverture et tâte son nez.
            if g.bras > 0.01 { let k = lisse(g.bras); let (ep, main) = (vec2(2.0, y - 1.0), vec2(4.0, y - 2.0).lerp(vec2(9.4 + g.main, -13.6), k)); membre(ep, main, BRAS * 1.1, BRAS * 1.1, -1.0, 3.8, 2.9, l.o(0xcfd8e8)); membre(ep, main, BRAS * 1.1, BRAS * 1.1, -1.0, 3.0, 2.2, l.c(0xf4f8ff)); rond(main.x, main.y, 1.6, l.c(PEAU)); }
        }
        Pose::Pompes => {
            // Le corps d'une seule planche, les bras qui plient. Avec du monde dessus, il descend plus bas, et il y reste.
            let b = (t * 4.2).sin() * 2.6 - 3.0; let charge = crate::poids::charge(m); let plat = crate::poids::a_plat(m); let tape = crate::poids::tape(m);
            let (h, e) = crate::poids::hauteur(m).map_or((vec2(-4.0, -5.4 + b * 0.5), vec2(5.4, -6.6 + b)), |k| (vec2(-4.0, -3.4 - 4.4 * k + 1.6 * charge * k), vec2(5.4, -3.6 - 8.4 * k)));
            let main = |d: f32| if plat { vec2(13.6 + d, -0.9 - 3.4 * tape) } else { vec2(5.8 + d, -0.8) };
            membre(e + vec2(-0.6, 0.4), if plat { vec2(-3.0, -0.6) } else { main(-0.8) }, BRAS, BRAS, -1.0, 3.6, 2.7, l.o(MANCHE));
            for (c, b, d) in [(l.o(PANT), l.o(BOTTES), -0.8), (l.c(PANT), l.c(BOTTES), 0.0)] { membre(h, vec2(-14.0 + d, -2.4), 5.5, 5.5, -1.0, 4.4, 3.4, c); avec(en(-14.4 + d, -2.4) * rot(1.1), || trace("M-1.900 -1.600L1.500 -1.600C1.700 -0.200 4.200 -0.200 4.500 2.300L-2.100 2.300Z", b)); }
            avec(en(h.x, h.y) * rot((e.y - h.y).atan2(e.x - h.x) + 1.5708), || torse(m, l, f));
            let effort = (0.35 * lisse(m.depuis / 3.0)).max(1.3 * charge); let bas = b < -3.0 || charge > 0.2;
            let mine = if plat { Mine { yeux: Yeux::Ronds, bouche: Bouche::Crie(0.5), rouge: 0.9, sourcil: 0.0, haut: 0.9, ..BOUGON } } else { Mine { yeux: if bas { Yeux::Plisses } else { Yeux::Las }, bouche: Bouche::Dents, rouge: effort, sourcil: 0.8, ..BOUGON } };
            avec(en(e.x + 5.6, e.y - if plat { 2.6 } else { 3.4 }) * rot(if plat { 0.12 } else { 0.42 }), || tete(l, f, mine, coiffe, t));
            let m1 = main(0.8); membre(e + vec2(0.4, 0.8), m1, BRAS, BRAS, -1.0, 4.4, 3.5, l.o(0xe0962e)); membre(e + vec2(0.4, 0.8), m1, BRAS, BRAS, -1.0, 3.6, 2.7, l.c(MANCHE)); rond(m1.x + 0.2, m1.y, 1.5, l.c(PEAU));
            crate::poids::dessus(m, l, h, e);
        }
        Pose::Abdos => {
            // Le dos au sol, les genoux pliés. Il se relève, de moins en moins haut.
            let q = (0.5 - 0.5 * (t * 4.6).cos()) * (1.0 - 0.5 * lisse(m.depuis / 3.0)); let a = -1.45 + 1.25 * q; let h = vec2(-1.0, -3.4); let ep = h + vec2(a.sin(), -a.cos()) * 9.6;
            for (i, d) in [(0, -1.0), (1, 0.0)] { let p = vec2(9.0 + d, -2.4); let c = if i == 0 { l.o(PEAU) } else { l.c(PEAU) }; membre(h, p, 6.4, 6.4, -1.0, 4.4, 3.4, c); crate::tenue::jambe(m, l, i, h, pli(h, p, 6.4, 6.4, -1.0), p); avec(en(p.x, p.y), || trace("M-1.900 -1.600L1.500 -1.600C1.700 -0.200 4.200 -0.200 4.500 2.300L-2.100 2.300Z", if i == 0 { l.o(0xe8503c) } else { l.c(0xe8503c) })); }
            avec(en(h.x, h.y) * rot(a), || torse(m, l, f));
            let ct = ep + vec2(a.sin(), -a.cos()) * 5.4 + vec2(1.4, 0.4);
            avec(en(ct.x, ct.y) * rot(a * 0.6 + 0.3), || { tete(l, f, Mine { yeux: Yeux::Plisses, bouche: Bouche::Dents, rouge: 1.1 * crate::sport::effort(m), sourcil: 0.8, ..BOUGON }, coiffe, t); crate::greffes::sur_la_tete(m, l, f); });
            // Les mains derrière la nuque.
            let main = ct + vec2(-3.4, 1.6); membre(ep, main, BRAS, BRAS, 1.0, 3.6, 2.7, l.c(PEAU)); rond(main.x, main.y, 1.5, l.c(PEAU)); crate::sport::sueur(m, l, ct);
        }
        Pose::Nage => {
            // Rouge comme il est, la mer fume autour de lui.
            if m.effet(Effet::CoupDeSoleil).is_some() { for i in 0..16 { let q = (t * 0.4 + hasard(i)).fract(); rond((hasard(i + 20) - 0.5) * 40.0 + (t + i as f32).sin() * 2.0, 2.0 - q * 40.0, 2.4 + q * 6.0, alpha(l.c(0xffffff), 0.6 * (1.0 - q) * lisse(q / 0.15))); } }
            let b = (t * 3.0).sin() * 0.8;
            coupe(h.y + 1.0, || {
                let a = t * 5.0;
                avec(en(-2.0, 9.0 + b) * rot(0.35), || torse(m, l, f));
                avec(en(2.6, -7.0 + b), || tete(l, f, Mine { bouche: Bouche::Dents, rouge: if m.effet(Effet::CoupDeSoleil).is_some() { 1.9 } else { 0.0 }, ..BOUGON }, coiffe, t));
                membre(vec2(1.0, -0.6 + b), vec2(3.0 + a.cos() * 9.0, a.sin() * 8.0 - 3.0), 5.5, 5.5, 1.0, 3.2, 2.5, l.c(MANCHE)); rond(3.0 + a.cos() * 9.0, a.sin() * 8.0 - 3.0, 1.4, l.c(PEAU));
            });
            ovale(0.0, 1.4, 14.0, 1.5, alpha(l.c(0xffffff), 0.7)); for i in 0..5 { rond(-9.0 - i as f32 * 2.6, 0.4 + (t * 6.0 + i as f32).sin() * 0.8, 1.0, alpha(l.c(0xffffff), 0.6)); }
        }
        // Au poteau gauche du linge, ou au phare, et le reste au vent.
        Pose::Drapeau => avec({ let (px, py) = if h.x > 260.0 { (h.x, h.y - 26.0) } else { (205.0, 177.0) }; en((h.x - px) / ECH, (py - h.y) / ECH) } * rot(-1.57 + (t * 6.3).sin() * 0.09) * en(0.0, 33.0), || debout(m, l, f, coiffe)),
        Pose::Toupie => avec(ech({ let c = (t * 13.0).cos(); c.abs().max(0.22) * c.signum() }, 1.0), || debout(m, l, f, coiffe)),
        Pose::Gele => {
            let q = (t * 40.0).sin() * 0.25 * (1.0 - lisse(m.depuis - 1.0));
            avec(en(q, 0.0), || {
                debout(m, &l.teinte(0x9cd4f4, 0.45), f, coiffe);
                trace("M-11 1L-12.500 -20L-9 -37L1 -41L10 -37L13 -18L11.500 1Z", alpha(l.c(0xc4ecfc), 0.5)); trace("M4 1L6 -18L4 -39L10 -37L13 -18L11.500 1Z", alpha(l.o(0x8cc8e8), 0.35));
                ligne(-8.6, -32.0, -9.6, -14.0, 1.3, alpha(l.c(0xffffff), 0.85)); ligne(-6.4, -34.0, -6.8, -27.0, 0.8, alpha(l.c(0xffffff), 0.7));
            });
            for (x, y) in [(-9.0, -36.0), (8.0, -30.0), (10.0, -8.0)] { eclat(x, y, 1.6 + (t * 3.0 + x).sin() * 0.8, l.c(0xffffff)); }
        }
        Pose::Bronze => {
            for i in 0..6 { rect(-22.0 + i as f32 * 7.4, -0.6, 7.4, 1.7, l.c(if i % 2 == 0 { 0x58a8c8 } else { 0xfff8ec })); }
            avec(en(15.0, -4.4 + (t * 1.6).sin() * 0.2) * rot(-1.5708), || debout(m, l, f, coiffe));
        }
        Pose::Transat => avec(en(4.0, -9.0) * rot(-0.98), || avec(en(0.0, 14.0), || debout(m, l, f, coiffe))),
        // Le hamac tourne, et lui avec.
        Pose::Hamac => avec(en(0.0, -20.0 / ECH) * rot(crate::vie::tour(m) * f) * en(16.0, 5.6) * rot(-1.45), || debout(m, l, f, coiffe)),
        Pose::Vole => avec(en(0.0, -14.0) * rot(crate::nid::culbute(m).unwrap_or(t * 9.0)) * en(0.0, 14.0), || debout(m, l, f, coiffe)),
        Pose::Plat => avec(en(0.0, -8.0) * rot(1.2) * en(0.0, 14.0), || debout(m, l, f, coiffe)),
        // Le plongeon : il bascule en entier, la tête la première, les bras devant. L'eau ou l'herbe le cache à mesure qu'il entre.
        Pose::Pique => coupe(if h.x < 112.0 { 231.0 } else { 205.0 }, || avec(en(0.0, -20.0) * rot(2.95 * lisse(m.age_de_la_pose() / 0.4)) * en(0.0, 20.0), || debout(m, l, f, coiffe))),
        Pose::Plante => coupe(h.y + 1.0, || avec(rot(3.1416) * en(0.0, 15.0), || debout(m, l, -f, coiffe))),
        Pose::Balaye => avec(ech(crate::balai::tourne(m), 1.0), || debout(m, l, f, coiffe)),
        _ => debout(m, l, f, coiffe),
    });
}

/// Taille du gardien. L'épaule est à l'origine des bras, longs de deux fois BRAS.
const ECH: f32 = 1.14;
const BRAS: f32 = 5.3;
/// Demi-foulée, en unités du dessin : le pied posé recule exactement à la vitesse du corps.
const PAS: f32 = 5.6;

/// Tout ce qui définit une attitude. Deux attitudes se mélangent, pour qu'il ne saute jamais de l'une à l'autre.
#[derive(Clone, Copy)]
struct Corps { hanche: Vec2, pente: f32, epaules: f32, pieds: [(Vec2, f32); 2], mains: [Vec2; 2], cou: f32, avance: f32 }
impl Corps {
    fn vers(self, b: Corps, k: f32) -> Corps {
        let f = |x: f32, y: f32| x + (y - x) * k;
        let p = |i: usize| (self.pieds[i].0.lerp(b.pieds[i].0, k), f(self.pieds[i].1, b.pieds[i].1));
        Corps { hanche: self.hanche.lerp(b.hanche, k), pente: f(self.pente, b.pente), epaules: f(self.epaules, b.epaules), pieds: [p(0), p(1)], mains: [self.mains[0].lerp(b.mains[0], k), self.mains[1].lerp(b.mains[1], k)], cou: f(self.cou, b.cou), avance: f(self.avance, b.avance) }
    }
}

/// Un pas : la phase va de 0 (talon qui pose, devant) à 1. Renvoie la position de la cheville et l'angle du pied.
fn foulee(phase: f32, a: f32, leve: f32) -> (Vec2, f32) {
    let q = phase.rem_euclid(1.0);
    if q < 0.5 {
        // Au sol : le pied recule à vitesse constante, se pose du talon et finit sur la pointe.
        let k = q * 2.0;
        (vec2(a * (1.0 - 2.0 * k), -lisse((k - 0.7) / 0.3) * 1.2), -0.32 * (1.0 - lisse(k / 0.22)) + 0.55 * lisse((k - 0.68) / 0.32))
    } else {
        // En l'air : il passe sous le corps, puis se tend vers l'avant.
        let k = (q - 0.5) * 2.0;
        (vec2(-a + 2.0 * a * lisse(k), -1.2 * (1.0 - k) - leve * (k * 3.1416).sin() * (1.2 - 0.4 * k)), 0.55 * (1.0 - lisse(k / 0.6)) - 0.32 * lisse((k - 0.55) / 0.45))
    }
}
/// La main au bout d'un bras qui se balance : `a` l'angle du bras, `c` la flexion du coude.
fn balance(a: f32, c: f32) -> Vec2 { vec2(a.sin(), a.cos()) * BRAS + vec2((a + c).sin(), (a + c).cos()) * BRAS }

fn corps(m: &Monde, pose: Pose, k: f32) -> Corps {
    let t = m.t;
    let v = vec2;
    let tau = 6.2832;
    let assis = matches!(pose, Pose::Assis | Pose::Peche | Pose::Rame | Pose::Boit | Pose::Lit | Pose::Tricote | Pose::Evente | Pose::Mange(_) | Pose::Protege) || pose == Pose::Harmonica && m.gag(Gag::Grillades).is_some();
    // Au repos : le dos un peu voûté, les bras qui pendent, la tête en avant.
    let mut c = Corps { hanche: v(0.0, if assis { -4.6 } else { -11.2 }), pente: 0.07, epaules: (t * 1.9).sin() * 0.18, pieds: if assis { [(v(9.0, 0.0), 0.0), (v(7.2, 0.2), 0.0)] } else { [(v(-2.8, 0.0), 0.0), (v(2.4, 0.0), 0.0)] }, mains: [balance(-0.08, 0.3), balance(0.02, 0.32)], cou: 0.05, avance: 0.0 };
    // La pointe du pied qui bat la mesure de l'agacement.
    let tape = |c: &mut Corps| c.pieds[1].1 = -0.42 * (t * 11.0).sin().max(0.0);
    match pose {
        Pose::Marche | Pose::Trot => {
            let trot = pose == Pose::Trot;
            // Énervé, il marche à grands pas, raide, en tapant des talons.
            // Calme, il traîne les pieds, tête basse, les bras qui pendent.
            let rage = m.enerve();
            let morne = if m.phare.panne.is_none() { 1.0 } else { 0.0 };
            let (a, leve) = if trot { (PAS * 1.45, 3.8) } else { (PAS * (1.0 + 0.16 * rage - 0.12 * morne), 2.0 + 1.6 * rage - 0.8 * morne) };
            // Une foulée complète couvre quatre demi-foulées de terrain.
            let p = m.heros.chemin / (ECH * a * 4.0);
            c.pieds = [foulee(p, a, leve), foulee(p + 0.5, a, leve)];
            // Le bassin est au plus bas quand les deux pieds touchent, au plus haut au passage.
            c.hanche.y = -10.9 + 0.55 * (p * tau * 2.0).cos();
            c.pente = if trot { 0.2 } else { 0.11 + 0.1 * rage } + 0.015 * (p * tau * 2.0).sin();
            // Chaque bras répond à la jambe opposée, avec un léger retard, et plie davantage en avant.
            let bras = |p: f32| { let s = ((p + 0.46) * tau).cos(); if trot { balance(0.62 * s - 0.1, 1.15 + 0.3 * s) } else { balance((0.4 + 0.26 * rage - 0.18 * morne) * s - 0.04 + 0.05 * morne, 0.34 + 0.2 * s + 0.35 * rage - 0.08 * morne) } };
            c.mains = [bras(p), bras(p + 0.5)];
            c.cou = 0.08 - 0.02 * (p * tau * 2.0 - 0.6).sin();
            c.avance = 0.5 + rage;
            if !trot { c.cou += 0.13 * morne; c.epaules += 0.8 * morne; }
        }
        Pose::Croise => { c.mains = [v(5.4, 5.4), v(4.0, 4.2)]; c.pente = -0.02; c.cou = 0.1; tape(&mut c); }
        Pose::Soupire => { let q = (k / 0.55).min(1.0); let h = (q * 3.1416).sin(); c.epaules = -1.5 * h + 0.9 * lisse((k - 0.45) / 0.3); c.pente = -0.05 * h + 0.13 * lisse((k - 0.45) / 0.3); c.cou = -0.18 * h + 0.32 * lisse((k - 0.45) / 0.3); }
        // Penché en avant, les deux poings serrés, un pied qui martèle.
        Pose::Colere => { let q = (t * 13.0).sin(); c.mains = [v(-3.6, 5.4 + q * 0.9), v(7.0, 2.2 - q * 1.6)]; c.pente = 0.2; c.cou = 0.02 + q * 0.06; c.avance = 1.4; c.epaules = -0.9; let p = (t * 10.0).sin().max(0.0); c.pieds[1] = (v(3.6, -p * 2.6), -0.3 * p); }
        Pose::Poing => { let q = (t * 17.0).sin(); c.mains = [v(-4.4, 4.6 + q * 0.6), v(8.0 + q * 1.0, -5.6 + q * 2.2)]; c.pente = 0.13; c.cou = -0.14 + q * 0.05; c.avance = 1.2; c.epaules = -0.8; c.hanche.y += q.abs() * 0.4; }
        // Il saute d'un pied sur l'autre.
        Pose::Trepigne => { let q = (t * 14.0).sin(); c.pieds = [(v(-3.2, -q.max(0.0) * 5.0), -0.2), (v(3.0, -(-q).max(0.0) * 5.0), -0.2)]; c.hanche.y += -0.4 - q.abs() * 0.9; c.pente = 0.1 + q * 0.05; c.epaules = -1.0; c.mains = [v(-5.0, 3.4 + q * 2.4), v(5.8, 3.4 - q * 2.4)]; c.cou = q * 0.08; c.avance = 0.8; }
        // La casquette vole par terre, et il lui saute dessus.
        Pose::JetteCap => {
            let q = (t * 13.0).sin();
            if k < 0.22 { c.mains = [balance(-0.3, 0.8), v(3.4, -8.6)]; c.pente = -0.08; }
            else if k < 0.42 { let e = lisse((k - 0.22) / 0.14); c.mains = [balance(-0.5, 0.8), v(3.4 + 5.0 * e, -8.6 + 15.0 * e)]; c.pente = -0.08 + 0.4 * e; }
            else { let p = q.max(0.0); c.pieds[1] = (v(7.0, -1.0 - p * 5.4), -0.2 * p); c.pente = 0.14; c.mains = [v(-5.0, 3.6 + q), v(6.0, 3.0 - q)]; c.epaules = -0.8; c.cou = 0.2; }
        }
        Pose::Facepalm => { c.mains = [balance(-0.05, 0.3), v(4.6, -5.0)]; c.pente = 0.12; c.cou = 0.3 + (t * 2.4).sin() * 0.05; }
        Pose::Ligote => { let q = (t * 9.0).sin() * 0.03; c.mains = [v(-2.4, 7.8), v(2.0, 8.0)]; c.pieds = [(v(-1.2, 0.0), 0.0), (v(1.2, 0.0), 0.0)]; c.pente = q; c.cou = -q * 2.0; }
        Pose::Blase => { c.mains = [v(-3.0, 6.6), v(2.6, 6.8)]; c.pente = -0.02; c.cou = -0.12 * lisse(k / 0.4); }
        Pose::Doute => { c.mains = [v(3.2, 5.4), v(5.0, 0.2)]; c.cou = -0.16; }
        Pose::Montre => { c.mains = [balance(-0.1, 0.3), v(5.6, 1.6)]; c.cou = 0.26; }
        // Un hochement de tête, un seul.
        Pose::Mouais => { c.mains = [v(-2.8, 6.6), v(3.0, 6.8)]; c.pente = 0.0; c.cou = 0.04 + 0.24 * ((k / 0.45).min(1.0) * 3.1416).sin(); }
        Pose::Surprise => { let q = ((k / 0.3).min(1.0) * 3.1416).sin(); c.hanche.y += 0.0 - q * 1.2; c.pente = 0.04 - q * 0.14; c.mains = [balance(-0.35 * q, 0.4 + q * 0.5), balance(0.3 * q, 0.4 + q * 0.7)]; c.cou = -0.12 * q; }
        Pose::Eternue => { let q = lisse(k / 0.55); let b = lisse((k - 0.62) / 0.1); c.pente = -0.16 * q + 0.62 * b; c.cou = -0.42 * q + 0.6 * b; c.mains = [balance(-0.2, 0.5), v(4.4, -2.6 + b * 1.6)]; c.epaules = -1.0 * q + b; }
        Pose::Trempe => { let s = crate::vague::ebroue(k); let g = (t * 41.0).sin() * 0.22; c.mains = [v(-6.4 + g, 6.8), v(6.6 + g, 7.0)]; c.cou = 0.2 * (1.0 - s) + 0.34 * s * (t * 27.0).sin(); c.epaules = -0.9; c.hanche.x += g; c.pente = 0.05 + 0.07 * s * (t * 27.0 + 0.8).sin(); }
        Pose::Carbonise => { c.mains = [v(-3.4, 8.4), v(4.0, 8.4)]; c.pente = 0.0; c.cou = 0.0; }
        Pose::Creuse => { let q = (t * 5.0).sin(); c.pente = 0.36 + q * 0.12; c.mains = [v(3.6, 5.6 + q), v(8.4, 6.4 - q * 1.6)]; c.pieds = [(v(-4.0, 0.0), 0.0), (v(4.6, 0.0), 0.0)]; c.hanche.y += 0.8; c.cou = 0.12; }
        // Un doigt par seconde, bien en l'air.
        Pose::Compte => { let q = (k / 0.8).fract(); c.mains = [v(-3.0, 6.6), v(5.6, -6.4 - 1.6 * lisse(q / 0.2) + 1.6 * lisse((q - 0.2) / 0.2))]; c.cou = -0.16; c.pente = -0.03; }
        Pose::TeteEnLair => { c.mains = [v(-3.4, 6.4), v(-2.0, 7.0)]; c.pente = -0.1; c.cou = -0.36 + (t * 0.9).sin() * 0.03; }
        Pose::Derape => { let q = (t * 15.0).sin(); let b = (t * 9.0).sin(); c.pieds = [(v(-3.0 + q * 5.0, 0.0), 0.1), (v(3.4 - q * 5.0, 0.0), -0.2)]; c.hanche.y += 1.6; c.pente = b * 0.3; c.cou = -b * 0.2; c.mains = [v(-7.6, -3.0 + (t * 19.0).sin() * 5.0), v(8.0, -3.0 + (t * 19.0).cos() * 5.0)]; }
        // L'arabesque, une jambe derrière. On ne savait pas.
        Pose::Patine => { let q = (t * 2.2).sin(); c.pieds = [(v(-9.6, -8.4 + q * 0.6), 0.9), (v(1.6, 0.0), 0.0)]; c.pente = 0.5; c.cou = -0.42; c.mains = [v(-9.0, -1.6 + q * 0.6), v(9.6, -2.4 - q * 0.6)]; c.hanche.x = -0.6; }
        Pose::Toupie => { c.pieds = [(v(0.6, 0.0), 0.3), (v(1.0, -5.0), 0.3)]; c.pente = 0.0; c.mains = [v(-2.6, -10.0), v(2.8, -10.0)]; c.cou = 0.0; }
        Pose::Gele => { c.pieds = [(v(-3.4, 0.0), 0.0), (v(4.4, -1.0), -0.2)]; c.mains = [v(-5.4, -6.0), v(7.4, -5.0)]; c.pente = 0.05; }
        Pose::Langue => { c.mains = [v(-3.4, 6.4), v(-2.0, 7.0)]; c.pente = -0.06; c.cou = -0.5; }
        // La langue tient au phare, le reste tire.
        Pose::Colle => { let q = (t * 7.0).sin() * 0.5 + 0.5; c.pente = 0.22 - 0.3 * q; c.hanche.x = -2.4 * q; c.pieds = [(v(-6.0, 0.0), 0.0), (v(1.0, 0.0), -0.2)]; c.mains = [v(-6.4, 1.0 + q * 3.0), v(7.6, 2.4 - q * 3.0)]; c.cou = 0.1; c.avance = 1.0; }
        Pose::Savonne => { let q = (t * 9.0).sin(); c.mains = [v(-4.0 - q * 1.2, -4.6 + q * 1.6), v(3.6 + q * 1.4, 1.0 - q * 2.6)]; c.pente = 0.06 + q * 0.06; c.hanche.x = q * 0.8; c.cou = (t * 4.5).sin() * 0.14; }
        // De grands gestes, l'un après l'autre.
        Pose::Discours => { let (a, b) = ((t * 2.3).sin(), (t * 2.3 + 1.9).sin()); c.mains = [v(-7.0 - a * 1.4, 1.0 - a * 7.0), v(7.6 + b * 1.2, -1.6 - b * 6.6)]; c.pente = 0.04 + b * 0.07; c.cou = -0.12 + a * 0.08; c.hanche.y += a.abs() * 0.5; }
        // Le front sur le bras, le bras sur le phare.
        Pose::CompteMur => { c.pente = 0.3; c.mains = [v(6.4, -2.4), v(6.8, -3.4)]; c.cou = 0.34; c.avance = 1.0; c.hanche.x = -0.6; }
        Pose::Hamac => { c.mains = [v(-2.4, 7.6), v(2.6, 6.8)]; c.pente = 0.0; c.cou = 0.16; c.pieds = [(v(-1.6, 0.0), 0.2), (v(2.0, -0.8), 0.0)]; }
        Pose::Lettre | Pose::Sourit => { c.mains = [v(5.4, 0.8), v(6.6, 1.4)]; c.cou = if pose == Pose::Sourit { -0.04 } else { 0.2 + (t * 0.9).sin() * 0.05 }; }
        Pose::SousCasquette => { let q = lisse(k / 0.3) - lisse((k - 1.1) / 0.3); c.mains = [v(-3.0, 6.4 - 16.4 * q), v(4.6, 4.0 - 14.4 * q)]; c.cou = -0.02; }
        Pose::Ciseaux => { c.mains = [v(-2.8, 6.6), v(7.2 + (t * 6.0).sin() * 0.4, -3.4)]; c.cou = -0.08; c.pente = 0.1; }
        Pose::Pointe => { let q = (t * 1.6).sin(); c.mains = [v(-3.2, 6.6), v(6.4 + q * 0.6, -8.0 + q * 0.7)]; c.cou = -0.3; c.pente = -0.06; }
        Pose::BainPieds => { let rire = crate::bain::rire(m); let q = if rire { (t * 15.0).sin() * 1.5 } else { (t * 1.8).sin() }; c.hanche = v(0.0, -3.4); c.pente = -0.12 + if rire { (t * 21.0).sin() * 0.05 - 0.08 } else { 0.0 }; c.pieds = [(v(6.6, 6.6 + q * 0.8), 0.5), (v(8.4, 7.0 - q * 0.8), 0.5)]; c.mains = [v(-5.0, 7.6), v(-1.6, 8.0)]; c.cou = -0.04; }
        Pose::Souffle => { let q = lisse(k / 0.5) - lisse((k - 0.6) / 0.12); c.pente = -0.1 * q + 0.32 * lisse((k - 0.6) / 0.14); c.cou = -0.16 * q + 0.1; c.mains = [v(-3.6, 5.6), v(3.6, 6.4)]; c.epaules = -1.0 * q; }
        // Personne ne regarde. Il se lâche.
        Pose::Danse => { let q = (t * 6.2).sin(); let p = (t * 3.1).sin(); c.hanche.x = q * 1.7; c.hanche.y += 0.8 + (t * 12.4).cos() * 0.7; c.pente = -q * 0.13; c.cou = q * 0.16; c.mains = [v(-5.6, -1.0 + p * 7.6), v(6.0, -1.0 - p * 7.6)]; c.pieds = [(v(-3.4, -q.max(0.0) * 3.0), 0.3 * q.max(0.0)), (v(3.4, -(-q).max(0.0) * 3.0), -0.3 * (-q).max(0.0))]; }
        // Le sport. Les étirements : un bras par-dessus la tête, d'un côté, puis de l'autre.
        Pose::Etire => { let q = (t * 3.4).sin(); c.pieds = [(v(-4.4, 0.0), 0.0), (v(4.4, 0.0), 0.0)]; c.pente = q * 0.34; c.cou = q * 0.2; c.mains = if q > 0.0 { [v(2.0 + q * 4.0, -9.0), v(3.0, 6.4)] } else { [v(-3.0, 6.4), v(-2.0 + q * 4.0, -9.0)] }; }
        // Sauts, bras et jambes écartés.
        Pose::Ecarts => { let q = 0.5 - 0.5 * (t * 11.0).cos(); let h = (t * 11.0).sin().abs() * 3.6; c.hanche.y -= h; c.pieds = [(v(-1.6 - 5.4 * q, -h), 0.2 * q), (v(1.6 + 5.4 * q, -h), -0.2 * q)]; c.pente = 0.0; c.mains = [v(-3.0 - 5.6 * (q * 3.14).sin(), 8.4 - 18.0 * q), v(3.0 + 5.6 * (q * 3.14).sin(), 8.4 - 18.0 * q)]; }
        // Flexions, les bras tendus devant.
        Pose::Flexions => { let q = 0.5 - 0.5 * (t * 7.0).cos(); c.hanche = v(-3.4 * q, -11.2 + 6.4 * q); c.pente = 0.07 + 0.42 * q; c.pieds = [(v(-3.0, 0.0), 0.0), (v(3.0, 0.0), 0.0)]; c.mains = [v(3.0 + 6.8 * q, 8.0 - 8.4 * q), v(4.0 + 6.4 * q, 8.2 - 8.0 * q)]; c.cou = -0.3 * q; }
        Pose::Pedale => {
            use crate::bricoles::*; let (a, k) = pedale(m); let p = pieds(m); c.hanche = SELLE + v(0.4 + a.sin() * 0.3, 0.0); c.pente = 0.42 + 0.06 * (a * 2.0).sin() * k; c.pieds = [(p[0] + v(0.0, -0.6), 0.1), (p[1] + v(0.0, -0.6), 0.1)]; c.cou = -0.2 + 0.05 * (a * 2.0).sin();
            let ep = c.hanche + v(c.pente.sin() * 9.6, -9.6 * c.pente.cos() + c.epaules); c.mains = [GUIDON - ep - v(-1.2, 1.0) + v(0.8, 0.0), GUIDON - ep - v(1.0, 1.0)];
        }
        Pose::Raquette => { let q = crate::jeux::frappe(m); c.mains = [v(-6.0, 3.0), v(-5.0 + 15.0 * q, -8.0 + 4.6 * q)]; c.pente = -0.16 + 0.3 * q; c.pieds = [(v(-4.6, 0.0), 0.0), (v(5.4 + q, 0.0), -0.1)]; }
        Pose::Circule => { let q = (t * 5.0).sin(); c.mains = [v(-9.6, -1.6), v(6.4 + q * 3.0, -4.0 - q * 2.6)]; c.pente = -0.03; c.cou = -0.06; c.epaules = -0.6; }
        Pose::Plat => { let q = (t * 19.0).sin() * 0.8; c.mains = [v(-9.0, -5.0 + q), v(9.4, -5.0 - q)]; c.pieds = [(v(-6.4, -1.0 + q * 0.4), 0.3), (v(6.4, -1.0 - q * 0.4), -0.3)]; c.pente = 0.0; c.cou = 0.0; }
        Pose::Protege => { let q = (t * 23.0).sin() * 0.16; c.mains = [v(-1.6 + q, -8.4), v(3.4 + q, -8.6)]; c.pente = 0.3; c.cou = 0.24; c.epaules = -0.8; c.pieds = [(v(5.0, 0.0), 0.0), (v(3.6, 0.2), 0.0)]; }
        Pose::Eponge => { let q = (t * 9.0).sin(); c.mains = [v(-3.2, 6.6), v(5.0 + q * 1.6, -5.6 + q * 0.5)]; c.cou = -0.1 + q * 0.06; c.pente = -0.02; }
        // Il ne court plus vraiment.
        Pose::Traine => { let p = m.heros.chemin / (ECH * PAS * 4.0); let q = (p * tau * 2.0).sin(); c.pieds = [foulee(p, PAS, 0.5), foulee(p + 0.5, PAS, 0.5)]; c.hanche.y = -10.2; c.pente = 0.46 + q * 0.05; c.mains = [v(3.0 + q, 9.6), v(4.4 - q, 9.4)]; c.cou = -0.16 + q * 0.1; c.avance = 1.0; c.epaules = 1.0; }
        // Les bras en l'air, comme s'il venait de gagner quelque chose.
        Pose::Victoire => { let a = PAS * 1.45; let p = m.heros.chemin / (ECH * a * 4.0); let q = (t * 12.0).sin(); c.pieds = if m.heros.x == m.heros.x.round() { [(v(-3.4, 0.0), 0.0), (v(3.4, 0.0), 0.0)] } else { [foulee(p, a, 3.8), foulee(p + 0.5, a, 3.8)] }; c.pente = -0.04; c.mains = [v(-6.0, -8.4 + q * 0.7), v(6.0, -8.4 - q * 0.7)]; c.cou = -0.2; }
        Pose::Somnambule => { let p = m.heros.chemin / (ECH * PAS * 0.9 * 4.0); c.pieds = [foulee(p, PAS * 0.9, 1.2), foulee(p + 0.5, PAS * 0.9, 1.2)]; c.hanche.y = -10.9 + 0.4 * (p * tau * 2.0).cos(); c.mains = [v(9.4, -1.0 + (t * 1.7).sin() * 0.5), v(9.8, 0.2 - (t * 1.7).sin() * 0.5)]; c.pente = -0.04; c.cou = 0.22 + (t * 1.1).sin() * 0.06; }
        Pose::Soude => { let q = (t * 2.1).sin(); c.pente = 0.26; c.mains = [v(6.4, 3.6), v(8.6 + q * 0.5, 3.4 + (t * 3.7).sin() * 0.4)]; c.cou = 0.14; c.epaules = 0.5; }
        Pose::Appelle => { c.mains = [v(7.6, 3.8 + (t * 2.0).sin() * 0.5), v(5.4, -3.4)]; c.pente = 0.14 + (t * 4.0).sin() * 0.02; c.cou = -0.02; }
        Pose::Transat => { c.hanche.y = -12.0; c.pieds = [(v(9.6, -9.6), 1.1), (v(10.6, -7.6), 1.1)]; c.mains = [v(-2.0, 8.0), v(9.2, 0.6 + (t * 1.1).sin() * 0.4)]; c.pente = 0.0; c.cou = 0.34; }
        Pose::Bronze => { c.mains = [v(-3.4, -8.4), v(2.4, 8.6)]; c.pente = 0.0; c.cou = 0.0; c.pieds = [(v(-2.4, 0.0), 0.0), (v(2.6, -1.2), -0.3)]; }
        // Bras et jambes en étoile. Il vibre, et décolle un peu.
        Pose::Electrise => {
            let (a, b) = ((t * 61.0).sin(), (t * 73.0).sin()); let y = -5.0 * lisse(k / 0.12);
            c.hanche += v(a * 0.5, y + b * 0.4); c.pieds = [(v(-7.6 + b * 0.7, y + 1.4), 0.5), (v(7.6 + a * 0.7, y + 1.4), -0.5)];
            c.mains = [v(-9.4, -4.0 + a * 0.9), v(9.4, -4.0 + b * 0.9)]; c.pente = a * 0.03; c.cou = b * 0.07; c.epaules = -1.2;
        }
        Pose::Sonne => { c.pente = (t * 2.4).sin() * 0.07; c.cou = (t * 2.4 + 0.8).sin() * 0.12; }
        Pose::Adosse => { c.hanche = v(1.5, -10.8); c.pente = -0.2; c.pieds = [(v(4.6, 0.0), 0.0), (v(7.0, 0.0), -0.2)]; c.mains = [v(5.2, 5.6), v(4.0, 4.4)]; c.cou = 0.16; }
        // Le marteau monte lentement et tombe vite.
        Pose::Marteau => { let q = (t * 2.7).fract(); let y = if q < 0.68 { 3.4 - 10.0 * lisse(q / 0.68) } else { -6.6 + 10.0 * ((q - 0.68) / 0.32).powi(2) }; c.mains = [v(6.6, 3.6), v(7.0 + (y < 0.0) as i32 as f32 * 0.0 - y.min(0.0) * 0.16, y)]; c.pente = 0.12 + (y + 3.0) * 0.008; }
        Pose::Peint => { c.mains = [balance(-0.05, 0.4), v(8.2, 1.6 + (t * 3.2).sin() * 5.4)]; c.cou = -0.02; }
        // Il note la panne : un pas en avant, et la main suit la craie.
        Pose::Craie if crate::ardoise::tenue(m).is_some() => if let Some(g) = crate::ardoise::tenue(m) {
            let bas = lisse((g.main.y - m.heros.y + 19.0) / 9.0); let (a, b) = (lisse(g.pas * 1.6), lisse(g.pas * 1.6 - 0.6));
            c.pieds = [(v(-2.8 + 3.0 * b, -((b * 3.14).sin()) * 1.4), 0.0), (v(3.4 + 3.0 * a, -((a * 3.14).sin()) * 1.4), 0.0)];
            c.hanche = v(1.4 + 3.0 * a - 1.8 * g.recul, -11.2 + 1.9 * bas); c.pente = 0.2 + 0.36 * bas - 0.3 * g.recul + 0.14 * g.souffle + 0.02 * g.tremble; c.cou = 0.02 + 0.16 * bas - 0.12 * g.recul + if g.grogne { (t * 9.0).sin() * 0.05 } else { 0.0 };
            let ep = c.hanche + v(c.pente.sin() * 9.6, -9.6 * c.pente.cos() + c.epaules); let o = ep + v(1.4, 1.2);
            let p = v((g.main.x - m.heros.x) / ECH, (g.main.y - m.heros.y) / ECH) - o; c.mains = [balance(-0.2, 0.4), p.clamp_length_max(BRAS * 1.96) + o - ep - v(1.0, 1.0)];
        },
        Pose::Craie => { c.pente = 0.3; c.hanche.x = 1.6; c.pieds[1].0.x = 5.0; c.mains = [balance(-0.2, 0.4), v(9.6, -2.6 + 5.0 * lisse(k / 0.4))]; c.cou = 0.1; }
        Pose::Salue => { let q = lisse(k / 0.2); c.mains = [balance(-0.05, 0.3), v(2.0 + 2.6 * q, 7.0 - 15.4 * q)]; c.pente = -0.06; c.epaules = -0.6; c.cou = -0.08; }
        Pose::Applaudit => { let q = (t * 16.0).sin().abs(); c.mains = [v(6.0 - q * 1.8, 0.6 - q * 1.6), v(6.4 + q * 1.8, 1.4 + q * 1.6)]; c.cou = -0.06; }
        Pose::Guitare => { let q = (t * 15.0).sin(); let p = (t * 3.8).sin(); c.mains = [v(-3.0 + q * 0.6, 5.0 + q * 1.8), v(9.0, -3.0 + p)]; c.pente = -0.1 + 0.14 * (t * 7.6).sin(); c.cou = 0.28 * (t * 7.6).sin(); c.hanche.y += (t * 7.6).cos() * 0.8; c.pieds = [(v(-5.4, 0.0), 0.2), (v(5.6, -(t * 7.6).sin().max(0.0) * 2.4), -0.3)]; }
        Pose::Souleve => { let q = lisse(k / 0.6); let e = (t * 21.0).sin() * 0.3; c.mains = [v(4.6 - 6.6 * q + e, 5.0 - 15.4 * q), v(6.0 - 2.8 * q + e, 5.0 - 15.4 * q)]; c.pente = 0.1 - 0.16 * q; c.cou = -0.2 * q; }
        Pose::Tend => { c.mains = [balance(-0.05, 0.3), v(10.0, -0.4)]; c.pente = 0.12; }
        Pose::Cachottier => { c.mains = [v(-6.0, 6.4), v(-5.0, 7.0)]; c.pente = -0.04; c.cou = -0.12 + (t * 2.0).sin() * 0.06; }
        Pose::Louche => { c.mains = [v(-3.2, 6.6), v(3.2, 6.8)]; c.pente = 0.05; c.epaules = 0.7; }
        Pose::Frotte => { let q = t * 9.0; c.mains = [v(6.4, 5.0), v(8.4 + q.cos() * 1.4, 3.6 + q.sin() * 3.4)]; c.pente = 0.12; }
        Pose::Visse => { let q = t * 7.0; c.mains = [v(7.0, 5.6), v(8.8 + q.cos() * 0.5, 3.0 + q.sin() * 0.9)]; c.pente = 0.12; c.cou = 0.12; }
        Pose::Bricole => { let q = t * 8.0; c.hanche = v(-1.0, -7.0); c.pente = 0.42; c.pieds = [(v(-5.0, 0.0), 0.35), (v(4.0, 0.0), 0.0)]; c.mains = [v(7.2, 5.0 + q.sin() * 0.6), v(8.4, 5.6 - q.sin() * 0.8)]; c.cou = 0.04; }
        Pose::Pousse => { let q = (t * 24.0).sin() * 0.22; c.hanche = v(-3.4 + q, -9.6); c.pente = 0.52; c.pieds = [(v(-11.0, 0.0), 0.5), (v(-5.6 + (t * 3.0).sin() * 0.8, 0.0), 0.2)]; c.mains = [v(9.4 + q, -2.6), v(9.8 + q, 0.6)]; c.cou = -0.22; c.epaules = q; }
        // Accroupi, le nez dessus. Une main tient la boîte, l'autre pose.
        Pose::Aligne => {
            let pas = crate::dominos::recule(m).map_or(0.0, |r| r.1); c.hanche = v(-1.6, -6.2 - pas * 0.9); c.pente = 0.5 - 0.08 * pas; c.pieds = [(v(-5.0 - pas * 1.6, -pas * 0.8), 0.4), (v(3.0, 0.0), 0.0)]; c.cou = 0.16; c.mains = [v(3.4, 5.0), v(4.4, 3.4)];
            if let Some((p, _)) = crate::dominos::main_droite(m) { let f = if m.heros.gauche { -1.0 } else { 1.0 }; let ep = c.hanche + v(c.pente.sin() * 9.6, -9.6 * c.pente.cos() + c.epaules); c.mains[1] = v((p.x - m.heros.x) / (f * ECH), (p.y - m.heros.y) / ECH) - ep - v(1.0, 1.4); }
            if crate::dominos::souffle_coupe(m) { c.cou = -0.1; c.pente = 0.4; c.epaules = -1.0; }
        }
        Pose::Decolle => match crate::huissier::geste(m) {
            Some((but, p)) => {
                // Il tire de tout son poids, sans jamais lâcher le bord.
                let q = (t * 26.0).sin() * 0.2 * p; c.hanche = v(-2.4 * p + q, -11.0 + 1.6 * p); c.pente = 0.12 - 0.44 * p; c.pieds = [(v(-2.0 + 3.0 * p, 0.0), -0.1 * p), (v(2.6 + 4.0 * p, 0.0), -0.3 * p)]; c.cou = 0.1 * p;
                let f = if m.heros.gauche { -1.0 } else { 1.0 }; let b = v((but.x - m.heros.x) / (f * ECH), (but.y - m.heros.y) / ECH); let ep = c.hanche + v(c.pente.sin() * 9.6, -9.6 * c.pente.cos() + c.epaules);
                c.mains = [b - ep - v(-1.2, 1.0) + v(0.0, 0.9), b - ep - v(1.0, 1.0) - v(0.0, 0.9)];
            }
            None => { let (q, froisse) = crate::huissier::apres(m).unwrap_or((9.0, false)); let r = 1.0 - lisse(q / 0.4); let g = if froisse { (t * 21.0).sin() * 1.1 } else { 0.0 }; c.pente = -0.3 * r + 0.04; c.mains = [v(6.6 + g, 0.6 - 7.0 * r - g * 0.6), v(7.2 - g, -0.4 - 7.0 * r + g * 0.6)]; c.cou = 0.14 - 0.3 * r; c.pieds[0].0.x -= 2.0 * r; }
        },
        Pose::Tire => { let q = (t * 24.0).sin() * 0.22; let e = (t * 2.4).sin() * 0.05; c.hanche = v(-3.0 + q, -8.8); c.pente = -0.5 + e; c.pieds = [(v(4.4, 0.0), -0.3), (v(7.4, 0.0), -0.3)]; c.mains = [v(8.6, -1.4), v(6.4, 0.6)]; c.cou = 0.2; }
        // Un bond, les bras en l'air. Puis à cloche-pied, l'autre dans les mains.
        Pose::Pince(bond) => {
            let h = crate::crabe::saute(k, bond) / ECH; let u = if bond { lisse((k - crate::crabe::BOND + 0.1) / 0.2) } else { 1.0 }; let s = (t * 26.0).sin() * 0.6;
            c.hanche = v(-0.6, -11.0 - h); c.pente = -0.16 + 0.34 * u; c.pieds = [(v(-0.6, -h + 1.4 * (1.0 - u)), 0.1), (v(9.4, -8.6 - h).lerp(v(10.4, -9.4 - h), u), -0.7)];
            c.mains = [v(-5.0 + s, -9.4).lerp(v(6.0, 5.4), u), v(5.4 - s, -9.8).lerp(v(8.0, 6.0), u)]; c.cou = -0.3 + 0.35 * u;
        }
        Pose::Interrupteur => { c.mains = [balance(-0.1, 0.35), v(8.8 * lisse(k / 0.25), 9.0 - 9.6 * lisse(k / 0.25))]; }
        Pose::CoupDePied => { let q = lisse(k / 0.18) - lisse((k - 0.26) / 0.2); c.pieds[1] = (v(2.4 + 7.4 * q, -5.0 * q), -0.5 * q); c.pente = 0.06 - 0.2 * q; c.mains = [balance(0.5 * q, 0.5), balance(-0.6 * q, 0.5)]; }
        Pose::Lanterne => { c.mains = [v(-3.4, 6.8), v(7.8, -7.4 + (t * 3.0).sin() * 0.4)]; c.pente = 0.0; c.cou = 0.02; }
        Pose::Lance => { let q = lisse(k / 0.22); c.mains = [balance(-0.4, 0.6), v(-6.0 + 14.4 * q, -7.0 + 2.0 * q)]; c.pente = -0.12 + 0.3 * q; }
        Pose::Coucou => { c.mains = [balance(-0.05, 0.3), v(5.8, -3.6 + (t * 6.0).sin() * 0.5)]; }
        Pose::Boit => { let q = (t * 1.5).sin().max(0.0); c.mains = [v(4.6, 7.4), v(6.4, 4.4 - q * 6.0)]; c.cou = 0.05 - q * 0.22; }
        Pose::Peche => { c.mains = [v(6.6, 4.6), v(5.0, 2.8)]; c.cou = 0.12; }
        // La hache part de derrière la tête et s'arrête net dans la bûche.
        Pose::Hache => { let q = (t * 0.95).fract(); let e = if q < 0.62 { lisse(q / 0.62) } else if q < 0.72 { 1.0 - ((q - 0.62) / 0.1).powi(2) } else { 0.0 }; let g = v(7.4 - 6.0 * e, 5.4 - 15.0 * e); c.mains = [g + v(-1.0, 1.6), g]; c.pente = 0.3 - 0.42 * e; c.cou = -0.02; c.epaules = -0.8 * e; c.hanche.y += 0.8 * (1.0 - e); }
        Pose::Accroupi => { let q = (t * 2.6).sin(); c.hanche = v(-1.6, -6.4); c.pente = 0.52; c.pieds = [(v(-5.0, 0.0), 0.4), (v(3.4, 0.0), 0.0)]; c.mains = [v(7.6 + q * 0.6, 6.4), v(8.6 + q * 1.4, 7.0)]; c.cou = -0.06; }
        Pose::Etend => { let q = (t * 2.6).sin(); c.mains = [v(5.4, -6.4 + q * 1.0), v(7.4, -6.0 - q * 1.2)]; c.cou = -0.14; c.pente = 0.03; }
        // Il regarde la mer. Elle n'a pas changé.
        Pose::Morose => { c.mains = [v(-3.4, 6.8), v(-1.4, 7.4)]; c.epaules = 0.9 + (t * 1.1).sin() * 0.3; c.pente = 0.12; c.cou = 0.16 + (t * 0.5).sin() * 0.05; }
        Pose::Ecrit => { let q = (t * 7.0).sin() * if (t * 0.45).fract() < 0.7 { 1.0 } else { 0.0 }; c.mains = [v(6.6, 1.8), v(7.2 + q * 0.5, 0.4 + (t * 2.2).sin() * 0.7)]; c.cou = if (t * 0.45).fract() < 0.7 { 0.24 } else { -0.02 }; c.epaules = 0.5; }
        Pose::Manivelle => { let a = t * 3.0; let q = v(a.cos() * 3.4, a.sin() * 3.4); c.mains = [v(7.0, 3.0) + q * 0.9, v(7.4, 3.4) + q]; c.pente = 0.16 + a.cos() * 0.06; c.cou = 0.12; c.epaules = 0.4; }
        Pose::Mange(p) => (c.mains, c.cou) = crate::repas::gestes(p, k, t),
        Pose::Cuisine(_) => { let q = (t * 0.85).fract(); let e = if q < 0.16 { (q / 0.16 * 3.1416).sin() } else { 0.0 }; c.mains = [v(-2.8, 6.6), v(8.0, 3.4 - e * 3.2)]; c.cou = if (0.1..0.6).contains(&q) { -0.12 } else { 0.1 }; }
        Pose::Halteres => { let q = lisse(0.5 - 0.75 * (t * 2.4).cos()); let y = 0.6 - 10.6 * q; c.mains = [v(4.6 - 3.0 * q, y), v(5.6 - 3.0 * q, y)]; c.hanche.y += 1.4 * (1.0 - q); c.pente = 0.1 - 0.12 * q; c.cou = -0.1 * q; }
        Pose::Corde => { let q = (t * 7.4).sin(); let h = q.max(0.0) * 3.2; c.hanche.y += 0.7 - h * 1.2; c.pieds = [(v(-1.6, -h * 1.5), 0.3 * q.max(0.0)), (v(1.6, -h * 1.5), 0.3 * q.max(0.0))]; let a = t * 7.4; c.mains = [v(-4.4 + a.cos() * 0.8, 6.4 + a.sin() * 0.8), v(5.4 + a.cos() * 0.8, 6.4 + a.sin() * 0.8)]; c.pente = 0.02; }
        // En équilibre sur une jambe, de moins en moins sûr de lui.
        Pose::Yoga => { let q = (t * 3.1).sin() * (0.03 + 0.05 * lisse(k / 3.0)); c.pieds = [(v(0.4, 0.0), 0.0), (v(1.6, -5.6), 0.9)]; c.pente = q; c.mains = [v(5.4, 0.8), v(4.6, 1.2)]; c.cou = -q * 1.5; c.hanche.x = q * 6.0; }
        // Les genoux relevés, le journal posé dessus.
        Pose::Lit => {
            c.pieds = [(v(8.4, 0.0), 0.0), (v(6.4, 0.2), 0.0)]; c.mains = [v(5.2, 7.0), v(4.8, 7.4)];
            if let Some((pente, cou, mains)) = crate::journal::tenue(m) { (c.pente, c.cou) = (pente, cou); let ep = c.hanche + v(c.pente.sin() * 9.6, -9.6 * c.pente.cos() + c.epaules); c.mains = [mains[0] - ep - v(-1.2, 1.0), mains[1] - ep - v(1.0, 1.0)]; }
        }
        Pose::Tricote => { let q = (t * 8.0).sin(); c.mains = [v(6.6, 4.0 + q * 0.5), v(5.8 + q * 0.4, 4.8 - q * 0.5)]; c.cou = 0.26; }
        // Une main après l'autre sur la corde.
        Pose::Puise => { let q = if k < 0.5 { 0.0 } else { (k * 5.6).sin() }; c.mains = [v(8.0 - q * 2.2, 2.0 + q * 2.0), v(5.6 + q * 2.2, 4.0 - q * 2.0)]; c.pente = if k < 0.4 { 0.2 } else { -0.1 - 0.06 * q }; c.pieds = [(v(-3.6, 0.0), 0.0), (v(3.6, 0.0), 0.0)]; c.cou = 0.24; }
        Pose::Verse => { let q = lisse(k / 0.5); c.mains = [v(7.6, 2.4 - 3.4 * q), v(9.4, 4.0 - 3.0 * q)]; c.pente = 0.04 - 0.1 * q; c.cou = 0.2; }
        // Arc-bouté, le nez au ras du seau.
        Pose::Tiraille => { let q = (t * 7.0).sin(); c.hanche = v(-5.0 - q * 0.9, -7.6); c.pente = 0.42 - q * 0.12; c.pieds = [(v(-3.4, 0.0), -0.2), (v(4.6, 0.0), -0.3)]; c.mains = [v(9.0, 6.2), v(8.0, 7.0)]; c.cou = -0.2; }
        Pose::Balaye => {
            let g = crate::balai::geste(m); (c.pente, c.cou) = (g.pente, g.cou); c.pieds = [(v(-4.2, 0.0), 0.0), (v(3.8, 0.0), 0.0)]; c.hanche.y += 0.6;
            if let Some((p, arc)) = crate::balai::jambes(m) { if p > 0.0 { c.pieds = [foulee(p + 0.5, PAS * 0.9, 1.6), foulee(p, PAS * 0.9, 1.6)]; } else { c.pieds[0].0.x -= 1.6 * arc; c.pieds[1].0.x += 2.6 * arc; c.hanche += v(-1.6, 1.4) * arc; } }
            let ep = c.hanche + v(c.pente.sin() * 9.6, -9.6 * c.pente.cos() + c.epaules); let b = g.mains(); c.mains = [b[0] - ep - v(-1.2, 1.0), b[1] - ep - v(1.0, 1.0)];
        }
        Pose::Harmonica => { let q = (t * 2.6).sin(); c.mains = [v(5.8 + q * 0.7, -4.6), v(5.0 + q * 0.7, -4.0)]; c.pente = q * 0.05; c.cou = 0.04 - q * 0.05; c.pieds[1].1 = -0.4 * (t * 5.2).sin().max(0.0); }
        Pose::Peigne => { let q = (t * 5.0).sin(); c.mains = [v(8.6, -4.0), v(6.0 + q * 0.8, -3.0 + q * 0.7)]; c.cou = -0.08; }
        Pose::PeigneCoince => { let u = tension(t, k); c.hanche = v(-1.0 - 2.4 * u, -9.6 + 0.6 * u); c.pente = 0.02 - 0.24 * u; c.cou = 0.10 + 0.26 * u; c.pieds = [(v(-4.6, 0.0), 0.0), (v(4.8 + 1.4 * u, 0.0), -0.3 * u)]; c.mains = [v(7.0 + 5.4 * u, -3.6 + 0.8 * u), v(5.0 + 5.4 * u, -2.6 + 0.8 * u)]; }
        Pose::Assis => c.mains = [v(6.4, 6.6), v(5.0, 7.4)],
        Pose::Rame => { let q = t * 2.5; c.pente = q.cos() * 0.16; c.mains = [v(7.0 + q.cos() * 3.0, 3.6 + q.sin() * 2.0), v(8.4 + q.cos() * 3.0, 4.4 + q.sin() * 2.0)]; }
        Pose::Parapluie => c.mains = [balance(-0.05, 0.3), v(5.0, 2.0)],
        // L'éventail bat vite ; les pieds trempent.
        Pose::Evente => { let q = (t * 9.0).sin(); c.pieds = [(v(9.4, -1.0), 0.0), (v(8.0, -1.0), 0.0)]; c.mains = [v(-4.4, 8.4), v(6.6 + q * 0.9, -2.6 + q * 0.5)]; c.pente = -0.16; c.cou = -0.1 + (t * 1.3).sin() * 0.05; }
        // Il s'accroche au manche des deux mains, penché contre le vent.
        Pose::Retourne => { let q = (t * 11.0).sin(); c.mains = [v(5.6 + q, -3.0), v(6.2 + q, -6.0 + q * 0.6)]; c.pente = 0.24 + q * 0.05; c.hanche.y += 0.6; c.pieds = [(v(-6.0, 0.0), 0.3), (v(4.4, 0.0), 0.0)]; c.cou = -0.2; }
        Pose::Pelle => { let p = m.heros.chemin / (ECH * PAS * 4.0) * 1.6; c.pieds = [foulee(p, PAS * 0.8, 1.6), foulee(p + 0.5, PAS * 0.8, 1.6)]; c.pente = 0.34 + (p * tau * 2.0).sin() * 0.03; c.mains = [v(4.6, 5.8), v(8.0, 5.4)]; c.cou = -0.12; }
        Pose::Enneige => { c.mains = [v(-5.4, 7.4), v(5.8, 7.6)]; c.cou = 0.04; c.epaules = 0.7; }
        // Une main près de l'œil, l'autre loin devant : elle suit la lunette, qui balaie l'horizon.
        Pose::Longuevue => { let u = Vec2::from_angle(vise(t)); c.mains = [OEIL + u * (3.6 + 6.0 * lisse(k / 0.4)) + v(1.2, 0.6), OEIL + u * 2.6 + v(-1.0, 0.8)]; c.pente = -0.02; c.cou = vise(t) * 0.6 + 0.04; c.avance = 0.6; }
        Pose::Suspendu | Pose::Vole | Pose::Drapeau => { let q = (t * 7.0).sin(); c.pieds = [(v(-2.5 + q * 2.2, 0.6), 0.4), (v(2.5 - q * 2.2, 0.2), 0.4)]; c.mains = if pose == Pose::Vole { [v(-7.6, -3.0 + q * 2.4), v(8.0, -3.0 - q * 2.4)] } else { [v(-3.0, -10.2), v(3.4, -10.2)] }; }
        Pose::Pique => { let q = (t * 14.0).sin() * 0.5; c.pieds = [(v(-1.6 + q, 0.0), 0.9), (v(1.2 - q, 0.6), 0.9)]; c.mains = [v(-0.4, -10.2), v(1.6, -10.4)]; c.cou = -0.1; }
        Pose::Plante => { let q = (t * 6.0).sin(); c.pieds = [(v(-3.4 + q * 1.6, 0.0), 0.5), (v(3.4 + q * 1.6, 0.6), 0.5)]; }
        _ => if k > 1.4 { tape(&mut c); },
    }
    // La lanterne, il la tient devant lui quoi qu'il fasse de l'autre main.
    if m.charge == Some(Charge::Lanterne) { c.mains[0] = v(9.0, 1.2 + (t * 2.0).sin() * 0.3); }
    // Les bras chargés, il les garde devant lui.
    else if m.charge == Some(Charge::Seau) && !matches!(pose, Pose::Puise | Pose::Verse | Pose::Accroupi) { c.mains = [v(6.4, 2.6), v(7.4, 3.0)]; c.pente -= 0.12; }
    else if m.charge.is_some() && matches!(pose, Pose::Marche | Pose::Trot | Pose::Debout | Pose::Morose) { c.mains = [v(5.6, 5.4), v(6.8, 6.0)]; c.pente -= 0.1; }
    c
}

fn mine(m: &Monde, pose: Pose, k: f32) -> Mine {
    let t = m.t;
    let marmonne = Bouche::Parle((0.5 + 0.5 * (t * 13.0).sin()) * (0.6 + 0.4 * (t * 5.3).sin()));
    match pose {
        Pose::Colere => Mine { bouche: Bouche::Crie(0.45 + 0.4 * (t * 15.0).sin().abs()), sourcil: 1.15, haut: -0.9, rouge: 0.35 + 0.35 * lisse(k / 0.4), ..BOUGON },
        Pose::Poing => Mine { bouche: Bouche::Crie(0.6 + 0.35 * (t * 17.0).sin().abs()), sourcil: 1.2, haut: -0.9, rouge: 0.4 + 0.35 * lisse(k / 0.4), ..BOUGON },
        Pose::Trepigne => Mine { yeux: if (t * 2.2).fract() < 0.5 { Yeux::Plisses } else { Yeux::Las }, bouche: Bouche::Dents, sourcil: 1.2, haut: -0.8, rouge: 0.45 + 0.35 * lisse(k / 0.4), chapeau: (t * 14.0).sin().abs() * 1.4, ..BOUGON },
        Pose::JetteCap => Mine { bouche: if k < 0.4 { Bouche::Dents } else { Bouche::Crie(0.5 + 0.35 * (t * 13.0).sin().abs()) }, sourcil: 1.2, haut: -0.8, rouge: 0.4 + 0.35 * lisse(k / 0.5), ..BOUGON },
        Pose::Craie if crate::ardoise::tenue(m).is_some_and(|g| g.souffle > 0.0) => Mine { yeux: Yeux::Plisses, bouche: Bouche::Parle(0.8), sourcil: 0.3, ..BOUGON },
        Pose::Craie if crate::ardoise::tenue(m).is_some_and(|g| g.grogne) => Mine { bouche: Bouche::Dents, sourcil: 1.2, rouge: 0.3, ..BOUGON },
        Pose::Craie => Mine { bouche: Bouche::Moue, sourcil: 0.8, ..BOUGON },
        Pose::Souleve => Mine { yeux: Yeux::Plisses, bouche: Bouche::Dents, rouge: 0.4 * lisse(k / 1.2), ..BOUGON },
        Pose::Guitare => Mine { yeux: Yeux::Fermes, bouche: Bouche::Crie(0.35 + 0.35 * (t * 7.6).sin().abs()), sourcil: 0.2, haut: 0.4, ..BOUGON },
        Pose::Applaudit | Pose::Salue => Mine { yeux: Yeux::Las, bouche: Bouche::Sourire, sourcil: 0.0, haut: 0.4, ..BOUGON },
        Pose::Cachottier => Mine { yeux: Yeux::Ciel, bouche: Bouche::Moue, sourcil: 0.0, haut: 0.7, ..BOUGON },
        Pose::Louche => Mine { yeux: Yeux::Ronds, bouche: Bouche::Moue, sourcil: 0.2, haut: 0.4, ..BOUGON },
        Pose::Croise => Mine { bouche: Bouche::Moue, sourcil: 0.8, haut: -0.6, ..BOUGON },
        Pose::Soupire => Mine { yeux: Yeux::Fermes, bouche: if (0.45..0.95).contains(&k) { Bouche::Parle(0.6) } else { Bouche::Rien }, sourcil: 0.2, haut: 0.1, ..BOUGON },
        // Les yeux au ciel.
        // Serré de près, il voit rouge. Ficelé pour de bon, il attend que ça passe.
        Pose::Ligote if k > 4.2 && m.gag(Gag::Cordage).is_some() => Mine { yeux: Yeux::Las, bouche: Bouche::Moue, ..BOUGON },
        Pose::Ligote => Mine { yeux: Yeux::Ronds, bouche: Bouche::Dents, rouge: 0.5 * lisse(k / 1.5), sourcil: 0.4, haut: 0.6, ..BOUGON },
        Pose::Blase => Mine { yeux: Yeux::Ciel, bouche: Bouche::Moue, sourcil: 0.1, haut: 0.5, ..BOUGON },
        Pose::Facepalm => Mine { yeux: Yeux::Fermes, bouche: Bouche::Moue, ..BOUGON },
        Pose::Doute | Pose::Montre => Mine { bouche: Bouche::Moue, sourcil: 0.6, haut: 0.1, ..BOUGON },
        // Un sursaut d'une demi-seconde, et la mauvaise humeur revient.
        Pose::Surprise if k < 0.5 => Mine { yeux: Yeux::Ronds, bouche: Bouche::Parle(0.7), sourcil: 0.0, haut: 0.9, chapeau: 1.8 * ((k / 0.3).min(1.0) * 3.1416).sin(), ..BOUGON },
        Pose::Surprise => Mine { bouche: Bouche::Moue, sourcil: 0.8, ..BOUGON },
        Pose::Drapeau => Mine { yeux: Yeux::Plisses, bouche: Bouche::Dents, sourcil: 1.0, rouge: 0.3, ..BOUGON },
        Pose::Creuse => Mine { bouche: Bouche::Dents, sourcil: 0.7, rouge: 0.2, ..BOUGON },
        Pose::Compte => Mine { yeux: Yeux::Ciel, bouche: Bouche::Parle(0.4 + 0.4 * (k * 7.8).sin().max(0.0)), sourcil: 0.3, haut: 0.3, ..BOUGON },
        Pose::TeteEnLair => Mine { yeux: Yeux::Ciel, sourcil: 0.0, haut: 0.6, ..BOUGON },
        Pose::Derape | Pose::Gele => Mine { yeux: Yeux::Ronds, bouche: Bouche::Parle(0.8), sourcil: 0.0, haut: 0.9, ..BOUGON },
        Pose::Patine | Pose::Toupie => Mine { yeux: Yeux::Fermes, sourcil: 0.0, haut: 0.5, ..BOUGON },
        Pose::Langue => Mine { yeux: Yeux::Plisses, bouche: Bouche::Parle(1.0), sourcil: 0.0, haut: 0.4, ..BOUGON },
        Pose::Colle => Mine { yeux: Yeux::Ronds, bouche: Bouche::Parle(1.0), sourcil: 0.4, haut: 0.6, rouge: 0.35, ..BOUGON },
        Pose::Savonne => Mine { yeux: Yeux::Fermes, bouche: Bouche::Parle(0.5 + 0.4 * (t * 5.0).sin()), sourcil: 0.0, haut: 0.4, ..BOUGON },
        Pose::Bronze => Mine { yeux: Yeux::Fermes, bouche: Bouche::Parle(((t * 1.6).sin()).max(0.0) * 0.6), sourcil: 0.1, haut: 0.1, ..BOUGON },
        Pose::Discours => Mine { bouche: Bouche::Crie((0.25 + 0.45 * ((t * 11.0).sin() * (t * 4.3).sin()).abs()).min(0.8)), sourcil: 0.5, haut: 0.3, ..BOUGON },
        Pose::CompteMur | Pose::Hamac | Pose::Somnambule => Mine { yeux: Yeux::Fermes, bouche: if pose == Pose::CompteMur { marmonne } else { Bouche::Parle(((t * 1.6).sin()).max(0.0)) }, sourcil: 0.1, haut: 0.1, ..BOUGON },
        // Une seconde. Il ne faudrait pas que ça se sache.
        Pose::Sourit => Mine { yeux: Yeux::Fermes, bouche: Bouche::Sourire, sourcil: -0.3, haut: 0.5, rouge: 0.25, ..BOUGON },
        Pose::Lettre => Mine { sourcil: 0.1, haut: 0.0, ..BOUGON },
        Pose::Lit => { use crate::journal::Humeur::*; let (h, regard) = crate::journal::humeur(m).unwrap_or((Lit, Vec2::ZERO)); let b = Mine { sourcil: 0.2, haut: -0.1, regard, ..BOUGON };
            match h { Lit => b, Marmonne => Mine { bouche: Bouche::Parle((0.4 + 0.4 * (t * 11.0).sin()) * 0.6), ..b }, Fronce => Mine { sourcil: 0.95, haut: -0.6, bouche: Bouche::Moue, ..b }, Etonne => Mine { yeux: Yeux::Ronds, sourcil: -0.2, haut: 0.7, bouche: Bouche::Parle(0.5), ..b }, Innocent => Mine { yeux: Yeux::Ciel, sourcil: 0.0, haut: 0.6, bouche: Bouche::Moue, ..b }, Mefiant => Mine { sourcil: 0.7, haut: -0.2, bouche: Bouche::Rien, ..b }, Crie => Mine { bouche: Bouche::Crie(0.5 + 0.35 * (t * 15.0).sin().abs()), sourcil: 1.1, haut: -0.8, rouge: 0.4, ..b }, Boude => Mine { sourcil: 0.9, haut: -0.6, bouche: Bouche::Moue, rouge: 0.15, ..b } } }
        Pose::SousCasquette => Mine { sourcil: 0.4, chapeau: 5.6 * (lisse((k - 0.25) / 0.15) - lisse((k - 0.95) / 0.15)), ..BOUGON },
        Pose::Ciseaux => Mine { yeux: Yeux::Plisses, bouche: Bouche::Moue, sourcil: 0.2, haut: 0.2, ..BOUGON },
        Pose::Pointe => Mine { yeux: Yeux::Ciel, bouche: marmonne, sourcil: 0.1, haut: 0.4, ..BOUGON },
        Pose::BainPieds if crate::bain::yeux_ouverts(m) => Mine { yeux: Yeux::Ronds, bouche: Bouche::Moue, sourcil: 0.0, haut: 0.9, ..BOUGON },
        Pose::BainPieds if crate::bain::rire(m) => Mine { yeux: Yeux::Fermes, bouche: Bouche::Crie(0.35 + 0.3 * (t * 21.0).sin().abs()), rouge: 0.35, sourcil: -0.2, haut: 0.8, ..BOUGON },
        Pose::BainPieds => Mine { yeux: Yeux::Fermes, sourcil: 0.0, haut: 0.3, ..BOUGON },
        Pose::Souffle => Mine { yeux: Yeux::Plisses, bouche: Bouche::Parle(if k < 0.6 { 1.0 } else { 0.4 }), rouge: 0.3 * lisse(k / 0.5), sourcil: 0.2, haut: 0.2, ..BOUGON },
        Pose::Danse => Mine { yeux: Yeux::Fermes, bouche: Bouche::Sourire, sourcil: 0.0, haut: 0.4 + 0.2 * (t * 6.2).sin(), ..BOUGON },
        Pose::Soude => Mine { yeux: Yeux::Plisses, bouche: Bouche::Moue, sourcil: 0.6, ..BOUGON },
        Pose::Appelle => Mine { bouche: Bouche::Crie(0.2 + 0.5 * ((t * 12.0).sin() * (t * 5.1).sin()).abs()), sourcil: 0.6, haut: 0.0, ..BOUGON },
        Pose::Transat => Mine { sourcil: 0.0, haut: 0.3, ..BOUGON },
        Pose::Vole | Pose::Suspendu | Pose::Plante | Pose::Pique => Mine { yeux: Yeux::Ronds, bouche: Bouche::Moue, sourcil: 0.5, haut: 0.2, ..BOUGON },
        Pose::Carbonise => Mine { yeux: Yeux::Ronds, sourcil: 0.2, haut: 0.0, ..BOUGON },
        Pose::Electrise => Mine { yeux: Yeux::Ronds, bouche: Bouche::Crie(0.9), sourcil: -0.4, haut: 1.4, ..BOUGON },
        Pose::Eternue => Mine { yeux: if k < 0.3 { Yeux::Las } else { Yeux::Plisses }, bouche: if k < 0.62 { Bouche::Parle(0.9 * lisse(k / 0.4)) } else { Bouche::Moue }, haut: 0.7 * lisse(k / 0.4), ..BOUGON },
        Pose::Aligne if crate::dominos::souffle_coupe(m) => Mine { yeux: Yeux::Ronds, bouche: Bouche::Dents, sourcil: -0.3, haut: 0.6, ..BOUGON },
        Pose::Balaye => match crate::balai::humeur(m) { 1 => Mine { yeux: Yeux::Plisses, bouche: Bouche::Dents, sourcil: 0.9, rouge: 0.3, ..BOUGON }, 2 => Mine { yeux: Yeux::Ronds, bouche: Bouche::Moue, sourcil: 0.1, ..BOUGON }, 3 => Mine { yeux: Yeux::Fermes, bouche: Bouche::Sourire, sourcil: 0.0, ..BOUGON }, _ => BOUGON },
        Pose::Aligne => Mine { yeux: Yeux::Plisses, bouche: Bouche::Moue, sourcil: 0.4, ..BOUGON },
        Pose::Decolle if crate::huissier::geste(m).is_some_and(|g| g.1 > 0.25) => Mine { yeux: Yeux::Plisses, bouche: Bouche::Dents, sourcil: 0.9, rouge: 0.5 * lisse(k / 2.0), ..BOUGON },
        Pose::Pousse | Pose::Tire | Pose::PeigneCoince | Pose::Tiraille => Mine { yeux: Yeux::Plisses, bouche: Bouche::Dents, sourcil: 0.9, rouge: 0.3 * lisse(k), ..BOUGON },
        Pose::Marteau | Pose::Hache | Pose::Frotte | Pose::Visse | Pose::Bricole => Mine { bouche: if (t * 0.6).fract() < 0.5 { marmonne } else { Bouche::Moue }, sourcil: 0.7, ..BOUGON },
        Pose::Sonne => Mine { yeux: if (t * 1.7).fract() < 0.5 { Yeux::Plisses } else { Yeux::Las }, bouche: Bouche::Moue, sourcil: 0.1, haut: 0.3, ..BOUGON },
        Pose::Trempe => Mine { bouche: if m.gag(Gag::Recrache).is_some_and(|q| (0.2..1.9).contains(&q)) { Bouche::Crie(0.5) } else { Bouche::Moue }, sourcil: 0.7, ..BOUGON },
        Pose::Evente => Mine { yeux: if (t * 0.35).fract() < 0.6 { Yeux::Plisses } else { Yeux::Las }, bouche: Bouche::Parle(0.55 + 0.3 * (t * 6.0).sin()), sourcil: 0.2, haut: 0.3, rouge: 0.5, ..BOUGON },
        Pose::Retourne | Pose::Pelle => Mine { yeux: Yeux::Plisses, bouche: Bouche::Dents, sourcil: 0.9, rouge: 0.15, ..BOUGON },
        Pose::Enneige => Mine { yeux: if k < 1.1 { Yeux::Ronds } else { Yeux::Las }, bouche: Bouche::Moue, sourcil: 0.4, haut: 0.1, ..BOUGON },
        Pose::Pince(b) => Mine { yeux: if b { Yeux::Ronds } else { Yeux::Plisses }, bouche: if b { Bouche::Crie(0.8 + 0.2 * (t * 30.0).sin()) } else { Bouche::Dents }, sourcil: 0.9, rouge: if m.porte(Habit::PiedNu).is_some() { 0.3 } else { 1.3 }, haut: 0.2, ..BOUGON },
        Pose::CoupDePied => Mine { bouche: Bouche::Dents, sourcil: 1.0, haut: -0.6, ..BOUGON },
        // Pas un sourire. Juste un peu moins de sourcils.
        Pose::Mouais | Pose::Adosse => Mine { yeux: Yeux::Fermes, sourcil: 0.15, haut: 0.1, ..BOUGON },
        Pose::Coucou => Mine { bouche: marmonne, ..BOUGON },
        Pose::Mange(p) => {
            use crate::repas::*;
            if bouche_bee(p, k) { Mine { yeux: if p == Plat::Poisson { Yeux::Ronds } else { Yeux::Las }, bouche: if p == Plat::Poisson { Bouche::Crie(0.7) } else { Bouche::Parle(1.2) }, sourcil: 0.0, haut: 0.5, ..BOUGON } }
            else if mache(p, k) { Mine { yeux: Yeux::Fermes, sourcil: 0.1, haut: 0.2 + 0.3 * (t * 15.0).sin(), ..BOUGON } }
            // Personne ne regarde. Il peut.
            else if fini(p, k) { Mine { yeux: Yeux::Fermes, bouche: Bouche::Sourire, sourcil: -0.2, haut: 0.4, rouge: 0.15, ..BOUGON } }
            else { Mine { sourcil: 0.1, haut: 0.1, ..BOUGON } }
        }
        Pose::Boit => Mine { yeux: Yeux::Fermes, sourcil: 0.2, haut: 0.0, ..BOUGON },
        Pose::Longuevue => Mine { yeux: Yeux::Plisses, bouche: Bouche::Moue, sourcil: 0.6, haut: 0.1, ..BOUGON },
        Pose::Morose => Mine { bouche: Bouche::Moue, sourcil: 0.1, haut: -0.3, ..BOUGON },
        Pose::Ecrit | Pose::Manivelle => Mine { bouche: Bouche::Moue, sourcil: 0.3, haut: -0.4, ..BOUGON },
        Pose::Halteres => Mine { yeux: Yeux::Plisses, bouche: Bouche::Dents, sourcil: 0.8, rouge: 0.3 * lisse(k / 2.0), ..BOUGON },
        Pose::Corde => Mine { bouche: Bouche::Parle(0.5 + 0.4 * (t * 7.4).sin()), rouge: 0.2 * lisse(k / 3.0), ..BOUGON },
        Pose::Etire | Pose::Flexions | Pose::Ecarts => Mine { yeux: if pose == Pose::Etire { Yeux::Fermes } else { Yeux::Plisses }, bouche: Bouche::Parle(0.5 + 0.4 * (t * 11.0).sin()), sourcil: 0.4, ..BOUGON },
        Pose::Pedale => Mine { yeux: Yeux::Plisses, bouche: if crate::bricoles::pedale(m).1 > 0.6 { Bouche::Dents } else { Bouche::Crie(0.5 + 0.3 * (t * 8.0).sin()) }, sourcil: 0.6, rouge: 0.9 * lisse(k / 5.0), ..BOUGON },
        Pose::Raquette => Mine { bouche: Bouche::Dents, sourcil: 0.9, ..BOUGON },
        Pose::Circule => Mine { bouche: Bouche::Crie(0.3 + 0.2 * (t * 9.0).sin()), sourcil: 0.8, ..BOUGON },
        Pose::Plat => Mine { yeux: Yeux::Fermes, bouche: Bouche::Sourire, sourcil: -0.3, haut: 0.5, ..BOUGON },
        Pose::Protege => Mine { yeux: if (t * 0.8).fract() < 0.6 { Yeux::Plisses } else { Yeux::Ronds }, bouche: Bouche::Dents, sourcil: -0.2, ..BOUGON },
        Pose::Traine => Mine { yeux: Yeux::Las, bouche: Bouche::Crie(0.6 + 0.3 * (t * 7.0).sin()), sourcil: -0.3, haut: 0.4, ..BOUGON },
        Pose::Victoire => Mine { yeux: Yeux::Fermes, bouche: Bouche::Sourire, sourcil: -0.2, haut: 0.6, ..BOUGON },
        Pose::Yoga | Pose::Harmonica => Mine { yeux: Yeux::Fermes, sourcil: 0.3, haut: 0.1, ..BOUGON },
        _ => BOUGON,
    }
}

/// Il tire par à-coups, de plus en plus loin, et ça tremble.
fn tension(t: f32, k: f32) -> f32 { (0.3 * lisse(k / 0.3) + 0.35 * lisse((k - 0.55) / 0.25) + 0.35 * lisse((k - 1.1) / 0.25)) * (1.0 + 0.03 * (t * 31.0).sin()) }
fn debout(m: &Monde, l: &Lumiere, f: f32, coiffe: Coiffe) {
    let (t, k) = (m.t, m.depuis);
    let pose = m.attitude();
    let v2 = vec2;
    let (bras, contour) = crate::tenue::bras(m).unwrap_or((MANCHE, 0xe0962e));
    let mut c = corps(m, pose, k);
    // Passage en douceur depuis l'attitude précédente.
    let special = |p: Pose| matches!(p, Pose::Cache | Pose::Dort | Pose::Nage | Pose::Vole | Pose::Plante | Pose::Suspendu | Pose::Rame | Pose::Pompes | Pose::Abdos | Pose::Drapeau | Pose::Toupie | Pose::Bronze | Pose::Transat | Pose::Hamac);
    let duree = if matches!(pose, Pose::Surprise | Pose::CoupDePied | Pose::Lance | Pose::Electrise | Pose::Pince(_)) { 0.1 } else { 0.24 };
    if k < duree && !special(pose) && !special(m.heros.avant) { c = corps(m, m.heros.avant, 9.0).vers(c, lisse(k / duree)); }
    let ep = c.hanche + v2(c.pente.sin() * 9.6, -9.6 * c.pente.cos() + c.epaules);
    let mains = [ep + v2(-1.2, 1.0) + c.mains[0], ep + v2(1.0, 1.0) + c.mains[1]];
    let ct = ep + v2(1.0 + c.avance, -6.1 - c.epaules * 0.5);
    if pose == Pose::Rame { crate::visiteurs::coque(l, 0.0, 3.0 + (t * 2.0).sin() * 0.6, true); }
    // Bras et jambe du fond.
    membre(ep + v2(-1.6, 1.0), mains[0], BRAS, BRAS, 1.0, 3.6, 2.7, l.o(bras)); crate::tenue::manche(m, l, ep + v2(-1.6, 1.0), mains[0], true); rond(mains[0].x, mains[0].y, 1.5, l.o(PEAU));
    for (i, (p, a)) in c.pieds.into_iter().enumerate() {
        // Pantalon retroussé, pieds nus.
        let (cp, b) = if pose == Pose::BainPieds { if i == 0 { (l.o(PEAU), l.o(PEAU)) } else { (l.c(PEAU), l.c(PEAU)) } } else if i == 0 { (l.o(PANT), l.o(BOTTES)) } else { (l.c(PANT), l.c(BOTTES)) };
        let (cp, b) = crate::greffes::jambe(m, l, i == 0).unwrap_or((cp, b));
        let b = if crate::crabe::pieds_nus(m) { if i == 0 { l.o(PEAU) } else { l.c(PEAU) } } else { b };
        let p = p + v2(0.0, -2.4);
        let ha = c.hanche + v2(if i == 0 { -1.0 } else { 1.0 }, 0.0);
        membre(ha, p, 5.5, 5.5, -1.0, 4.4, 3.4, cp);
        crate::tenue::jambe(m, l, i, ha, pli(ha, p, 5.5, 5.5, -1.0), p);
        avec(en(p.x, p.y) * rot(a), || trace("M-1.900 -1.600L1.500 -1.600C1.700 -0.200 4.200 -0.200 4.500 2.300L-2.100 2.300Z", b));
        crate::greffes::au_pied(m, l, i, p); crate::tenue::palme(m, l, i, p);
    }
    avec(en(c.hanche.x, c.hanche.y) * rot(c.pente), || { torse(m, l, f); crate::greffes::sur_le_torse(m, l, f); });
    let mut e = mine(m, pose, k); (e.rase, e.poil, e.teint) = (m.rase, crate::greffes::poil(m), crate::greffes::teint(m));
    // Tant que le phare est en panne, il reste rouge et marmonne, quoi qu'il fasse.
    let rage = m.enerve();
    if rage > 0.0 && !matches!(pose, Pose::Surprise | Pose::Carbonise | Pose::Electrise) {
        e.rouge = e.rouge.max(0.5 * rage); e.sourcil = e.sourcil.max(0.7 + 0.4 * rage); e.haut = e.haut.min(-0.6);
        if matches!(pose, Pose::Marche | Pose::Trot | Pose::Debout) { e.bouche = if (t * 0.9).fract() < 0.6 { Bouche::Crie(0.15 + 0.4 * ((t * 13.0).sin() * (t * 5.3).sin()).abs()) } else { Bouche::Dents }; }
    }
    if let Some(q) = m.effet(Effet::CoupDeSoleil) { e.rouge = 1.9 * lisse(q / 6.0); }
    e.rouge = e.rouge.max(1.1 * crate::sport::effort(m));
    if m.effet(Effet::Picote).is_some() { e.rouge = e.rouge.max(1.2); }
    // Le dernier grêlon lui a enfoncé la casserole jusqu'au nez.
    let coiffe = if matches!(coiffe, Coiffe::Casserole) && m.objets.get(&Objet::Grelon).is_some_and(|a| a.y > 160.0) { Coiffe::Enfoncee } else { coiffe };
    let nu = pose == Pose::JetteCap && k > 0.24;
    // Après la décharge, sa casquette retombe une seconde plus tard, sur des cheveux qui ne sont plus d'accord.
    let choc = pose == Pose::Carbonise && m.heros.avant == Pose::Electrise;
    let dresse = pose == Pose::Electrise || choc;
    avec(en(ct.x, ct.y) * rot(c.cou), || {
        if dresse { herisse(l, if choc { 0.8 } else { 1.0 }, t, choc); }
        tete(l, f, e, if nu || dresse { Coiffe::Rien } else { coiffe }, t);
    });
    if let Pose::Mange(p) = pose { avec(en(ct.x, ct.y) * rot(c.cou), || crate::repas::joue(l, p, k, t, l.c(PEAU))); }
    if crate::sieste::tache_sur_lui(m) { avec(en(ct.x, ct.y) * rot(c.cou), || { avec(en(5.4, 0.9) * ech(0.56, 0.6), || crate::sieste::tache(l, 1.0)); avec(en(-1.4, -7.4) * ech(0.7, 0.62), || crate::sieste::tache(l, 1.0)); }); }
    if crate::huissier::au_front(m) { avec(en(ct.x, ct.y) * rot(c.cou), || etiquette_au_front(l, f)); }
    if dresse {
        let (y, a) = if choc { let q = (k - 0.75) / 0.35; if q < 0.0 { (26.0, 0.3) } else if q < 1.0 { (26.0 - 20.5 * q * q, 0.3 * (1.0 - q)) } else { (5.5 + ((q - 1.0) * 9.0).sin().abs() * 3.0 * (-(q - 1.0) * 2.4).exp(), 0.12) } }
            else { (5.0 + 21.0 * lisse(k / 0.3), (t * 9.0).sin() * 0.35) };
        avec(en(ct.x, ct.y - y) * rot(a), || coiffer(l, coiffe, t));
    }
    if nu {
        // De sa tête au sol, puis aplatie à coups de talon.
        let q = ((k - 0.24) / 0.2).min(1.0); let p = lisse((k - 0.42) / 0.12);
        avec(en(3.0 + 7.0 * q, -29.0 + 26.4 * q * q + 2.2 * p) * rot(1.8 * q * (1.0 - p)) * ech(1.0 + 0.25 * p, 1.0 - (0.45 + 0.15 * (t * 13.0).sin()) * p), || avec(en(0.0, 3.0), || coiffer(l, coiffe, t)));
    }
    if m.effet(Effet::Lunettes).is_some() { avec(en(ct.x, ct.y) * rot(c.cou), || { for x in [1.0, 4.0] { ovale(x, -0.9, 1.6, 1.3, l.o(0x2a2436)); } ligne(-3.4, -1.4, 4.0, -1.4, 0.7, l.o(0x2a2436)); for x in [0.6, 3.6] { rond(x, -1.3, 0.4, alpha(WHITE, 0.8)); } }); }
    if m.temps.est(Fete::PremierAvril) { avec(en(c.hanche.x - 4.4, c.hanche.y - 7.0) * rot(c.pente + 0.1 + (t * 3.0).sin() * 0.06), || crate::annee::poisson_papier(l, 5.6, 0)); }
    if matches!(pose, Pose::Langue | Pose::Colle) {
        // Le flocon se pose dessus. Le phare, lui, ne la rend pas.
        let b = ct + v2(2.8, 3.4).rotate(Vec2::from_angle(c.cou)); let rose = l.c(0xf08a94);
        if pose == Pose::Langue { let o = b + v2(3.4, -1.6); trait_(b, o, 1.9, rose); rond(o.x, o.y, 1.2, rose); if (k * 0.55).fract() > 0.5 { eclat(o.x, o.y - 1.0, 1.7, l.c(0xffffff)); } }
        else { let o = v2(12.6, -27.6); let n = (o - b).normalize_or_zero(); trait_(b, o, 1.7, rose); trait_(b + n * 2.0, o, 0.4, l.o(0xd86a78)); ovale(o.x, o.y, 1.0, 2.0, rose); for s in [-1.0, 1.0] { let p = b.lerp(o, 0.5) + v2(0.0, s * 2.6); ligne(p.x - 1.6, p.y, p.x + 1.6, p.y, 0.4, alpha(l.c(0xffffff), 0.5 + 0.5 * (t * 14.0).sin())); } }
    }
    if m.air.gel > 0.5 && !matches!(pose, Pose::Gele | Pose::Colle | Pose::Langue) && !m.heros.haut { let q = (t * 0.42).fract() * 2.6; if q < 1.0 { for i in 0..4 { rond(ct.x + 6.0 + q * 9.0 + i as f32 * 1.8, ct.y + 3.6 - q * 2.4 + (i as f32 * 2.4).sin(), 1.0 + q * 2.0, alpha(l.c(0xffffff), 0.5 * (1.0 - q))); } } }
    if pose == Pose::Electrise && radio(k) { squelette(&c, ep, mains, ct, t); }
    humeur(l, pose, ct, t, k);
    crate::sport::sueur(m, l, ct);
    if rage > 0.0 && matches!(pose, Pose::Marche | Pose::Trot) { gribouillis(l, ct, t, 0.7); }
    if pose == Pose::Carbonise {
        if (t * 0.7).fract() > 0.12 { for x in [0.9, 3.7] { rond(ct.x + x, ct.y - 0.9, 1.4, WHITE); rond(ct.x + x + 0.2, ct.y - 0.8, 0.55, BLACK); } }
        for i in 0..4 { let k = (t * 0.5 + i as f32 / 4.0).fract(); rond(ct.x + (k * 8.0 + i as f32 * 2.0).sin() * 3.0, ct.y - 7.0 - k * 16.0, 1.0 + k * 2.2, alpha(hex(0x8a8c98), 0.55 * (1.0 - k))); }
    }
    objet_tenu(m, l, pose, mains, ep, t, false);
    crate::canne::tenue(m, l, mains, ECH);
    if let (Pose::Pince(b), None) = (pose, m.porte(Habit::PiedNu)) { crate::crabe::accroche(m, l, c.pieds[1].0 + v2(4.4, -4.2), b && crate::crabe::pieds_nus(m)); }
    if m.charge == Some(Charge::Seau) { match pose { Pose::Puise => crate::seau::puiser(m, l, mains, ECH), Pose::Verse => crate::seau::verser(m, l, mains, ECH), _ => { let o = (mains[0] + mains[1]) * 0.5; avec(en(o.x, o.y - 1.4), || crate::seau::porte(m, l, ECH)); } } }
    else if let Some(q) = m.charge { let o = if q == Charge::Lanterne { mains[0] + v2(0.0, 1.8) } else { (mains[0] + mains[1]) * 0.5 }; avec(en(o.x, o.y - 1.4), || crate::visiteurs::charge(m, l, q)); }
    membre(ep + v2(1.4, 1.2), mains[1], BRAS, BRAS, 1.0, 4.4, 3.5, l.o(contour));
    membre(ep + v2(1.4, 1.2), mains[1], BRAS, BRAS, 1.0, 3.6, 2.7, l.c(bras));
    crate::tenue::manche(m, l, ep + v2(1.4, 1.2), pli(ep + v2(1.4, 1.2), mains[1], BRAS, BRAS, 1.0), false);
    if matches!(pose, Pose::Croise | Pose::Adosse) && k > 0.14 {
        // Bras croisés : l'autre avant-bras passe par-dessus, la main sur le coude.
        for (e, c) in [(3.9, l.o(contour)), (3.1, l.c(bras))] { trait_(ep + v2(5.4, 4.6), ep + v2(-0.6, 5.9), e, c); }
        rond(ep.x - 1.4, ep.y + 5.9, 1.6, l.c(PEAU));
    } else { rond(mains[1].x, mains[1].y, 1.6, l.c(PEAU)); }
    if pose == Pose::PeigneCoince {
        // Les poils s'étirent de sa lèvre jusqu'aux dents du peigne.
        let o = ct + v2(5.2, 2.7).rotate(Vec2::from_angle(c.cou)); let p = (mains[0] + mains[1]) * 0.5 + v2(-0.6, -0.4);
        for i in 0..6 { let d = i as f32 / 5.0 - 0.5; let b = p + v2(-1.2, d * 4.4); courbe(o + v2(0.0, d * 2.0), (o + b) * 0.5 + v2(0.0, d * 1.2 + (t * 40.0 + i as f32).sin() * 0.25), b, 1.1, 0.55, if i % 2 == 0 { l.c(POIL) } else { l.o(POIL) }); }
        arrondi(p.x - 0.4, p.y - 3.4, 1.3, 6.8, 0.4, l.o(0x3a3448)); for i in 0..7 { rect(p.x - 2.0, p.y - 3.1 + i as f32 * 0.95, 1.8, 0.4, l.o(0x3a3448)); }
        rond(mains[1].x, mains[1].y, 1.6, l.c(PEAU));
    }
    objet_tenu(m, l, pose, mains, ep, t, true);
    if let Pose::Mange(p) = pose { crate::repas::mange(l, p, k, ep, t, |y| m.heros.y + y * ECH); }
    if let Some(q) = m.effet(Effet::Mousse) {
        // De la mousse partout, et des bulles qui montent.
        for i in 0..20 { let (x, y) = ((hasard(i) - 0.5) * 11.0, -2.0 - hasard(i + 40) * 24.0); let r = (1.6 + hasard(i + 80) * 1.9) * lisse((q - i as f32 * 0.12) / 0.5); if r > 0.0 { rond(x + 0.5, y + 0.6, r, l.o(0xcfe0ee)); rond(x, y, r, l.c(0xffffff)); } }
        for i in 0..6 { let q = (t * 0.5 + i as f32 / 6.0).fract(); let (x, y, r) = ((hasard(i + 9) - 0.5) * 18.0 + (q * 9.0 + i as f32).sin() * 2.0, -10.0 - q * 34.0, 1.2 + hasard(i + 5) * 1.4); rond(x, y, r, alpha(l.c(0xc8ecff), 0.4 * (1.0 - q))); rond(x - r * 0.3, y - r * 0.3, r * 0.3, alpha(WHITE, 0.8 * (1.0 - q))); }
    }
    if m.effet(Effet::Casque).is_some() {
        // Cling, cling : un grêlon après l'autre.
        for i in 0..4 { let q = t * 2.6 + i as f32 / 4.0; let (k, g) = (q.fract(), q as i32 * 7 + i); let d = if hasard(g) > 0.5 { 1.0 } else { -1.0 }; let x = ct.x + (hasard(g + 1) - 0.5) * 8.0;
            let (x, y) = if k < 0.3 { (x, ct.y - 10.6 - (0.3 - k) * 90.0) } else { let u = (k - 0.3) / 0.7; (x + d * u * 16.0, ct.y - 10.6 - 26.0 * u * (1.0 - u) + 14.0 * u * u) };
            rond(x, y, 1.3, alpha(l.c(0xffffff), 1.0 - k * k)); if (0.3..0.46).contains(&k) { for a in [-2.4, -1.57, -0.7] { let u = Vec2::from_angle(a); trait_(v2(x, ct.y - 11.5) + u * 1.6, v2(x, ct.y - 11.5) + u * 4.4, 0.6, l.c(0xffe48a)); } } }
    }
    if pose == Pose::Compte {
        // Un bâton de plus à chaque seconde.
        for i in 0..((k / 0.8) as i32 + 1).min(8) { let x = ct.x - 7.0 + i as f32 * 3.6; ligne(x, ct.y - 21.0, x + 0.5, ct.y - 14.6, 1.2, mix(l.c(0xffffff), WHITE, 0.6)); }
    }
    if m.effet(Effet::CoupDeSoleil).is_some_and(|q| q > 5.0) && pose != Pose::Bronze {
        // Il chauffe encore : dans l'eau, il fume.
        for i in 0..3 { let q = (t * 0.7 + i as f32 / 3.0).fract(); let x = ct.x - 6.0 + hasard(i) * 12.0; courbe(v2(x, ct.y - 9.0 - q * 12.0), v2(x + 2.4, ct.y - 11.0 - q * 12.0), v2(x, ct.y - 14.0 - q * 12.0), 1.4, 0.8, alpha(l.c(0xffffff), 0.8 * (1.0 - q))); }
    }
    if pose == Pose::Electrise && radio(k) { os(ep + v2(1.4, 1.2), mains[1]); main_os(mains[1], 1.0); }
    if choc {
        // Il en reste un peu dedans : un petit hoquet électrique.
        for (n, a) in [0.35, 1.45].into_iter().enumerate() { let q = (k - a) / 0.22; if (0.0..1.0).contains(&q) { for i in 0..3 { let o = v2(ct.x + [-7.0, 8.0, 1.0][(i + n) % 3], ct.y + [2.0, 9.0, -11.0][i]); arc(o, o + v2([-7.0, 7.0, 4.0][(i + n) % 3], -5.0), 1.0, t, i as i32 + 3, 1.0 - q); } } }
    }
    avec(en(ct.x, ct.y) * rot(c.cou), || crate::greffes::sur_la_tete(m, l, f));
    crate::greffes::en_main(m, l, mains, ep, f);
    crate::ardoise::en_main(m, l, mains[1], f, ECH);
    crate::huissier::en_main(m, l, mains, f);
    crate::dominos::en_main(m, l, mains, f, ECH);
    if m.refuse { let e = ep + (c.hanche - ep) * 0.45; avec(en(e.x + 0.6, e.y) * rot(c.pente), || crate::decor::croix(0.0, 0.0, 4.2, 0.12)); }
    if pose == Pose::Sonne { for i in 0..2 { let a = t * 3.4 + i as f32 * 3.14; eclat(ct.x + a.cos() * 7.5, ct.y - 9.5 + a.sin() * 1.8, 1.9, hex(0xffe07a)); } }
    if pose == Pose::Rame { crate::visiteurs::coque(l, 0.0, 3.0 + (t * 2.0).sin() * 0.6, false); ligne(mains[1].x, mains[1].y, mains[1].x - 9.0, mains[1].y + 13.0, 1.0, l.c(0xd8ac74)); ovale(mains[1].x - 9.5, mains[1].y + 13.6, 1.8, 2.6, l.c(0xe8c08c)); }
}

/// Ça colle vraiment bien.
fn etiquette_au_front(l: &Lumiere, f: f32) { avec(en(2.6, -4.4) * ech(0.74 * f, 0.74), || crate::fins::etiquette(l, 0.0, 0.0, -0.14 * f, 1.0)); }

/// Sous la décharge on voit au travers, trois fois en une seconde. Pas plus vite : ça fatigue les yeux.
fn radio(k: f32) -> bool { k > 0.12 && ((k - 0.12) / 0.36).fract() < 0.6 }
const OS: Color = Color::new(1.0, 0.99, 0.92, 1.0);
/// Un os : une tige et deux têtes rondes à chaque bout.
fn os(a: Vec2, b: Vec2) {
    let u = (b - a).normalize_or_zero(); let n = vec2(-u.y, u.x) * 0.75;
    trait_(a, b, 1.1, OS); for p in [a, b] { rond(p.x + n.x, p.y + n.y, 0.95, OS); rond(p.x - n.x, p.y - n.y, 0.95, OS); }
}
fn main_os(p: Vec2, s: f32) { for i in 0..4 { let a = -0.9 + i as f32 * 0.55; let u = vec2(a.cos() * s, a.sin()); trait_(p, p + u * 3.4, 0.7, OS); } }
/// Les os du gardien. Même en dessous, il a une moustache.
fn squelette(c: &Corps, ep: Vec2, mains: [Vec2; 2], ct: Vec2, t: f32) {
    let h = c.hanche; let milieu = |k: f32| ep.lerp(h, k) + vec2(0.4, 0.0);
    for i in 0..7 { let p = milieu(i as f32 / 6.0); ovale(p.x, p.y, 1.1, 0.75, OS); }
    for i in 0..4 { let p = milieu(0.12 + i as f32 * 0.17); let r = 3.7 - i as f32 * 0.35; courbe(p + vec2(-r, 1.3), p + vec2(0.0, -1.5), p + vec2(r, 1.3), 0.85, 0.85, OS); }
    poly(&[h + vec2(-3.4, -1.0), h + vec2(3.8, -1.0), h + vec2(1.9, 1.7), h + vec2(-1.5, 1.7)], OS);
    os(ep + vec2(-1.6, 1.0), mains[0]); main_os(mains[0], -1.0);
    for (i, (p, _)) in c.pieds.iter().enumerate() { let a = h + vec2(if i == 0 { -1.6 } else { 2.0 }, 1.0); let p = *p + vec2(0.0, -2.0); let g = a.lerp(p, 0.5) + vec2(if i == 0 { -0.8 } else { 0.8 }, 0.0); os(a, g); os(g, p); trait_(p + vec2(0.0, 1.4), p + vec2(if i == 0 { -3.2 } else { 3.2 }, 2.4), 1.2, OS); }
    // Le crâne, un peu trop grand : c'est lui qu'on regarde.
    let n = hex(0x14143a);
    avec(en(ct.x + 0.6, ct.y) * rot(c.cou), || {
        rond(0.0, -0.9, 5.5, OS); arrondi(-3.0, 2.4, 6.6, 4.4, 1.4, OS);
        for x in [-1.7, 2.5] { rond(x, -0.7, 1.75, n); rond(x + (t * 50.0).sin() * 0.3, -0.7, 0.55, OS); }
        poly(&[vec2(0.4, 0.8), vec2(1.2, 2.2), vec2(-0.4, 2.2)], n);
        arrondi(-2.3, 4.0, 5.2, 1.7, 0.5, n); for i in 0..4 { rect(-2.0 + i as f32 * 1.25, 4.1, 0.95, 1.5, OS); }
        for s in [-1.0, 1.0] { courbe(vec2(0.5, 2.8), vec2(0.5 + s * 3.4, 4.0), vec2(0.5 + s * 7.0, -0.6 + (t * 37.0).sin() * 0.5), 2.0, 0.6, hex(0x8a5434)); }
    });
}
/// Les cheveux au garde-à-vous, en éventail autour de la tête.
fn herisse(l: &Lumiere, k: f32, t: f32, fume: bool) {
    let c = if fume { hex(0x2c2630) } else { l.c(POIL) };
    for i in 0..11 { let a = -2.95 + i as f32 * 0.275; let r = (8.6 + (i % 2) as f32 * 2.2 + if fume { 0.0 } else { (t * 50.0 + i as f32 * 2.0).sin() * 0.6 }) * k; let u = vec2(a.cos(), a.sin()); courbe(u * 3.2, u * 6.0 + vec2(0.0, -0.5), u * r, 2.0, 0.5, c); }
}
/// Un arc électrique en zigzag, qui change de chemin quinze fois par seconde.
pub fn arc(a: Vec2, b: Vec2, e: f32, t: f32, g: i32, o: f32) {
    let s = (t * 15.0) as i32 * 13 + g * 31; let n = ((b - a).length() / 5.0).clamp(3.0, 12.0) as i32; let d = (b - a).normalize_or_zero(); let u = vec2(-d.y, d.x);
    let p: Vec<Vec2> = (0..=n).map(|i| a.lerp(b, i as f32 / n as f32) + if i == 0 || i == n { Vec2::ZERO } else { u * (hasard(s + i) - 0.5) * 7.0 }).collect();
    for (e, c) in [(e * 2.6, alpha(hex(0x7ad0ff), 0.45 * o)), (e, alpha(hex(0xfffce0), o))] { ruban(&p.iter().map(|&p| (p, e)).collect::<Vec<_>>(), c); }
}

/// Un nuage de gribouillis noir au-dessus de la tête.
fn gribouillis(l: &Lumiere, c: Vec2, t: f32, a: f32) {
    let o = c + vec2(7.5, -11.0 + (t * 3.0).sin() * 0.4);
    let v: Vec<(Vec2, f32)> = (0..=34).map(|i| { let u = i as f32 / 34.0; let q = u * 24.0 + (t * 8.0).floor() * 0.7; (o + vec2(q.cos() * (1.5 + 1.7 * (q * 0.37).sin().abs()) + (u - 0.5) * 4.0, q.sin() * (1.2 + 1.5 * (q * 0.53).cos().abs())), 0.6) }).collect();
    ruban(&v, alpha(mix(l.o(0x3a3448), hex(0x3a3448), 0.5), 0.9 * a));
}
/// Les petits signes autour de la tête : un gribouillis quand il ronchonne, un souffle quand il soupire.
fn humeur(l: &Lumiere, p: Pose, c: Vec2, t: f32, k: f32) {
    match p {
        Pose::Colere | Pose::Poing | Pose::Trepigne | Pose::JetteCap => {
            if p == Pose::JetteCap { gribouillis(l, c, t, lisse(k / 0.25)); }
            // La vapeur sort des oreilles, par petits jets.
            let a = lisse((k - 0.1) / 0.3);
            for d in [-1.0, 1.0] { for i in 0..4 { let q = (t * 2.3 + i as f32 / 4.0).fract(); rond(c.x + d * (5.4 + q * 8.0), c.y - 1.0 - q * 5.0, 0.9 + q * 2.0, alpha(mix(l.c(0xffffff), WHITE, 0.4), 0.7 * a * (1.0 - q))); } }
            // Et des éclairs d'agacement autour de la tête.
            for i in 0..5 { let a0 = -2.5 + i as f32 * 0.47; let r = 11.5 + (t * 15.0 + i as f32 * 1.9).sin() * 0.8; let u = vec2(a0.cos(), a0.sin()); let o = vec2(c.x, c.y - 3.0); trait_(o + u * r, o + u * (r + 2.8), 0.8, alpha(mix(l.c(0xe8604c), hex(0xe8604c), 0.5), 0.9 * a)); }
        }
        Pose::Soupire | Pose::Facepalm => { let q = (k - 0.5) / 0.7; if (0.0..1.0).contains(&q) { for i in 0..3 { rond(c.x + 6.5 + q * 8.0 + i as f32 * 1.6, c.y + 4.0 + q * 1.5 - i as f32 * 0.6, 0.9 + q * 1.6, alpha(l.c(0xffffff), 0.6 * (1.0 - q))); } } }
        Pose::Eternue => { let q = (k - 0.64) / 0.5; if (0.0..1.0).contains(&q) { for i in 0..12 { let a = (hasard(i) - 0.5) * 0.9 + 0.12; let d = 5.0 + q * (14.0 + hasard(i + 20) * 12.0); rond(c.x + 3.0 + a.cos() * d, c.y + 3.0 + a.sin() * d, 0.6 + q * 1.6, alpha(l.c(0xf0faff), 0.8 * (1.0 - q))); } } }
        Pose::Souffle if k > 0.6 => for i in 0..8 { let q = ((k - 0.6) * 1.8 - i as f32 * 0.05).clamp(0.0, 1.0); if q > 0.0 && q < 1.0 { rond(c.x + 6.0 + q * 15.0, c.y + 4.0 + q * (4.0 + hasard(i) * 5.0), 0.7 + q * 1.8, alpha(l.c(0xffffff), 0.7 * (1.0 - q))); } },
        // Il dort debout.
        Pose::Somnambule => for i in 0..3 { let q = (t * 0.4 + i as f32 / 3.0).fract(); let (x, y, s) = (c.x + 4.0 + q * 8.0 + (q * 7.0).sin(), c.y - 9.0 - q * 13.0, 0.7 + q * 0.8); let b = alpha(mix(l.c(0xffffff), WHITE, 0.6), (1.0 - q) * lisse(q / 0.15)); avec(en(x, y) * ech(s, s), || { ligne(-1.6, -1.8, 1.6, -1.8, 0.8, b); ligne(1.6, -1.8, -1.6, 1.8, 0.8, b); ligne(-1.6, 1.8, 1.6, 1.8, 0.8, b); }); },
        Pose::Evente => for i in 0..4 { let q = (t * 0.8 + i as f32 / 4.0).fract(); let d = if i % 2 == 0 { -1.0 } else { 1.0 }; ovale(c.x + 1.0 + d * (5.0 + q * 3.0), c.y - 4.0 + q * q * 12.0, 0.7, 1.1, alpha(l.c(0xa8dcf4), 1.0 - q)); },
        Pose::Trempe => crate::vague::trempe(l, c, t, k, true),
        _ => {}
    }
}

/// La longue-vue part de son œil, depuis l'épaule. `vise` : l'angle, qui se promène sur l'horizon.
const OEIL: Vec2 = vec2(6.4, -7.0);
fn vise(t: f32) -> f32 { -0.1 + (t * 0.9).sin() * 0.09 + (t * 2.3).sin() * 0.02 }
/// Trois tubes de laiton qui coulissent, une gaine de cuir, des bagues, et une lentille qui brille. `k` : depuis quand il la déplie.
fn longue_vue(l: &Lumiere, k: f32, t: f32) {
    let tube = |x: f32, w: f32, h: f32, c: u32, o: u32, r: u32| { arrondi(x, -h, w, h * 2.0, 0.5, l.c(c)); rect(x + 0.2, h * 0.3, w - 0.4, h * 0.6, l.o(o)); rect(x + 0.3, -h * 0.68, w - 0.6, h * 0.3, l.c(r)); };
    let bague = |x: f32, h: f32| { arrondi(x, -h, 1.3, h * 2.0, 0.5, l.o(0xa8702c)); arrondi(x, -h, 1.3, h * 1.5, 0.5, l.c(0xf0c050)); };
    // Clac, clac : un tube, puis l'autre.
    let (a, b) = (lisse((k - 0.05) / 0.16), lisse((k - 0.24) / 0.16)); let (x1, x2) = (1.4 + 4.0 * a, 1.4 + 4.0 * a + 0.8 + 4.2 * b);
    tube(1.0, x1, 1.35, 0xe8b850, 0xb07c30, 0xfff0b0); tube(x1, x2 - x1 + 0.6, 1.9, 0xe0a840, 0xa87028, 0xfff0b0); bague(x1 - 0.2, 2.3);
    tube(x2, 7.4, 2.6, 0x9c5438, 0x743a2c, 0xc88060); for i in 0..3 { ligne(x2 + 2.2 + i as f32 * 1.5, -2.5, x2 + 2.2 + i as f32 * 1.5, 2.5, 0.3, alpha(l.o(0x5c2c24), 0.7)); }
    bague(x2 - 0.3, 3.0); bague(x2 + 6.6, 3.3); let bout = x2 + 8.0; ovale(bout, 0.0, 1.1, 3.2, l.o(0xa8702c)); ovale(bout + 0.25, 0.0, 0.8, 2.6, l.c(0xbfe8f8)); ovale(bout + 0.35, -1.0, 0.35, 0.9, l.c(0xffffff));
    // L'œilleton, contre son sourcil.
    trace("M-0.600 -2.100L1.400 -1.500L1.400 1.500L-0.600 2.100Z", l.o(0x3a3040));
    let q = (t * 0.45).fract() * 4.0; if q < 1.0 && b > 0.9 { let e = (q * 3.1416).sin(); lueur(bout + 0.6, -0.6, 9.0 * e, 9.0 * e, WHITE, 0.6 * e); eclat(bout + 0.6, -0.8, 4.4 * e, WHITE); }
}

fn objet_tenu(m: &Monde, l: &Lumiere, p: Pose, mains: [Vec2; 2], ep: Vec2, t: f32, dessus: bool) {
    let k = m.depuis;
    let g = mains[1];
    let bois = l.c(0xb8825a);
    match (p, dessus) {
        (Pose::Hache, false) => { let u = (g - ep).normalize_or_zero(); let k = g + u * 7.6; trait_(mains[0] - u * 2.0, k, 1.2, bois); avec(en(k.x, k.y) * rot(u.y.atan2(u.x)), || { trace("M-2 -0.800L1.600 -0.800L2.600 5C0.600 6 -1.600 6 -3 5Z", l.c(0xb4bcc8)); trace("M-2.700 4L2.400 4L2.600 5C0.600 6 -1.600 6 -3 5Z", l.c(0xe8eef4)); }); }
        (Pose::Marteau, false) => { let k = g + vec2(3.6, -5.6); trait_(g, k, 1.2, bois); avec(en(k.x, k.y) * rot(0.6), || { arrondi(-3.0, -1.7, 6.4, 3.2, 0.8, l.c(0xb4bcc8)); arrondi(1.4, -1.7, 2.0, 3.2, 0.6, l.o(0x9aa4b4)); }); }
        (Pose::Peint, false) => { let k = g + vec2(3.4, -4.2); trait_(g, k, 1.1, bois); avec(en(k.x, k.y) * rot(0.65), || { arrondi(-1.6, -1.0, 3.2, 1.6, 0.3, l.c(0xb4bcc8)); trace("M-1.500 -1L1.500 -1L1.800 -4.500C1 -5.600 -1 -5.600 -1.700 -4.500Z", l.c(0xe0705c)); }); }
        (Pose::Frotte, true) => avec(en(g.x + 1.0, g.y) * rot(0.3), || { arrondi(-1.4, -2.8, 3.4, 5.6, 1.2, l.c(0xffd860)); for i in 0..5 { let q = (t * 1.4 + i as f32 / 5.0).fract(); rond(1.0 + hasard(i) * 3.0 + q * 2.0, -2.0 + hasard(i + 5) * 4.0 - q * 7.0, 1.3 * (1.0 - q * 0.4), alpha(l.c(0xeaf8ff), 0.85 * (1.0 - q))); } }),
        (Pose::Lanterne, true) => {
            let (x, y) = (g.x + 0.4, g.y + 3.0);
            let (lx, k) = (300.0, 0.35 + 0.65 * l.nuit);
            poly(&[vec2(x, y - 1.0), vec2(x + lx, y - 42.0), vec2(x + lx, y + 46.0), vec2(x, y + 1.0)], P::H(x, alpha(hex(0xffeeb0), 0.5 * k), x + lx, alpha(hex(0xffeeb0), 0.0)));
            lueur(x, y, 34.0, 34.0, hex(0xffd070), 0.9 * k); courbe(vec2(x - 1.6, y - 2.4), vec2(x, y - 6.0), vec2(x + 1.6, y - 2.4), 0.5, 0.5, l.o(0x59606e));
            arrondi(x - 1.8, y - 2.6, 3.6, 5.2, 0.8, hex(0xfff0b0)); arrondi(x - 2.3, y - 3.2, 4.6, 1.2, 0.4, l.o(0x59606e)); arrondi(x - 2.3, y + 2.2, 4.6, 1.2, 0.4, l.o(0x59606e));
        }
        (Pose::Ecrit, true) => {
            avec(en(mains[0].x + 1.0, mains[0].y - 0.6) * rot(-0.5), || { arrondi(-3.8, -1.0, 8.4, 1.8, 0.5, l.c(0x7a4c44)); arrondi(-3.4, -1.7, 7.6, 1.0, 0.3, l.c(0xfffdf4)); });
            trait_(g + vec2(-0.4, 0.6), g + vec2(1.6, -3.6), 0.7, l.c(0xf0b848));
        }
        (Pose::Manivelle, true) => {
            // Une boîte à engrenages fixée au pied du phare, et une manivelle qui grince.
            let o = ep + vec2(8.2, 4.4); arrondi(o.x + 0.6, o.y - 4.6, 6.4, 9.2, 1.2, l.o(0x7a8698)); arrondi(o.x + 0.6, o.y - 4.6, 5.0, 9.2, 1.2, l.c(0x98a6ba));
            rond(o.x + 1.0, o.y, 1.8, l.o(0x59606e)); trait_(o + vec2(1.0, 0.0), g, 1.2, l.o(0x59606e)); rond(g.x, g.y, 1.1, l.c(0xd8584c));
        }
        (Pose::Cuisine(plat), true) => {
            // La crêpe s'envole au coup de poignet, et retombe (presque toujours) dans la poêle.
            let q = (t * 0.85).fract();
            trait_(g, g + vec2(5.6, 0.4), 1.4, l.o(0x3a3448)); let o = g + vec2(10.4, 0.6);
            ovale(o.x, o.y + 0.7, 5.6, 1.7, l.o(0x2c2838)); ovale(o.x, o.y, 5.6, 1.4, l.o(0x59606e));
            let (h, a) = if (0.1..0.72).contains(&q) { let u = (q - 0.1) / 0.62; (17.0 * 4.0 * u * (1.0 - u), u * 6.2832) } else { (0.0, 0.0) };
            if plat == Plat::Poisson { for i in 1..m.friture.min(3) { let i = i as f32; avec(en(o.x + (i - 1.5) * 3.0, o.y - 0.4 - i * 0.7) * rot((i - 1.5) * 0.3) * ech(0.7, 0.56), || crate::repas::grille(&l.pres(0.4 * l.nuit))); } avec(en(o.x, o.y - 1.0 - h) * rot(a) * ech(0.8, 0.66), || crate::repas::grille(&l.pres(0.4 * l.nuit))); }
            else if plat != Plat::Rien { avec(en(o.x, o.y - 0.4 - h) * rot(a), || { ovale(0.0, 0.0, 4.4, 1.3, l.pres(0.4 * l.nuit).c(0xf4cc78)); ovale(-0.8, -0.3, 2.4, 0.5, l.pres(0.4 * l.nuit).c(0xd89a4c)); }); }
            for i in 0..3 { let q = (t * 0.7 + i as f32 / 3.0).fract(); rond(o.x - 2.0 + i as f32 * 2.0 + (q * 6.0).sin(), o.y - 3.0 - q * 9.0, 0.7 + q * 1.3, alpha(WHITE, 0.4 * (1.0 - q))); }
        }
        (Pose::Halteres, true) => {
            // Un manche à balai et deux seaux de pierres.
            let o = (g + mains[0]) * 0.5; ligne(o.x - 13.0, o.y, o.x + 13.0, o.y, 1.3, bois);
            for d in [-1.0, 1.0] { avec(en(o.x + d * 13.0, o.y), || { rond(0.0, 0.0, 4.2, l.o(0x6a6478)); rond(-0.6, -0.6, 3.6, l.c(0x9a94a8)); rond(-1.6, -1.6, 0.9, alpha(l.c(0xffffff), 0.6)); }); }
        }
        (Pose::Corde, true) => {
            let a = t * 7.4; let (p, q) = (mains[0], g); let m0 = (p + q) * 0.5;
            // Sous les pieds quand il saute, par-dessus la tête ensuite.
            let b = vec2(m0.x, m0.y + if a.sin() > 0.0 { 21.0 } else { 47.0 } * a.sin());
            let v: Vec<(Vec2, f32)> = (0..=18).map(|i| { let k = i as f32 / 18.0; let u = 1.0 - k; (p * u * u * u + (b + vec2(-11.0, 0.0)) * 3.0 * u * u * k + (b + vec2(11.0, 0.0)) * 3.0 * u * k * k + q * k * k * k, 0.7) }).collect();
            ruban(&v, alpha(l.c(0xe8604c), 0.9)); for h in [p, q] { trait_(h, h + vec2(0.0, 2.6), 1.4, l.c(0xf0cc7c)); }
        }
        (Pose::Lit, false) => crate::journal::journal(m, l),
        (Pose::Tricote, true) => {
            // L'écharpe a pris une certaine longueur.
            let o = (g + mains[0]) * 0.5; let sol = 0.0;
            for i in 0..7 { let y = o.y + 1.0 + i as f32 * 1.9; if y > sol + 0.6 { break; } rect(o.x - 1.6, y, 3.6, 2.0, l.c(if i % 2 == 0 { 0xd8584c } else { 0xfff3de })); }
            for i in 0..6 { rect(o.x + 1.0 + i as f32 * 2.0, sol - 1.0, 2.1, 1.5, l.c(if i % 2 == 0 { 0xfff3de } else { 0xd8584c })); }
            ligne(mains[0].x - 1.0, mains[0].y + 1.0, mains[0].x + 5.0, mains[0].y - 4.4, 0.5, l.c(0xc8d0dc)); ligne(g.x - 1.0, g.y - 3.8, g.x + 4.4, g.y + 1.0, 0.5, l.c(0xc8d0dc));
        }
        (Pose::Balaye, true) => crate::balai::balai(m, l),
        (Pose::Harmonica, true) => {
            let o = (g + mains[0]) * 0.5; arrondi(o.x - 2.2, o.y - 2.0, 4.6, 1.7, 0.6, l.c(0xc8d0dc)); arrondi(o.x - 2.2, o.y - 1.3, 4.6, 0.5, 0.2, l.o(0x8a94a4));
            for i in 0..3 { let q = (t * 0.55 + i as f32 / 3.0).fract(); let (x, y) = (o.x + 5.0 + q * 9.0, o.y - 5.0 - q * 11.0 + (q * 9.0 + i as f32).sin() * 1.4); let c = alpha(mix(l.o(0x34405c), hex(0xfffdf6), l.nuit), 0.9 * (1.0 - q)); avec(en(x, y) * rot(-0.3), || ovale(0.0, 0.0, 1.5, 1.1, c)); ligne(x + 1.2, y - 0.2, x + 1.2, y - 5.4, 0.55, c); if i == 1 { ligne(x + 1.2, y - 5.2, x + 3.4, y - 4.0, 0.9, c); } }
        }
        (Pose::Peigne, true) => { let o = mains[0]; trait_(o, o + vec2(0.8, -2.4), 1.0, bois); ovale(o.x + 1.2, o.y - 5.0, 2.3, 2.9, bois); ovale(o.x + 1.0, o.y - 5.0, 1.7, 2.3, l.c(0xbfe4f0)); avec(en(g.x - 0.6, g.y - 1.0) * rot(-0.5), || { rect(-2.6, -0.6, 5.0, 0.8, l.o(0x3a3448)); for i in 0..6 { rect(-2.5 + i as f32 * 0.8, 0.1, 0.35, 1.4, l.o(0x3a3448)); } }); }
        // L'ampoule, seulement quand il en change une. L'horloge et la radio se tournent à main nue.
        (Pose::Visse, true) if m.scene().is_some_and(|s| s.repare.is_some()) || m.heros.avant == Pose::Somnambule => avec(en(g.x + 1.4, g.y - 1.8), || { rond(0.0, 0.0, 2.1, hex(couleur(m))); rect(-1.0, 1.6, 2.0, 1.8, l.o(0x8a94a4)); }),
        (Pose::Bricole, true) => avec(en(g.x + 1.2, g.y - 0.4) * rot(0.5), || { arrondi(-0.8, -3.6, 1.6, 6.4, 0.5, l.c(0xe8604c)); trace("M-1.600 -3.400L-1.200 -6.400L0 -5L1.200 -6.400L1.600 -3.400Z", l.c(0xb4bcc8)); }),
        // La corde va de ses mains au sommet du phare, quand il le redresse. Ailleurs, il tire autre chose.
        (Pose::Tire, false) if crate::meche::attache(m).is_some() || m.scene().is_some_and(|s| s.repare == Some(Panne::Penche)) => { let h = crate::meche::attache(m).unwrap_or_else(|| crate::decor::pivot(m).transform_point2(vec2(PHARE_X, GALERIE_Y + 6.0))); let f = if m.heros.gauche { -1.0 } else { 1.0 }; let b = vec2((h.x - m.heros.x) / (f * ECH), (h.y - m.heros.y) / ECH); let o = mains[0]; courbe(o, (o + b) * 0.5 + vec2(0.0, 3.0), b, 0.8, 0.8, l.c(0xe8d0a0)); courbe(mains[1], mains[1] + vec2(-4.0, 6.0), mains[1] + vec2(-3.0, 12.0), 0.8, 0.8, l.c(0xe8d0a0)); }
        (Pose::Montre, true) => { arrondi(g.x - 2.4, g.y - 1.2, 1.4, 2.6, 0.4, l.o(0x59606e)); rond(g.x - 1.8, g.y - 0.2, 1.1, l.c(0xfff6e0)); }
        (Pose::Boit, true) if crate::cuisine::cafe_chic(m) => avec(en(g.x + 1.4, g.y - 0.8), || crate::cuisine::assiette_de_cafe(l, t)),
        (Pose::Boit, true) => avec(en(g.x + 0.8, g.y - 0.6), || { ovale(2.4, -1.2, 1.5, 1.5, l.o(0xd05c50)); ovale(2.4, -1.2, 0.7, 0.7, l.c(PEAU)); arrondi(-2.0, -3.4, 4.2, 4.4, 0.7, l.c(0xea6a5a)); ovale(0.1, -3.3, 2.0, 0.6, l.o(0x5c3830)); for i in 0..2 { let k = (t * 0.6 + i as f32 * 0.5).fract(); courbe(vec2(-0.5 + i as f32, -4.0 - k * 3.0), vec2(0.8, -5.6 - k * 3.0), vec2(0.0, -7.0 - k * 3.0), 0.5, 0.2, alpha(WHITE, 0.5 * (1.0 - k))); } }),
        (Pose::Parapluie, false) => {
            let c = g + vec2(-1.6, -21.0);
            ligne(g.x, g.y + 1.0, c.x, c.y, 0.8, l.o(0x59606e)); courbe(g + vec2(0.0, 1.0), g + vec2(0.4, 4.4), g + vec2(2.4, 2.2), 0.9, 0.9, bois);
            avec(en(c.x, c.y) * rot(-0.05 + (t * 2.0).sin() * 0.03), || {
                crate::visiteurs::toile(l, false);
            });
        }
        (Pose::Retourne, false) => {
            // D'abord il gonfle, puis il claque à l'envers.
            let c = mains[1] + vec2(6.0, -17.0);
            ligne(mains[0].x, mains[0].y + 1.0, c.x, c.y, 0.8, l.o(0x59606e));
            avec(en(c.x, c.y) * rot(0.5 + (t * 11.0).sin() * 0.12) * ech(1.0, 1.0 + (t * 23.0).sin() * 0.05) * en(0.0, if m.depuis > 0.5 { 8.0 } else { 0.0 }), || crate::visiteurs::toile(l, m.depuis > 0.5));
        }
        (Pose::Evente, true) => {
            avec(en(g.x + 0.6, g.y - 0.6) * rot(0.35 + (t * 9.0).sin() * 0.4), || { for i in 0..7 { let a = -2.5 + i as f32 * 0.31; let u = |a: f32| vec2(a.cos(), a.sin()) * 8.0; poly(&[vec2(0.0, 0.0), u(a), u(a + 0.31)], l.c(if i % 2 == 0 { 0xe8604c } else { 0xfff3de })); } rond(0.0, 0.0, 0.8, bois); });
            // Le seau cache ses pieds.
avec(en(10.4, 1.2) * ech(1.0 / ECH, 1.0 / ECH), || { crate::seau::trace_seau(l, true, false, t); for x in [-1.8, 1.4] { trait_(vec2(x, -14.0), vec2(x, -10.6), 3.2, l.c(PANT)); } ovale((t * 2.0).sin(), -10.2, 3.4, 0.5, alpha(WHITE, 0.6)); });
        }
        (Pose::Lettre | Pose::Sourit, true) if m.scene().is_some_and(|s| s.etapes.iter().any(|e| matches!(e, Etape::Pose(Pose::Lettre, _)))) => avec(en(g.x + 1.0, g.y - 2.6) * rot(-0.14), || { poly(&[vec2(-3.4, -4.4), vec2(3.8, -4.8), vec2(3.8, 4.2), vec2(-3.4, 4.6)], l.c(0xfff8e4)); for i in 0..4 { rect(-2.4, -3.0 + i as f32 * 1.4, 5.0 - (i % 2) as f32 * 1.4, 0.4, l.o(0x8a94b4)); } avec(en(2.0, 3.0) * ech(0.16, 0.16), || trace("M0 6C-9 0 -8 -6 -4 -6C-1.500 -6 0 -4 0 -3C0 -4 1.500 -6 4 -6C8 -6 9 0 0 6Z", l.c(0xe8604c))); }),
        (Pose::SousCasquette, true) if m.depuis < 0.9 => avec(en(g.x - 0.6, g.y - 1.0) * rot(0.3), || arrondi(-2.4, -1.4, 4.8, 2.8, 0.3, l.c(0xfff8e4))),
        (Pose::Ciseaux, true) => avec(en(g.x - 1.0, g.y - 0.6) * rot(-2.7), || { let o = 0.32 * (t * 12.0).sin().abs(); for s in [-1.0, 1.0] { avec(rot(s * o), || { trait_(vec2(-1.0, 0.0), vec2(5.4, 0.0), 0.8, l.c(0xc8d0dc)); rond(-2.2, s * 1.0, 1.1, l.c(0xe8604c)); rond(-2.2, s * 1.0, 0.5, l.c(PEAU)); }); } }),
        (Pose::Soude, true) => {
            let k = g + vec2(5.0, 2.0); trait_(g, k, 1.1, l.c(0xe8604c)); trait_(k, k + vec2(2.4, 1.0), 0.6, l.c(0xc8d0dc)); let o = k + vec2(2.8, 1.2); let vif = if (t * 0.9).fract() < 0.6 { 1.0 } else { 0.0 };
            lueur(o.x, o.y, 10.0, 10.0, hex(0xbfe4ff), 0.7 * vif); if vif > 0.0 { for i in 0..6 { let q = (t * 2.4 + i as f32 / 6.0).fract(); let a = -2.8 + hasard(i + (t * 2.4) as i32 * 7) * 2.4; rond(o.x + a.cos() * q * 9.0, o.y + a.sin() * q * 8.0 + q * q * 7.0, 0.7 * (1.0 - q), hex(0xffe48a)); } }
            for i in 0..3 { let q = (t * 0.6 + i as f32 / 3.0).fract(); rond(o.x + (q * 5.0 + i as f32).sin() * 1.6, o.y - 2.0 - q * 13.0, 0.7 + q * 1.8, alpha(l.c(0xffffff), 0.45 * (1.0 - q))); }
        }
        (Pose::Appelle, true) => {
            // Le micro est une boîte de conserve, au bout de son fil.
            let b = vec2((ep.x + 13.0).max(g.x + 6.0), ep.y + 6.0); courbe(g + vec2(0.0, 2.0), g + vec2(3.0, 12.0), b, 0.6, 0.6, l.o(0x59606e)); arrondi(g.x - 1.6, g.y - 2.8, 3.6, 4.4, 0.6, l.c(0xc8d0dc)); rect(g.x - 1.4, g.y - 1.4, 3.2, 1.6, l.c(0xe8604c)); ovale(g.x + 0.2, g.y - 2.8, 1.8, 0.6, l.o(0x59606e));
        }
        (Pose::BainPieds, true) => for i in 0..2 { let q = (t * 0.7 + i as f32 * 0.5).fract(); ovale(8.0, 7.6, 3.0 + q * 7.0, 0.7 + q * 1.4, alpha(l.c(0xffffff), 0.6 * (1.0 - q))); },
        (Pose::Transat, true) => avec(en(mains[1].x, mains[1].y) * rot(0.98), || {
            // Le cornet. La boule a sa vie à elle.
            trace("M-2 -2.600L2 -2.600L0 4.600Z", l.c(0xe8b060)); trace("M0.600 -2.600L2 -2.600L0 4.600Z", l.o(0xd09848));
            if !m.objets.contains_key(&Objet::Boule) && m.effet(Effet::Lunettes).is_some_and(|q| q < 9.0) { rond(0.0, -4.0, 2.8, l.c(0xf79ab0)); rond(-0.8, -4.9, 0.8, l.c(0xffd8e0)); }
        }),
        (Pose::Creuse, true) => {
            let (a, b) = (mains[0], g); let u = (b - a).normalize_or_zero(); let bout = b + u * 6.4; trait_(a - u * 3.4, bout, 1.2, bois);
            avec(en(bout.x, bout.y) * rot(u.y.atan2(u.x) - 1.5708), || { trace("M-2.600 -0.600L2.600 -0.600L2.200 4.600L0 6.200L-2.200 4.600Z", l.c(0xa8b4c4)); });
            for i in 0..9 { let q = (t * 0.8 + i as f32 / 9.0).fract(); rond(bout.x - 2.0 - q * (13.0 + hasard(i) * 10.0), bout.y + 2.0 - 58.0 * q * (1.0 - q) + 4.0 * q, 1.3 - q * 0.5, l.c([0x9c7450, 0xb08860, 0x7c5c44][i as usize % 3])); }
        }
        (Pose::Savonne, true) => avec(en(mains[1].x, mains[1].y) * rot(0.8), || { trait_(vec2(0.0, 0.0), vec2(0.0, -7.0), 1.2, bois); arrondi(-1.8, -11.0, 3.6, 4.6, 1.0, bois); for i in 0..3 { rect(1.6, -10.6 + i as f32 * 1.4, 1.6, 0.8, l.c(0xfff3de)); } }),
        (Pose::Pelle, true) => {
            let k = g + vec2(6.6, 7.4); trait_(mains[0] + vec2(-2.4, -2.0), k, 1.2, bois);
            avec(en(k.x + 1.0, k.y + 0.4) * rot(0.3), || arrondi(-1.6, -3.4, 4.6, 6.4, 1.0, l.o(0x8a94a4)));
            // Ce qu'il pousse devant lui.
            for (x, y, r) in [(5.0, 0.0, 4.0), (9.0, 1.0, 3.2), (6.6, -2.8, 2.8), (12.0, 2.0, 2.0)] { rond(k.x + x, (k.y + y).min(-r * 0.4) + (t * 9.0 + x).sin() * 0.3, r, l.c(if x > 8.0 { 0xeaf2fb } else { 0xfbfdff })); }
        }
        (Pose::Enneige, true) => { let c = l.c(0xfbfdff); for (x, y, r) in [(-3.0, -15.6, 3.0), (0.4, -17.2, 3.6), (3.8, -15.6, 3.0), (-4.6, 0.0, 2.6), (4.8, 0.2, 2.6)] { rond(ep.x + x, ep.y + y, r, c); } for i in 0..7 { rond(-12.0 + i as f32 * 4.0, -1.6 - (i as f32 * 0.52).sin() * 4.0, 4.2, c); } }
        (Pose::Longuevue, false) => { let o = ep + OEIL; avec(en(o.x, o.y) * rot(vise(t)), || longue_vue(l, k, t)); }
        _ => {}
    }
}
fn couleur(m: &Monde) -> u32 { if m.phare.panne == Some(Panne::Ampoule) { 0xf4efd8 } else { 0xfff0b0 } }
