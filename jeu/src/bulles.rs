//! Les bulles : ce qu'il pense, ce qu'on se dit, ce qu'on crie. Aucun texte à traduire : des pictogrammes et des onomatopées.
//! La forme dit le ton (un nuage pense, une pointe parle, des piques crient, les notes et les cœurs s'envolent),
//! et le contenu change à chaque fois, selon qui parle : voir `choix`.
use crate::decor::Vue;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use crate::visiteurs;
use macroquad::prelude::*;

/// Dessine un pictogramme centré en (0, 0), et renvoie sa demi-largeur.
fn largeur(i: Icone) -> f32 { match i { Icone::UneEtoile => 17.0, Icone::Juron => 16.0, Icone::Points => 7.5, Icone::Exclamation => 3.6, Icone::Question => 5.0, Icone::Telephone => 5.0, Icone::Larme => 5.0, _ => 8.0 } }
fn etoile5(x: f32, y: f32, r: f32, c: Color) { let v: Vec<Vec2> = (0..10).map(|k| { let a = k as f32 * 0.62832 - 1.5708; let r = if k % 2 == 0 { r } else { r * 0.46 }; vec2(x + a.cos() * r, y + a.sin() * r) }).collect(); forme(&v, c); }
pub fn dessin(i: Icone, t: f32) {
    let (n, r, j, b) = (hex(0x34405c), hex(0xe8604c), hex(0xffc840), hex(0x5c94cc));
    match i {
        Icone::Coeur => avec(ech(1.0 + (t * 6.0).sin() * 0.06, 1.0 + (t * 6.0).sin() * 0.06), || { trace("M0 6C-9 0 -8 -6 -4 -6C-1.500 -6 0 -4 0 -3C0 -4 1.500 -6 4 -6C8 -6 9 0 0 6Z", r); ovale(-3.6, -3.0, 1.4, 1.1, alpha(WHITE, 0.55)); }),
        Icone::Exclamation => { trace("M-2 -7C-2 -8.300 2 -8.300 2 -7L1.200 2L-1.200 2Z", r); rond(0.0, 5.0, 1.7, r); }
        Icone::Question => { ruban(&[(vec2(-3.4, -3.6), 2.2), (vec2(-2.4, -6.0), 2.2), (vec2(0.4, -6.8), 2.2), (vec2(3.0, -5.2), 2.2), (vec2(3.0, -2.6), 2.2), (vec2(0.4, -0.4), 2.2), (vec2(0.0, 2.0), 2.2)], b); rond(0.0, 5.4, 1.5, b); }
        Icone::Points => for k in 0..3 { let y = (t * 5.0 - k as f32 * 0.9).sin().max(0.0) * -1.6; rond(-5.0 + k as f32 * 5.0, y, 1.7, n); },
        Icone::Zzz => for (x, y, s) in [(-4.4, 2.6, 1.3), (1.0, -1.0, 1.0), (5.0, -4.4, 0.75)] { avec(en(x, y) * ech(s, s), || { ligne(-2.2, -2.4, 2.2, -2.4, 1.2, b); ligne(2.2, -2.4, -2.2, 2.4, 1.2, b); ligne(-2.2, 2.4, 2.2, 2.4, 1.2, b); }); },
        Icone::Note => { ligne(-3.0, 4.0, -3.0, -5.6, 1.1, n); ligne(5.0, 2.6, 5.0, -7.0, 1.1, n); ligne(-3.0, -5.4, 5.0, -6.8, 2.2, n); for (x, y) in [(-4.8, 4.2), (3.2, 2.8)] { avec(en(x, y) * rot(-0.3), || ovale(0.0, 0.0, 2.5, 1.8, n)); } }
        Icone::Idee => { lueur(0.0, -1.5, 11.0, 11.0, j, 0.5); trace("M-2.400 3C-2.600 1 -5 0 -5 -3C-5 -9 5 -9 5 -3C5 0 2.600 1 2.400 3Z", j); rect(-2.2, 3.6, 4.4, 1.2, n); rect(-1.7, 5.4, 3.4, 1.2, n); ligne(-1.4, 2.4, -1.4, -2.0, 0.6, hex(0xd8902c)); ligne(1.4, 2.4, 1.4, -2.0, 0.6, hex(0xd8902c)); }
        Icone::Bateau => { trace("M-7.500 2L7.500 2C6.500 5.500 4 6.500 3 6.500L-4 6.500C-5.500 6.500 -7 5 -7.500 2Z", r); ligne(-0.4, 2.0, -0.4, -8.0, 0.8, n); trace("M0.600 -7.500C5 -4 6 -1 6 1L0.600 1Z", b); trace("M-1.400 -5C-4 -2.500 -5 -0.500 -5.200 1L-1.400 1Z", hex(0x9cc8e8)); }
        Icone::Cafe => { trace("M-6 -2.500L3.500 -2.500L3 4.500C2.500 6.500 -5 6.500 -5.500 4.500Z", r); ovale(4.4, 0.8, 2.4, 2.4, r); ovale(4.4, 0.8, 1.1, 1.1, WHITE); for (k, x) in [-3.4, 0.0].into_iter().enumerate() { let s = (t * 3.0 + k as f32).sin() * 0.8; courbe(vec2(x, -4.0), vec2(x + s + 1.0, -5.8), vec2(x, -8.0), 0.9, 0.5, n); } }
        Icone::Soleil => { for k in 0..8 { let a = k as f32 * 0.785 + t * 0.4; ligne(a.cos() * 5.4, a.sin() * 5.4, a.cos() * 7.6, a.sin() * 7.6, 1.3, j); } rond(0.0, 0.0, 4.0, j); }
        Icone::Etoile => etoile5(0.0, 0.0, 7.6, j),
        Icone::UneEtoile => for k in 0..5 { etoile5(-13.2 + k as f32 * 6.6, 0.0, 3.5, if k == 0 { j } else { hex(0xd4d8e0) }); },
        Icone::Juron => {
            // Spirale, éclair, tête de mort, étoile : ça tremble de rage.
            let q = |i: f32| ((t * 31.0 + i * 2.0).sin() * 0.5, (t * 27.0 + i * 3.0).cos() * 0.5);
            let (x, y) = q(0.0); let v: Vec<(Vec2, f32)> = (0..=24).map(|k| { let u = k as f32 / 24.0; let a = u * 14.0; (vec2(-12.6 + x + a.cos() * u * 4.2, y + a.sin() * u * 4.2), 1.1) }).collect(); ruban(&v, n);
            let (x, y) = q(1.0); avec(en(-4.2 + x, y), || trace("M1.500 -6.500L-3 0.800L-0.200 0.800L-1.800 6.500L3.400 -1.400L0.600 -1.400L3 -6.500Z", j));
            let (x, y) = q(2.0); avec(en(4.4 + x, y), || { ovale(0.0, -1.2, 4.0, 3.8, n); arrondi(-2.2, 1.0, 4.4, 4.0, 0.8, n); for d in [-1.5, 1.5] { rond(d, -1.0, 1.1, WHITE); } for d in [-0.9, 0.9] { ligne(d, 3.0, d, 5.0, 0.5, WHITE); } });
            let (x, y) = q(3.0); etoile5(12.6 + x, y, 4.4, r);
        }
        Icone::Aie => mot("AÏE!", t, r, None, 1.0),
        Icone::Sous => { rond(0.0, 0.0, 6.4, hex(0xc88830)); rond(0.0, 0.0, 5.4, hex(0xffd45c)); rond(0.0, 0.0, 3.8, hex(0xf0b840)); eclat(-2.0, -2.0, 2.6, WHITE); }
        Icone::Clap => { arrondi(-7.4, -2.6, 14.8, 10.0, 1.0, n); for y in [1.6, 4.4] { ligne(-5.4, y, 5.4, y, 0.7, WHITE); } avec(en(-7.0, -3.4) * rot(-0.3 * (0.5 + 0.5 * (t * 5.0).sin())), || { arrondi(-0.4, -2.8, 14.8, 3.2, 0.6, n); for i in 0..4 { let x = 1.0 + i as f32 * 3.6; poly(&[vec2(x, -2.4), vec2(x + 1.7, -2.4), vec2(x + 0.7, 0.0), vec2(x - 1.0, 0.0)], WHITE); } }); }
        Icone::Larme => { trace("M0 -7C3 -2 5 0 5 2.500C5 8 -5 8 -5 2.500C-5 0 -3 -2 0 -7Z", b); ovale(-2.0, 2.6, 1.0, 1.7, alpha(WHITE, 0.6)); }
        Icone::Colere => for k in 0..4 { avec(rot(k as f32 * 1.5708 + 0.1), || courbe(vec2(1.6, -6.4), vec2(1.8, -1.8), vec2(6.4, -1.6), 1.9, 1.9, r)); },
        Icone::Telephone => { arrondi(-4.0, -7.0, 8.0, 14.0, 1.6, n); arrondi(-3.0, -5.2, 6.0, 9.4, 0.5, hex(0xa8dcf0)); rond(0.0, 5.6, 0.7, WHITE); }
        Icone::Radio => { ligne(3.0, -4.0, 6.0, -9.0, 0.9, n); rond(6.0, -9.0, 1.0, r); arrondi(-7.0, -4.4, 14.0, 10.0, 1.4, hex(0xb8704c)); rond(-2.6, 0.6, 3.2, n); rond(-2.6, 0.6, 2.4, hex(0xd8c8a0)); arrondi(1.8, -2.6, 4.0, 2.4, 0.4, j); rond(2.8, 2.6, 0.9, j); rond(5.0, 2.6, 0.9, j); }
        Icone::Planche => for (y, a) in [(-3.2, 0.1), (3.2, -0.08)] { avec(en(0.0, y) * rot(a), || { arrondi(-7.6, -2.0, 15.2, 4.0, 0.6, hex(0xd8a468)); ligne(-4.0, 0.0, 3.0, 0.2, 0.5, hex(0xb07c48)); for x in [-6.2, 6.2] { rond(x, 0.0, 0.6, n); } }); },
        Icone::Pinceau => avec(rot(0.7), || { arrondi(-1.1, -0.5, 2.2, 8.5, 1.0, hex(0xd8a468)); rect(-1.8, -2.4, 3.6, 2.4, hex(0xa8b4c4)); trace("M-1.900 -2.400L1.900 -2.400C2.400 -5 1 -7 0 -8.500C-1 -7 -2.400 -5 -1.900 -2.400Z", r); }),
        Icone::Brique => for (x, y) in [(-4.2, 3.0), (3.6, 3.0), (-0.3, -1.4), (-7.0, -1.4), (6.4f32, -1.4)] { let w = if x.abs() > 6.0 { 3.0 } else { 7.0 }; arrondi(x - w / 2.0, y - 1.8, w, 3.6, 0.6, hex(0xd87c58)); }
        Icone::Eponge => { arrondi(-6.5, -2.0, 13.0, 7.6, 2.4, j); for (x, y, r) in [(-3.6, 1.0, 1.1), (1.0, 2.6, 0.9), (3.8, 0.2, 1.0)] { rond(x, y, r, hex(0xe09a2c)); } for (x, y, r) in [(-4.0, -4.4, 2.4), (0.0, -5.4, 2.8), (3.8, -4.0, 2.0)] { rond(x, y, r, hex(0xbfe4f4)); rond(x - r * 0.3, y - r * 0.3, r * 0.3, WHITE); } }
        Icone::Phare => { trace("M-2.200 -4L2.200 -4L3.800 7.500L-3.800 7.500Z", hex(0xfff3de)); for (y, w) in [(-1.6, 2.6), (3.0, 3.2)] { rect(-w, y, w * 2.0, 2.2, r); } rect(-2.0, -6.6, 4.0, 2.6, j); trace("M-3 -6.400L0 -9.400L3 -6.400Z", r); for s in [-1.0, 1.0] { poly(&[vec2(s * 2.2, -5.6), vec2(s * 8.0, -8.0), vec2(s * 8.0, -3.0)], alpha(j, 0.65)); } ligne(-3.8, 7.5, 3.8, 7.5, 1.2, n); }
        Icone::Pizza => { trace("M-6.500 -4.500C-3 -7 3 -7 6.500 -4.500L5.800 -2.600L0.300 7.500L-5.800 -2.600Z", hex(0xffd060)); ruban(&[(vec2(-6.0, -4.2), 2.4), (vec2(-2.0, -5.7), 2.4), (vec2(2.0, -5.7), 2.4), (vec2(6.0, -4.2), 2.4)], hex(0xd08a4c)); for (x, y) in [(-2.0, -1.0), (2.2, -0.6), (0.2, 3.0)] { rond(x, y, 1.3, r); } }
        Icone::Poisson => { trace("M-8 0C-4.500 -5 1.500 -4.600 3.500 -0.700L7.600 -4L7 0.300L7.600 4.400L3.500 1.200C1.500 4.800 -4.500 5 -8 0Z", b); rond(-4.6, -1.0, 1.0, WHITE); rond(-4.7, -1.0, 0.5, n); }
        Icone::Botte => { trace("M-4 -7L1 -7L1 0C2 1.500 7 1 7 4.500L-4 4.500Z", hex(0xa8704c)); rect(-4.0, 4.0, 11.0, 2.0, n); arrondi(-4.6, -7.6, 6.2, 2.4, 0.8, hex(0xd8a878)); }
    }
}


// ---------------------------------------------------------------- Le ton et le contenu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ton {
    /// Une bulle à pointe.
    Dit,
    /// Un nuage, et deux petits ronds qui y mènent.
    Pense,
    /// Des piques, et ça tremble.
    Crie,
    /// Rose et ronde.
    Aime,
    /// Un nuage de nuit.
    Reve,
    /// Pas de bulle : cela s'échappe et monte.
    Envole,
    /// Pas de bulle : le bruit, écrit en grosses lettres.
    Bruit,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Signe {
    Ic(Icone), Mot(&'static str),
    Mouton, Scie, Lune, CoeurBrise, NuageNoir, Bombe, Volcan, Blase, Sablier, Frites, Engrenage, Loupe, Trophee, Couronne, PouceBas, PhareCasse, Planete, Rire,
    /// « Pas de mouette », et « pas de gardien ».
    SansMouette, SansGardien,
    /// Ce qui s'envole sans bulle.
    Coeurs, Notes, Zeds,
}
use Signe::*;

/// Ce qu'il y a dans la bulle : la même idée, dite autrement à chaque fois. `n` avance d'un à chaque bulle de cette sorte.
pub fn choix(qui: Option<Objet>, i: Icone, n: usize) -> (Ton, &'static [Signe]) {
    let mouette = qui == Some(Objet::Goeland); let lui = qui.is_none();
    let v: &'static [(Ton, &'static [Signe])] = match i {
        Icone::Juron if lui => &[
            (Ton::Crie, &[Ic(Icone::Juron)]), (Ton::Crie, &[Mot("GRRR!")]), (Ton::Crie, &[Bombe, Mot("!")]), (Ton::Dit, &[SansMouette]),
            (Ton::Crie, &[Volcan]), (Ton::Bruit, &[Mot("GNNN!")]), (Ton::Crie, &[PhareCasse, Mot("!!")]), (Ton::Pense, &[NuageNoir]),
        ],
        Icone::Juron if mouette => &[(Ton::Bruit, &[Mot("KRAAA!")]), (Ton::Crie, &[Ic(Icone::Juron)]), (Ton::Dit, &[SansGardien]), (Ton::Crie, &[Bombe, Mot("!")])],
        Icone::Juron => &[(Ton::Crie, &[Ic(Icone::Juron)]), (Ton::Crie, &[Volcan])],
        Icone::Colere if mouette => &[(Ton::Crie, &[Ic(Icone::Colere)]), (Ton::Bruit, &[Mot("KRAAA!")]), (Ton::Crie, &[Volcan])],
        Icone::Colere => &[(Ton::Crie, &[Ic(Icone::Colere)]), (Ton::Crie, &[Mot("GRRR!")])],
        Icone::Coeur if mouette => &[
            (Ton::Aime, &[Ic(Icone::Coeur)]), (Ton::Envole, &[Coeurs]), (Ton::Aime, &[Ic(Icone::Poisson), Ic(Icone::Coeur)]), (Ton::Pense, &[Frites, Ic(Icone::Coeur)]), (Ton::Bruit, &[Mot("HI HI")]),
        ],
        Icone::Coeur => &[(Ton::Envole, &[Coeurs]), (Ton::Aime, &[Ic(Icone::Coeur)])],
        // Elle se moque, le plus souvent.
        Icone::Note if mouette => &[(Ton::Envole, &[Notes]), (Ton::Bruit, &[Mot("HA HA!")]), (Ton::Dit, &[Rire]), (Ton::Dit, &[Ic(Icone::Note)]), (Ton::Bruit, &[Mot("KRA KRA")])],
        Icone::Note => &[(Ton::Envole, &[Notes]), (Ton::Dit, &[Ic(Icone::Note)])],
        Icone::Question if lui => &[(Ton::Pense, &[Ic(Icone::Question)]), (Ton::Pense, &[Loupe, Mot("?")]), (Ton::Bruit, &[Mot("HMM?")]), (Ton::Pense, &[Engrenage, Mot("?")]), (Ton::Pense, &[Mot("???")])],
        Icone::Question => &[(Ton::Dit, &[Ic(Icone::Question)]), (Ton::Dit, &[Mot("?!")]), (Ton::Dit, &[Blase, Mot("?")]), (Ton::Dit, &[Mot("???")])],
        Icone::Exclamation if mouette => &[(Ton::Crie, &[Mot("!!")]), (Ton::Bruit, &[Mot("KRAA!")]), (Ton::Crie, &[Ic(Icone::Exclamation)])],
        Icone::Exclamation => &[(Ton::Crie, &[Ic(Icone::Exclamation)]), (Ton::Crie, &[Mot("!!")]), (Ton::Bruit, &[Mot("OH!")])],
        Icone::Aie => &[(Ton::Crie, &[Mot("AÏE!")]), (Ton::Crie, &[Mot("OUILLE!")])],
        Icone::Points if lui => &[(Ton::Pense, &[Ic(Icone::Points)]), (Ton::Bruit, &[Mot("PFFF...")]), (Ton::Pense, &[Sablier]), (Ton::Pense, &[NuageNoir])],
        Icone::Points => &[(Ton::Dit, &[Blase]), (Ton::Dit, &[Ic(Icone::Points)]), (Ton::Dit, &[Sablier]), (Ton::Dit, &[Blase, Mot("...")])],
        Icone::Zzz => &[(Ton::Envole, &[Zeds]), (Ton::Reve, &[Mouton]), (Ton::Dit, &[Scie]), (Ton::Reve, &[Lune, Ic(Icone::Zzz)])],
        Icone::Larme => &[(Ton::Dit, &[CoeurBrise]), (Ton::Bruit, &[Mot("SNIF")]), (Ton::Dit, &[Ic(Icone::Larme)]), (Ton::Pense, &[NuageNoir])],
        Icone::Idee => &[(Ton::Pense, &[Ic(Icone::Idee)]), (Ton::Crie, &[Ic(Icone::Idee), Mot("!")]), (Ton::Pense, &[Engrenage, Ic(Icone::Idee)])],
        // À la radio, les étoiles sont de vraies étoiles.
        Icone::Etoile if qui == Some(Objet::Poste) => &[(Ton::Dit, &[Planete, Ic(Icone::Etoile)])],
        Icone::Etoile if mouette => &[(Ton::Dit, &[Ic(Icone::Etoile)]), (Ton::Dit, &[Couronne]), (Ton::Dit, &[Trophee])],
        Icone::Etoile => &[(Ton::Dit, &[Ic(Icone::Etoile)])],
        Icone::UneEtoile => &[(Ton::Dit, &[Ic(Icone::UneEtoile)]), (Ton::Dit, &[PouceBas])],
        Icone::Poisson if mouette => &[(Ton::Dit, &[Ic(Icone::Poisson)]), (Ton::Pense, &[Ic(Icone::Poisson), Mot("!")]), (Ton::Aime, &[Ic(Icone::Coeur), Ic(Icone::Poisson)])],
        Icone::Poisson => &[(Ton::Pense, &[Ic(Icone::Poisson)])], Icone::Botte => &[(Ton::Dit, &[Ic(Icone::Botte)])], Icone::Bateau => &[(Ton::Dit, &[Ic(Icone::Bateau)])],
        Icone::Cafe => &[(Ton::Dit, &[Ic(Icone::Cafe)])], Icone::Planche => &[(Ton::Pense, &[Ic(Icone::Planche)])], Icone::Pinceau => &[(Ton::Pense, &[Ic(Icone::Pinceau)])],
        Icone::Soleil => &[(Ton::Pense, &[Ic(Icone::Soleil)])], Icone::Brique => &[(Ton::Pense, &[Ic(Icone::Brique)])], Icone::Eponge => &[(Ton::Pense, &[Ic(Icone::Eponge)])],
        Icone::Phare => &[(Ton::Dit, &[Ic(Icone::Phare)])], Icone::Pizza => &[(Ton::Dit, &[Ic(Icone::Pizza)])], Icone::Telephone => &[(Ton::Dit, &[Ic(Icone::Telephone)])],
        Icone::Radio => &[(Ton::Pense, &[Ic(Icone::Radio)])], Icone::Clap => &[(Ton::Crie, &[Ic(Icone::Clap)])], Icone::Sous => &[(Ton::Dit, &[Ic(Icone::Sous), Mot("?")])],
    };
    let (t, s) = v[n % v.len()];
    // Le gardien ne parle à personne : une bulle calme est une pensée.
    (if lui && t == Ton::Dit { Ton::Pense } else { t }, s)
}

// ---------------------------------------------------------------- Les lettres et les signes.
/// Les traits d'une lettre, dans une case de 3,6 sur 6 centrée en (0, 0).
fn lettre(c: char) -> (f32, &'static [&'static [(f32, f32)]]) {
    match c {
        'A' => (4.5, &[&[(-1.8, 3.0), (0.0, -3.0), (1.8, 3.0)], &[(-1.1, 1.1), (1.1, 1.1)]]),
        'B' => (4.5, &[&[(-1.5, 3.0), (-1.5, -3.0), (0.6, -3.0), (1.4, -1.7), (0.6, -0.2), (-1.5, -0.1)], &[(0.6, -0.2), (1.8, 1.3), (0.8, 3.0), (-1.5, 3.0)]]),
        'E' => (4.0, &[&[(1.6, -3.0), (-1.4, -3.0), (-1.4, 3.0), (1.6, 3.0)], &[(-1.4, 0.0), (1.0, 0.0)]]),
        'Ï' => (3.4, &[&[(0.0, -1.6), (0.0, 3.0)], &[(-1.1, -3.4), (-1.1, -3.3)], &[(1.1, -3.4), (1.1, -3.3)]]),
        'L' => (3.8, &[&[(-1.3, -3.0), (-1.3, 3.0), (1.5, 3.0)]]),
        'U' => (4.5, &[&[(-1.6, -3.0), (-1.6, 1.4), (-0.8, 2.8), (0.8, 2.8), (1.6, 1.4), (1.6, -3.0)]]),
        'F' => (4.0, &[&[(1.6, -3.0), (-1.4, -3.0), (-1.4, 3.0)], &[(-1.4, 0.0), (1.0, 0.0)]]),
        'G' => (4.6, &[&[(1.6, -2.0), (0.2, -3.0), (-1.4, -1.9), (-1.7, 0.6), (-0.7, 2.8), (1.0, 2.8), (1.7, 1.6), (1.7, 0.4), (0.4, 0.4)]]),
        'H' => (4.5, &[&[(-1.6, -3.0), (-1.6, 3.0)], &[(1.6, -3.0), (1.6, 3.0)], &[(-1.6, 0.0), (1.6, 0.0)]]),
        'I' => (2.4, &[&[(0.0, -3.0), (0.0, 3.0)]]),
        'K' => (4.4, &[&[(-1.5, -3.0), (-1.5, 3.0)], &[(1.6, -3.0), (-1.4, 0.3), (1.7, 3.0)]]),
        'M' => (5.4, &[&[(-2.1, 3.0), (-1.8, -3.0), (0.0, 0.8), (1.8, -3.0), (2.1, 3.0)]]),
        'N' => (4.6, &[&[(-1.6, 3.0), (-1.6, -3.0), (1.6, 3.0), (1.6, -3.0)]]),
        'O' => (4.8, &[&[(0.0, -3.0), (-1.6, -1.9), (-1.9, 0.4), (-1.0, 2.6), (0.6, 2.9), (1.8, 1.4), (1.7, -1.2), (0.0, -3.0)]]),
        'P' => (4.3, &[&[(-1.4, 3.0), (-1.4, -3.0), (0.8, -3.0), (1.7, -1.5), (0.8, 0.1), (-1.4, 0.2)]]),
        'R' => (4.4, &[&[(-1.5, 3.0), (-1.5, -3.0), (0.8, -3.0), (1.6, -1.6), (0.8, 0.0), (-1.5, 0.1)], &[(0.0, 0.1), (1.7, 3.0)]]),
        'S' => (4.3, &[&[(1.5, -2.3), (0.2, -3.0), (-1.3, -2.2), (-1.0, -0.7), (1.1, 0.6), (1.4, 2.0), (0.1, 3.0), (-1.6, 2.3)]]),
        '!' => (2.8, &[&[(0.0, -3.2), (0.0, 0.8)], &[(0.0, 2.9), (0.0, 3.0)]]),
        '?' => (4.4, &[&[(-1.6, -1.8), (-0.8, -3.0), (0.8, -3.0), (1.6, -1.8), (0.9, -0.5), (0.0, 0.2), (0.0, 1.0)], &[(0.0, 2.9), (0.0, 3.0)]]),
        '.' => (2.2, &[&[(0.0, 2.9), (0.0, 3.0)]]),
        _ => (2.2, &[]),
    }
}
/// Un bruit : chaque lettre a son penchant, et elles dansent. `fond` les cerne, quand il n'y a pas de bulle derrière.
fn mot(s: &str, t: f32, c: Color, fond: Option<Color>, agite: f32) {
    let l: f32 = s.chars().map(|c| lettre(c).0).sum();
    for passe in 0..2 {
        let (e, c) = match (passe, fond) { (0, Some(f)) => (3.4, f), (0, None) => continue, _ => (1.5, c) };
        let mut x = -l / 2.0;
        for (i, k) in s.chars().enumerate() {
            let (a, traits) = lettre(k); let q = i as f32;
            avec(en(x + a / 2.0, (t * 9.0 + q * 1.3).sin() * 0.7 * agite) * rot((hasard(i as i32 * 7 + 3) - 0.5) * 0.3 + (t * 13.0 + q).sin() * 0.05 * agite), || for p in traits {
                for w in p.windows(2) { ligne(w[0].0, w[0].1, w[1].0, w[1].1, e, c); }
                for (x, y) in *p { rond(*x, *y, e / 2.0, c); }
            });
            x += a;
        }
    }
}
/// « ! » et « ? » se lisent de loin : ils sont plus gros que les mots.
fn gros(m: &str) -> f32 { if m.starts_with(['!', '?']) { 1.5 } else { 1.0 } }
fn demi(s: Signe) -> f32 {
    match s {
        Ic(i) => largeur(i), Mot(m) => m.chars().map(|c| lettre(c).0).sum::<f32>() / 2.0 * gros(m),
        Rire | PhareCasse => 8.0, Lune | Sablier | Loupe => 5.5, Blase => 8.0, Mouton | Scie => 9.0, SansMouette | SansGardien => 8.4, _ => 7.4,
    }
}
/// Le contour d'une roue dentée.
fn roue(x: f32, y: f32, r: f32, a: f32, c: Color) { let v: Vec<Vec2> = (0..32).map(|k| { let u = a + k as f32 * std::f32::consts::TAU / 32.0; let r = if k % 4 < 2 { r } else { r * 0.76 }; vec2(x + u.cos() * r, y + u.sin() * r) }).collect(); forme(&v, c); }
fn tete_mouette(rit: bool) {
    let n = hex(0x34405c); rond(-0.6, 0.0, 5.7, n); rond(-0.6, 0.0, 4.9, hex(0xb8c6dc)); rond(-0.9, -0.5, 4.2, WHITE);
    if rit { trace("M2.600 -1.400L8 -4L4.200 0.200Z", hex(0xffb03c)); trace("M3.200 0.600L7.600 3.600L2 2.800Z", hex(0xf0902c)); courbe(vec2(-1.8, -0.6), vec2(-0.4, -2.6), vec2(1.2, -0.6), 0.9, 0.9, n); }
    else { trace("M3 -1.600L8.400 0.600L3 2Z", hex(0xffb03c)); rond(0.6, -1.0, 0.9, n); }
}
fn interdit() { let v: Vec<(Vec2, f32)> = (0..=28).map(|k| { let a = k as f32 * std::f32::consts::TAU / 28.0; (vec2(a.cos() * 7.4, a.sin() * 7.4), 1.5) }).collect(); let r = hex(0xe04c40); ruban(&v, r); ligne(-5.2, -5.2, 5.2, 5.2, 1.5, r); }
fn signe(s: Signe, t: f32, ton: Ton) {
    let (n, r, j, b) = (hex(0x34405c), hex(0xe8604c), hex(0xffc840), hex(0x5c94cc));
    match s {
        Ic(i) => dessin(i, t),
        Mot(m) => { let c = if ton == Ton::Crie { hex(0xc83c30) } else if m.starts_with('?') { b } else { n }; avec(ech(gros(m), gros(m)), || mot(m, t, c, None, if ton == Ton::Crie { 1.0 } else { 0.4 })); }
        // Il saute la barrière, encore et encore.
        Mouton => {
            let q = (t * 0.8).fract(); let (x, y) = (-7.0 + q * 14.0, 1.4 - (q * 3.1416).sin() * 5.6);
            for x in [-1.6, 1.6] { ligne(x, 0.6, x, 6.4, 1.0, hex(0xc89868)); } for y in [2.0, 4.4] { ligne(-3.2, y, 3.2, y, 0.9, hex(0xe0b080)); }
            avec(en(x, y) * rot((q - 0.5) * 0.7) * ech(0.9, 0.9), || { for x in [-1.8, 1.6] { ligne(x, 1.6, x - 0.6, 4.4, 0.8, hex(0x8c94b0)); } for (x, y, r) in [(-2.6, 0.0, 2.2), (0.0, -1.2, 2.6), (2.2, 0.2, 2.1), (-0.4, 1.0, 2.3)] { rond(x, y, r, hex(0xfffaf0)); } ovale(4.2, -1.2, 1.7, 1.4, hex(0x5c6484)); rond(4.6, -1.5, 0.35, WHITE); });
        }
        // Il scie du bois.
        Scie => { arrondi(-8.0, 0.4, 16.0, 5.6, 2.6, hex(0xb8804c)); ovale(7.0, 3.2, 1.8, 2.8, hex(0xf0c890)); ovale(7.0, 3.2, 0.9, 1.5, hex(0xc89458)); let q = (t * 7.0).sin() * 2.4; avec(en(q - 1.0, -1.6) * rot(-0.14), || { let mut v = vec![vec2(-6.6, -2.4), vec2(5.0, -1.0)]; for i in 0..12 { v.push(vec2(5.0 - i as f32, if i % 2 == 0 { 2.0 } else { 1.0 })); } v.push(vec2(-6.6, 1.6)); forme(&v, hex(0xa8b4c8)); arrondi(-9.6, -3.6, 4.0, 5.6, 1.2, r); }); for i in 0..3 { let q = (t * 2.0 + i as f32 / 3.0).fract(); rond(-1.0 + i as f32 * 1.4, 1.0 + q * 6.0, 0.5, hex(0xe8c088)); } }
        Lune => { trace("M2.600 -6.200C-7 -6 -7 6 2.600 6.200C-1.800 3 -1.800 -3 2.600 -6.200Z", hex(0xffe49a)); eclat(3.0, -1.4, 1.8 + (t * 4.0).sin() * 0.4, hex(0xfff6d0)); }
        CoeurBrise => { let q = 0.6 + (t * 5.0).sin().max(0.0) * 0.5; avec(en(-q, 0.0) * rot(-0.1 * q), || trace("M0 -3C-0.800 -5.200 -2.600 -6 -4 -6C-8.400 -6 -9 0 0 6L-1.600 3L0.900 0.700L-1.300 -1Z", r)); avec(en(q, 0.0) * rot(0.1 * q), || trace("M0 -3C0.800 -5.200 2.600 -6 4 -6C8.400 -6 9 0 0 6L-1.600 3L0.900 0.700L-1.300 -1Z", hex(0xd04c40))); }
        NuageNoir => { for i in 0..4 { let q = (t * 1.6 + i as f32 * 0.27).fract(); let x = -4.4 + i as f32 * 2.9; ligne(x, 1.6 + q * 4.6, x - 0.5, 3.4 + q * 4.6, 0.9, alpha(b, 1.0 - q * 0.6)); } for (x, y, r) in [(-4.0, -0.8, 2.9), (0.0, -3.0, 3.8), (4.0, -1.0, 3.1), (0.0, 0.2, 3.0)] { rond(x, y, r, hex(0x6a7490)); } if (t * 1.3).fract() < 0.35 { trace("M1.500 1L-1.400 4.600L0.400 4.600L-0.800 7.600L3 3.600L1.200 3.600L2.600 1Z", j); } }
        Bombe => { rond(-0.8, 1.6, 5.2, n); rond(-2.6, -0.4, 1.3, alpha(WHITE, 0.6)); avec(en(2.8, -2.6) * rot(0.7), || arrondi(-1.6, -1.6, 3.2, 2.4, 0.4, hex(0x5c6888))); courbe(vec2(3.4, -3.6), vec2(4.8, -6.6), vec2(6.6, -5.2), 0.9, 0.7, hex(0xc89458)); eclat(6.8, -5.2, 2.6 + (t * 23.0).sin() * 0.8, j); rond(6.8, -5.2, 0.9, r); }
        Volcan => { for i in 0..5 { let q = (t * 1.5 + i as f32 / 5.0).fract(); let d = (hasard(i * 5) - 0.5) * 2.0; rond(d * 6.4 * q, -2.0 - (q * 3.1416).sin() * 5.6, 1.4 * (1.0 - q * 0.5), if i % 2 == 0 { r } else { hex(0xff9c3c) }); } trace("M-7.400 7L-2.400 -2L2.400 -2L7.400 7Z", hex(0x8a5c54)); trace("M-2.600 -2L2.600 -2L3.800 0.400C3 1.200 2.600 3 1.600 2.600C0.800 2 0.600 4.600 -0.400 4.600C-1.400 4.400 -1 1.400 -2 1.800C-3 2 -3.400 1 -3.600 0Z", r); }
        // Deux yeux à moitié fermés, qui regardent ailleurs.
        Blase => for d in [-3.7, 3.7] { ovale(d, 0.4, 3.5, 3.7, n); ovale(d, 0.4, 2.8, 3.0, WHITE); rond(d + (t * 1.7).sin().clamp(-0.5, 0.5) * 2.4, 1.4, 1.2, n); arrondi(d - 3.6, -4.2, 7.2, 4.2, 1.0, if ton == Ton::Pense { hex(0xf0c4a4) } else { hex(0xb4c0d6) }); ligne(d - 3.6, 0.0, d + 3.6, 0.0, 1.0, n); },
        Sablier => avec(rot({ let q = (t * 0.55).fract(); lisse((q - 0.75) / 0.25) * 3.1416 }), || { let q = ((t * 0.55).fract() / 0.75).min(1.0); trace("M-3.800 -6L3.800 -6C3.800 -2.600 0.700 -1.400 0.700 0C0.700 1.400 3.800 2.600 3.800 6L-3.800 6C-3.800 2.600 -0.700 1.400 -0.700 0C-0.700 -1.400 -3.800 -2.600 -3.800 -6Z", hex(0xcfe6f2)); let h = 4.0 * (1.0 - q); poly(&[vec2(-h * 0.7, -1.2 - h), vec2(h * 0.7, -1.2 - h), vec2(0.0, -0.8)], j); if q < 1.0 { ligne(0.0, -1.0, 0.0, 5.0, 0.5, j); } let h = 4.0 * q; poly(&[vec2(-3.2 * q.sqrt(), 5.6), vec2(3.2 * q.sqrt(), 5.6), vec2(0.0, 5.6 - h)], j); for y in [-6.4, 6.4] { arrondi(-4.8, y - 0.9, 9.6, 1.8, 0.7, hex(0xb8704c)); } }),
        Frites => { for (x, h, a) in [(-3.4, 4.6, -0.2), (-1.7, 6.6, -0.08), (0.0, 5.4, 0.02), (1.7, 7.0, 0.09), (3.4, 5.0, 0.2f32)] { avec(en(x, 0.6) * rot(a), || arrondi(-0.8, -h, 1.6, h + 1.0, 0.3, j)); } trace("M-5 -1.400C-2 1 2 1 5 -1.400L3.800 7L-3.800 7Z", r); trace("M-1.700 0.300L-1.300 7L1.300 7L1.700 0.300Z", hex(0xfff3de)); }
        Engrenage => { roue(-2.0, 1.4, 5.0, t * 1.6, n); rond(-2.0, 1.4, 1.7, hex(0xfffdf6)); roue(4.4, -3.4, 3.4, -t * 2.35 + 0.2, hex(0xf09a3c)); rond(4.4, -3.4, 1.1, hex(0xfffdf6)); }
        Loupe => avec(en((t * 3.0).sin() * 1.2, (t * 3.0).cos() * 0.8), || { ligne(1.8, 1.8, 5.4, 5.8, 2.2, hex(0xb8704c)); rond(-1.2, -1.4, 4.7, n); rond(-1.2, -1.4, 3.5, hex(0xbfe4f4)); ovale(-2.4, -2.8, 1.2, 0.8, WHITE); }),
        Trophee => { for d in [-1.0, 1.0] { courbe(vec2(d * 3.4, -5.0), vec2(d * 8.4, -4.6), vec2(d * 2.6, 0.6), 1.2, 1.2, hex(0xe8a82c)); } trace("M-4.200 -6.400L4.200 -6.400C4.200 -1 2.600 1.800 0 2.200C-2.600 1.800 -4.200 -1 -4.200 -6.400Z", j); rect(-0.8, 2.0, 1.6, 2.4, hex(0xe8a82c)); arrondi(-3.4, 4.2, 6.8, 2.6, 0.6, hex(0x8a5c44)); etoile5(0.0, -3.0, 2.0, WHITE); }
        Couronne => { trace("M-6.600 -3.600L-3.200 0.200L0 -5.600L3.200 0.200L6.600 -3.600L5.400 5L-5.400 5Z", j); rect(-5.4, 3.4, 10.8, 1.8, hex(0xe8a82c)); for (x, y, c) in [(-6.6, -4.2, r), (0.0, -6.2, b), (6.6, -4.2, r)] { rond(x, y, 1.1, c); } eclat(-2.6 + (t * 1.4).fract() * 6.0, 0.6, 1.5, WHITE); }
        PouceBas => avec(en(0.0, (t * 7.0).sin().max(0.0) * 0.9), || { let p = hex(0xf4c4a0); trace("M-0.800 0L2.800 0L2.400 5.600C2 7.200 0 7 0 5.400Z", p); arrondi(-1.4, -5.0, 6.6, 6.0, 1.8, p); for y in [-3.2, -1.6] { ligne(2.4, y, 5.0, y, 0.5, hex(0xd8986c)); } arrondi(-6.0, -5.2, 4.4, 6.0, 0.8, b); }),
        PhareCasse => { let q = (t * 8.0).sin() * 0.05; let f = hex(0xf0d8b0); trace("M-3.400 0.600L-1.200 1.800L0.600 0.200L3 1.400L4 7.400L-4.400 7.400Z", f); rect(-3.9, 4.0, 7.5, 1.9, r); avec(en(2.6, -1.0) * rot(0.65 + q), || { trace("M-2 -4L2 -4L2.900 1L1.200 0L-0.600 1.400L-2.700 0.400Z", f); rect(-2.4, -2.2, 4.8, 1.7, r); rect(-1.6, -6.0, 3.2, 2.2, n); trace("M-2.400 -5.800L0 -8.200L2.400 -5.800Z", r); }); for (x, y) in [(-4.4, -1.4), (-3.0, -4.0), (6.6, 3.0)] { rect(x, y + (t * 9.0 + x).sin() * 0.4, 1.4, 1.2, f); } ligne(-5.0, 7.4, 5.0, 7.4, 1.1, n); }
        Planete => { rond(0.0, 0.0, 4.4, hex(0xb48ce0)); ovale(-1.0, -1.4, 2.4, 1.2, alpha(WHITE, 0.4)); avec(rot(-0.35), || ruban(&(0..=14).map(|k| { let a = k as f32 * 3.1416 / 14.0; (vec2(a.cos() * 7.4, a.sin() * 2.0), 1.1) }).collect::<Vec<_>>(), j)); }
        Rire => avec(en(0.0, (t * 14.0).sin().abs() * -1.2) * rot(-0.2 + (t * 7.0).sin() * 0.08), || { tete_mouette(true); for i in 0..2 { let q = (t * 1.8 + i as f32 * 0.5).fract(); rond(-3.4 - q * 4.0, -2.0 - (q * 3.1416).sin() * 2.4, 0.9 * (1.0 - q * 0.5), b); } }),
        SansMouette => { interdit(); avec(ech(0.9, 0.9) * en(-0.6, 0.0), || tete_mouette(false)); }
        SansGardien => { interdit(); rond(0.0, 0.8, 4.6, hex(0xf4c4a0)); trace("M-4.900 -0.800C-5 -6.400 5 -6.400 4.900 -0.800Z", WHITE); trace("M-5.200 -1.600L6.800 -1.600L6.400 0L-5.200 0Z", n); trace("M0 1.600C-2.600 0.800 -4.600 2.600 -5 4.400C-3 5 -1 4.400 0 3.200C1 4.400 3 5 5 4.400C4.600 2.600 2.600 0.800 0 1.600Z", hex(0x7c5440)); for x in [-1.9, 1.9] { rond(x, 0.8, 0.6, n); } }
        Coeurs | Notes | Zeds => {}
    }
}
/// Un cœur, une note ou un Z qui monte. Le liseré le détache du ciel, de jour comme de nuit.
fn volant(s: Signe, k: usize) {
    let f = hex(0xfffdf6); let n = hex(0x34405c);
    match s {
        Coeurs => { const C: &str = "M0 6C-9 0 -8 -6 -4 -6C-1.500 -6 0 -4 0 -3C0 -4 1.500 -6 4 -6C8 -6 9 0 0 6Z"; avec(ech(1.28, 1.28), || trace(C, f)); trace(C, hex([0xe8604c, 0xf4849c][k % 2])); ovale(-3.6, -3.0, 1.4, 1.1, alpha(WHITE, 0.6)); }
        Notes => for (e, c) in [(2.6, f), (0.0, [n, hex(0xd8543c), hex(0x3c78b8)][k % 3])] {
            if k % 2 == 0 { ligne(-3.0, 4.0, -3.0, -5.6, 1.3 + e, c); ligne(5.0, 2.6, 5.0, -7.0, 1.3 + e, c); ligne(-3.6, -5.3, 5.6, -6.8, 2.4 + e, c); for (x, y) in [(-4.8, 4.2), (3.2, 2.8)] { avec(en(x, y) * rot(-0.3), || ovale(0.0, 0.0, 2.6 + e / 2.0, 1.9 + e / 2.0, c)); } }
            else { ligne(1.6, 3.4, 1.6, -7.0, 1.3 + e, c); courbe(vec2(1.6, -6.8), vec2(5.4, -4.6), vec2(4.6, -0.8), 2.0 + e, 0.8 + e, c); avec(en(-0.4, 4.0) * rot(-0.3), || ovale(0.0, 0.0, 2.8 + e / 2.0, 2.0 + e / 2.0, c)); }
        },
        _ => for (e, c) in [(2.8, n), (0.0, hex(0xd4e6ff))] { for w in [[(-3.4, -3.8), (3.4, -3.8)], [(3.4, -3.8), (-3.4, 3.8)], [(-3.4, 3.8), (3.4, 3.8)]] { ligne(w[0].0, w[0].1, w[1].0, w[1].1, 1.8 + e, c); for (x, y) in w { rond(x, y, 0.9 + e / 2.0, c); } } },
    }
}

// ---------------------------------------------------------------- La bulle.
/// Un pictogramme est dessiné dans une case de 16 : dans la bulle, il est un peu réduit.
const TAILLE: f32 = 0.78;
const ECART: f32 = 2.4;
fn demi_large(s: &[Signe]) -> f32 { (s.iter().map(|s| demi(*s)).sum::<f32>() + (s.len() as f32 - 1.0) * ECART / 2.0) * TAILLE }

/// `b` : la bouche. `k` : depuis combien de temps, et `reste` : pour combien de temps encore.
fn dessiner(v: &Vue, ton: Ton, s: &[Signe], b: Vec2, cote: f32, t: f32, k: f32, reste: f32) {
    // Elle arrive avec un petit rebond, et repart d'un coup.
    let e = if k < 0.26 { let u = k / 0.26; lisse(u) * (1.0 + (u * 3.1416).sin() * 0.22) } else { 1.0 } * lisse(reste / 0.12);
    if e <= 0.01 { return; }
    if ton == Ton::Envole {
        for i in 0..6 {
            let u = (k - i as f32 * 0.3) / 1.4; if !(0.0..1.0).contains(&u) { continue; }
            let g = lisse(u / 0.2) * lisse((1.0 - u) / 0.3) * lisse(reste / 0.12) * (0.46 + 0.18 * hasard(i * 3 + 1));
            let (x, y) = ((b.x + cote * (3.0 + u * 7.0) + (if i % 2 == 0 { -1.0 } else { 1.0 }) * (2.0 + u * 5.0) + (u * 6.0 + i as f32 * 2.1).sin() * 1.6).clamp(v.x0 + 6.0, v.x1 - 6.0), (b.y - 3.0 - u * 23.0).max(v.y0 + 6.0));
            avec(en(x, y) * rot((u * 5.0 + i as f32).sin() * 0.25) * ech(g, g), || volant(s[0], i as usize));
        }
        return;
    }
    let encre = hex(0x34405c); let large = demi_large(s);
    if ton == Ton::Bruit {
        let Mot(m) = s[0] else { return }; let fort = m.ends_with('!') as i32 as f32; let mou = m.ends_with('.') || m == "SNIF";
        let c = if m.starts_with('G') || m.starts_with("KRAA") { hex(0xffa050) } else if mou { hex(0xc4d8ec) } else { hex(0xffd860) };
        let g = (0.95 + 0.12 * fort) * e * (1.0 + if mou { 0.0 } else { (t * 11.0).sin() * 0.03 }); let w = large / TAILLE * 1.1;
        let (x, y) = ((b.x + cote * (w * 0.6 + 2.0)).clamp(v.x0 + w + 3.0, v.x1 - w - 3.0), (b.y - 7.0 - if mou { k * 2.0 } else { 0.0 }).max(v.y0 + 8.0));
        avec(en(x, y) * rot(-0.12 * cote) * ech(g, g), || mot(m, t, c, Some(encre), if mou { 0.3 } else { 1.0 }));
        return;
    }
    let (w, h) = (large + if ton == Ton::Crie { 5.0 } else { 3.6 }, 8.6);
    let haut = if ton == Ton::Pense || ton == Ton::Reve { 5.4 } else { 4.4 };
    // La bulle reste toujours dans l'écran.
    let x = (b.x + cote * (w * 0.62 + 4.0)).clamp(v.x0 + w + 4.0, v.x1 - w - 4.0);
    let y = (b.y - h - haut).max(v.y0 + h + 4.0) + (t * 2.2).sin() * 0.4;
    let (fond, bord) = match ton { Ton::Crie => (hex(0xffe99a), hex(0xc83c30)), Ton::Aime => (hex(0xffe6ea), hex(0xc85870)), Ton::Reve => (hex(0x34447c), hex(0x9cb4e8)), Ton::Pense => (hex(0xf4f9ff), encre), _ => (hex(0xfffdf6), encre) };
    let pied = vec2(x - cote * w * 0.42, y + h * 0.7);
    let contour = |g: f32, c: Color| match ton {
        Ton::Pense | Ton::Reve => {
            let n = (7.0 + w * 0.34) as i32;
            ovale(x, y, w - 1.6 + g, h - 1.4 + g, c);
            for i in 0..n { let a = i as f32 * std::f32::consts::TAU / n as f32 + 0.3; rond(x + a.cos() * (w - 3.0), y + a.sin() * (h - 3.4), 4.2 + (i as f32 * 1.9 + t * 1.8).sin() * 0.35 + g, c); }
            let d = vec2(x - cote * w * 0.5, y + h) - b; rond(b.x + d.x * 0.66, b.y + d.y * 0.7 + 1.0, 1.7 + g, c); rond(b.x + d.x * 0.25, b.y + d.y * 0.3 + 1.0, 1.0 + g, c);
        }
        Ton::Crie => {
            // Les piques changent dix fois par seconde. La plus longue montre qui crie.
            let n = 11 + (w * 0.35) as i32; let z = (t * 10.0) as i32;
            let p: Vec<Vec2> = (0..n * 2).map(|i| { let a = i as f32 * std::f32::consts::PI / n as f32; let r = if i % 2 == 0 { 1.24 + 0.16 * hasard(i * 13 + z) } else { 0.96 }; vec2(x + a.cos() * (w * r + g), y + a.sin() * (h * r + g)) }).collect();
            forme(&p, c); let n = vec2(2.4 + g, 0.0); let d = (b - pied).normalize_or_zero(); poly(&[pied - n, pied + n, b + d * g], c);
        }
        _ => {
            arrondi(x - w - g, y - h + 0.6 - g, (w + g) * 2.0, (h - 0.6 + g) * 2.0, 7.4 + g, c);
            let n = vec2(2.6 + g, 0.0); let d = (b - pied).normalize_or_zero(); let q = pied + (b - pied) * 0.55 + vec2(cote * 1.4, 0.0);
            forme(&[pied - n, pied + n, q + vec2(1.2 + g, 0.0), b + d * g * 1.6, q - vec2(1.2 + g, 0.0)], c);
        }
    };
    avec(en(b.x, b.y) * ech(e, e) * en(-b.x, -b.y), || {
        avec(en(0.6, 1.5), || contour(0.7, Color::new(0.08, 0.08, 0.2, 0.18)));
        contour(0.75, bord); contour(0.0, fond);
        let mut px = x - large;
        for s in s { let d = demi(*s) * TAILLE; avec(en(px + d, y) * ech(TAILLE, TAILLE), || signe(*s, t, ton)); px += d * 2.0 + ECART * TAILLE; }
    });
}

/// Il parle, il parle, il parle. La bulle se remplit, puis elle défile.
fn blabla(m: &Monde, v: &Vue) {
    let k = m.depuis; let n = ((k - 0.1) / 0.24).max(0.0) as i32; if n == 0 { return; }
    const PAR: i32 = 3; const LIGNES: i32 = 3; const PAS: f32 = 7.6; const LARGE: f32 = 13.2;
    let lignes = (n + PAR - 1) / PAR; let vues = lignes.min(LIGNES); let premiere = lignes - vues;
    // Elle grandit avec ce qu'il dit.
    let douce = |a: f32| lisse((k - 0.1 - a * 0.24) / 0.2);
    let w = 9.0 + LARGE * 0.5 * (1..PAR).map(|i| douce(i as f32 + 1.0)).sum::<f32>(); let h = 6.4 + PAS * 0.5 * (1..LIGNES).map(|i| douce((i * PAR) as f32 + 1.0)).sum::<f32>();
    let b = vec2(m.heros.x + if m.heros.gauche { -7.0 } else { 7.0 }, m.heros.y - 41.0); let tremble = (m.t * 21.0).sin() * 0.25;
    let (x, y) = ((m.heros.x - 4.0).clamp(v.x0 + w + 4.0, v.x1 - w - 4.0), b.y - 11.0 - h + tremble);
    let contour = |g: f32, c: Color| { arrondi(x - w - g, y - h - g, (w + g) * 2.0, (h + g) * 2.0, 6.4 + g, c); let p = vec2(x + 3.0, y + h - 1.0); poly(&[p + vec2(-3.0 - g, 0.0), p + vec2(3.0 + g, 0.0), b + vec2(0.0, g * 1.6)], c); };
    avec(en(0.6, 1.5), || contour(0.7, Color::new(0.08, 0.08, 0.2, 0.18))); contour(0.75, hex(0x34405c)); contour(0.0, hex(0xfffdf6));
    for i in premiere * PAR..n {
        let (c, r) = (i % PAR, i / PAR - premiere); let ici = if lignes == 1 { n.min(PAR) } else { PAR }; let age = k - 0.1 - (i + 1) as f32 * 0.24; let e = 0.8 * (1.0 + 0.45 * (-age * 9.0).exp());
        avec(en(x + (c as f32 - (ici - 1) as f32 / 2.0) * LARGE, y + (r as f32 - (vues - 1) as f32 / 2.0) * PAS) * ech(e, e), || mot("BLA", m.t + i as f32, hex(if i == n - 1 { 0xd8543c } else { 0x34405c }), None, 0.5));
    }
}
pub fn bulle(m: &Monde, v: &Vue) {
    if m.heros.pose == Pose::Discours && !matches!(m.bulle, Some((None, _))) { blabla(m, v); }
    let Some((qui, i)) = m.bulle else { return };
    let (bx, by) = match qui.and_then(|o| m.objets.get(&o).map(|a| (o, a))) {
        // Le réalisateur est au premier plan, en bas de l'image.
        Some((Objet::Realisateur, _)) => (146.0, v.y1 - 62.0),
        Some((o, a)) => { let (dx, dy) = visiteurs::bouche(o); let p = vec2(a.x + dx, a.y + dy); if visiteurs::DERRIERE.contains(&o) { (p.x, p.y) } else { crate::fins::ile(m).transform_point2(p).into() } }
        None => (crate::fins::ile(m).transform_point2(vec2(m.heros.x, m.heros.y)).x + 3.0, m.heros.y - match m.attitude() { Pose::Dort => 15.0, Pose::Trepigne | Pose::Poing | Pose::Colere | Pose::Pince(_) => 48.0, Pose::Assis | Pose::Peche | Pose::Boit | Pose::Lit | Pose::Tricote | Pose::Mange(_) => 36.0, Pose::Hamac | Pose::BainPieds => 30.0, _ => 38.0 }),
    };
    let (ton, s) = choix(qui, i, m.dits(i));
    // Elle passe de l'autre côté quand elle cacherait sa tête.
    let w = demi_large(s) + 4.0;
    let cote = if qui.is_some() && (-4.0..w * 1.7 + 12.0).contains(&(m.heros.x - bx)) && (-2.0..34.0).contains(&(by - m.heros.y + 40.0)) { -1.0 } else { 1.0 };
    dessiner(v, ton, s, vec2(bx, by), cote, m.t, m.age_bulle(), m.reste_bulle());
}

#[cfg(test)]
mod tests {
    use super::*;
    const TOUTES: [Icone; 28] = [Icone::Aie, Icone::Poisson, Icone::Botte, Icone::Bateau, Icone::Coeur, Icone::Zzz, Icone::Note, Icone::Idee, Icone::Exclamation, Icone::Question, Icone::Cafe, Icone::Planche, Icone::Pinceau, Icone::Soleil, Icone::Etoile, Icone::Brique, Icone::Eponge, Icone::Phare, Icone::Pizza, Icone::UneEtoile, Icone::Colere, Icone::Points, Icone::Larme, Icone::Telephone, Icone::Radio, Icone::Clap, Icone::Sous, Icone::Juron];
    /// Une bulle reste petite, et la même idée n'est pas dite deux fois de suite de la même façon par ceux qui parlent le plus.
    #[test]
    fn petites_et_variees() {
        for i in TOUTES { for qui in [None, Some(Objet::Goeland), Some(Objet::Poste), Some(Objet::Crabe)] { for n in 0..12 {
            let (ton, s) = choix(qui, i, n); assert!(!s.is_empty() && demi_large(s) < 16.0, "{i:?} : trop large");
            assert!(ton != Ton::Bruit || matches!(s, [Mot(_)]), "{i:?} : un bruit est un mot"); assert_eq!(ton == Ton::Envole, matches!(s, [Coeurs | Notes | Zeds]), "{i:?}");
            for s in s { if let Mot(m) = s { for c in m.chars() { assert!(c == ' ' || !lettre(c).1.is_empty(), "lettre {c} pas dessinée"); } } }
        } } }
        for (qui, i) in [(None, Icone::Juron), (None, Icone::Question), (None, Icone::Points), (None, Icone::Zzz), (Some(Objet::Goeland), Icone::Coeur), (Some(Objet::Goeland), Icone::Note), (Some(Objet::Goeland), Icone::Points)] { for n in 0..12 { assert_ne!(choix(qui, i, n), choix(qui, i, n + 1), "{i:?}"); } }
    }
}
