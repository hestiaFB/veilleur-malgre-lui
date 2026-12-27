//! Les événements qui se greffent sur les scènes : ce qu'on porte de drôle, et les effets d'une seule fois.
use crate::decor::Vue;
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use crate::trucs::dessin;
use macroquad::prelude::*;

// ------------------------------------------------------------------ Ce qu'il porte

pub fn poil(m: &Monde) -> Option<Habit> { [Habit::Ressort, Habit::Couchee, Habit::Allumee, Habit::Gelee, Habit::Herissee].into_iter().find(|h| m.porte(*h).is_some()).or((m.heros.pose == Pose::Trempe).then_some(Habit::Algues)) }
pub fn teint(m: &Monde) -> Option<u32> { if m.porte(Habit::Bleu).is_some() { Some(0x4c70c8) } else if m.porte(Habit::SeptCouleurs).is_some() { Some(0xf07848) } else { None } }
pub fn sans_casquette(m: &Monde) -> bool { m.habits.iter().any(|h| matches!(h.0, Habit::Tete(k) if k != Truc::CasquetteRouge) || h.0 == Habit::Main(Truc::CasquetteCaneton)) || rouge(m) || m.gag(Gag::Echange).is_some() || crate::tenue::sport(m) || crate::jeux::tete_nue(m) }
/// La casquette rouge est sur l'une des deux îles, jamais sur les deux.
fn rouge(m: &Monde) -> bool { m.gag(Gag::Echange).is_none() && m.porte(Habit::Tete(Truc::CasquetteRouge)).is_some() != crate::memorables::est_voisine() }
/// La couleur de ses jambes et de ses pieds, s'ils ont changé.
pub fn jambe(m: &Monde, l: &Lumiere, fond: bool) -> Option<(Color, Color)> {
    let c = |c: u32| if fond { l.o(c) } else { l.c(c) };
    if crate::tenue::sport(m) { return Some((c(0xf6c6a2), c(0xe8503c))); }
    if m.porte(Habit::SeptCouleurs).is_some() { return Some((c(0x5078d8), c(0x8c5cc8))); }
    if m.porte(Habit::PiedNu).is_some() && !fond { return Some((c(0x4a6690), c(0xf6c6a2))); }
    None
}
/// La moustache, quand elle n'en fait qu'à sa tête. Dans le repère de la tête.
pub fn moustache(l: &Lumiere, h: Habit, t: f32) {
    const POIL: u32 = 0x8a6656;
    match h {
        Habit::Ressort => for s in [-1.0, 1.0] { let k = (t * 17.0).sin(); let long = 7.0 + k * 3.4; let v: Vec<(Vec2, f32)> = (0..=30).map(|i| { let u = i as f32 / 30.0; let a = u * 25.0; (vec2(2.9 + s * (0.6 + u * long), 2.6 + a.sin() * 1.5 + u * 1.2), 1.1) }).collect(); ruban(&v, l.c(POIL)); },
        Habit::Couchee => { let b = (t * 40.0).sin() * 0.4; for (y, w) in [(1.8, 12.0), (3.0, 10.0)] { courbe(vec2(3.6, y), vec2(-3.0, y - 0.8 + b), vec2(3.0 - w, y - 0.4 - b), 2.0, 0.6, l.c(POIL)); } }
        // Mouillée : elle pend, des deux côtés.
        Habit::Algues => { for s in [-1.0, 1.0] { let b = (t * 2.2 + s).sin() * 0.3; courbe(vec2(2.9, 2.2), vec2(2.9 + s * 4.2, 1.8), vec2(2.9 + s * 3.9 + b, 8.4), 2.6, 0.7, l.c(POIL)); courbe(vec2(2.9, 2.6), vec2(2.9 + s * 2.4, 2.8), vec2(2.9 + s * 2.1 + b, 7.0), 2.2, 0.7, l.o(POIL)); } }
        Habit::Gelee => { trace("M-0.700 4.500C0 1.600 1.800 1.200 2.900 1.800C4 1.200 5.700 1.600 6.300 4.300C5 4 3.900 3.300 2.900 2.700C2 3.400 0.700 4.300 -0.700 4.500Z", l.c(0xcfeaf8)); for (x, h) in [(-0.4, 3.4), (1.0, 2.4), (4.6, 2.4), (6.0, 3.8)] { poly(&[vec2(x - 0.6, 3.6), vec2(x + 0.6, 3.6), vec2(x, 3.6 + h)], l.c(0xeaf8ff)); } eclat(5.4, 2.4, 1.6, l.c(0xffffff)); }
        // Comme une brosse, dans tous les sens.
        Habit::Herissee => for i in 0..13 { let a = -3.0 + i as f32 * 0.24; let u = Vec2::from_angle(a); courbe(vec2(2.9, 2.6), vec2(2.9, 2.2) + u * 4.0, vec2(2.9, 2.2) + u * (6.4 + (i % 2) as f32 * 1.8), 1.5, 0.5, l.c(POIL)); },
        Habit::Allumee => { let q = 0.75 + 0.25 * (t * 9.0).sin(); lueur(2.9, 3.0, 20.0 * q, 14.0 * q, hex(0xffe07a), 0.9); trace("M-1.600 4C-1 1 1.800 1 2.900 1.800C4 1 6.600 1 7.400 4C5.600 3.600 4.200 3.400 2.900 2.900C1.800 3.400 0.200 3.800 -1.600 4Z", hex(0xfff2a8)); }
        _ => {}
    }
}
/// Dans le repère de la tête.
pub fn sur_la_tete(m: &Monde, l: &Lumiere, _f: f32) {
    if rouge(m) { avec(en(0.0, -3.6), || dessin(m, l, Truc::CasquetteRouge, 9.0)); }
    crate::memorables::grimace(m, l); crate::bricoles::crasse(m, l); crate::bain::marques(m, l); crate::parapluie::suie(m, l);
    for (h, q) in &m.habits { match h {
        Habit::Tete(Truc::CasquetteRouge) => {}
        Habit::Tete(k) => avec(en(0.0, -3.6), || dessin(m, l, *k, *q)),
        Habit::Sport => crate::tenue::bandeau(l, m.t, 1.0),
        Habit::Algues => crate::vague::algues(l, m.t),
        Habit::AmpouleBouche => { lueur(6.6, 4.0, 60.0, 60.0, hex(0xffe890), 0.8); rond(6.6, 4.0, 3.0, hex(0xfffbe0)); rect(2.6, 3.0, 2.2, 2.0, l.o(0x8a94a4)); }
        Habit::SeptCouleurs => { for (i, c) in [0xf05048, 0xf79a3c, 0xffdc50].into_iter().enumerate() { rect(-4.6, -5.4 + i as f32 * 1.7, 9.0, 1.7, alpha(l.c(c), 0.55)); } }
        _ => {}
    } }
}
/// Dans le repère du buste : les hanches à l'origine, le cou à y = -11.
pub fn sur_le_torse(m: &Monde, l: &Lumiere, f: f32) {
    let t = m.t;
    let pull = |c1: u32, c2: u32| { trace("M-4.300 -1L-4.500 -8C-4.500 -10.600 -2.600 -11 0 -11C2.600 -11 4.500 -10.600 4.500 -8L4.300 -1L4.600 2C2 3 -2 3 -4.600 2Z", l.c(c1)); for y in [-8.4, -5.0, -1.6] { let v: Vec<(Vec2, f32)> = (0..=8).map(|i| (vec2(-4.3 + i as f32 * 1.08, y + if i % 2 == 0 { 0.7 } else { -0.7 }), 0.8)).collect(); ruban(&v, l.c(c2)); } };
    for (h, q) in &m.habits { match h {
        Habit::Tache => crate::crachat::tache(l, *q),
        Habit::Raye => { trait_(vec2(-4.2, -9.0), vec2(-4.6, 3.6), 2.2, l.c(0xe8503c)); trait_(vec2(-4.4, -8.0), vec2(-4.6, 0.0), 0.6, l.c(0xff9a80)); }
        Habit::SeptCouleurs => for (i, c) in [0xffdc50, 0x9cd860, 0x50b870, 0x48b0c8, 0x5078d8].into_iter().enumerate() { rect(-4.6, -11.0 + i as f32 * 3.1, 9.2, 3.2, l.c(c)); },
        // La mouette a dormi là. Tout le reste a bronzé.
        Habit::Silhouette => avec(en(0.6, -1.0) * ech(0.52, 0.62), || { trace("M-7.600 -4C-5 -8.600 0 -10 3 -8.400C5.400 -6.600 4.400 -2.600 1 -1.600C-2 -0.900 -5 -2 -7.600 -4Z", l.c(0xffffff)); rond(3.6, -10.4, 3.0, l.c(0xffffff)); trace("M6 -11L10.600 -9.800L6 -9Z", l.c(0xffffff)); }),
        Habit::Bleu => for (x, y) in [(-1.0, -8.0), (2.0, -6.4), (0.0, -3.0)] { ovale(x, y, 0.9, 1.4, l.c(0x4c70c8)); },
        Habit::SansManteau => pull(0xfff3de, 0x34507c),
        // La troisième manche pend devant. Elle bat un peu, toute seule.
        Habit::Pull => { pull(0xd8584c, 0xfff3de); let b = (t * 2.0).sin(); let v: Vec<(Vec2, f32)> = (0..=8).map(|i| { let k = i as f32 / 8.0; (vec2(1.6 + k * 3.0 + b * k * 1.2, -7.0 + k * 12.0), 3.4) }).collect(); ruban(&v, l.o(0xc84a40)); ruban(&v.iter().map(|p| (p.0, p.1 - 0.8)).collect::<Vec<_>>(), l.c(0xe8685a)); let (p, _) = v[8]; rect(p.x - 1.8, p.y - 0.8, 3.6, 1.6, l.c(0xfff3de)); }
        Habit::Aimant => for (i, (x, y, a, k)) in [(-6.4, -6.0, -1.2, Truc::Marteau), (6.0, -2.0, 0.8, Truc::Clou), (-5.0, 3.0, 2.0, Truc::Clou), (5.4, 4.0, -0.6, Truc::Manivelle), (0.0, -3.0, 0.2, Truc::PieceRadio)].into_iter().enumerate() { let k0 = lisse(q * 2.2 - i as f32 * 0.35); if k0 > 0.0 { let u = vec2(x, y).normalize_or(vec2(1.0, 0.0)) * (1.0 - k0) * 70.0; avec(en(x + u.x * f, y + u.y) * rot(a + (1.0 - k0) * 9.0), || dessin(m, l, k, 9.0)); } },
        Habit::Tonneau => avec(en(0.0, 9.6), || dessin(m, l, Truc::Tonneau, 9.0)),
        _ => {}
    } }
}
pub fn au_pied(m: &Monde, l: &Lumiere, i: usize, p: Vec2) {
    if m.porte(Habit::Glacons).is_some() { arrondi(p.x - 4.4, p.y - 2.6, 9.6, 5.4, 1.2, alpha(l.c(0xbfe8fc), 0.8)); ligne(p.x - 3.0, p.y - 1.6, p.x - 3.0, p.y + 1.0, 0.7, l.c(0xffffff)); }
    if i == 1 { if let Some(q) = m.porte(Habit::PiedEnFeu) { flammes(p.x + 1.0, p.y + 2.0, 0.9 * lisse(q / 0.3), m.t); } }
}
/// Un petit feu, posé en (x, y).
pub fn flammes(x: f32, y: f32, k: f32, t: f32) {
    lueur(x, y - 5.0 * k, 22.0 * k, 20.0 * k, hex(0xffa040), 0.6);
    for (i, c) in [0xf0642c, 0xffa83c, 0xffe48a].into_iter().enumerate() { let e = k * (1.0 - i as f32 * 0.28); for d in [-1.0, 0.0, 1.0] { let h = (11.0 + 3.0 * (t * 13.0 + d * 2.0 + i as f32).sin()) * e * if d == 0.0 { 1.0 } else { 0.7 }; let b = x + d * 2.6 * e; forme(&[vec2(b - 2.4 * e, y), vec2(b - 1.6 * e, y - h * 0.5), vec2(b + (t * 9.0 + d).sin() * e, y - h), vec2(b + 1.8 * e, y - h * 0.5), vec2(b + 2.4 * e, y)], hex(c)); } }
}
/// Ce qu'il tient, dans son repère à lui.
pub fn en_main(m: &Monde, l: &Lumiere, mains: [Vec2; 2], ep: Vec2, f: f32) {
    crate::bricoles::pliage(m, l, mains);
    for (h, q) in &m.habits { match h {
        Habit::Tache => crate::crachat::manche(l, ep, *q),
        // Son parapluie fermé, c'est sa guitare.
        Habit::Main(Truc::Parapluie) if m.heros.pose == Pose::Guitare => { let u = (mains[1] - mains[0]).normalize_or_zero(); let (a, b) = (mains[0] - u * 7.0, mains[1] + u * 7.0); let n = vec2(-u.y, u.x); trait_(a, b, 1.0, l.o(0x59606e)); poly(&[a - u * 1.0, a + u * 1.0 + n * 3.4, a + u * 9.0 + n * 1.6, a + u * 17.0, a + u * 9.0 - n * 1.6, a + u * 1.0 - n * 3.4], l.c(0xe8604c)); poly(&[a - u * 1.0, a + u * 1.0 + n * 1.2, a + u * 17.0, a + u * 1.0 - n * 1.2], l.c(0xfff3de)); courbe(b, b + u * 4.0, b + u * 3.0 - n * 3.4, 1.2, 1.2, l.o(0x8a5c40)); for p in mains { rond(p.x, p.y, 1.5, l.c(0xf6c6a2)); } }
        // Le geste a déjà sa tasse, ou son éponge.
        Habit::Main(Truc::Tasse | Truc::Porcelaine) if m.heros.pose == Pose::Boit => {}
        Habit::Main(Truc::Savon) if m.heros.pose == Pose::Frotte => {}
        Habit::Main(k) => avec(en(mains[1].x, mains[1].y) * rot(incline(*k)) * if ecrit(*k) { ech(f, 1.0) } else { ech(1.0, 1.0) }, || dessin(m, l, *k, *q)),
        // Le parapluie se tient au-dessus de la tête, quoi que fasse l'autre main.
        Habit::Autre(Truc::Parapluie) => avec(en(ep.x - 3.4, ep.y + 2.0) * rot(0.08 + (m.t * 1.7).sin() * 0.03), || dessin(m, l, Truc::Parapluie, *q)),
        Habit::Autre(k) => avec(en(mains[0].x, mains[0].y) * rot(incline(*k)) * if ecrit(*k) { ech(f, 1.0) } else { ech(1.0, 1.0) }, || dessin(m, l, *k, *q)),
        // Il bat comme un cœur.
        Habit::Pouce => { let b = 1.0 + 0.22 * (m.t * 6.0).sin().max(0.0); let u = (mains[1] - ep).normalize_or_zero(); let p = mains[1] + u * 0.8 + vec2(0.0, -1.0); let r = 3.6 * b * lisse(q / 0.2); lueur(p.x, p.y, r * 3.0, r * 3.0, hex(0xff5040), 0.35 * (b - 1.0) * 4.0); ovale(p.x, p.y, r, r * 1.15, l.c(0xf0402c)); ovale(p.x - r * 0.3, p.y - r * 0.4, r * 0.35, r * 0.28, l.c(0xffb0a0)); for i in 0..3 { let a = -2.2 + i as f32 * 0.6; let w = Vec2::from_angle(a); trait_(p + w * (r + 1.4), p + w * (r + 2.6 + b), 0.6, alpha(l.c(0xf0402c), 0.9)); } }
        _ => {}
    } }
}
/// Ce qui se lit ne se retourne pas quand il se tourne.
fn ecrit(k: Truc) -> bool { matches!(k, Truc::Pancarte(_) | Truc::Notice | Truc::Constat | Truc::Facture | Truc::Journal | Truc::Page) }
fn incline(k: Truc) -> f32 { match k { Truc::Bouteille => 1.2, Truc::Mouchoir => 0.0, Truc::Chrono => 0.0, _ => 0.0 } }

// ------------------------------------------------------------------ Ce que porte la mouette

/// Au bout du bec, dans le repère de sa tête posée.
pub fn bec(m: &Monde, l: &Lumiere) { for (h, q) in &m.habits { if let Habit::Bec(k) = h { avec(en(8.0, -1.0) * rot(pend(*k)), || dessin(m, l, *k, *q)); } } }
/// Ce qui pend au bec pend vers le bas.
fn pend(k: Truc) -> f32 { match k { Truc::Botte => 0.3, Truc::Chaussette => 0.2, Truc::Crayon => 1.2, _ => 0.0 } }
pub fn mouette_posee(m: &Monde, l: &Lumiere, _rit: bool) {
    let t = m.t;
    if m.gag(Gag::Plonge).is_some() && m.objets.get(&Objet::Goeland).is_some_and(|a| a.y > 236.0) { crate::rares::vedette(l, t); }
    for (h, q) in &m.habits { match h {
        Habit::Chapeau(Truc::Lunettes) => avec(en(5.2, -11.4), || dessin(m, l, Truc::Lunettes, *q)),
        Habit::Chapeau(k) => avec(en(3.6, -13.6), || dessin(m, l, *k, *q)),
        Habit::Patte(k) => avec(en(4.6, -4.6), || dessin(m, l, *k, *q)),
        Habit::MouetteMoustache => avec(en(3.6, -12.4) * ech(0.9, 0.9), || trace("M-0.700 4.500C0 1.600 1.800 1.200 2.900 1.800C4 1.200 5.700 1.600 6.300 4.300C5 4 3.900 3.300 2.900 2.700C2 3.400 0.700 4.300 -0.700 4.500Z", l.c(0x8a6656))),
        Habit::MouetteScotch => { for (y, a) in [(-7.6, 0.2), (-5.4, -0.15), (-3.4, 0.1)] { avec(en(-1.6, y) * rot(a), || rect(-6.6, -1.0, 13.0, 2.0, l.c(0xc8d4dc))); } avec(en(6.6, -10.0) * rot(0.1), || rect(-2.6, -0.9, 5.6, 1.9, l.c(0xc8d4dc))); }
        Habit::MouetteRouge => for x in [-0.8, 1.0] { ovale(x + 0.3, 0.0, 1.6, 0.7, l.c(0xe8503c)); },
        // Trois boules, une carotte. Elle ne trouve pas ça drôle.
        Habit::MouetteNeige => { let c = l.c(0xfbfdff); let o = l.o(0xd4e4f0); rond(-0.6, -5.0, 7.2, o); rond(-1.0, -5.4, 6.8, c); rond(1.4, -13.4, 4.8, o); rond(1.1, -13.8, 4.5, c); for x in [0.6, 3.0] { rond(x, -14.6, 0.6, l.o(0x20202c)); } trace("M4 -14L10 -12.800L4 -12.400Z", l.c(0xf7863c)); ligne(-7.0, -8.0, -11.0, -11.0, 0.7, l.o(0x6a4c40)); let _ = t; }
        _ => {}
    } }
}
pub fn mouette_en_vol(m: &Monde, l: &Lumiere) {
    for (h, q) in &m.habits { match h {
        Habit::Bec(k) => avec(en(8.6, -0.6) * rot(pend(*k)), || dessin(m, l, *k, *q)),
        Habit::Chapeau(Truc::Lunettes) => avec(en(5.4, -1.8), || dessin(m, l, Truc::Lunettes, *q)),
        Habit::Chapeau(k) => avec(en(4.8, -3.0), || dessin(m, l, *k, *q)),
        Habit::Patte(k) => avec(en(-1.4, 6.0), || dessin(m, l, *k, *q)),
        Habit::MouetteMoustache => avec(en(3.4, -3.4) * ech(0.9, 0.9), || trace("M-0.700 4.500C0 1.600 1.800 1.200 2.900 1.800C4 1.200 5.700 1.600 6.300 4.300C5 4 3.900 3.300 2.900 2.700C2 3.400 0.700 4.300 -0.700 4.500Z", l.c(0x8a6656))),
        _ => {}
    } }
}

// ------------------------------------------------------------------ Les effets

/// Ce qui apparaît et s'en va en douceur, sur une durée de `d` secondes.
use crate::gags::passage;
pub fn derriere(m: &Monde, l: &Lumiere, v: &Vue) { crate::degats::derriere(m, l, v); crate::chutes::derriere(m, l, v); crate::gags::derriere(m, l, v); crate::visites::derriere(m, l); }

/// Dans le repère du phare : la galerie à l'origine.
pub fn sur_le_phare(m: &Monde, l: &Lumiere) {
    let t = m.t; crate::gags::sur_le_phare(m, l); crate::degats::sur_le_phare(m, l); crate::chutes::sur_le_phare(m, l); avec(en(-PHARE_X, -GALERIE_Y), || crate::meche::sur_le_phare(m, l)); crate::bricoles::sur_le_phare(m, l); crate::parapluie::sur_le_toit(m, l);
    if let Some(q) = m.gag(Gag::Fraiche) {
        // Elle monte avec le pinceau, elle brille, elle coule un peu. Puis elle sèche.
        let k = lisse(q / 5.0); let a = 1.0 - lisse((q - 50.0) / 8.0); let c = alpha(l.c(0xf84834), a); let haut = 112.0 - 24.0 * k;
        let n = 10; let bas = 112.6; for i in 0..n { let (y0, y1) = (haut + (bas - haut) * i as f32 / n as f32, haut + (bas - haut) * (i + 1) as f32 / n as f32); let (w0, w1) = (crate::decor::tour(y0), crate::decor::tour(y1)); let e = |y: f32, w: f32| -w + 7.0 + (y * 0.9).sin() * 1.2; poly(&[vec2(-w0, y0), vec2(e(y0, w0), y0), vec2(e(y1, w1), y1), vec2(-w1, y1)], c); }
        let w = crate::decor::tour(haut); for i in 0..4 { let x = -w + 0.9 + i as f32 * 1.8; rond(x, haut + (i as f32 * 2.3).sin() * 0.8, 1.2, c); }
        for i in 0..3 { let y = haut + 3.0 + i as f32 * 6.0; if y < bas - 3.0 { ligne(-crate::decor::tour(y) + 1.6, y, -crate::decor::tour(y) + 1.4, y + 3.4, 0.8, alpha(l.c(0xffb4a0), 0.8 * a)); } }
        let e = (t * 0.8).fract() * 3.0; if e < 1.0 { eclat(-crate::decor::tour(98.0) + 3.4, 98.0, 2.6 * (e * 3.1416).sin(), alpha(WHITE, a)); }
    }
}

/// Sur l'île, devant tout le monde.
pub fn sur_l_ile(m: &Monde, l: &Lumiere) {
    let t = m.t; let h = &m.heros; crate::gags::sur_l_ile(m, l); crate::numeros::sur_l_ile(m, l); crate::degats::sur_l_ile(m, l); crate::chutes::sur_l_ile(m, l); crate::belles::sur_l_ile(m, l); crate::bricoles::sur_l_ile(m, l); crate::visites::sur_l_ile(m, l); crate::jeux::sur_l_ile(m, l); crate::cuisine::sur_l_ile(m, l); crate::corde::sur_l_ile(m, l); crate::poids::sur_l_ile(m, l); crate::bain::sur_l_ile(m, l);
    if let Some(q) = m.gag(Gag::Pattes) { let a = 1.0 - lisse((q - 50.0) / 8.0); for i in 0..((q * 4.9) as i32).min(16) { let x = 288.0 - i as f32 * 7.4; let y = sol(x) + if i % 2 == 0 { 0.6 } else { 3.0 }; for d in [-0.7, 0.0, 0.7] { ligne(x + 1.2, y, x - 1.6, y + d * 1.6, 0.7, alpha(l.c(0xe8402c), a)); } } }
    if let Some(q) = m.gag(Gag::Jet) {
        // Tout ce que la bûche avait bu.
        let k = 1.0 - lisse((q - 1.0) / 0.4); let o = vec2(141.0, sol(141.0) - 6.0); let but = vec2(h.x + if h.gauche { -4.0 } else { 4.0 }, h.y - 30.0);
        if q < 1.4 { let mi = (o + but) * 0.5 + vec2(0.0, -7.0); courbe(o, mi, o.lerp(but, lisse(q / 0.12)), 3.0 * k, 6.0 * k, alpha(l.c(0xb4e4f8), 0.9)); courbe(o, mi, o.lerp(but, lisse(q / 0.12)), 1.2 * k, 2.6 * k, l.c(0xf4fcff)); for i in 0..16 { let u = (t * 2.6 + hasard(i)).fract(); let a = hasard(i + 9) * 6.28; rond(but.x + a.cos() * u * 13.0, but.y + a.sin() * u * 10.0 + u * u * 9.0, 1.4 * (1.0 - u) * k, l.c(0xe4f6ff)); } }
    }
    if let Some(q) = m.gag(Gag::Equipage) { if let Some(a) = m.objets.get(&Objet::Navire) { let k = lisse(q / 0.4); for i in 0..6 { let x = a.x - 15.0 + i as f32 * 5.0; let y = a.y - 5.0 - k * 4.0; let b = (t * 9.0 + i as f32 * 1.3).sin(); let c = [0xe8604c, 0x58a8c8, 0xffd050, 0xfff3de, 0x78b860, 0xf79a4c][i]; ligne(x, y, x, y + 4.0, 1.8, l.c(c)); rond(x, y - 1.6, 1.2, l.c(0xf6c6a2)); for d in [-1.0, 1.0] { ligne(x, y + 0.6, x + d * 2.0, y - 2.4 - b * d * 1.2, 0.7, l.c(c)); } } } }
}

/// Devant toute l'île, et parfois tout près de nous.
pub fn devant(m: &Monde, l: &Lumiere, v: &Vue) {
    crate::numeros::devant(m, l, v); crate::degats::devant(m, l, v); crate::chutes::devant(m, l, v); crate::vague::devant(m, l, v); crate::ballon::devant(m, l, v); crate::belles::devant(m, l); crate::cargo_brume::devant(m, l, v);
    if let Some(q) = m.gag(Gag::Reflet) { reflet(m, l, passage(q, 6.3)); }
    for (g, patte) in [(Gag::Page, false), (Gag::Signature, true)] { if let Some(q) = m.gag(g) { page(m, v, q, patte); } }
}
/// La vitre si propre qu'elle fait miroir : tout reste dans les carreaux de la lanterne, derrière leurs montants.
fn reflet(m: &Monde, l: &Lumiere, k: f32) {
    avec(crate::decor::pivot(m) * en(PHARE_X, GALERIE_Y), || {
        rect(-6.8, -17.0, 13.6, 17.0, alpha(hex(0xbfe0f2), 0.94 * k));
        avec(en(0.6, -6.6) * ech(-0.6 * k, 0.6 * k), || crate::heros::buste(m, l, m.heros.pose, m.depuis));
        poly(&[vec2(-5.4, -16.6), vec2(-3.4, -16.6), vec2(-6.2, -6.0), vec2(-6.6, -9.0)], alpha(WHITE, 0.55 * k));
        for x in [-6.8, 6.8] { ligne(x, -17.0, x, 0.0, 0.8, alpha(l.c(0x59606e), k)); }
        eclat(6.4, -16.0, 3.4 * k * (0.7 + 0.3 * (m.t * 5.0).sin()), WHITE);
    });
}
/// Lundi, rien. Mardi, rien. Mercredi, rien.
fn page(m: &Monde, v: &Vue, q: f32, patte: bool) {
    let k = passage(q, 5.4); let encre = hex(0x34507c); let x = ((v.x0 + v.x1) * 0.5 - 80.0).max(v.x0 + 66.0);
    avec(en(x, 82.0 + 20.0 * (1.0 - k)) * rot(-0.05) * ech(k, k), || {
        arrondi(-62.0, -42.0, 124.0, 88.0, 3.0, hex(0x7a4c44)); arrondi(-59.0, -40.0, 59.0, 82.0, 1.0, hex(0xf4ead4)); arrondi(0.0, -40.0, 59.0, 82.0, 1.0, hex(0xfffaec)); rect(-3.0, -40.0, 6.0, 82.0, P::H(-3.0, hex(0xe8dcc4), 3.0, hex(0xfaf2e0)));
        for i in 0..7 { ligne(-53.0, -30.0 + i as f32 * 10.0, -9.0, -30.0 + i as f32 * 10.0, 0.4, hex(0xc8d4e4)); }
        // À gauche, ce qui s'est passé avant : pareil.
        for i in 0..6 { let y = -33.0 + i as f32 * 10.0; ligne(-50.0, y, -46.0, y, 0.9, alpha(encre, 0.6)); courbe(vec2(-40.0, y), vec2(-28.0, y - 0.8), vec2(-14.0, y), 0.7, 0.7, alpha(encre, 0.6)); }
        for i in 0..3 {
            let y = -26.0 + i as f32 * 25.0; let e = lisse((q - 0.6 - i as f32 * 1.1) / 0.8); if e <= 0.0 { continue; }
            crate::decor::chiffres(i as i32 + 1, 9.0, y, 9.0, |p, _| rond(p.x, p.y, 0.8, encre));
            // La mer, sans rien dessus, et ce qu'il en pense.
            rect(18.0, y - 8.0, 22.0 * e, 16.0, hex(0xe4f0f4)); let c: Vec<(Vec2, f32)> = (0..=12).map(|j| { let u = j as f32 / 12.0 * e; (vec2(18.0 + u * 22.0, y + 2.0 + (u * 16.0).sin() * 0.7), 0.8) }).collect(); ruban(&c, encre);
            if e > 0.9 { let (cx, cy) = (49.0, y); for d in [-2.4, 2.4] { ligne(cx + d - 1.2, cy - 2.0, cx + d + 1.2, cy - 2.0, 0.8, encre); } ligne(cx - 2.6, cy + 5.0, cx + 2.6, cy + 5.0, 0.8, encre); courbe(vec2(cx - 4.0, cy + 3.0), vec2(cx, cy - 1.0), vec2(cx + 4.0, cy + 3.0), 1.4, 1.4, encre); }
        }
        if patte && q > 4.0 { let e = lisse((q - 4.0) / 0.12); avec(en(34.0, 6.0) * rot(-0.4) * ech(2.0 - e, 2.0 - e), || for a in [-0.55, 0.0, 0.55] { let u = Vec2::from_angle(a - 1.57); trait_(vec2(0.0, 14.0), vec2(0.0, 14.0) + u * 30.0, 4.6, alpha(hex(0x2c3c70), 0.92 * e)); }); for (x, y) in [(20.0, 20.0), (52.0, -8.0), (44.0, 26.0)] { rond(x, y, 1.8 * e, hex(0x2c3c70)); } }
    });
    let _ = m;
}
