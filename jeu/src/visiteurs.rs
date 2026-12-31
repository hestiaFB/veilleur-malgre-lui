//! Objets et visiteurs.
use crate::decor::*;
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Ce qui se dessine derrière le rocher.
pub const DERRIERE: [Objet; 11] = [Objet::SousMarin, Objet::PhareLoin, Objet::Avion, Objet::PhareNeuf, Objet::Croisiere, Objet::Navire, Objet::Iceberg, Objet::Canard, Objet::Tortue, Objet::Poulpe, Objet::Baleine];

/// Où accrocher la bulle d'un objet.
pub fn bouche(o: Objet) -> (f32, f32) {
    match o {
        Objet::Gardienne => (3.0, -42.0), Objet::Poussin => (2.0, -12.0), Objet::Sirene => (2.0, -30.0), Objet::SousMarin => (10.0, -36.0), Objet::NidAuSol(_) => (2.0, -14.0),
        Objet::Tortue => (-26.0, -52.0), Objet::Poulpe => (24.0, -32.0), Objet::Pingouin => (1.0, -23.0), Objet::Scooter => (4.0, -27.0),
        Objet::Soucoupe => (12.0, -20.0), Objet::Baleine => (-22.0, -8.0), Objet::Croisiere => (34.0, -62.0), Objet::Cargo => (-30.0, -62.0), Objet::NuagePerso => (6.0, -10.0), Objet::NuageLui => (22.0, -22.0), Objet::Inspecteur => (3.0, -47.0), Objet::Goeland => (3.0, -13.0), Objet::PhareNeuf => (2.0, -80.0), Objet::Navire => (-10.0, -28.0), Objet::Poste => (-2.0, -8.0), Objet::PetitTentacule => (0.0, -8.0), Objet::Drone => (8.0, -8.0), Objet::Huissier => (3.0, -52.0), Objet::Machino => (3.0, -46.0), Objet::Grue => (-10.0, -40.0), Objet::Realisateur => (0.0, 0.0), Objet::PhareLoin => (2.0, 134.0), Objet::Montgolfiere => (10.0, -4.0), Objet::TentaculeG | Objet::TentaculeD => (0.0, -8.0), _ => (0.0, -10.0),
    }
}

pub fn ecume(m: &Monde, l: &Lumiere, x: f32, y: f32, w: f32) {
    let v: Vec<(Vec2, f32)> = (0..=24).map(|i| { let k = i as f32 / 24.0; (vec2(x - w / 2.0 + k * w, y + (m.t * 2.6 + k * w * 0.35).sin() * 0.8), (k * 3.1416).sin().max(0.0).sqrt() * 2.2 + 0.1) }).collect();
    ruban(&v, alpha(l.c(0xffffff), 0.85));
    let v: Vec<(Vec2, f32)> = v.iter().map(|(p, e)| (vec2(x + (p.x - x) * 0.8, p.y + 3.2), e * 0.4)).collect();
    ruban(&v, alpha(l.c(0xffffff), 0.45));
}

pub fn caisse(l: &Lumiere, cadeau: bool) {
    // 12 de large, posée sur y = 6.
    if cadeau {
        arrondi(-6.0, -3.0, 12.0, 9.0, 0.6, l.c(0xea6a5a)); rect(2.4, -3.0, 3.6, 9.0, l.o(0xd8584c)); arrondi(-6.8, -4.6, 13.6, 2.8, 0.5, l.c(0xf47c68));
        rect(-1.2, -4.6, 2.4, 10.6, l.c(0xffe08a)); trace("M0 -4.600C-2 -9 -6 -8.500 -5 -6C-4.500 -4.800 -2 -4.600 0 -4.600C2 -4.600 4.500 -4.800 5 -6C6 -8.500 2 -9 0 -4.600Z", l.c(0xffd05c)); rond(0.0, -5.2, 1.1, l.o(0xe8b04c));
        return;
    }
    rect(-6.0, -3.6, 12.0, 9.6, l.c(0xdcb27a)); rect(2.6, -3.6, 3.4, 9.6, l.o(0xcfa26c));
    trait_(vec2(-4.6, 4.6), vec2(4.6, -2.2), 1.3, l.o(0xc89660));
    for y in [-3.6, 4.4] { rect(-6.4, y, 12.8, 1.7, l.c(0xf0ca90)); } for x in [-6.2, 4.6] { rect(x, -3.4, 1.6, 9.2, l.c(0xe8be84)); }
}
pub fn coque(l: &Lumiere, x: f32, y: f32, fond: bool) {
    avec(en(x, y), || if fond { ovale(0.0, -3.4, 18.0, 2.6, l.o(0x8a5c44)); } else {
        trace("M-19 -3.500C-12 -1.500 12 -1.500 19 -3.500C17 1.500 13 4 9 4L-9 4C-13 4 -17 1.500 -19 -3.500Z", l.c(0xc87c54));
        trace("M19 -3.500C17 1.500 13 4 9 4L-1 4C6 3 11 1 13 -2.400C15.500 -2.700 17.500 -3 19 -3.500Z", l.o(0xb46c4c));
        courbe(vec2(-19.0, -3.6), vec2(0.0, 0.0), vec2(19.0, -3.6), 1.5, 1.5, l.c(0xffe6c4)); courbe(vec2(-16.0, 0.6), vec2(0.0, 2.8), vec2(16.0, 0.6), 0.4, 0.4, l.o(0x9c5c44));
    });
}

pub fn goeland(l: &Lumiere, t: f32) {
    let b = (t * 9.0).sin();
    courbe(vec2(-1.0, -0.6), vec2(-4.0, -4.5 - b * 3.0), vec2(-9.5, -2.0 - b * 6.0), 2.4, 0.4, l.o(0xd8dce4));
    trace("M-6.500 1.200C-4 -1.800 1 -2.200 4 -0.800C5.500 0.600 3 2.600 0 2.600C-3 2.600 -5 2 -6.500 1.200Z", l.c(0xffffff));
    rond(4.8, -1.4, 1.9, l.c(0xffffff)); trace("M6.200 -1.800L9 -0.900L6.200 -0.300Z", l.c(0xf7a03c)); rond(5.3, -1.8, 0.4, l.o(0x2a2436));
    courbe(vec2(0.4, -0.4), vec2(-1.0, -5.0 - b * 3.0), vec2(-6.0, -4.0 - b * 7.0), 2.8, 0.5, l.c(0xeef1f5)); trait_(vec2(-5.0, -3.6 - b * 6.2), vec2(-6.4, -4.1 - b * 7.2), 0.9, l.o(0x4c5468));
    ligne(-1.0, 2.4, -2.6, 3.8, 0.5, l.c(0xf7a03c));
}
pub fn crabe(l: &Lumiere, t: f32, marche: bool) {
    let a = if marche { (t * 14.0).sin() } else { 0.0 };
    for i in 0..3 { let d = (i as f32 - 1.0) * a * 0.7; for s in [-1.0, 1.0] { courbe(vec2(s * 2.8, -1.8), vec2(s * (5.0 + i as f32 * 0.8), -3.4 + i as f32), vec2(s * (5.2 + i as f32 * 0.7) + d, 0.4), 0.9, 0.5, l.o(0xd05c50)); } }
    for s in [-1.0, 1.0] { courbe(vec2(s * 3.0, -2.6), vec2(s * 6.0, -3.0), vec2(s * 5.8, -5.6), 1.1, 0.9, l.c(0xea6a5a)); avec(en(s * 5.8, -6.6) * ech(s, 1.0) * rot((t * 2.0).sin() * 0.15), || trace("M-0.600 1C-2.400 -0.500 -1.800 -3 0 -3L0.300 -1L1.200 -2.800C2.800 -2 2.400 0.500 0.600 1.200Z", l.c(0xf47c68))); }
    ovale(0.0, -2.4, 4.4, 2.8, l.c(0xea6a5a)); trace("M1 -5.100C3.600 -4.800 4.600 -3.400 4.400 -2.200C4.200 -0.600 2.400 0.300 0.600 0.400C2.600 -1 2.600 -3.600 1 -5.100Z", l.o(0xd8584c));
    for s in [-1.4, 1.4] { ligne(s, -4.4, s, -6.4, 0.5, l.o(0xd05c50)); rond(s, -6.8, 1.0, l.c(0xffffff)); rond(s + 0.2, -6.8, 0.45, l.o(0x2a2436)); }
    courbe(vec2(-1.1, -1.6), vec2(0.0, -0.7), vec2(1.1, -1.6), 0.4, 0.4, l.o(0x74323c));
}
pub fn bouteille(l: &Lumiere) { avec(rot(0.35), || { arrondi(-1.6, -3.0, 3.2, 6.4, 1.1, l.c(0x9ccfa8)); arrondi(-0.8, -5.6, 1.6, 3.2, 0.4, l.c(0x8cc09a)); arrondi(-0.7, -6.6, 1.4, 1.5, 0.3, l.c(0xc89660)); rect(-0.8, -1.9, 1.6, 4.0, l.c(0xfff6e4)); ligne(-1.0, -2.2, -1.0, 2.2, 0.35, alpha(WHITE, 0.6)); }); }
pub fn botte(l: &Lumiere) { trace("M-3.500 -6L1.200 -6L1.200 -0.500C2 0.800 5.500 0.500 5.500 3L5.500 4L-3.500 4Z", l.c(0xb07c54)); trace("M-3.500 2.600L5.500 2.600L5.500 4.200L-3.500 4.200Z", l.o(0x5c4040)); arrondi(-3.9, -6.6, 5.6, 1.9, 0.6, l.c(0xd8a878)); for y in [-2.6, -0.8] { ligne(-0.6, y, 1.4, y + 0.3, 0.4, l.c(0xffe6c4)); } }
pub fn poisson(l: &Lumiere) { trace("M-6 0C-3 -4 2.500 -3.600 4.500 -0.500L8 -3.200L7.500 0.300L8 3.400L4.500 1C2.500 3.800 -3 4 -6 0Z", l.c(0x7fb0d4)); trace("M-5.800 0.300C-3 4 2.500 3.800 4.500 1C1 1.800 -3 1.600 -5.800 0.300Z", l.c(0xe8f2f4)); trace("M-1 -2.900C0.500 -5 2.500 -4.500 3 -2.200Z", l.o(0x6a98c0)); rond(-3.4, -0.8, 0.9, l.c(0xffffff)); rond(-3.5, -0.8, 0.45, l.o(0x2a2436)); courbe(vec2(-1.6, -1.8), vec2(-0.6, 0.0), vec2(-1.6, 1.6), 0.4, 0.4, l.o(0x5a88b0)); }

/// La mouette de l'île : posée, elle observe le gardien, et se moque de lui.
fn mouette(m: &Monde, l: &Lumiere, a: &Acteur) {
    let t = m.t;
    if crate::corde::mouette_prise(m) || crate::poids::mouette_prise(m) || crate::sport::mouette_au_relais(m) || crate::bricoles::mouette_occupee(m) || crate::visites::mouette_a_l_eau(m) { return; }
    // Posée : sur l'ardoise, sur le toit du phare ou sur la tête du gardien.
    let posee = (a.x - PERCHOIR.0).abs() < 1.0 || (a.x - PHARE_X).abs() < 3.0 && a.y < 60.0 && !m.phare.panne.is_some_and(|p| p.tombe() || p.envole() || matches!(p, Panne::Ecroule | Panne::Explose | Panne::Casse)) || m.objets.get(&Objet::Bonhomme).is_some_and(|b| (a.x - b.x).abs() < 2.0) || a.y > 182.0 || (a.x - m.heros.x).abs() < 14.0 && a.y > m.heros.y - 52.0;
    let posee = posee || m.objets.contains_key(&Objet::Nid) && (a.x - PHARE_X).abs() < 2.0;
    // À petite vitesse, au sol, elle marche.
    let pas = a.y > 195.0 && a.v <= 45.0 && a.x != a.tx && a.sous.is_none();
    let vol = !pas && (a.x != a.tx || a.y != a.ty || !posee && m.porte(Habit::Posee).is_none());
    // Elle se redresse et freine des ailes avant de se poser. Sur place, elle monte et descend au rythme de ses ailes.
    let reste = vec2(a.tx - a.x, a.ty - a.y).length(); let (freine, flotte) = if reste > 0.0 { (1.0 - lisse(reste / 22.0), 0.0) } else if m.objets.values().any(|o| o.sous == Some(Objet::Goeland)) { (0.0, 0.0) } else { (0.45, (t * 9.0).cos() * 1.1 + (t * 2.1).sin() * 1.4) };
    // Dans les étoiles, elles l'éclairent.
    let (l, taille) = if m.gag(Gag::Mord).is_some() { (&l.pres(0.75), 1.25) } else { (l, 1.0) };
    if vol { avec(en(a.x, a.y + flotte) * ech(if a.gauche != crate::chutes::a_reculons(m) { -1.0 } else { 1.0 }, 1.0) * rot(-0.6 * freine) * ech(taille, taille), || { goeland(l, t); crate::greffes::mouette_en_vol(m, l); if m.affublee { avec(en(-1.0, -0.6) * ech(0.7, 0.7), || crate::fins::etiquette(l, 0.0, 0.0, 0.1, 1.0)); } if m.echarpe { let v: Vec<(Vec2, f32)> = (0..=8).map(|i| { let k = i as f32 / 8.0; (vec2(4.0 - k * 11.0, -0.6 - k * 1.5 + (t * 9.0 - k * 5.0).sin() * k * 1.3), 2.0) }).collect(); ruban(&v, l.c(0xd8584c)); rond(4.2, -0.6, 1.5, l.c(0xfff3de)); } }); return; }
    let rire = m.moquerie();
    let boude = crate::memoire::elle_boude(m);
    let f = if (m.heros.x < a.x) != boude { -1.0 } else { 1.0 };
    let rire = rire && !boude;
    crate::memoire::humeur(m, l, a.x, a.y);
    let s = if rire { (t * 22.0).sin() } else { (t * 1.6).sin() * 0.3 };
    let sur_lui = crate::sieste::mouette(m).or_else(|| crate::dominos::mouette(m)).or_else(|| crate::canne::mouette(m)).or_else(|| crate::gags::mouette(m)).or_else(|| crate::nid::mouette(m)).or_else(|| crate::soleil::mouette(m)).or_else(|| crate::jeux::mouette(m)).or_else(|| crate::chutes::spectatrice(m));
    let (f, corps, bec, tasse) = sur_lui.map_or((f, 0.0, None, 0.0), |g| (g.sens, g.corps, Some(g.tete), g.tasse));
    let f = if pas { if a.gauche { -1.0 } else { 1.0 } } else { f };
    let place = en(a.x, a.y + 3.4 - crate::soleil::couchee(m) - if pas { (t * 11.0).sin().abs() * 1.2 } else { 0.0 }) * ech(f, (1.0 + s * if rire { 0.06 } else { 0.02 }) * (1.0 - tasse)) * rot(corps);
    if bec.is_some() { crate::sieste::dessous(m, l, place); }
    avec(place, || {
        for x in [-0.8, 1.0] { if x > 0.0 && m.porte(Habit::UnePatte).is_some() { courbe(vec2(x, -2.4), vec2(x + 3.0, -1.6), vec2(x + 1.0, -0.4), 0.5, 0.5, l.c(0xf7a03c)); continue; } ligne(x, -2.0, x, 0.0, 0.5, l.c(0xf7a03c)); ligne(x - 0.6, 0.0, x + 1.2, 0.0, 0.6, l.c(0xf7a03c)); }
        trace("M-7.600 -4C-5 -8.600 0 -10 3 -8.400C5.400 -6.600 4.400 -2.600 1 -1.600C-2 -0.900 -5 -2 -7.600 -4Z", l.c(0xffffff));
        trace("M-8.400 -4.200C-6 -7.600 -2 -8.200 1.600 -6.800C0.600 -4 -3 -2.800 -8.400 -4.200Z", l.o(0xc4ccd8)); trait_(vec2(-8.2, -4.2), vec2(-6.0, -4.6), 0.9, l.o(0x4c5468));
        // La tête bascule en arrière quand elle rit.
        avec(en(3.0, -8.4) * rot(if let Some(b) = bec { b } else if rire { -0.5 + s * 0.08 } else { (t * 0.7).sin() * 0.12 }), || {
            if m.temps.est(Fete::Halloween) { ovale(0.6, -4.8, 4.6, 1.0, l.o(0x4a3a68)); trace("M-1.800 -4.800L-0.400 -11.500L3 -4.800Z", l.c(0x6a5490)); rect(-1.6, -6.0, 4.2, 1.0, l.c(0xf79a4c)); }
            if m.temps.est(Fete::Paques) && !m.temps.est(Fete::PremierAvril) { for x in [-0.8, 1.6] { ovale(x, -8.4, 1.0, 3.4, l.c(0xffffff)); ovale(x, -8.2, 0.5, 2.4, l.c(0xf7b0c0)); } }
            if m.temps.est(Fete::NouvelAn) { trace("M-1.800 -4.600L1 -11L3 -4.800Z", l.c(0xff8a78)); rond(0.5, -6.0, 0.5, l.c(0xffe48a)); rond(1.4, -8.0, 0.5, l.c(0xffe48a)); rond(1.0, -11.0, 1.0, l.c(0xffdc70)); }
            rond(0.6, -2.4, 3.1, l.c(0xffffff)); trait_(vec2(0.0, 0.4), vec2(0.5, -1.6), 4.0, l.c(0xffffff));
            if rire { let o = 0.35 + 0.2 * s; avec(en(3.2, -2.2) * rot(-o), || trace("M-0.400 -0.900L5.400 -0.200L-0.400 0.700Z", l.c(0xf7a03c))); avec(en(3.2, -1.8) * rot(o), || trace("M-0.400 -0.500L4.800 0.300L-0.400 0.900Z", l.o(0xe88830))); ruban(&[(vec2(0.6, -3.8), 0.5), (vec2(1.7, -3.0), 0.5), (vec2(0.6, -2.4), 0.5)], l.o(0x2a2436)); }
            else { trace("M3.200 -3L8.600 -1.700L8.200 -0.800L3.200 -0.900Z", l.c(0xf7a03c)); rond(7.0, -1.2, 0.4, l.c(0xe8604c)); crate::canne::au_bec(m, l); crate::greffes::bec(m, l); if (t * 0.37).fract() > 0.04 { rond(1.7, -3.0, 0.65, l.o(0x2a2436)); rond(1.9, -3.2, 0.2, WHITE); ligne(0.8, -4.0, 2.6, -3.6, 0.4, l.o(0x6a7080)); } else { ligne(1.1, -3.0, 2.3, -3.0, 0.4, l.o(0x2a2436)); } }
        });
        crate::greffes::mouette_posee(m, l, rire);
        if m.temps.est(Fete::SaintValentin) { avec(en(4.4, -7.2), || { trace("M0 0L-2.800 -1.900L-2.800 1.900Z", l.c(0xe85a68)); trace("M0 0L2.800 -1.900L2.800 1.900Z", l.c(0xe85a68)); rond(0.0, 0.0, 0.9, l.o(0xc8485c)); }); }
        if m.temps.est(Fete::PremierAvril) { avec(en(-3.4, -5.4) * rot(0.5), || crate::annee::poisson_papier(l, 3.0, 2)); }
        if m.affublee { avec(en(-2.0, -4.8) * ech(0.8 * f, 0.8), || crate::fins::etiquette(l, 0.0, 0.0, 0.16, 1.0)); }
        if m.traces.contains(&Trace::Medaille) { avec(en(4.2, -1.8 + (t * 2.0).sin() * 0.2) * ech(0.62, 0.62), || crate::fins::medaille(l)); }
        if m.echarpe {
            // Un tour de cou, et un pan qui se balance devant.
            let b = (t * 2.3).sin();
            for i in 0..4 { let k = i as f32; avec(en(4.6 + b * k * 0.22, -7.6 + k * 1.7) * rot(b * 0.1), || rect(-1.0, 0.0, 2.1, 1.8, l.c(if i % 2 == 0 { 0xd8584c } else { 0xfff3de }))); }
            avec(en(3.2, -8.7) * rot(0.22), || { arrondi(-3.3, -1.3, 6.6, 2.6, 1.2, l.c(0xd8584c)); rect(-1.0, -1.3, 1.6, 2.6, l.c(0xfff3de)); });
        }
        if rire { for i in 0..3 { let q = (t * 1.5 + i as f32 / 3.0).fract(); let x = 9.0 + q * 7.0; let y = -14.0 - i as f32 * 2.4 - q * 4.0; for d in [0.0, 1.8] { ligne(x + d, y, x + d + 0.5, y + 2.2, 0.6, alpha(hex(0xfffdf6), 1.0 - q)); } } }
    });
    if m.vol_au_seau().is_some_and(|q| q < 0.75) { crate::seau::devant(m, l); }
}
/// L'inspecteur des phares : long, raide, chapeau melon et porte-document.
fn inspecteur(m: &Monde, l: &Lumiere, a: &Acteur) {
    let t = m.t;
    let marche = a.x != a.tx && a.y < 216.0;
    let f = if m.phare.croix > 0 || m.effet(Effet::Tampon).is_some() { if a.gauche { -1.0 } else { 1.0 } } else if a.x == a.tx { if m.heros.x < a.x && !a.gauche && (t * 0.23).fract() < 0.5 { 1.0 } else if a.gauche { -1.0 } else { 1.0 } } else if a.gauche { -1.0 } else { 1.0 };
    let w = t * 10.0;
    avec(en(a.x, a.y - if marche { (w * 2.0).sin().abs() * 0.6 } else { 0.0 }) * ech(f, 1.0), || {
        ovale(1.0, 0.6, 6.0, 1.2, alpha(l.o(0x4c5040), 0.4));
        for (i, c) in [l.o(0x4a4458), l.c(0x565066)].into_iter().enumerate() { let q = if marche { (w + i as f32 * 3.1416).sin() * 5.0 } else { i as f32 * 2.6 - 1.3 }; trait_(vec2(0.0, -15.0), vec2(q, -1.0), 2.4, c); arrondi(q - 1.4, -1.6, 4.4, 2.0, 0.9, l.o(0x2a2436)); }
        trace("M-3.600 -30C-3.600 -32 3.200 -32 3.400 -30L4.200 -13C2 -12.200 -2 -12.200 -4.400 -13Z", l.c(0x6a6480)); trace("M1.200 -31.600C2.600 -31.400 3.400 -31 3.400 -30L4.200 -13C3.400 -12.700 2.400 -12.500 1.600 -12.400C2.200 -19 2 -26 1.200 -31.600Z", l.o(0x565066));
        if m.temps.est(Fete::PremierAvril) { avec(en(-4.6, -22.0) * rot(0.12 + (t * 8.0).sin() * if marche { 0.2 } else { 0.03 }), || crate::annee::poisson_papier(l, 5.6, 0)); }
        trace("M-0.600 -31.600L3 -31.600L1.600 -25Z", l.c(0xffffff)); trace("M0.900 -31L1.900 -31L2.100 -26.500L1.400 -25L0.800 -26.500Z", l.c(0xd8584c));
        trait_(vec2(0.0, -33.0), vec2(0.4, -31.0), 2.4, l.o(0xf0c0a0)); ovale(0.6, -37.4, 3.3, 5.0, l.c(0xf4ccb0)); trace("M3 -38C5.600 -37.600 7.400 -36.400 7.200 -35.400C6 -35 4 -35 3 -35.400Z", l.c(0xf0b498));
        for x in [0.6, 3.0] { rond(x, -38.4, 1.4, l.o(0x3a3448)); rond(x, -38.4, 1.0, l.c(0xeaf4f8)); rond(x + 0.2, -38.2, 0.4, l.o(0x2a2436)); } ligne(-2.6, -38.8, 0.0, -38.6, 0.3, l.o(0x3a3448)); ligne(-0.4, -40.4, 1.6, -40.0, 0.5, l.o(0x4a4048)); ligne(2.4, -40.0, 4.2, -40.6, 0.5, l.o(0x4a4048));
        courbe(vec2(1.0, -34.2), vec2(2.6, -35.0), vec2(4.2, -34.0), 0.7, 0.4, l.o(0x4a4048)); ligne(1.6, -33.2, 3.4, -33.4, 0.4, l.o(0x8a4c4c));
        trace("M-3.800 -41C-3.800 -47 4.600 -47 4.600 -41Z", l.o(0x3a3448)); arrondi(-5.8, -41.8, 12.6, 1.7, 0.8, l.o(0x2c2838)); rect(-3.8, -42.8, 8.4, 1.1, l.c(0xd8584c));
        // Il coche, il coche.
        let c = (t * 9.0).sin() * if marche { 0.0 } else { 0.8 };
        courbe(vec2(-1.6, -29.0), vec2(-3.0, -23.0), vec2(4.6, -23.6), 2.2, 1.8, l.o(0x565066)); avec(en(6.4, -24.4) * rot(-0.25), || { arrondi(-2.8, -4.0, 6.0, 7.6, 0.5, l.c(0xb8825a)); arrondi(-2.2, -3.2, 4.8, 6.2, 0.3, l.c(0xfffdf6)); for y in [-2.0, -0.6, 0.8, 2.2] { ligne(-1.4, y, 1.8, y, 0.3, l.o(0xa8b0c0)); } });
        if let Some(q) = m.effet(Effet::Tampon) {
            // Il arme loin derrière, et il cogne.
            let k = if q < 0.32 { -lisse(q / 0.25) } else if q < 0.4 { -1.0 + 2.0 * (q - 0.32) / 0.08 } else { 1.0 - lisse((q - 0.6) / 0.2) };
            let h = if k < 0.0 { vec2(8.0, -27.0).lerp(vec2(-5.0, -43.0), -k) } else { vec2(8.0, -27.0).lerp(vec2(12.0, -31.0), k) };
            courbe(vec2(2.2, -29.0), (vec2(2.2, -29.0) + h) * 0.5 + vec2(1.0, 3.0), h, 2.4, 2.0, l.c(0x6a6480));
            avec(en(h.x, h.y) * rot(if k < 0.0 { 0.9 * k } else { 0.0 }), || { arrondi(-1.0, -1.7, 5.6, 3.4, 1.4, l.c(0xc88a58)); arrondi(3.6, -6.4, 3.0, 12.8, 0.8, l.o(0x8a5c40)); rect(6.4, -6.0, 1.6, 12.0, hex(0xd83a34)); }); rond(h.x, h.y, 1.4, l.c(0xf4ccb0));
            return;
        }
        courbe(vec2(2.2, -29.0), vec2(3.6, -24.0), vec2(8.0 + c, -26.4), 2.2, 1.7, l.c(0x6a6480)); rond(8.0 + c, -26.6, 1.1, l.c(0xf4ccb0)); ligne(8.0 + c, -26.8, 6.6 + c, -24.4, 0.5, l.c(0xf0c04c));
    });
}
/// Une caisse, un damier, et une partie qu'il va perdre.
pub fn damier(l: &Lumiere) {
    ovale(1.0, 0.6, 8.0, 1.2, alpha(l.o(0x4c5040), 0.4)); arrondi(-6.4, -9.4, 12.8, 9.8, 0.8, l.c(0xc8966a)); rect(-6.4, -5.2, 12.8, 0.6, l.o(0x9a6c50)); rect(3.0, -9.4, 3.4, 9.8, l.o(0xb08058));
    poly(&[vec2(-7.4, -9.2), vec2(7.4, -9.2), vec2(6.0, -12.2), vec2(-6.0, -12.2)], l.c(0xfff3de));
    for i in 0..4 { for j in 0..2 { if (i + j) % 2 == 0 { let (y0, y1) = (-9.4 - j as f32 * 1.4, -10.8 - j as f32 * 1.4); let k = |y: f32| 7.2 - (-9.2 - y) * 0.46; let x = |i: i32, y: f32| -k(y) + 2.0 * k(y) * i as f32 / 4.0; poly(&[vec2(x(i, y0), y0), vec2(x(i + 1, y0), y0), vec2(x(i + 1, y1), y1), vec2(x(i, y1), y1)], l.o(0x6a4a42)); } } }
}
/// La corde à linge : une marinière, un caleçon long, une chaussette veuve.
fn linge(m: &Monde, l: &Lumiere) {
    let t = m.t; let b = |k: f32| (t * 1.7 + k).sin() * 0.12;
    for x in [-17.0, 17.0] { ligne(x, 1.0, x, -29.0, 1.4, l.o(0xa87c54)); }
    courbe(vec2(-17.0, -28.0), vec2(0.0, -24.6), vec2(17.0, -28.0), 0.5, 0.5, l.c(0xf0e4cc));
    avec(en(-9.0, -26.8) * rot(b(0.0)), || { trace("M-4 0L-7 4L-5 6L-3.400 4.400L-3.400 12L3.400 12L3.400 4.400L5 6L7 4L4 0Z", l.c(0xfff8ec)); for y in [2.6, 5.4, 8.2, 11.0] { rect(-3.4, y, 6.8, 1.2, l.c(0x34507c)); } });
    avec(en(2.4, -26.0) * rot(b(1.0)), || { trace("M-3.200 0L3.200 0L3.800 14L0.800 14L0 5L-0.800 14L-3.800 14Z", l.c(0xe8a08c)); rect(-3.2, 0.0, 6.4, 1.4, l.o(0xd08870)); });
    avec(en(11.4, -26.8) * rot(b(2.0) * 1.6), || trace("M-1.500 0L1.500 0L1.500 5L4 7.400C4.200 9 2 9.400 0.600 8.600L-1.500 6.800Z", l.c(0x5ca08c)));
    for x in [-12.0, -6.0, 0.0, 5.0, 11.4] { rect(x - 0.4, -28.0 + (17.0 - (x as f32).abs()) * 0.1, 0.8, 2.2, l.c(0xe8bc60)); }
}
fn buche(l: &Lumiere) { arrondi(-5.0, -5.6, 10.0, 6.0, 0.8, l.o(0x8a5c40)); ovale(0.0, -5.6, 5.0, 1.7, l.c(0xe0b888)); ovale(0.0, -5.6, 2.8, 0.9, l.o(0xc89868)); trait_(vec2(-3.0, -8.4), vec2(2.4, -7.2), 2.6, l.c(0x9a6c4c)); ovale(2.8, -7.1, 0.8, 1.3, l.c(0xe8c498)); }
/// Ce qu'il porte, centré entre ses mains.
pub fn charge(m: &Monde, l: &Lumiere, c: Charge) {
    match c {
        Charge::Bois => for (x, y) in [(-1.6, 0.4), (1.8, 0.6), (0.0, -2.2), (3.2, -2.0), (1.4, -4.4)] { trait_(vec2(x - 5.0, y + 0.6), vec2(x + 4.0, y - 0.4), 2.5, l.c(0x9a6c4c)); ovale(x + 4.4, y - 0.4, 0.8, 1.2, l.c(0xe8c498)); },
        Charge::Seau => {} // Dessiné avec lui : voir seau.rs.
        Charge::Linge => { arrondi(-5.0, -1.0, 11.0, 5.4, 1.4, l.c(0xe0b070)); for k in 0..4 { ligne(-4.0 + k as f32 * 2.8, -0.6, -4.0 + k as f32 * 2.8, 4.0, 0.4, l.o(0xb88848)); } for (x, y, r, c) in [(-2.0, -2.0, 2.6, 0xfff8ec), (1.6, -2.6, 2.8, 0x5ca08c), (4.0, -1.6, 2.0, 0xe8a08c)] { ovale(x, y, r, r * 0.8, l.c(c)); } }
        Charge::Poisson => avec(en(1.0, -0.6) * rot((m.t * 9.0).sin() * 0.14), || { ovale(0.0, 0.0, 5.6, 2.8, l.c(0x5c94cc)); ovale(-0.6, 0.9, 4.0, 1.5, l.c(0xb8dcf0)); trace("M4.600 0L9 -3L8 0L9 3Z", l.c(0x4a7cb0)); rond(-3.4, -0.7, 0.7, WHITE); rond(-3.5, -0.7, 0.35, l.o(0x2a2436)); }),
        // Tenue à bout de bras : elle est dessinée avec lui.
        Charge::Lanterne => { lueur(0.0, 3.4, 40.0, 34.0, hex(0xffd070), 0.75); courbe(vec2(-1.8, 1.0), vec2(0.0, -2.6), vec2(1.8, 1.0), 0.5, 0.5, l.o(0x59606e)); arrondi(-2.0, 0.6, 4.0, 6.0, 0.8, hex(0xfff0b0)); arrondi(-2.6, 0.0, 5.2, 1.3, 0.4, l.o(0x59606e)); arrondi(-2.6, 6.0, 5.2, 1.3, 0.4, l.o(0x59606e)); }
        Charge::Damier => avec(en(1.0, 8.0), || damier(l)),
        Charge::Bouchon => avec(en(2.0, 1.0), || crate::fins::bouchon(l)), Charge::Ampoule => avec(en(1.6, -4.0) * ech(0.9, 0.9), || crate::fins::ampoule(l)),
    }
}
/// Un nuage qui lui ressemble : la casquette, la moustache, et le caractère.
fn nuage_lui(m: &Monde, l: &Lumiere, a: &Acteur) {
    let pleut = m.effet(Effet::Averse);
    let k = pleut.map_or(0.0, |t| lisse(t / 0.5)); let (x, y) = (a.x, a.y + (m.t * 0.9).sin() * 1.2);
    let c = |a: Color, b: u32| mix(a, l.o(b), 0.75 * k);
    if pleut.is_some() { for i in 0..34 { let q = (m.t * 1.7 + hasard(i)).fract(); let px = x - 21.0 + hasard(i + 40) * 44.0; ligne(px, y + 2.0 + q * (196.0 - y), px - 0.8, y + 8.0 + q * (196.0 - y), 0.7, alpha(mix(l.c(0x8cc4ec), WHITE, 0.3), 0.8)); } }
    nuage(x, y, 40.0, 77, 0, c(mix(l.nuage[0], WHITE, 0.35), 0x8a8ca4), c(l.nuage[1], 0x6c6e88), l.ciel[2], 1.0);
    avec(en(x - 4.0, y - 13.5) * ech(2.5, 2.5), || {
        avec(en(-0.6, 0.4) * rot(-0.06), || crate::heros::casquette(l));
        let n = l.o(0x2a3450); if pleut.is_some() { for ex in [0.4, 4.4] { ovale(ex, 0.1, 1.5, 1.6, l.c(0xf4f4fa)); } }
        for ex in [0.4, 4.4] { if pleut.is_none() && (m.t * 0.3).fract() < 0.05 { ligne(ex - 0.9, 0.0, ex + 0.9, 0.0, 0.5, n); } else { ovale(ex, 0.0, 0.8, 1.0, n); } }
        for (ex, s) in [(0.4, 1.0), (4.4, -1.0)] { let i = 0.7 * (0.35 + k); ligne(ex - 1.4, -1.9 - i * s, ex + 1.4, -1.9 + i * s, 0.8, l.c(0x8a6656)); }
        avec(en(-0.4, 1.0), || trace("M-1.700 4.500C-0.600 1.200 1.600 0.800 2.900 1.600C4.200 0.800 6.400 1.200 7.300 4.300C5.600 4.200 4 3.500 2.900 2.700C2 3.600 0 4.500 -1.700 4.500Z", l.c(0x9a7666)));
    });
}
fn meteore(m: &Monde, l: &Lumiere, a: &Acteur) {
    let vole = !a.arrive(); let d = vec2(a.tx - a.x, a.ty - a.y).normalize_or_zero(); let b = 0.8 + 0.2 * (m.t * 5.0).sin();
    lueur(a.x, a.y, if vole { 96.0 } else { 44.0 }, if vole { 96.0 } else { 34.0 }, hex(0xffa850), if vole { 0.9 } else { 0.55 * b });
    if vole { for i in 0..34 { let q = i as f32 / 34.0; let j = (m.t * 31.0 + i as f32 * 2.0).sin() * 6.0 * q; rond(a.x - d.x * q * 150.0 + d.y * j, a.y - d.y * q * 150.0 - d.x * j, 17.0 * (1.0 - q), alpha(mix(hex(0xfff0a0), hex(0xf07040), q), 1.0 - q)); } }
    avec(en(a.x, a.y) * rot(if vole { m.t * 6.0 } else { 0.4 }) * ech(1.9, 1.9), || { trace("M-7 -2L-3 -7L3 -6.500L7 -1L5.500 5L0 7L-6 4.500Z", l.c(0x8a7078)); trace("M3 -6.500L7 -1L5.500 5L0 7L2 1Z", l.o(0x7a6068)); for (x, y, r) in [(-2.0, -2.0, 1.8), (2.6, 1.4, 1.4), (-1.0, 3.4, 1.1)] { rond(x, y, r, l.o(0x6a5460)); }
        // Elle est encore rouge à l'intérieur.
        for (p, q) in [(vec2(-5.4, 0.6), vec2(-1.6, 1.4)), (vec2(-1.6, 1.4), vec2(0.6, -2.6)), (vec2(0.6, -2.6), vec2(4.6, -3.0)), (vec2(-1.6, 1.4), vec2(1.0, 5.4))] { trait_(p, q, 0.9, hex(0xff8a3c)); trait_(p, q, 0.4, hex(0xffe08a)); } });
    if !vole { for i in 0..9 { let k = (m.t * 0.4 + i as f32 / 9.0).fract(); rond(a.x + (hasard(i) - 0.5) * 16.0 + (k * 5.0 + i as f32).sin() * 4.0, a.y - 10.0 - k * 56.0, 2.0 + k * 7.0, alpha(l.o(0x6a6472), 0.5 * (1.0 - k) * (k * 6.0).min(1.0))); } }
}
pub fn casserole(l: &Lumiere) { avec(en(0.0, 21.0), || crate::decor::dome(l, 1)); }
/// Le remplaçant : lisse, automatique, impeccable.
/// Une île toute neuve, au loin, avec son phare, son canon et pas de gardien.
fn phare_neuf(m: &Monde, l: &Lumiere, a: &Acteur) {
    const E: f32 = 0.6;
    let eau = 186.0;
    let tir = m.effet(Effet::Canon);
    let recul = tir.map_or(0.0, |t| if t < 1.3 { 0.0 } else { (-(t - 1.3) * 5.0).exp() });
    coupe(eau, || avec(en(a.x, a.y) * ech(E, E), || {
        trace("M-44 14L-40 -3L-30 -9L-12 -11L8 -12L26 -9L38 -2L43 14Z", l.c(0xdfe6ee)); trace("M8 -12L26 -9L38 -2L43 14L12 14L16 0Z", l.o(0xb9c6d6)); trace("M-40 -3L-30 -9L-12 -11L8 -12L26 -9L38 -2C20 -5 -20 -5 -40 -3Z", l.c(0x8fc98a));
        avec(en(4.0, -10.0), || {
            trace("M-9 2L-6 -86L6 -86L9 2Z", l.c(0xf8fcff)); trace("M2 2L1.600 -86L6 -86L9 2Z", l.o(0xd8e4f0));
            for y in [-60.0, -34.0, -10.0] { rect(-7.0 - (y + 86.0) * 0.027, y, 14.0 + (y + 86.0) * 0.054, 4.0, l.c(0x58c0d8)); }
            arrondi(-10.0, -89.0, 20.0, 4.0, 1.6, l.c(0xe4eef8)); arrondi(-6.0, -103.0, 12.0, 14.0, 2.0, hex(0xe8fcff)); arrondi(-7.4, -107.0, 14.8, 4.6, 2.2, l.c(0x58c0d8));
            // De très bons yeux, qu'il plisse pour viser. Après, il est content.
            let (n, vise) = (l.o(0x2a3450), tir.is_some_and(|t| t < 2.4));
            for (i, x) in [-3.6, 0.8].into_iter().enumerate() { if vise && i == 1 || (m.t * 0.3).fract() < 0.04 { ligne(x - 1.6, -74.4, x + 1.6, -74.4, 1.1, n); } else if m.phare.panne == Some(Panne::Explose) && !vise { courbe(vec2(x - 1.7, -73.2), vec2(x, -77.0), vec2(x + 1.7, -73.2), 1.1, 1.1, n); } else { ovale(x, -74.4, 1.3, 2.2, n); } }
            courbe(vec2(-4.0, -69.6), vec2(-1.4, if vise { -69.6 } else { -66.4 }), vec2(1.2, -69.6), 1.1, 1.1, n);
        });
        // Le canon : il se lève, la mèche brûle, il recule.
        let leve = tir.map_or(0.0, |t| lisse(t / 0.6));
        avec(en(-24.0 + recul * 6.0, -15.0), || {
            avec(rot(0.12 + 0.72 * leve), || { arrondi(-30.0, -5.0, 36.0, 10.0, 3.0, l.o(0x4a4e62)); arrondi(-32.0, -6.2, 6.0, 12.4, 2.0, l.o(0x5c6078)); arrondi(-28.0, -3.8, 28.0, 2.4, 1.2, alpha(WHITE, 0.25)); rond(7.0, 0.0, 2.6, l.o(0x34384a));
                if let Some(t) = tir { if t < 1.3 { ligne(2.0, -5.0, 5.0, -11.0 + 5.0 * t / 1.3, 1.0, l.c(0xe8d0a0)); eclat(5.0, -11.0 + 5.0 * t / 1.3, 6.0 + (m.t * 30.0).sin() * 2.0, hex(0xffd060)); } } });
            rond(2.0, 5.0, 6.4, l.o(0x8a5c40)); rond(2.0, 5.0, 4.2, l.o(0xa87450)); rond(2.0, 5.0, 1.4, l.o(0x4a3a38));
        });
    }));
    if a.y == a.ty { let (x, y) = (a.x + 2.4, a.y - 64.0); let f = 0.5 + 0.5 * l.nuit; lueur(x, y, 34.0, 34.0, hex(0xd8f8ff), 0.9 * f); for s in [1.0, -1.0] { let c = (m.t * 1.3).cos() * s; let w = 4.0 + 7.0 * c.abs(); poly(&[vec2(x, y - 1.0), vec2(x + 220.0 * c, y - w), vec2(x + 220.0 * c, y + w), vec2(x, y + 1.0)], P::H(x, alpha(hex(0xe0faff), 0.55 * f), x + 220.0 * c, alpha(hex(0xe0faff), 0.0))); } }
    else { for i in 0..16 { let k = (m.t * 1.3 + hasard(i)).fract(); rond(a.x + (hasard(i + 9) - 0.5) * 60.0, eau - (k * 3.1416).sin() * (4.0 + hasard(i + 20) * 12.0), 2.4 * (1.0 - k * 0.6), alpha(l.c(0xffffff), 0.9 * (1.0 - k))); } }
    ecume(m, l, a.x, eau, 56.0);
}
pub fn valise(l: &Lumiere) { arrondi(-6.0, -8.6, 12.0, 8.8, 1.2, l.c(0xc07c54)); rect(2.4, -8.0, 3.4, 7.8, l.o(0xb07048)); for x in [-3.8, 2.2] { rect(x, -8.6, 1.4, 8.8, l.c(0xf0c878)); } arrondi(-2.2, -10.6, 4.4, 2.6, 1.0, l.o(0x6a4a42)); arrondi(-1.2, -9.8, 2.4, 1.8, 0.6, l.c(0xc07c54)); avec(en(-1.0, -4.6) * rot(0.15), || arrondi(-1.6, -1.2, 3.2, 2.4, 0.3, l.c(0x9cc8e0))); }

fn navire(m: &Monde, l: &Lumiere, a: &Acteur) {
    avec(en(a.x, a.y + (m.t * 1.1).sin() * 0.5) * crate::belles::virage(m).map_or(ech(if a.gauche { -1.0 } else { 1.0 }, 1.0), |(s, g)| rot(g) * ech(if s.abs() < 0.12 { 0.12 } else { s }, 1.0)) * rot(-crate::numeros::echoue(m)), || {
        trace("M-27 -8L28 -8C27 -3 24 0 21 0L-22 0C-25 -1 -27 -4 -27 -8Z", l.c(0x4c6c9c)); trace("M-25.500 -2.600L25.700 -2.600C24.500 -1 23 0 21 0L-22 0C-23.500 -0.400 -24.700 -1.300 -25.500 -2.600Z", l.o(0xc8604c)); ligne(-26.6, -6.6, 27.4, -6.6, 0.5, l.c(0xffffff));
        for (i, c) in [0xe0705c, 0x7fae82, 0xf0c05c, 0x6f9db4, 0xf79a4c].into_iter().enumerate() { let x = -6.0 + i as f32 * 6.0; rect(x, -13.0, 5.4, 5.0, l.c(c)); rect(x + 3.6, -13.0, 1.8, 5.0, l.o(c)); if i % 2 == 0 { let d = [0xf0c05c, 0xe0705c, 0x7fae82][i / 2]; rect(x, -18.0, 5.4, 4.8, l.c(d)); rect(x + 3.6, -18.0, 1.8, 4.8, l.o(d)); } }
        rect(-22.0, -19.0, 12.0, 11.0, l.c(0xfff6e8)); rect(-13.0, -19.0, 3.0, 11.0, l.o(0xe8d8c4)); rect(-24.0, -21.0, 16.0, 2.4, l.c(0xf4e6d0)); rect(-19.0, -27.0, 5.0, 6.0, l.c(0xf79a4c)); rect(-19.0, -25.4, 5.0, 1.6, l.c(0xfff6e8));
        for i in 0..3 { arrondi(-20.4 + i as f32 * 3.0, -16.8, 1.9, 2.4, 0.4, if l.nuit > 0.3 { hex(0xffdf8c) } else { l.o(0x7fa7b5) }); }
        fumee(m, l, -16.5, -28.0, 0.7);
        if m.effet(Effet::PhareClignote).is_some_and(|t| (t * 3.0 + 1.6).sin() > 0.0) { lueur(26.0, -11.0, 20.0, 20.0, hex(0xfff0b8), 0.9); rond(26.0, -11.0, 1.8, WHITE); }
    });
    ecume(m, l, a.x, a.y + 0.6, 58.0);
}

/// Le même cargo, tout près. Il monte sur les rochers, la proue enfoncée et la cargaison envolée.
fn cargo(m: &Monde, l: &Lumiere, a: &Acteur) {
    let q = m.effet(Effet::Echouage);
    let k = q.map_or(0.0, |t| lisse(t / 0.22));
    // Il grimpe, retombe un peu, et reste de travers.
    let angle = -0.17 * k + q.map_or(0.0, |t| (t * 13.0).sin() * 0.05 * (-t * 3.0).exp()) + if q.is_none() { (m.t * 1.6).sin() * 0.02 } else { 0.0 };
    let eau = 233.0;
    if q.is_none() { for i in 0..12 { let p = (m.t * 1.5 + i as f32 / 12.0).fract(); rond(a.x + 56.0 + hasard(i) * 8.0 - p * 14.0, eau - 2.0 - (p * 3.1416).sin() * (5.0 + hasard(i + 4) * 9.0), 2.6 * (1.0 - p * 0.6), alpha(l.c(0xffffff), 0.9 * (1.0 - p))); } }
    coupe(eau, || avec(en(a.x + 7.0 * k, a.y - 4.0 * k) * rot(angle) * ech(2.2, 2.2), || {
        if q.is_some() { trace("M-27 -8L22.500 -8L24.200 -6.200L21.600 -4.600L23.600 -2.400L20.600 -0.600L22 2L19.500 4L20 8L-20 8C-24 5 -27 -2 -27 -8Z", l.c(0x4c6c9c)); trace("M-25.800 -1.500L21.800 -1.500L20.600 -0.600L22 2L19.500 4L20 8L-20 8C-23 6 -25 2.500 -25.800 -1.500Z", l.o(0xc8604c)); for (x, y) in [(18.0, -5.4), (16.4, -2.8), (17.4, 1.4)] { ligne(x, y, x + 3.4, y + 0.8, 0.5, l.o(0x2c3c60)); } }
        else { trace("M-27 -8L29 -9C28 -3 25 2 21 8L-20 8C-24 5 -27 -2 -27 -8Z", l.c(0x4c6c9c)); trace("M-25.800 -1.500L26.200 -1.500C25 2 23 5 21 8L-20 8C-23 6 -25 2.500 -25.800 -1.500Z", l.o(0xc8604c)); }
        ligne(-26.6, -6.6, 22.0, -6.6, 0.5, l.c(0xffffff));
        for (i, c) in [0xe0705c, 0x7fae82, 0xf0c05c, 0x6f9db4, 0xf79a4c].into_iter().enumerate() {
            let x = -6.0 + i as f32 * 6.0;
            // Ceux du dessus et celui de l'avant s'envolent au choc.
            if q.is_none() || i < 4 { avec(en(x + 2.7, -10.5) * ech(0.45, 0.45) * rot(if q.is_some() { [0.0, 0.1, -0.12, 0.3][i] } else { 0.0 }), || crate::effets::conteneur(l, c)); }
            if q.is_none() && i % 2 == 0 { avec(en(x + 2.7, -15.6) * ech(0.45, 0.45), || crate::effets::conteneur(l, [0x7fae82, 0xf0c05c, 0xe0705c][i / 2])); }
        }
        rect(-22.0, -19.0, 12.0, 11.0, l.c(0xfff6e8)); rect(-13.0, -19.0, 3.0, 11.0, l.o(0xe8d8c4)); rect(-24.0, -21.0, 16.0, 2.4, l.c(0xf4e6d0)); rect(-19.0, -27.0, 5.0, 6.0, l.c(0xf79a4c)); rect(-19.0, -25.4, 5.0, 1.6, l.c(0xfff6e8));
        for i in 0..3 { arrondi(-20.4 + i as f32 * 3.0, -16.8, 1.9, 2.4, 0.4, if l.nuit > 0.3 { hex(0xffdf8c) } else { l.o(0x7fa7b5) }); }
        for x in [-20.0, -14.0, -8.0] { rond(x, -4.0, 0.8, l.o(0x2c3c60)); }
        fumee(m, l, -16.5, -28.0, 0.7);
    }));
    ecume(m, l, a.x - 4.0, eau, 118.0);
    // Les rochers qui l'ont arrêté.
    if k > 0.0 { let (c, o) = (l.c(0xe3cba4), l.o(0xae9288)); trace("M104 236L108 222L115 217L121 224L127 219L134 229L139 239L120 240Z", o); trace("M104 236L108 222L115 217L117 228L113 239Z", c); trace("M121 224L127 219L129 230L124 239L119 232Z", c); ecume(m, l, 120.0, 238.0, 40.0); }
}

/// Le parapluie du gardien : ouvert au-dessus de celui qui le tient, ou retourné et emporté.
fn parapluie_vole(m: &Monde, l: &Lumiere, a: &Acteur) {
    let tenu = a.sous.is_some();
    avec(en(a.x + 1.0, a.y - if tenu { 6.0 } else { 0.0 }) * rot(if tenu { -0.1 + (m.t * 2.0).sin() * 0.04 } else { m.t * -7.0 }), || {
        ligne(0.0, -10.0, 0.0, 12.0, 0.8, l.o(0x59606e)); courbe(vec2(0.0, 11.0), vec2(0.4, 14.4), vec2(2.4, 12.2), 0.9, 0.9, l.c(0xb8825a));
        toile(l, !tenu);
    });
}
/// La toile du parapluie, le sommet en (0, -10). Retournée, elle fait un entonnoir.
pub fn toile(l: &Lumiere, retournee: bool) {
    if retournee {
        trace("M-15 -21C-11 -17 -4 -9 0 -5C4 -9 11 -17 15 -21C12 -20 9 -20.500 7.500 -22C5 -20 2 -20 0 -22C-2 -20 -5 -20 -7.500 -22C-9 -20.500 -12 -20 -15 -21Z", l.c(0xf79a4c)); trace("M0 -5C4 -9 11 -17 15 -21C12 -20 9 -20.500 7.500 -22C6 -15 3 -9 0 -5Z", l.o(0xe88640)); trace("M0 -5C-3 -9 -6 -15 -7.500 -22C-5 -20 -2 -20 0 -22Z", l.c(0xffe6c4));
        for x in [-15.0, -7.5, 7.5, 15.0] { ligne(x * 0.9, -20.0, x, -23.6, 0.4, l.o(0x59606e)); }
    } else {
        trace("M-15 5C-14 -6 -6 -10 0 -10C6 -10 14 -6 15 5C12 3 9 3.200 7.500 5C5 3 2 3 0 5C-2 3 -5 3 -7.500 5C-9 3.200 -12 3 -15 5Z", l.c(0xf79a4c)); trace("M0 -10C6 -10 14 -6 15 5C12 3 9 3.200 7.500 5C7 -2 4 -8 0 -10Z", l.o(0xe88640)); trace("M0 -10C-4 -8 -7 -2 -7.500 5C-5 3 -2 3 0 5Z", l.c(0xffe6c4)); ligne(0.0, -10.0, 0.0, -12.4, 0.8, l.o(0x59606e));
    }
}

/// Trois boules l'une après l'autre, puis le visage et les bras.
fn bonhomme(m: &Monde, l: &Lumiere, a: &Acteur) {
    let t = a.age;
    let (c, o) = (l.c(0xfbfdff), l.o(0xc8d6ea));
    avec(en(a.x, a.y + 1.0), || {
        ovale(1.0, 0.0, 10.0, 1.6, alpha(l.o(0x4c5040), 0.35));
        let boule = |y: f32, r: f32, debut: f32| { let k = lisse((t - debut) / 1.4); if k > 0.0 { let r = r * (0.3 + 0.7 * k); rond(0.0, y, r, o); rond(-r * 0.12, y - r * 0.1, r * 0.88, c); } };
        let croise = m.gag(Gag::BonhommeCroise).is_some();
        if t > 3.6 && !croise { for (d, h) in [(-1.0, -3.0), (1.0, -6.0)] { let k = lisse((t - 3.6) / 0.3); trait_(vec2(d * 5.0, -18.0), vec2(d * (5.0 + 8.0 * k), -18.0 + h * k), 0.9, l.o(0x7a5a44)); trait_(vec2(d * (5.0 + 5.4 * k), -18.0 + h * 0.7 * k), vec2(d * (5.0 + 7.6 * k), -18.0 + (h * 0.7 - 2.4) * k), 0.6, l.o(0x7a5a44)); } }
        boule(-7.0, 8.4, 0.0); boule(-18.0, 6.4, 1.1); boule(-26.6, 4.9, 2.2);
        if t > 3.6 {
            let n = l.o(0x2a2436);
            for x in [0.2, 3.0] { rond(x, -27.8, 0.6, n); } trace("M1.600 -26.900L8 -25.600L1.600 -25.200Z", l.c(0xf0883c));
            // Il sourit, lui.
            courbe(vec2(-0.6, -24.4), vec2(1.6, -22.8), vec2(3.6, -24.2), 0.5, 0.5, n);
            for y in [-20.4, -17.4, -9.0] { rond(1.6, y, 0.7, n); }
            crate::numeros::bras_du_bonhomme(m, l); crate::numeros::gros_nez(m, l);
        }
    });
}
fn oeuf(m: &Monde, l: &Lumiere, a: &Acteur) {
    // Il glisse de la coquille, s'étale, puis les bords dorent.
    let (k, d) = (lisse(a.age / 0.7), lisse((a.age - 2.0) / 2.5));
    avec(en(a.x, a.y - if a.sous.is_some() { 1.0 } else { 4.6 }) * ech(1.5, 1.5), || {
        ovale(0.2, 0.2, 1.4 + 3.6 * k, 0.6 + 0.9 * k, mix(l.c(0xf4f0ec), l.c(0xd8a868), d)); ovale(0.0, 0.0, 1.0 + 3.4 * k, 0.5 + 0.7 * k, l.c(0xffffff)); ovale(-0.4, -0.5, 1.5, 1.0, l.c(0xffc030)); ovale(-0.8, -0.8, 0.4, 0.25, alpha(WHITE, 0.8));
        for i in 0..3 { let q = (m.t * 0.6 + i as f32 / 3.0).fract(); rond(-2.0 + i as f32 * 2.0 + (q * 6.0).sin(), -2.0 - q * 10.0, 0.7 + q * 1.4, alpha(WHITE, 0.45 * (1.0 - q))); }
    });
}
fn pierre(l: &Lumiere, a: &Acteur) { avec(en(a.x, a.y + 1.4) * ech(1.5, 1.35), || { trace("M-9 0C-9 -3.500 -5 -5 0 -5C5.500 -5 9 -3.500 9 0Z", l.o(0x9d8a90)); ovale(0.0, -3.8, 7.4, 1.5, l.c(0xc8b4b0)); }); }

fn paquebot(m: &Monde, l: &Lumiere, a: &Acteur) {
    avec(en(a.x, a.y + (m.t * 0.8).sin() * 0.7), || {
        for (i, (x0, x1)) in [(-96.0, 92.0), (-88.0, 80.0), (-78.0, 66.0), (-64.0, 48.0)].into_iter().enumerate() {
            let y = -29.0 - i as f32 * 9.4;
            forme(&[vec2(x0, y + 10.0), vec2(x0 + 3.0, y), vec2(x1 - 7.0, y), vec2(x1, y + 10.0)], P::V(y, l.c(0xfffaf0), y + 10.0, l.c(0xf0e4d4)));
            rect(x0 + 1.0, y + 8.2, x1 - x0 - 2.0, 1.4, l.o(0xc8c0c4));
            for k in 0..((x1 - x0 - 14.0) / 6.6) as i32 { let x = x0 + 6.0 + k as f32 * 6.6; let on = l.nuit > 0.3 && hasard(k + i as i32 * 40) > 0.25; arrondi(x, y + 2.4, 4.2, 4.0, 0.7, if on { hex(0xffdc8c) } else { l.o(0x86b0c4) }); }
        }
        for x in [-42.0, -12.0] { avec(en(x, -66.0), || { trace("M-9 9L-6 -10L8 -10L9 9Z", l.c(0xf79a4c)); trace("M3 -10L8 -10L9 9L4 9Z", l.o(0xe88640)); trace("M-6.300 -8L-6 -10L8 -10L8.200 -8L8.200 -5.500L-6.700 -5.500Z", l.o(0x3f5c8c)); fumee(m, l, 0.0, -12.0, 1.7); }); }
        trace("M-112 -20L118 -20C114 -9 106 0 96 0L-98 0C-106 -3 -111 -11 -112 -20Z", P::V(-20.0, l.c(0xfffaf0), 0.0, l.c(0xe8dccc)));
        trace("M-106 -6L109 -6C105 -2.500 101 0 96 0L-98 0C-101.500 -1.200 -104 -3.400 -106 -6Z", l.o(0x3f5c8c)); ligne(-111.5, -16.5, 116.0, -16.5, 0.9, l.c(0xf79a4c));
        for k in 0..31 { rond(-98.0 + k as f32 * 6.6, -11.6, 1.2, if l.nuit > 0.3 && k % 3 != 0 { hex(0xffdc8c) } else { l.o(0x7fa7b5) }); }
        for i in 0..5 { avec(en(-62.0 + i as f32 * 22.0, -21.6), || arrondi(-5.0, -1.6, 10.0, 3.2, 1.5, l.c(0xf0885c))); }
        if l.nuit > 0.3 { for i in 0..=22 { let k = i as f32 / 22.0; let x = -100.0 + k * 200.0; let y = -44.0 - (k * 3.14).sin() * 36.0; rond(x, y, 0.7, hex(0xffe8a8)); } }
        if m.effet(Effet::Photos).is_some() {
            for i in 0..46 {
                // Chaque passager a son propre rythme : ça scintille sans faire clignoter l'écran.
                let k = (m.t * (0.35 + hasard(i) * 0.4) + hasard(i + 90)).fract();
                if k < 0.14 { let (x, y) = (hasard(i * 2 + 7) * 160.0 - 84.0, -22.0 - hasard(i * 2 + 8) * 38.0); let s = (k / 0.14 * 3.14).sin(); lueur(x, y, 8.0, 8.0, WHITE, 0.7 * s); eclat(x, y, 5.0 * s, WHITE); }
            }
        }
    });
    ecume(m, l, a.x, a.y + 0.8, 232.0);
}

fn tortue(m: &Monde, l: &Lumiere, a: &Acteur, bebe: bool) {
    let s = if bebe { 0.34 } else { 1.0 };
    avec(en(a.x, a.y + (m.t * 1.3).sin() * 1.2 * s) * ech(s, s), || {
        let (c, o) = (l.c(0x9cc47c), l.o(0x7cae74));
        courbe(vec2(-40.0, -8.0), vec2(-52.0, -6.0), vec2(-60.0, -16.0), 13.0, 10.0, o); courbe(vec2(-40.0, -10.0), vec2(-52.0, -8.0), vec2(-60.0, -17.0), 11.0, 9.0, c);
        ovale(-65.0, -19.0, 12.0, 9.5, c); trace("M-74 -14C-70 -9 -60 -9 -55 -13C-58 -7 -72 -7 -74 -14Z", o); rond(-69.0, -21.5, 2.7, l.c(0xffffff)); rond(-69.6, -21.3, 1.4, l.o(0x2a2436)); courbe(vec2(-76.0, -16.0), vec2(-71.0, -12.6), vec2(-65.0, -14.4), 0.7, 0.7, l.o(0x4c7048)); ovale(-63.0, -16.6, 2.4, 1.4, alpha(l.c(0xf08a78), 0.4));
        trace("M-50 0C-50 -26 -28 -40 0 -40C28 -40 52 -26 52 0Z", P::V(-40.0, l.c(0xc89a64), 0.0, l.o(0xa87850)));
        for (x, y, w, h) in [(-30.0, -14.0, 10.0, 8.0), (-9.0, -20.0, 11.0, 9.0), (14.0, -20.0, 11.0, 9.0), (35.0, -13.0, 9.0, 7.5), (-20.0, -4.5, 8.0, 4.0), (2.5, -6.5, 9.0, 4.5), (25.0, -4.5, 8.0, 4.0)] { let v: Vec<Vec2> = (0..6).map(|i| { let a = i as f32 * 1.0472; vec2(x + a.cos() * w, y + a.sin() * h) }).collect(); poly(&v, alpha(l.c(0xe8c084), 0.5)); }
        trace("M20 -36.500C40 -31 52 -18 52 0L36 0C38 -14 32 -28 20 -36.500Z", alpha(l.o(0x7a5044), 0.5)); trace("M-50 0C-50 -3 -49.500 -5 -49 -7L51 -7C51.700 -4.500 52 -2 52 0Z", alpha(l.c(0xf0d09c), 0.7));
        let n = (m.t * 1.6).sin(); courbe(vec2(30.0, -2.0), vec2(42.0, 1.0), vec2(50.0 + n * 6.0, 4.0), 9.0, 4.0, o); courbe(vec2(-30.0, -1.0), vec2(-38.0, 3.0), vec2(-46.0 - n * 6.0, 4.0), 10.0, 4.0, c);
        // Maison, cheminée, linge.
        avec(en(-2.0, -37.0), || {
            rect(7.0, -28.0, 5.0, 12.0, l.o(0xd5967c)); fumee(m, l, 9.5, -29.0, 0.8);
            rect(-15.0, -16.0, 30.0, 18.0, l.c(0xfef0da)); rect(6.0, -16.0, 9.0, 18.0, l.o(0xf0dfc4)); trace("M-18.500 -15L-11 -27L11 -27L18.500 -15Z", l.c(0xe1907a)); trace("M4 -27L11 -27L18.500 -15L9 -15Z", l.o(0xd88874));
            if l.nuit > 0.3 { lueur(-7.0, -7.0, 15.0, 15.0, hex(0xffc860), 0.7); } arrondi(-10.4, -11.0, 7.2, 7.4, 0.6, l.c(0xfffcec)); rect(-9.6, -10.2, 5.6, 5.8, if l.nuit > 0.3 { hex(0xffd878) } else { l.c(0xadcada) }); ligne(-6.8, -10.0, -6.8, -4.4, 0.5, l.c(0xfffcec));
            trace("M1 2L1 -6C1 -11 8.500 -11 8.500 -6L8.500 2Z", l.o(0x7498a5));
        });
        if !bebe {
            ligne(36.0, -28.0, 36.0, -52.0, 1.0, l.o(0x9c6c58)); courbe(vec2(13.0, -48.0), vec2(25.0, -46.0), vec2(36.0, -51.0), 0.4, 0.4, l.o(0x6a5058));
            for (i, c) in [0xffd860, 0xf0a0b0, 0xa8dcf0].into_iter().enumerate() { let x = 16.0 + i as f32 * 6.4; let v = (m.t * 2.6 + i as f32).sin(); forme(&[vec2(x, -47.6), vec2(x + 5.0, -48.0), vec2(x + 5.2 + v, -39.0), vec2(x + 2.4 + v, -40.0), vec2(x + v, -38.8)], l.c(c)); }
            // Mamie fait coucou.
            avec(en(-27.0, -31.0), || {
                let b = (m.t * 7.0).sin();
                courbe(vec2(-2.4, -9.0), vec2(-6.0, -12.0), vec2(-7.0 + b * 1.6, -19.0), 2.2, 1.7, l.c(0xc49ad0)); rond(-7.0 + b * 1.6, -19.6, 1.4, l.c(0xf6c6a2));
                trace("M-3.600 -10C-3 -12 3 -12 3.600 -10L5.500 1L-5.500 1Z", l.c(0xb886c8)); trace("M1 -11.400C2.600 -11.200 3.300 -10.800 3.600 -10L5.500 1L2 1Z", l.o(0xa878b8)); arrondi(-3.0, -7.0, 6.0, 7.4, 1.0, l.c(0xfff6e8));
                rond(0.0, -15.0, 3.7, l.c(0xf6c6a2)); for (x, y, r) in [(-2.6, -17.0, 2.0), (0.0, -18.2, 2.3), (2.6, -17.0, 2.0), (1.2, -20.6, 1.9)] { rond(x, y, r, l.c(0xf0eef4)); }
                for x in [-2.0, 0.6] { rond(x, -14.8, 1.2, l.o(0x6a5870)); rond(x, -14.8, 0.8, l.c(0xffffff)); rond(x - 0.2, -14.8, 0.4, l.o(0x2a2436)); } courbe(vec2(-2.0, -12.8), vec2(-0.8, -11.8), vec2(0.6, -12.8), 0.4, 0.4, l.o(0xa84c4c));
            });
        }
    });
    ecume(m, l, a.x - 4.0 * s, a.y + 1.0, 134.0 * s);
}

fn canard(m: &Monde, l: &Lumiere, a: &Acteur) {
    avec(en(a.x, a.y + (m.t * 0.9).sin() * 1.6) * rot((m.t * 0.7).sin() * 0.03), || canard_nu(m, l));
    if a.y > 195.0 { ecume(m, l, a.x, a.y + 7.0, 126.0); }
}
/// Lui seul, sans la houle. Ses petits sont pareils.
pub fn canard_nu(_m: &Monde, l: &Lumiere) {
    let (h, b) = (l.c(0xffe46c), l.o(0xf4b83c));
    trace("M-62 -22C-62 -44 -40 -52 -14 -50C10 -48 34 -46 46 -58C54 -66 68 -66 66 -52C64 -20 48 8 0 8C-40 8 -62 0 -62 -22Z", P::V(-60.0, h, 8.0, b));
    trace("M66 -52C64 -20 48 8 0 8C-20 8 -36 6 -46 0C-10 4 36 -6 50 -44C54 -56 60 -62 66 -52Z", alpha(l.o(0xe8983c), 0.4));
    rond(-31.0, -76.0, 31.0, P::V(-107.0, h, -40.0, mix(h, b, 0.6))); trace("M-10 -99C4 -88 4 -62 -11 -53C-16 -50 -24 -46 -34 -45.500C-14 -56 -6 -80 -10 -99Z", alpha(l.o(0xe8983c), 0.35));
    trace("M-10 -30C6 -42 34 -40 40 -34C36 -18 18 -8 4 -12C-6 -15 -12 -22 -10 -30Z", P::V(-40.0, l.c(0xfff09a), -8.0, b)); courbe(vec2(-6.0, -24.0), vec2(8.0, -8.0), vec2(34.0, -26.0), 1.2, 0.6, alpha(l.o(0xc87830), 0.5));
    trace("M-56 -74C-66 -82 -84 -80 -86 -74C-86 -69 -70 -64 -55 -67Z", l.c(0xf79a4c)); trace("M-85.500 -73C-76 -71 -64 -71 -55 -71L-55 -67C-70 -64 -84 -68 -85.500 -73Z", l.o(0xe07c40));
    ovale(-44.0, -84.0, 5.4, 6.8, l.c(0xffffff)); ovale(-45.4, -83.4, 3.4, 4.8, l.o(0x2a2436)); rond(-46.6, -86.0, 1.4, WHITE); ovale(-34.0, -70.0, 5.0, 3.0, alpha(l.c(0xf08a60), 0.4));
    avec(en(-22.0, -98.0) * rot(0.5), || ovale(0.0, 0.0, 8.0, 3.0, alpha(WHITE, 0.55 * (1.0 - l.nuit * 0.7))));
}

fn poulpe(m: &Monde, l: &Lumiere, a: &Acteur) {
    let y = a.y + (m.t * 1.4).sin() * 1.2;
    let (c, o) = (l.c(0xc484bc), l.o(0xa866a8));
    coupe(212.0, || avec(en(a.x, y), || {
        trace("M-46 40C-50 10 -46 -38 0 -40C46 -38 50 10 46 40Z", P::V(-40.0, c, 40.0, o));
        trace("M14 -38C46 -32 50 10 46 40L26 40C34 10 34 -20 14 -38Z", alpha(l.o(0x8c4c94), 0.45));
        let (gonfle, ouvre) = crate::crachat::joues(m); for (d, c) in [(-31.0, mix(c, o, 0.62)), (31.0, o)] { ovale(d, 12.0, 17.0 * gonfle.max(0.0), 15.0 * gonfle.max(0.0), c); }
        for (x, y, r) in [(-24.0, -20.0, 4.4), (-10.0, -31.0, 3.4), (10.0, -30.0, 4.6), (22.0, -20.0, 3.2), (-32.0, -8.0, 2.8)] { ovale(x, y, r, r * 0.8, alpha(l.c(0xf0c0e0), 0.55)); }
        // Le regard suit le héros.
        let r = vec2(((m.heros.x - a.x) / 18.0).clamp(-3.6, 3.6), ((m.heros.y - 16.0 - y) / 18.0).clamp(-3.0, 3.4));
        let cligne = (m.t * 0.31).fract() < 0.035;
        for d in [-15.0, 15.0] {
            ovale(d, -3.0, 10.0, 11.0, l.c(0xffffff)); if cligne { ovale(d, -3.0, 10.4, 11.4, c); courbe(vec2(d - 8.0, -2.0), vec2(d, 3.0), vec2(d + 8.0, -2.0), 0.9, 0.9, l.o(0x6a3870)); continue; }
            rond(d + r.x, -3.0 + r.y, 5.4, l.o(0x2a2436)); rond(d + r.x - 1.8, -5.4 + r.y, 1.7, WHITE); rond(d + r.x + 1.8, -1.0 + r.y, 0.8, alpha(WHITE, 0.7));
        }
        for d in [-25.0, 25.0] { ovale(d, 9.0, 5.0, 2.8, alpha(l.c(0xf08a98), 0.5)); }
        let b = crate::crachat::BOUCHE; if ouvre > 0.05 { ovale(b.x, b.y, 7.0, 6.0, o); ovale(b.x, b.y, 4.6 * ouvre, 4.0 * ouvre, l.o(0x3a1c48)); } else if gonfle > 0.05 { ovale(b.x, b.y, 3.4, 2.2, l.o(0x6a3870)); } else { courbe(vec2(-6.0, 10.0), vec2(0.0, 16.0), vec2(6.0, 10.0), 1.3, 1.3, l.o(0x6a3870)); }
    }));
    if a.y < 236.0 { ecume(m, l, a.x, 213.0, 100.0); }
}
fn tentacule(m: &Monde, l: &Lumiere, a: &Acteur, gauche: bool) {
    let bx = if gauche { 84.0 } else { 398.0 };
    if a.y > 232.0 { return; }
    // Posé sur le phare, il le suit quand il penche.
    let bout = if !gauche && a.arrive() && a.y < 200.0 { pivot(m).transform_point2(vec2(a.x, a.y)) } else { vec2(a.x, a.y) };
    let (p0, p2) = (vec2(bx, 238.0), bout + vec2(0.0, (m.t * 2.0).sin() * 1.4));
    let p1 = vec2(bx + (bx - 240.0) * 0.12 + (m.t * 1.2).sin() * 3.0, a.y - 48.0);
    let q = |k: f32| p0 * (1.0 - k) * (1.0 - k) + p1 * 2.0 * k * (1.0 - k) + p2 * k * k;
    let v = |e: f32, d: Vec2| -> Vec<(Vec2, f32)> { (0..=36).map(|i| { let k = i as f32 / 36.0; (q(k) + d, (15.0 - k * 10.5) * e) }).collect() };
    ruban(&v(1.0, Vec2::ZERO), l.o(0xa866a8)); ruban(&v(0.66, vec2(-0.8, -1.4)), l.c(0xc484bc));
    for i in 1..13 { let k = i as f32 / 13.0; let p = q(k); let d = (q((k + 0.02).min(1.0)) - p).normalize_or_zero(); let r = (15.0 - k * 10.5) * 0.17; let n = vec2(-d.y, d.x) * if gauche { 1.0 } else { -1.0 }; let p = p + n * r * 1.5; rond(p.x, p.y, r, l.c(0xf4cce4)); rond(p.x, p.y, r * 0.45, l.o(0xb878b0)); }
    ovale(bx, 238.0, 13.0, 2.6, alpha(l.mer[2], 0.9)); ecume(m, l, bx, 236.0, 30.0);
}

fn scooter(m: &Monde, l: &Lumiere, a: &Acteur) {
    let marche = a.x != a.tx;
    avec(en(a.x, a.y + (m.t * 9.0).sin() * 0.5) * ech(if a.gauche { -1.0 } else { 1.0 }, 1.0) * rot(if marche { -0.05 } else { 0.0 }), || {
        for x in [-9.0, 10.5] { rond(x, -3.4, 4.2, l.o(0x34384a)); rond(x, -3.4, 2.0, l.c(0xc8d0dc)); }
        trace("M-15 -5.500C-15 -11 -9 -12.500 -4 -12L-2 -6.500L5 -6.500L8.500 -16L11 -16L10.500 -8C13 -7.500 15 -6 15 -4L8 -3.500L-4 -3L-8 -4.500C-11 -7 -14 -5 -15 -5.500Z", l.c(0xea6a5a)); trace("M-4 -3L-2 -6.500L5 -6.500L8.500 -16L11 -16L10.500 -8C11.500 -7.800 12.500 -7.300 13.300 -6.700L8 -3.500Z", l.o(0xd8584c));
        arrondi(-13.0, -13.8, 10.0, 2.6, 1.2, l.o(0x5c4048)); ligne(8.6, -16.0, 6.4, -19.0, 1.2, l.o(0x59606e)); rond(12.0, -11.5, 1.6, if l.nuit > 0.3 { hex(0xfff0b0) } else { l.c(0xfff6d8) }); if l.nuit > 0.3 { lueur(18.0, -10.0, 22.0, 9.0, hex(0xfff0b0), 0.5); }
        arrondi(-20.0, -24.0, 11.0, 10.5, 1.0, l.c(0xfff3de)); rect(-12.0, -24.0, 3.0, 10.5, l.o(0xe8d4b8)); avec(en(-16.0, -18.6) * ech(0.6, 0.6), || part_pizza(l));
        // Le livreur.
        courbe(vec2(-6.0, -14.0), vec2(3.0, -15.0), vec2(1.5, -6.5), 3.8, 3.0, l.o(0x55799a)); trace("M-9.500 -14C-10 -22 -7 -25 -3 -25C0 -25 1.500 -21 1 -14Z", l.c(0x7fae82)); trace("M-3 -25C0 -25 1.500 -21 1 -14L-2.500 -14C-1.500 -18 -1.500 -22 -3 -25Z", l.o(0x6c9c74)); courbe(vec2(-3.0, -22.0), vec2(2.0, -16.0), vec2(6.6, -18.6), 2.8, 2.2, l.c(0x7fae82)); rond(6.8, -18.6, 1.3, l.c(0xf6c6a2));
        ovale(-2.4, -28.6, 4.0, 4.0, l.c(0xf6c6a2)); trace("M-7 -28C-7.500 -35 2 -36 2.500 -29.500L-1.500 -29.500L-3 -26.500Z", l.c(0xea6a5a)); trace("M-1.500 -29.500L2.800 -29.800L2.600 -27.600L-1 -27.600Z", l.o(0x6a98b0)); rond(1.4, -26.4, 0.9, l.c(0xf6ae90)); ligne(-4.0, -34.0, 0.0, -34.0, 0.8, l.c(0xfff6e8));
        if marche { for i in 0..12 { let k = (m.t * 1.8 + i as f32 / 12.0).fract(); rond(-12.0 - k * 26.0, -(k * 3.14).sin() * 10.0 * hasard(i), 1.5 * (1.0 - k) + 0.3, alpha(l.c(0xffffff), 0.8 * (1.0 - k))); } }
    });
    ecume(m, l, a.x, a.y + 0.8, 38.0);
}
pub fn part_pizza(l: &Lumiere) { trace("M-6 -4.500C-3 -6.500 3 -6.500 6 -4.500L5.500 -2.800L0.300 6.500L-5.500 -2.800Z", l.c(0xffd878)); trace("M-6.600 -4C-3.600 -7.500 3.600 -7.500 6.600 -4C6.600 -2.200 5 -2.200 4.600 -3C2 -4.500 -2 -4.500 -4.600 -3C-5 -2.200 -6.600 -2.200 -6.600 -4Z", l.c(0xd8955c)); for (x, y) in [(-1.8, -1.2), (2.0, -0.6), (0.1, 2.6)] { rond(x, y, 1.15, l.c(0xe0584c)); } }

fn soucoupe(m: &Monde, l: &Lumiere, a: &Acteur) {
    avec(en(a.x, a.y + (m.t * 2.0).sin() * 1.6) * rot((m.t * 1.6).sin() * 0.05), || {
        lueur(0.0, 2.0, 60.0, 30.0, hex(0xb8ffcc), 0.3);
        trace("M-15 -4C-15 -20 15 -20 15 -4Z", alpha(l.c(0xbcf0e4), 0.85));
        // Petit pilote vert.
        ovale(0.0, -4.0, 4.6, 4.0, hex(0x6fae66)); ovale(0.0, -9.0, 5.4, 4.6, hex(0x9ad884)); for s in [-1.0, 1.0] { avec(en(s * 2.3, -8.8) * rot(s * 0.5), || ovale(0.0, 0.0, 1.5, 2.2, hex(0x2a2436))); rond(s * 2.0, -9.6, 0.5, WHITE); courbe(vec2(s * 2.0, -13.0), vec2(s * 2.6, -15.0), vec2(s * 4.0, -15.8), 0.5, 0.5, hex(0x9ad884)); rond(s * 4.0, -15.9, 0.8, hex(0xd8ff9c)); }
        crate::numeros::essuie_glaces(m, l);
        courbe(vec2(-1.2, -6.2), vec2(0.0, -5.4), vec2(1.2, -6.2), 0.4, 0.4, hex(0x3c6c44)); trace("M-12 -6C-11.500 -14 -6 -16.500 -3 -16.600C-8 -14 -9 -10 -9.500 -5.500Z", alpha(WHITE, 0.45));
        ovale(0.0, 0.0, 39.0, 8.6, P::V(-8.0, l.pres(0.35 * l.nuit).c(0xd4dcec), 8.6, l.o(0x8890b0))); ovale(0.0, -2.6, 29.0, 4.4, alpha(l.c(0xf8fbff), 0.7)); ovale(0.0, 5.0, 17.0, 3.4, l.o(0x6a7098));
        for i in 0..9 { let k = (i as f32 - 4.0) / 4.0; let on = 0.5 + 0.5 * (m.t * 3.4 - i as f32 * 0.9).sin(); let (x, y) = (k * 33.0, 3.4 + (1.0 - k * k) * 2.6); lueur(x, y, 7.0, 7.0, hex(0xffd878), 0.7 * on); rond(x, y, 1.7, mix(hex(0xb8705c), hex(0xffeca0), on)); }
    });
}
fn main_geante(l: &Lumiere, a: &Acteur) {
    avec(en(a.x, a.y), || {
        let haut = -a.y - 60.0;
        let (p, o) = (l.c(0xf8caa8), l.o(0xe8a88c));
        for (x, h, r) in [(-15.0, 12.0, 0.18), (-5.0, 19.0, 0.05), (6.0, 19.0, -0.05), (16.0, 13.0, -0.16)] { avec(en(x, -14.0) * rot(r), || { trait_(vec2(0.0, 0.0), vec2(0.0, h), 10.5, p); trait_(vec2(3.0, 0.0), vec2(3.0, h - 1.0), 3.6, alpha(o, 0.6)); arrondi(-3.0, h - 1.0, 6.0, 5.0, 2.2, l.c(0xffe4d0)); }); }
        trace("M-23 -18C-24 -32 -16 -40 -12 -44L14 -44C20 -38 25 -30 23 -17C16 -8 -16 -8 -23 -18Z", p); trace("M6 -44L14 -44C20 -38 25 -30 23 -17C20 -12 14 -10 8 -9.500C16 -18 14 -34 6 -44Z", alpha(o, 0.6)); courbe(vec2(-20.0, -24.0), vec2(-32.0, -14.0), vec2(-25.0, -1.0), 10.0, 8.0, p);
        rect(-20.0, haut, 42.0, -42.0 - haut, P::H(-20.0, l.c(0x8fb4e0), 22.0, l.o(0x7aa0d4))); for i in 0..5 { rect(-17.0 + i as f32 * 8.6, haut, 3.4, -42.0 - haut, alpha(l.c(0xffffff), 0.65)); } arrondi(-22.5, -48.0, 47.0, 8.0, 3.0, l.c(0xfff6e8)); rond(16.0, -44.0, 1.6, l.c(0xf79a4c));
    });
}

pub fn objet(m: &Monde, l: &Lumiere, o: Objet, a: &Acteur) {
    let t = m.t;
    let marche = a.x != a.tx || a.y != a.ty;
    let f = if a.gauche { -1.0 } else { 1.0 };
    let eau = a.y > 215.0;
    let y = if eau { a.y + (t * 2.2).sin() * 0.8 } else { a.y };
    let ici = en(a.x, y);
    match o {
        Objet::Truc(Truc::Periscope) => crate::guet::objet(m, l),
        Objet::Truc(k) => crate::trucs::objet(m, l, k, a),
        Objet::Damier => avec(en(a.x, a.y), || { damier(l); crate::gags::pions(m, l); }), Objet::Linge => avec(en(a.x, a.y), || linge(m, l)), Objet::Buche => avec(en(a.x, a.y), || buche(l)), Objet::Arete => avec(en(a.x, a.y - 2.0) * rot(if marche { m.t * 9.0 } else { 0.12 }), || crate::repas::arete(l)), Objet::Crepe if a.y < 90.0 && a.arrive() => avec(en(a.x, a.y + 1.0) * ech(1.25, 1.25), || { trace("M-10 -5C-9 -10.600 9 -10.600 10 -5C11.200 0 9.400 7.200 7 9.600C5 6 4 10 2 8C0 6 -2 11 -4 8.400C-5.600 6.600 -7.400 9 -9 5C-10.400 2 -10.800 -2 -10 -5Z", l.o(0x9c5c34)); trace("M-9 -5C-8 -9.500 8 -9.500 9 -5C10 0 8.600 6 7 8.600C5.600 5 4 9 2 7C0 5 -2 10 -4 7.400C-5.600 5.600 -7 8 -8 5C-9.400 2 -9.800 -2 -9 -5Z", l.c(0xeeb45c)); for (x, y, r) in [(-4.0, -3.0, 2.0), (3.0, -4.4, 1.6), (0.4, 1.4, 1.9), (5.4, 1.6, 1.2), (-5.0, 3.0, 1.1)] { ovale(x, y, r, r * 0.8, l.c(0xb8703c)); } }), Objet::Crepe => avec(en(a.x, a.y) * rot(m.t * 8.0) * ech(1.7, 1.7), || { ovale(0.0, 0.0, 5.2, 1.9, l.o(0x9c5c34)); ovale(0.0, 0.0, 4.8, 1.5, l.c(0xf4cc78)); ovale(-0.8, -0.3, 2.6, 0.7, l.c(0xd89a4c)); }),
        Objet::Grelon => avec(en(a.x, a.y) * rot(a.y * 0.05), || { rond(0.0, 0.0, 9.0, P::V(-9.0, l.c(0xffffff), 9.0, l.o(0xa8d0e8))); for (x, y, r) in [(-3.0, -3.4, 2.8), (3.6, 1.0, 2.2), (-2.0, 4.0, 1.8)] { rond(x, y, r, alpha(l.c(0xd4ecf8), 0.9)); } ovale(-4.0, -5.0, 1.8, 1.0, l.c(0xffffff)); }),
        Objet::Piece => avec(en(a.x, a.y) * ech((t * 4.0).cos().abs().max(0.25), 1.0), || { rond(0.0, 0.0, 3.8, l.o(0xd89a2c)); rond(-0.3, -0.2, 3.2, l.c(0xffd23c)); rect(-0.6, -1.8, 1.2, 3.6, l.o(0xd89a2c)); eclat(1.6, -2.0, 2.6 + (t * 5.0).sin(), WHITE); }),
        Objet::Tas => { ovale(a.x - 11.0, a.y + 1.6, 8.0, 2.0, l.o(0x3c2c2c)); avec(en(a.x + 8.0, a.y + 2.0), || { trace("M-13 0C-9 -3 -6 -9 -1 -10C5 -9 7 -3 12 0Z", l.c(0xa87c58)); trace("M0 -9.900C5 -9 7 -3 12 0L2 0C4 -3 3 -7 0 -9.900Z", l.o(0x8c6448)); for (x, y) in [(-5.0, -3.0), (1.0, -5.6), (-1.6, -1.4), (6.0, -1.6)] { rond(x, y, 0.9, l.c(0xc8a078)); } }); }
        Objet::NuageLui => nuage_lui(m, l, a),
        Objet::Avion | Objet::Drone | Objet::Pivert | Objet::Montgolfiere | Objet::PhareLoin | Objet::Nid | Objet::Bernard(_) => crate::ennuis::objet(m, l, o, a),
        Objet::Bouchon | Objet::Dominos | Objet::Huissier | Objet::Realisateur | Objet::Machino | Objet::Grue | Objet::AmpouleNeuve | Objet::Medaille => crate::fins::objet(m, l, o, a),
        Objet::Gardienne | Objet::NidAuSol(_) | Objet::Poussin | Objet::Chiffon => crate::memoire::objet(m, l, o, a),
        Objet::Sirene | Objet::SousMarin => crate::rares::objet(m, l, o, a),
        Objet::Luge | Objet::RougeGorge => crate::hiver::objet(m, l, o, a),
        Objet::Hamac | Objet::Chevalet | Objet::Tableau | Objet::Miroir | Objet::Chateau | Objet::PetitTentacule | Objet::Gateau | Objet::Poste | Objet::PosteVole | Objet::Talkie | Objet::Fil | Objet::Vis => crate::vie::objet(m, l, o, a),
        Objet::OeufPaques(_) | Objet::Seau | Objet::TableDeux | Objet::Traineau | Objet::Renne | Objet::Feuilles | Objet::Chaise | Objet::Boule | Objet::Pendule => crate::annee::objet(m, l, o, a),
        Objet::Meteore => meteore(m, l, a), Objet::Casserole => avec(en(a.x, a.y) * rot(m.t * 9.0), || casserole(l)), Objet::PhareNeuf => phare_neuf(m, l, a),
        Objet::Toit => avec(en(a.x, a.y) * rot((m.t * 2.6).sin() * 0.12) * en(0.0, 22.0), || crate::decor::dome(l, m.phare.toit_perdu)),
        // Plus elle s'approche de l'île neuve, au loin, plus elle est petite.
        Objet::Goeland => { let k = if m.objets.contains_key(&Objet::PhareNeuf) { lisse((a.x - 280.0) / 90.0) } else { 0.0 }; let b = crate::bricoles::ballade(m); avec(en(a.x + b.x, a.y + b.y) * ech(1.0 - 0.25 * k, 1.0 - 0.25 * k) * en(-a.x, -a.y), || mouette(m, l, a)); } Objet::Inspecteur => inspecteur(m, l, a), Objet::Valise => avec(en(a.x, a.y + 1.0), || valise(l)), Objet::Navire => navire(m, l, a), Objet::Cargo => cargo(m, l, a), Objet::ParapluieVole => parapluie_vole(m, l, a), Objet::Bonhomme => bonhomme(m, l, a), Objet::Oeuf => oeuf(m, l, a), Objet::Pierre => pierre(l, a), Objet::Croisiere => paquebot(m, l, a),
        Objet::Tortue => crate::chutes::voisine(m, l, a, || tortue(m, l, a, false)), Objet::BebeTortue => tortue(m, l, a, true), Objet::Canard => canard(m, l, a),
        Objet::Poulpe => poulpe(m, l, a), Objet::TentaculeG => tentacule(m, l, a, true), Objet::TentaculeD => tentacule(m, l, a, false),
        Objet::Soucoupe => soucoupe(m, l, a), Objet::Main => main_geante(l, a), Objet::Scooter => scooter(m, l, a),
        Objet::Barque => { coque(l, a.x, y, true); coque(l, a.x, y, false); ecume(m, l, a.x, y + 4.0, 40.0); }
        Objet::Caisse => { avec(ici, || caisse(l, m.temps.noel())); if eau { ecume(m, l, a.x, y + 6.0, 18.0); } }
        Objet::Bouteille => { avec(ici * rot(if eau { (t * 2.0).sin() * 0.3 } else { t * 9.0 }), || bouteille(l)); if eau { ecume(m, l, a.x, y + 2.6, 12.0); } }
        Objet::Poisson if crate::seau::dans_le_seau(m, o) => {}
        Objet::Poisson | Objet::Botte | Objet::Conserve | Objet::Pneu | Objet::Reveil | Objet::Calecon | Objet::PecheInterdite if crate::canne::au_bout(m, o) => crate::canne::pendue(m, l, o, a),
        Objet::Conserve | Objet::Pneu | Objet::Reveil | Objet::Calecon | Objet::PecheInterdite => crate::canne::lachee(m, l, o, a),
        // Il est dessiné la tête à gauche : quand il part à droite, on le retourne.
        Objet::Poisson => avec(ici * ech(if a.v > 0.0 && !a.gauche { -1.0 } else { 1.0 }, 1.0) * rot(if marche && !eau { (t * 16.0).sin() * 0.4 } else { 0.0 }), || poisson(l)),
        Objet::Botte => avec(ici * rot(if marche && a.v > 50.0 { t * 10.0 } else { 0.0 }), || botte(l)),
        Objet::Pizza => avec(ici, || { arrondi(-7.0, -2.0, 14.0, 3.6, 0.6, l.c(0xf0d8b0)); rect(-7.0, 0.4, 14.0, 1.2, l.o(0xd8b88c)); arrondi(-2.4, -1.5, 4.8, 1.6, 0.6, l.c(0xe0584c)); }),
        Objet::Casquette => avec(en(a.x, y + 4.0), || crate::heros::coiffe_du_jour(m, l)),
        Objet::Citrouille => avec(en(a.x, y + 1.0), || {
            for (x, w) in [(-5.0, 4.2), (5.0, 4.2), (-2.6, 4.6), (2.6, 4.6)] { ovale(x, -5.6, w, 6.0, l.pres(0.4).c(0xe88640)); } ovale(0.0, -5.6, 4.4, 6.2, l.pres(0.4).c(0xf79a4c)); courbe(vec2(0.0, -11.0), vec2(0.6, -14.0), vec2(3.0, -14.0), 1.6, 1.0, l.c(0x7a9a5e));
            lueur(0.0, -5.0, 20.0, 18.0, hex(0xffb44c), 0.5 + 0.1 * (t * 7.0).sin()); let j = hex(0xffe48c); trace("M-5 -6.500L-2.800 -10L-1 -6.500Z", j); trace("M5 -6.500L2.800 -10L1 -6.500Z", j); trace("M-5.500 -4.500L-3 -3.800L-1.800 -4.600L0 -3.600L1.800 -4.600L3 -3.800L5.500 -4.500C4 -0.500 -4 -0.500 -5.500 -4.500Z", j);
        }),
        Objet::Fantome => avec(en(a.x, y + (t * 3.0).sin() * 1.6) * ech(f, 1.0), || {
            lueur(0.0, 0.0, 24.0, 24.0, hex(0xdce4ff), 0.4); let s = (t * 5.0).sin();
            let mut v = vec![vec2(-6.5, 8.0)]; v.extend((0..=12).map(|i| { let a = 3.1416 + i as f32 / 12.0 * 3.1416; vec2(a.cos() * 6.5, -2.0 + a.sin() * 8.0) })); v.extend((0..=12).map(|i| { let k = i as f32 / 12.0; vec2(6.5 - 13.0 * k, 8.0 + (k * 12.6 + s).sin() * 1.8) }));
            forme(&v, P::V(-10.0, hex(0xffffff), 10.0, alpha(hex(0xd4dcf8), 0.75))); for x in [-0.6, 3.4] { ovale(x, -3.4, 1.1, 1.7, hex(0x2a2c48)); } ovale(1.4, 1.0, 1.4, 1.8, hex(0x2a2c48)); for x in [-2.8, 5.2] { ovale(x, -0.8, 1.2, 0.7, alpha(hex(0xf0a0b0), 0.7)); }
        }),
        Objet::Crabe if crate::crabe::vedette(m) => {}
        Objet::Crabe => match crate::soleil::crabe(m) {
            // Figé en plein élan, sur trois pattes.
            Some((penche, s)) => avec(en(a.x + s * 2.0, a.y - 0.6) * rot(penche), || crabe(l, 0.1, true)),
            None => avec(en(a.x, a.y + 0.5 - crate::belles::rythme(m) * 1.6), || crabe(l, t, marche)),
        },
        Objet::Goelands => crate::voleurs::bande_de_voleurs(m, l),
        Objet::Pingouin => crate::pingouin::objet(m, l, a),
        Objet::Iceberg => {
            avec(crate::choc::glace(m) * en(a.x, y), || { trace("M-36 2L-30 -10L-22 -13L-14 -26L-7 -24L1 -38L9 -27L16 -24L24 -12L32 -8L37 2Z", P::V(-38.0, l.c(0xffffff), 2.0, l.c(0xc8e6f4))); trace("M1 -38L9 -27L16 -24L24 -12L32 -8L37 2L10 2L14 -10L5 -20Z", l.o(0xb4dcf0)); trace("M-14 -26L-7 -24L-10 -12L-20 2L-26 2L-20 -8Z", alpha(l.o(0xb4dcf0), 0.55)); });
            ecume(m, l, a.x, y + 2.0, 78.0);
        }
        Objet::Girafe => avec(en(a.x, a.y + 1.0), || {
            let (b, s) = (l.c(0xe8bc80), l.o(0xd4a068));
            ovale(1.0, 0.4, 13.0, 1.6, alpha(l.o(0x4c5040), 0.4)); for (x, c) in [(-6.0, s), (6.0, s), (-9.0, b), (3.0, b)] { ligne(x, -16.0, x - 1.0, 0.0, 2.2, c); } arrondi(-11.5, -25.0, 19.0, 10.0, 3.0, b); arrondi(-11.5, -19.0, 19.0, 4.0, 2.0, s); courbe(vec2(4.0, -20.0), vec2(9.0, -34.0), vec2(8.0, -50.0), 6.0, 3.6, b); courbe(vec2(6.0, -22.0), vec2(10.8, -34.0), vec2(9.4, -50.0), 1.8, 1.0, s);
            avec(en(10.0, -53.0) * rot(0.15), || { arrondi(-4.0, -3.0, 11.0, 5.6, 2.4, b); for x in [-1.6, 1.0] { ligne(x, -2.6, x, -6.4, 0.8, s); rond(x, -6.8, 1.0, l.o(0x8a5c40)); } rond(1.0, -0.8, 0.7, l.o(0x2a2436)); rond(5.6, 0.0, 0.5, l.o(0x8a5c40)); });
            for (x, y, r) in [(-7.0, -21.0, 1.9), (-1.0, -22.0, 2.1), (3.6, -19.0, 1.6), (7.0, -31.0, 1.4), (8.0, -39.0, 1.2), (-4.0, -18.0, 1.2)] { rond(x, y, r, l.o(0xb87c50)); } for (x, y) in [(-11.0, -24.0), (6.6, -17.6), (6.0, -25.0)] { rond(x, y, 0.8, l.c(0xc8d0dc)); }
        }),
        Objet::Tabouret => avec(en(a.x, a.y + 1.0) * rot(0.05), || { ligne(-4.6, -8.0, -6.6, 0.0, 1.8, l.o(0xd4a068)); ligne(4.6, -8.0, 5.6, -2.4, 1.8, l.o(0xd4a068)); ligne(0.4, -8.0, 0.8, 0.4, 1.8, l.c(0xe8bc80)); arrondi(-7.5, -10.4, 15.0, 3.2, 1.4, l.c(0xf0ca90)); }),
        Objet::Parachute => avec(en(a.x + (t * 1.7).sin() * 2.4, a.y) * rot((t * 1.7).cos() * 0.06), || {
            for x in [-20.0, -7.0, 7.0, 20.0] { ligne(x, -34.0, x * 0.35, -8.0, 0.4, l.o(0x6a5870)); } voile_parachute(l, 0x6f9db4, 0xffe6c4, 1.0);
            arrondi(-14.0, -9.0, 28.0, 10.0, 0.8, l.c(0xe0b47c)); rect(6.0, -9.0, 8.0, 10.0, l.o(0xd0a06c)); rect(-14.0, -5.4, 28.0, 1.4, l.c(0xf4e6d0)); avec(en(-6.0, -4.0) * rot(-0.1), || arrondi(-3.0, -2.2, 6.0, 4.4, 0.5, l.c(0xfff6e8))); ligne(-8.0, -4.6, -4.0, -5.0, 0.6, l.o(0x59606e));
        }),
        Objet::Aileron => { avec(en(a.x, y) * ech(f, 1.0), || { trace("M-8 1C-4 -4 -3 -12 5 -15C3 -9 4.500 -4 8 1Z", l.c(0x8c9cb4)); trace("M5 -15C3 -9 4.500 -4 8 1L2 1C1 -4 2 -10 5 -15Z", l.o(0x748498)); }); ecume(m, l, a.x, y + 1.0, 28.0); }
        Objet::NuagePerso => {
            let h = (sol(a.x) - a.y - 8.0).max(0.0);
            for i in 0..18 { let k = (t * 1.5 + hasard(i)).fract(); let x = a.x - 12.0 + hasard(i + 20) * 24.0; ligne(x, y + 5.0 + k * h, x - 0.4, y + 9.0 + k * h, 0.55, alpha(l.c(0xa8dcf8), 0.85)); }
            coupe(y + 6.0, || avec(en(a.x, y), || { for (x, dy, r) in [(-11.0, 2.0, 7.0), (0.0, -3.0, 10.0), (11.0, 1.0, 7.5)] { rond(x, dy, r, P::V(-12.0, l.c(0x9a9eb4), 6.0, l.o(0x74788e))); } }));
            for d in [-3.6, 3.6] { ovale(a.x + d, y - 1.0, 1.0, 1.5, l.o(0x2a2436)); ligne(a.x + d - 1.6 * d.signum() * -1.0, y - 4.0, a.x + d - 1.4 * d.signum(), y - 3.0, 0.8, l.o(0x2a2436)); } courbe(vec2(a.x - 2.0, y + 3.0), vec2(a.x, y + 1.6), vec2(a.x + 2.0, y + 3.0), 0.7, 0.7, l.o(0x2a2436));
        }
        Objet::Crabes => {
            let n = ((a.age * 1.3) as i32).clamp(1, 11);
            for i in 0..n {
                let cote = if i % 2 == 0 { 1.0 } else { -1.0 };
                let but = a.x + cote * ((i + 1) / 2) as f32 * 15.0;
                let k = ((a.age - i as f32 / 1.3) / 1.6).clamp(0.0, 1.0);
                let depart = if cote > 0.0 { 366.0 } else { 114.0 };
                let cx = depart + (but - depart) * k;
                let danse = m.effet(Effet::Disco).is_some() && k >= 1.0;
                let (dx, dy, r) = if danse { let s = (t * 6.3).sin(); ((t * 3.15).sin() * 3.4, -s.abs() * 6.0, (t * 3.15).sin() * 0.3) } else { (0.0, 0.0, 0.0) };
                avec(en(cx + dx, sol(cx) + 2.0 + dy) * rot(r), || crabe(&l.pres(0.4 * l.nuit), t, k < 1.0));
            }
        }
        Objet::Bouteilles => for i in 0..120 {
            // Elles tombent une à une et s'entassent.
            let k = a.age - (i as f32).sqrt() * 0.27;
            if k < 0.0 { continue; }
            let rang = (i as f32 / 120.0 * 6.0).floor();
            let dx = (hasard(i * 3) - 0.5) * (66.0 - rang * 9.6);
            let but = sol(a.x + dx) - 3.0 - rang * 6.0;
            let y = -14.0 + k * k * 260.0;
            // Puis le tas s'écroule du côté de la mer.
            let fuit = a.y * (0.7 + hasard(i + 33) * 0.9 + rang * 0.12); let x = a.x + dx + fuit;
            if fuit > 0.0 { let bas = if x < 372.0 { sol(x) - 2.0 } else { 204.0 + (x - 372.0) * 1.6 + 10.0 }; if bas > 236.0 { continue; } avec(en(x, but.max(bas.min(but + fuit * 0.8)).min(bas.max(but))) * rot(hasard(i * 7) * 6.0 + fuit * 0.12), || avec(ech(1.5, 1.5), || bouteille(l))); continue; }
            avec(en(a.x + dx, y.min(but)) * rot(if y < but { k * 8.0 } else { hasard(i * 7) * 6.0 }), || avec(ech(1.5, 1.5), || bouteille(l)));
        },
        Objet::Baleine => {
            let s = 201.0;
            let y = a.y + (t * 1.2).sin() * 0.8;
            coupe(s, || avec(en(a.x, y), || {
                trace("M-32 22C-34 2 -20 -8 0 -7C18 -6 24 6 34 4C38 3 40 -2 40 -6L46 -4C46 10 36 22 20 24Z", P::V(-8.0, l.c(0x7a9cc4), 20.0, l.o(0x5c7cac)));
                avec(en(42.0, -5.0) * rot((t * 1.4).sin() * 0.14), || trace("M-2 1C-6 -5 -12 -6 -13 -5C-10 -1 -6 2 0 2C6 2 12 -2 14 -7C10 -7 4 -4 2 1Z", l.o(0x5c7cac)));
                rond(-20.0, 5.0, 1.5, l.o(0x20202c)); rond(-20.5, 4.5, 0.5, WHITE); courbe(vec2(-31.0, 9.0), vec2(-24.0, 13.0), vec2(-16.0, 10.0), 0.8, 0.6, l.o(0x40587c)); ovale(-14.0, 7.6, 3.0, 1.6, alpha(l.c(0xf0a0a8), 0.5));
                crate::degats::enrhumee(m, l);
            }));
            if y < 194.0 { for i in 0..22 { let k = (t * 0.8 + i as f32 / 22.0).fract(); let d = (hasard(i) - 0.5) * 26.0; rond(a.x - 8.0 + d * k, y - 7.0 - (k * 3.0).sin() * 24.0, 1.3 * (1.0 - k * 0.5), alpha(l.c(0xe8f8ff), 0.9 * (1.0 - k * 0.6))); } }
            crate::numeros::ombre_de_bateau(m, l, a.x, y);
            if a.y < 201.0 { ecume(m, l, a.x, s, 72.0); }
        }
    }
}
pub fn voile_parachute(l: &Lumiere, c1: u32, c2: u32, g: f32) {
    // Voile de 52 de large, bas à y = -34.
    for i in 0..6 {
        let (a, b) = (i as f32 / 6.0, (i + 1) as f32 / 6.0);
        let q = |k: f32| { let u = k * 2.0 - 1.0; vec2(u * 26.0, -34.0 - 24.0 * g * (1.0 - u * u).max(0.0).sqrt()) };
        let mut v: Vec<Vec2> = (0..=6).map(|j| q(a + (b - a) * j as f32 / 6.0)).collect();
        v.extend((0..=5).map(|j| { let k = j as f32 / 5.0; vec2((b + (a - b) * k) * 52.0 - 26.0, -34.0 - (k * 3.14).sin() * 2.6 * g) }));
        let c = if i % 2 == 0 { c1 } else { c2 };
        forme(&v, if i >= 4 { l.o(c) } else { l.c(c) });
    }
}
