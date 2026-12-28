//! Ce qu'on ne voit presque jamais : la sirène, le sous-marin, l'île d'en face. Et le jour où il nous remarque.
//! Et aussi ce qui répond quand on touche l'île du doigt.
use crate::decor::*;
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use crate::visiteurs::ecume;
use macroquad::prelude::*;

/// La sirène, sur son rocher, se coiffe. Dès qu'il se retourne, il ne reste que des ronds dans l'eau.
fn sirene(m: &Monde, l: &Lumiere, a: &Acteur) {
    let t = m.t; let (x, y) = (a.x, a.y);
    // Le rocher reste. Elle, elle monte dessus, ou elle plonge.
    const EAU: f32 = 255.0;
    let dehors = 1.0 - lisse((y + 5.0 - EAU) / 16.0);
    let plonge = m.gag(Gag::Plonge); let saut = plonge.map_or(0.0, |r| ((r - 0.3) / 0.85).max(0.0)); if saut > 1.3 { if dehors > 0.02 { coupe(EAU, || trace_roche(l, x, y)); ecume(m, l, x, EAU, 50.0 * dehors); } return; }
    if dehors > 0.02 { coupe(EAU, || trace_roche(l, x, y)); ecume(m, l, x, EAU, 50.0 * dehors); }
    let Some(q) = m.effet(Effet::Sirene) else { return };
    let monte = lisse(q / 0.8); if monte <= 0.0 { return; }
    let b = (t * 1.7).sin() * 0.05;
    // Elle a vu la mouette arriver : un joli saut de carpe, la tête la première, et la queue en dernier.
    let place = if saut > 0.0 { en(x - 2.0 - 34.0 * saut, y - 3.0 - 34.0 * 4.0 * saut * (0.86 - saut)) * rot(-2.3 * lisse(saut / 0.75)) } else { en(x - 2.0, y - 3.0 + 34.0 * (1.0 - monte)) };
    coupe(if saut > 0.0 { EAU } else { y + 5.0 }, || avec(place, || {
        // La queue, qui bat doucement.
        let v = (t * 2.0).sin() * 2.0; let (c, o) = (l.c(0x4cb8a0), l.o(0x348c80));
        let p = [vec2(1.0, -4.0), vec2(8.0, -4.6), vec2(14.0, -1.0), vec2(18.0, 2.0 + v * 0.4), vec2(22.0, -2.0 - v)]; let e = [8.0, 7.4, 5.0, 3.0, 1.6];
        ruban(&p.iter().copied().zip(e).collect::<Vec<_>>(), c); avec(en(22.0, -2.0 - v) * rot(-0.7 - v * 0.08), || { trace("M-1 0C2 -5 6 -7 9 -6C7 -3 4 0 0 1Z", c); trace("M-1 0C3 0 8 2 9 6C5 6 1 4 -1 1Z", o); });
        for i in 0..6 { let x = 4.0 + i as f32 * 2.0; courbe(vec2(x, -6.6 + i as f32 * 0.5), vec2(x + 1.4, -4.4 + i as f32 * 0.4), vec2(x, -2.2 + i as f32 * 0.5), 0.4, 0.4, o); }
        // Les cheveux, derrière.
        trace("M-6 -24C-11 -18 -8 -10 -10 -3C-5 -1 -1 -4 1 -8L3 -22Z", l.o(0xc8503c));
        ruban(&[(vec2(0.6, -4.0), 6.0), (vec2(-0.6, -9.0), 4.4), (vec2(0.0, -14.0), 5.6)], l.c(0xf4c8a8)); ovale(2.2, -12.4, 1.9, 1.6, l.c(0xf0a0b4)); ovale(-1.8, -12.4, 1.7, 1.6, l.o(0xf0a0b4));
        avec(en(0.6, -20.0) * rot(b), || {
            ovale(0.0, 0.0, 4.2, 4.7, l.c(0xf6d0b0)); trace("M-5.600 1C-6.600 -7 4 -8.600 5 -1.600C2 -3.400 0 -4 -2 -1.600C-3 0 -4 2 -5.600 1Z", l.c(0xe8684c));
            for x in [0.5, 3.2] { courbe(vec2(x - 0.8, 0.0), vec2(x, 0.8), vec2(x + 0.8, 0.0), 0.4, 0.4, l.o(0x2a2436)); } courbe(vec2(1.2, 2.4), vec2(2.4, 3.2), vec2(3.4, 2.3), 0.5, 0.5, l.c(0xd8586c)); ovale(0.2, 1.6, 1.0, 0.6, alpha(l.c(0xf08a78), 0.6)); eclat(-2.4, -4.0, 2.6, l.c(0xffd860));
        });
        // Le peigne, c'est une arête de poisson.
        let k = (t * 1.5).sin(); let h = vec2(-5.6 - k * 0.8, -16.0 + k * 4.6);
        courbe(vec2(-1.4, -13.4), vec2(-7.6, -10.6), h, 1.9, 1.5, l.c(0xf4c8a8)); ligne(h.x - 1.0, h.y - 3.4, h.x - 1.0, h.y + 3.0, 0.6, l.c(0xffffff)); for i in 0..5 { let y = h.y - 2.8 + i as f32 * 1.3; ligne(h.x - 1.0, y, h.x + 1.6, y, 0.4, l.c(0xffffff)); }
        courbe(vec2(2.0, -13.0), vec2(5.6, -10.0), vec2(4.4, -6.0), 1.8, 1.4, l.c(0xf4c8a8));
    }));
}
/// Ce que la mouette ajoute pour lui ressembler : l'étoile dans les cheveux, et des cils qui battent. Dans le repère de la mouette posée.
pub fn vedette(l: &Lumiere, t: f32) {
    let b = (t * 0.9).fract() < 0.18; avec(en(3.0, -8.4), || { for i in 0..5 { let a = i as f32 * 1.2566 - 1.57; let u = Vec2::from_angle(a); trait_(vec2(-0.8, -5.0), vec2(-0.8, -5.0) + u * 2.6, 1.5, l.c(0xff9a50)); } rond(-0.8, -5.0, 1.2, l.c(0xffc078)); for i in 0..3 { let a = -1.1 + i as f32 * 0.45; let u = Vec2::from_angle(a) * if b { 1.0 } else { 2.0 }; trait_(vec2(1.9, -3.3), vec2(1.9, -3.3) + u, 0.4, l.o(0x2a2436)); } ovale(0.4, -1.4, 0.9, 0.6, alpha(l.c(0xf08a98), 0.8)); });
}
fn trace_roche(l: &Lumiere, x: f32, y: f32) { avec(en(x, y), || { trace("M-19 6C-18 0 -12 -4 -4 -4C4 -4.600 12 -1 17 6Z", l.o(0x9a8484)); trace("M-16 4C-14 -1 -10 -3 -4 -3C0 -3 4 -2 6 0C0 0 -6 2 -8 5Z", l.c(0xc8ac98)); }); }

/// Le sous-marin : un périscope curieux, puis tout le reste. L'effet dit de combien il est sorti.
fn sous_marin(m: &Monde, l: &Lumiere, a: &Acteur) {
    let t = m.t; let x = a.x; let (c, o) = (l.c(0x7c9c8c), l.o(0x5c7c74));
    let q = m.effet(Effet::Periscope); let sorti = q.map_or(0.0, |q| lisse(q / 1.4)); let coque = q.map_or(0.0, |q| lisse((q - 4.4) / 1.6));
    let bas = HORIZON + 27.0;
    coupe(bas, || {
        avec(en(x, bas + 42.0 * (1.0 - coque) + a.y + (t * 1.6).sin() * 0.6), || {
            trace("M-46 4C-46 -6 -34 -11 -14 -11L22 -11C34 -11 44 -6 50 0L50 6L-46 6Z", c); trace("M-46 4C-40 0 -10 -1 50 0L50 6L-46 6Z", o);
            for i in 0..6 { rond(-30.0 + i as f32 * 11.0, -5.0, 1.9, l.o(0x34505c)); rond(-30.0 + i as f32 * 11.0, -5.0, 1.3, mix(l.c(0xffe89a), hex(0xffe89a), l.nuit)); }
            trace("M-12 -11L-9 -26L11 -26L15 -11Z", c); trace("M4 -11L5 -26L11 -26L15 -11Z", o); arrondi(-11.0, -27.6, 24.0, 2.6, 1.0, l.c(0xa8c4b4)); avec(en(-1.0, -18.6) * ech(0.42, 0.42), || eclat(0.0, 0.0, 9.0, l.c(0xe8604c)));
            // Un petit capitaine salue la mouette.
            if coque > 0.96 { let s = (t * 8.0).sin() * 0.25; ovale(8.0, -26.4, 3.8, 2.4, l.o(0x34507c)); ovale(8.0, -30.0, 2.8, 3.0, l.c(0xf4ccb0)); trace("M4.600 -31C4.800 -35 11.200 -35 11.400 -31Z", l.c(0xffffff)); arrondi(4.4, -31.8, 7.4, 1.2, 0.5, l.o(0x34507c)); courbe(vec2(8.0, -29.4), vec2(8.0, -27.4), vec2(9.6, -28.6), 0.8, 0.5, l.c(0xffffff)); avec(en(5.4, -27.6) * rot(-0.6 + s), || ligne(0.0, 0.0, -1.0, -7.0, 1.7, l.o(0x34507c))); }
        });
        // Le périscope regarde à gauche, à droite, puis droit sur lui.
        let vers = match q { Some(q) if q < 2.2 => -1.0, Some(q) if q < 3.2 => 1.0, _ => 0.0 };
        let h = bas + 30.0 * (1.0 - sorti) - 24.0 * sorti - 18.0 * coque + a.y; let px = x - 4.0;
        rect(px - 1.5, h, 3.0, bas - h + 4.0, o); rect(px - 1.5, h, 1.4, bas - h + 4.0, c);
        if vers == 0.0 { rond(px, h - 1.0, 4.4, c); rond(px, h - 1.0, 3.2, l.o(0x34505c)); rond(px + 0.3, h - 1.2, 2.2, l.c(0xa8e0f0)); rond(px - 0.8, h - 2.2, 0.8, WHITE); if (t * 0.6).fract() > 0.93 { rond(px, h - 1.0, 3.3, c); } }
        else { avec(en(px, h) * ech(vers, 1.0), || { trace("M-2 3L-2 -3C-2 -5 0 -5 1 -5L5 -5L5 1L2 1L1.600 3Z", c); ovale(5.2, -2.0, 1.0, 3.0, l.c(0xa8e0f0)); }); }
    });
    // L'écume se referme sur lui quand il plonge.
    let reste = 1.0 - lisse(a.y / 34.0);
    if sorti > 0.0 && reste > 0.03 { ecume(m, l, x - 4.0 + 6.0 * coque, bas, (12.0 + 92.0 * coque) * reste); }
}

/// L'île d'en face : la même, à l'envers. Le même gardien y fait les mêmes gestes.
pub fn ile_voisine(m: &Monde, l: &Lumiere, dessiner: impl FnOnce(&Lumiere)) {
    let Some((x0, y0, k)) = crate::memorables::cousine(m) else { return };
    avec(en(x0, y0) * ech(-k, k) * en(-240.0, -228.0), || crate::memorables::en_voisine(|| dessiner(&l.teinte(0xb4c4dc, 0.3 * (1.0 - k)))));
    // La nuit, sa lampe brille aussi.
    if l.nuit > 0.05 { let (x, y) = (x0 - k * (PHARE_X - 240.0), y0 + k * (GALERIE_Y - 12.0 - 228.0)); lueur(x, y, 26.0, 20.0, hex(0xffe9a8), 0.85 * l.nuit); }
}

// ---------------------------------------------------------------- Il nous remarque.
/// Il vient, il souffle, il dessine un bonhomme dans la buée, il l'essuie, il toque pour vérifier. Il n'aurait pas dû. Il colle un pansement, et repart sur la pointe des pieds.
const ALLER: f32 = 1.7; const LEVE: f32 = 1.0; const SOUFFLE: f32 = 3.0; const DESSINE: f32 = 4.7; const ESSUIE: f32 = 8.0; const PASSE: f32 = 0.6; const TOQUE: f32 = 11.0; pub const FELE: f32 = 11.72; const PANSE: f32 = 14.9; const PART: f32 = 16.9;
/// Pendant qu'il est devant nous, il n'est plus sur l'île.
pub fn absent(m: &Monde) -> bool { m.effet(Effet::Vitre).is_some() }
/// Là où il toque, dans le repère de la vitre : à côté de lui, sur le ciel.
const COIN: Vec2 = Vec2::new(-112.0, -64.0);
fn taille(v: &Vue) -> f32 { ((v.x1 - v.x0) / 270.0).min((v.y1 - v.y0) / 270.0).clamp(0.7, 1.6) }
/// La fêlure, puis le pansement collé dessus. Ils restent jusqu'à la fin de l'histoire.
pub fn felure(m: &Monde, l: &Lumiere, v: &Vue) {
    let Some(q) = m.gag(Gag::Fele) else { return }; let s = taille(v); let k = lisse(q / 0.1);
    avec(en((v.x0 + v.x1) * 0.5, v.y1 - 110.0 * s) * ech(s, s) * en(COIN.x, COIN.y), || {
        for i in 0..11 {
            let a = i as f32 * 0.5712 + (hasard(i + 3) - 0.5) * 0.36; let long = (20.0 + hasard(i + 9) * 30.0) * k; let mut p = vec2(0.0, 0.0); let mut pts = vec![(p, 1.9)];
            for j in 1..=5 { p += Vec2::from_angle(a + (hasard(i * 7 + j) - 0.5) * 0.9) * long / 5.0; pts.push((p, 1.9 - j as f32 * 0.34)); }
            ruban(&pts.iter().map(|p| (p.0 + vec2(0.9, 1.1), p.1)).collect::<Vec<_>>(), alpha(hex(0x1c2434), 0.45)); ruban(&pts, alpha(hex(0xf8fcff), 0.95));
            if i % 2 == 0 { let (b, c) = (pts[3].0, Vec2::from_angle(a + 0.57) * long * (0.42 + 0.2 * hasard(i))); trait_(b, c, 0.9, alpha(hex(0xf0f8ff), 0.8)); }
        }
        poly(&[vec2(0.0, 0.0), vec2(9.0, -4.0), vec2(6.0, 5.0)], alpha(WHITE, 0.4)); lueur(0.0, 0.0, 16.0, 16.0, WHITE, 0.5);
        if q > PANSE - FELE + 0.3 { avec(rot(-0.5), || pansement(l)); }
    });
}
fn pansement(l: &Lumiere) {
    arrondi(-39.0, -11.0, 80.0, 25.0, 12.0, alpha(hex(0x1c2434), 0.25)); arrondi(-40.0, -13.0, 80.0, 25.0, 12.0, l.c(0xe8b48c)); arrondi(-40.0, -13.0, 80.0, 6.0, 3.0, alpha(WHITE, 0.25)); arrondi(-14.0, -13.0, 28.0, 25.0, 2.0, l.c(0xf4d0ac));
    for i in 0..4 { for j in 0..3 { for s in [-1.0, 1.0] { rond(s * (19.0 + i as f32 * 5.0), -6.6 + j as f32 * 6.0, 0.9, l.o(0xb87c5c)); } } } for i in 0..4 { for j in 0..3 { rond(-8.0 + i as f32 * 5.4, -6.6 + j as f32 * 6.0, 0.7, alpha(l.o(0xb87c5c), 0.6)); } }
}
/// Le bonhomme dans la buée : un rond, deux yeux, sa moustache, un sourire. Chaque trait, et quand il commence.
fn bonhomme() -> Vec<Vec<Vec2>> {
    let arc = |cx: f32, cy: f32, rx: f32, ry: f32, a: f32, b: f32| (0..=22).map(|i| { let a = a + (b - a) * i as f32 / 22.0; vec2(cx + a.cos() * rx, cy + a.sin() * ry) }).collect::<Vec<_>>();
    vec![arc(-92.0, -30.0, 27.0, 28.0, -1.57, 4.71), vec![vec2(-101.0, -40.0), vec2(-101.0, -33.0)], vec![vec2(-83.0, -40.0), vec2(-83.0, -33.0)], arc(-92.0, -26.0, 17.0, 15.0, 0.35, 2.8)]
}
pub fn vitre(m: &Monde, l: &Lumiere, v: &Vue) {
    let Some(t) = m.effet(Effet::Vitre) else { return };
    let cx = (v.x0 + v.x1) * 0.5; let h = &m.heros; let s = taille(v);
    // Il grandit en venant vers nous, puis rapetisse en repartant, sur la pointe des pieds.
    let approche = if t < ALLER { Some(t / ALLER) } else if t > PART + 0.9 { Some(1.0 - (t - PART - 0.9) / ALLER) } else { None };
    if let Some(k) = approche {
        let k = k.clamp(0.0, 1.0); let g = 1.0 + 7.0 * k.powi(3); let (x, y) = (h.x + (cx - h.x) * k * k, h.y + (v.y1 + 250.0 - h.y) * k.powi(3)); let saute = if t > PART { -(t * 9.0).sin().abs() * 3.0 } else { 0.0 };
        avec(en(x, y) * ech(g, g) * en(-h.x, -h.y + saute), || crate::heros::dessiner(m, l)); return;
    }
    let l = &l.pres(0.25); let u = t - ALLER;
    // Il surgit du bas de l'image, le nez contre la vitre. Après son coup, il aimerait bien disparaître.
    let monte = lisse(u / LEVE) * (1.0 - lisse((t - PART) / 0.9)); let honte = lisse((t - FELE - 0.5) / 0.4) * (1.0 - lisse((t - PANSE + 0.5) / 0.4));
    let y = v.y1 - 104.0 * s + 200.0 * (1.0 - monte) + (m.t * 1.7).sin() * 0.8 + 34.0 * honte * s;
    let toc = |a: f32| { let q = (t - a) / 0.18; if (0.0..1.0).contains(&q) { (q * 3.1416).sin() } else { 0.0 } };
    let frappe = toc(TOQUE).max(toc(TOQUE + 0.32)).max(toc(FELE - 0.09)); let tapote = toc(PANSE + 0.3).max(toc(PANSE + 0.7)).max(toc(PANSE + 1.0));
    let souffle = lisse((t - SOUFFLE) / 0.25) * (1.0 - lisse((t - SOUFFLE - 1.3) / 0.25)); let essuie = (ESSUIE..ESSUIE + 4.0 * PASSE).contains(&t); let q = (t - ESSUIE) / PASSE; let va = if q as i32 % 2 == 0 { q.fract() } else { 1.0 - q.fract() };
    // Un œil à gauche, un œil à droite. Puis nous. Personne n'a rien vu ?
    let fele = t > FELE; let louche = t - FELE - 0.9; let regard = if essuie { (va - 0.5) * 9.0 } else if (DESSINE..ESSUIE).contains(&t) { -6.5 } else if (TOQUE - 0.4..FELE).contains(&t) || t > PANSE - 0.5 && t < PART - 0.6 { -7.5 } else if (0.0..0.75).contains(&louche) { -8.0 } else if (0.75..1.5).contains(&louche) { 8.0 } else if t < SOUFFLE { (t * 3.4).sin() * 5.0 } else { 0.0 };
    let rond_ = fele && t < PANSE - 0.5 || (ESSUIE + 2.5..TOQUE - 0.4).contains(&t);
    avec(en(cx, y) * ech(s, s), || visage(m, l, &Visage { regard, plisse: if souffle > 0.0 { 0.62 } else if essuie { 0.4 } else if rond_ { 0.0 } else { 0.3 }, cligne: (louche - 1.75).abs() < 0.1 || (louche - 2.1).abs() < 0.09, souffle, voit: rond_, hoche: if essuie { ((t - ESSUIE) * 10.4).sin() * 0.02 } else { 0.0 }, colle: t < SOUFFLE, siffle: t > PANSE + 1.2 }));
    // La buée, qui part là où la manche passe.
    let passe = |p: Vec2| -> f32 { let r = ((p.y + 74.0) / 37.0).clamp(0.0, 3.99); let (i, f) = (r.floor(), (p.x + 128.0) / 256.0); ESSUIE + (i + if i as i32 % 2 == 0 { f } else { 1.0 - f }) * PASSE };
    let fond = l.c(0xf4fbff);
    avec(en(cx, y - 6.0 * s) * ech(s, s), || {
        for i in 0..190 {
            let (a, r) = (i as f32 * 2.399_963, (i as f32 / 190.0).sqrt()); let p = vec2(a.cos() * r * 126.0, a.sin() * r * 80.0 - 4.0);
            let vient = lisse((t - SOUFFLE - 0.15 - r * 1.1) / 0.5); let part = lisse((t - passe(p)) / 0.12); let sort = 1.0 - lisse((t - PART) / 0.8);
            // Il oublie toujours un coin.
            let oubli = p.x > 78.0 && p.y > 28.0; let k = vient * if oubli { sort } else { 1.0 - part }; if k > 0.01 { lueur(p.x, p.y, 25.0, 25.0, fond, 0.34 * k); }
        }
        let (jaune, ombre) = (l.c(0xffd65a), l.o(0xe0962e)); let (droite, gauche) = (vec2(92.0, 116.0), vec2(-92.0, 116.0));
        // Son dessin, du bout du doigt.
        if (DESSINE..ESSUIE + 4.0 * PASSE).contains(&t) {
            let mut bout = None; let trait_c = mix(l.o(0x4c6078), l.mer[1], 0.4);
            for (i, tr) in bonhomme().into_iter().enumerate() { let (d, long) = [(0.3, 1.1), (1.55, 0.16), (1.85, 0.16), (2.2, 0.5)][i]; let k = ((t - DESSINE - d) / long).clamp(0.0, 1.0); if k <= 0.0 { continue; }
                let n = ((tr.len() - 1) as f32 * k).ceil() as usize; let pts: Vec<(Vec2, f32)> = tr[..=n.min(tr.len() - 1)].iter().filter(|p| t < passe(**p)).map(|p| (*p, 5.4)).collect(); if pts.len() > 1 { ruban(&pts, alpha(trait_c, 0.75)); } bout = tr.get(n).copied(); }
            let k = lisse((t - DESSINE) / 0.3) * (1.0 - lisse((t - ESSUIE + 0.5) / 0.3)); if k > 0.0 { let p = bout.unwrap_or(vec2(-92.0, -58.0)).lerp(vec2(-80.0, 130.0), 1.0 - k); miroir(|| { let p = vec2(-p.x, p.y); bras(droite, p + vec2(5.0, 24.0), jaune, ombre); avec(en(p.x, p.y), || { arrondi(-7.0, 13.0, 28.0, 25.0, 10.0, l.c(0xf6c6a2)); arrondi(-4.0, -2.0, 9.0, 24.0, 4.4, l.c(0xfcd4b4)); arrondi(-2.4, 0.0, 5.4, 6.0, 2.4, l.c(0xffe8d8)); }); }); }
        }
        // Les traces de la manche.
        if t > ESSUIE { for i in 0..4 { let q = ((t - ESSUIE) / PASSE - i as f32).clamp(0.0, 1.0); let fin = 1.0 - lisse((t - ESSUIE - 3.0) / 2.6); if q > 0.0 && fin > 0.0 { let y = -56.0 + i as f32 * 37.0; let (a, b) = if i % 2 == 0 { (-124.0, -124.0 + 248.0 * q) } else { (124.0, 124.0 - 248.0 * q) }; for d in [-9.0, 3.0, 10.0] { courbe(vec2(a, y + d + 4.0), vec2((a + b) * 0.5, y + d - 6.0), vec2(b, y + d + 4.0), 0.9, 0.5, alpha(WHITE, 0.28 * fin)); } } } }
        if essuie {
            let i = q.floor(); let p = vec2(-124.0 + 248.0 * va, -56.0 + i * 37.0 - (va * 3.1416).sin() * 8.0); bras(droite, p, jaune, ombre);
            // Le poing serré dans la manche.
            avec(en(p.x, p.y), || { arrondi(-20.0, -17.0, 40.0, 34.0, 13.0, ombre); arrondi(-20.0, -18.0, 38.0, 31.0, 12.0, jaune); for d in [-9.0, 0.0, 9.0] { courbe(vec2(d - 3.0, -12.0), vec2(d + 1.0, 0.0), vec2(d - 2.0, 9.0), 1.2, 1.2, ombre); } });
        }
        // Il toque. Puis, plus tard, le pansement.
        let main = |p: Vec2, g: f32| avec(en(p.x, p.y) * ech(g, g), || { arrondi(-15.0, -13.0, 30.0, 26.0, 10.0, l.c(0xf6c6a2)); for i in 0..4 { arrondi(-14.0 + i as f32 * 7.2, -15.0, 6.6, 14.0, 3.0, l.c(0xfcd4b4)); } courbe(vec2(-14.0, 6.0), vec2(-6.0, 12.0), vec2(4.0, 6.0), 6.0, 5.0, l.c(0xfcd4b4)); });
        let coin = vec2(-COIN.x, COIN.y); let decale = vec2(0.0, 6.0 - 34.0 * honte - 6.0);
        if (TOQUE - 0.4..FELE + 0.7).contains(&t) {
            let k = lisse((t - TOQUE + 0.4) / 0.3) * (1.0 - lisse((t - FELE - 0.25) / 0.2)); let p = (coin + vec2(-5.0, 7.0) * (1.0 - frappe)).lerp(vec2(90.0, 150.0), 1.0 - k);
            miroir(|| { bras(droite, p, jaune, ombre); main(p, 1.0 + 0.12 * frappe); });
            if frappe > 0.3 && !fele { for a in [-2.6f32, -1.9, -1.2, -0.5] { let u = vec2(a.cos(), a.sin()); let p = COIN; trait_(p + u * 21.0, p + u * (27.0 + 7.0 * frappe), 2.2, l.c(0xffffff)); } }
        }
        if (PANSE - 0.5..PART).contains(&t) {
            let k = lisse((t - PANSE + 0.5) / 0.6) * (1.0 - lisse((t - PART + 0.7) / 0.4)); let p = (coin + decale + vec2(-8.0, 12.0) * (1.0 - tapote)).lerp(vec2(90.0, 150.0), 1.0 - k);
            miroir(|| { bras(droite, p, jaune, ombre); if t < PANSE + 0.3 { avec(en(p.x + 6.0, p.y - 10.0) * rot(0.5), || pansement(l)); } main(p, 1.0 + 0.1 * tapote); });
        }
        let _ = gauche;
    });
}
fn miroir(f: impl FnOnce()) { avec(ech(-1.0, 1.0), f); }
fn bras(e: Vec2, p: Vec2, c: Color, o: Color) { let m = (e + p) * 0.5 + vec2(26.0, 30.0); courbe(e + vec2(2.0, 3.0), m + vec2(2.0, 4.0), p + vec2(1.0, 4.0), 50.0, 32.0, o); courbe(e, m, p, 46.0, 28.0, c); }

/// Ce que dit son visage.
#[derive(Default)]
pub struct Visage { pub regard: f32, pub plisse: f32, pub cligne: bool, pub souffle: f32, pub voit: bool, pub hoche: f32, pub colle: bool, pub siffle: bool }
/// Son visage, de face, tout près. On n'avait jamais vu ses yeux.
pub fn visage(m: &Monde, l: &Lumiere, q: &Visage) {
    let Visage { regard: suit, plisse, cligne, souffle, voit, hoche, colle, siffle } = *q;
    let n = l.o(0x2a2436); let (peau, ombre, poil, poilo) = (l.c(0xf6c6a2), l.o(0xf6c6a2), l.c(0x8a6656), l.o(0x8a6656));
    // Le ciré et le col.
    trace("M-104 130C-104 74 -62 58 0 58C62 58 104 74 104 130Z", l.c(0xffcf44)); trace("M36 60C74 64 104 80 104 130L54 130C60 100 54 78 36 60Z", l.o(0xf0ac40)); trace("M-24 56L24 56L0 96Z", l.c(0xfff8ec)); for y in [66.0, 77.0] { let w = (96.0 - y) * 0.56; ligne(-w, y, w, y, 4.0, l.c(0x34507c)); } trace("M-34 54L0 98L-22 92L-46 66Z", l.c(0xffe07a)); trace("M34 54L0 98L22 92L46 66Z", l.o(0xffcf5c));
    // Quand il souffle, il se penche.
    let g = 1.0 + 0.06 * souffle;
    avec(rot(hoche) * ech(g, g), || {
        for s in [-1.0, 1.0] { ovale(s * 50.0, 4.0, 9.0, 13.0, if s < 0.0 { peau } else { ombre }); ovale(s * 50.0, 5.0, 4.6, 7.6, l.o(0xe09a80)); }
        trace("M-51 -16C-54 6 -50 18 -44 22L-38 -20Z", poil); trace("M51 -16C54 6 50 18 44 22L38 -20Z", poilo);
        ovale(0.0, 4.0, 48.0, 54.0, peau); trace("M20 -45C48 -34 52 40 14 57C36 30 36 -14 20 -45Z", alpha(ombre, 0.55)); trace("M-34 34C-30 56 -10 60 0 59C10 60 30 56 34 34C16 44 -16 44 -34 34Z", alpha(poilo, 0.26));
        for s in [-1.0, 1.0] { ovale(s * 31.0, 20.0, 12.0, 7.6, alpha(l.c(0xf08a78), 0.4 + 0.3 * souffle)); }
        // Les yeux : ils cherchent, ils se plissent, et ils nous trouvent.
        for s in [-1.0, 1.0] {
            let x = s * 19.0; let y = -9.0; let (rx, ry) = if voit { (13.6, 14.4) } else { (12.6, 12.4) };
            if cligne { courbe(vec2(x - 11.0, y), vec2(x, y + 5.0), vec2(x + 11.0, y), 3.0, 3.0, n); continue; }
            ovale(x, y, rx, ry, l.c(0xffffff)); let r = if voit { 5.0 } else { 6.0 }; let px = x + suit - if voit { s * 1.4 } else { 0.0 }; rond(px, y + 0.6, r + 1.4, l.c(0x6c9cb0)); rond(px, y + 0.6, r - 0.6, n); rond(px - 2.0, y - 1.8, 1.8, WHITE);
            // Les paupières lourdes.
            let h = ry * 2.0 * plisse; if h > 0.0 { poly(&[vec2(x - rx - 1.0, y - ry - 1.4), vec2(x + rx + 1.0, y - ry - 1.4), vec2(x + rx + 1.0, y - ry + h), vec2(x - rx - 1.0, y - ry + h)], peau); ligne(x - rx + 1.0, y - ry + h, x + rx - 1.0, y - ry + h, 2.0, n); }
            if plisse > 0.5 { poly(&[vec2(x - rx - 1.0, y + ry * 0.55), vec2(x + rx + 1.0, y + ry * 0.55), vec2(x + rx + 1.0, y + ry + 1.4), vec2(x - rx - 1.0, y + ry + 1.4)], peau); ligne(x - rx + 1.0, y + ry * 0.55, x + rx - 1.0, y + ry * 0.55, 1.4, alpha(n, 0.7)); }
            courbe(vec2(x - 9.0, y + ry + 3.0), vec2(x, y + ry + 6.4), vec2(x + 9.0, y + ry + 3.0), 1.4, 1.4, alpha(ombre, 0.9));
        }
        // Les sourcils se lèvent quand il nous voit.
        let (haut, fronce) = if voit { (9.0, -2.0) } else { (0.0, 5.0) }; for s in [-1.0, 1.0] { let y = -28.0 - haut; ruban(&[(vec2(s * 5.0, y + fronce), 6.0), (vec2(s * 18.0, y - 1.0), 8.6), (vec2(s * 34.0, y + 3.0), 4.0)], if s < 0.0 { poil } else { poilo }); }
        // La bouche, puis la moustache, puis le nez.
        if souffle > 0.0 { ovale(0.0, 45.0, 7.0 + 3.0 * souffle, 9.0 * souffle, l.o(0x5c2030)); } else if voit || siffle { ovale(0.0, 44.0, if siffle { 3.4 } else { 4.6 }, if siffle { 3.6 } else { 5.4 }, l.o(0x5c2030)); }
        let d = -3.0 * souffle; avec(en(0.0, d), || { trace("M0 24C10 18 30 20 44 44C32 44 16 42 0 33C-16 42 -32 44 -44 44C-30 20 -10 18 0 24Z", poil); trace("M0 24C10 18 30 20 44 44C32 44 16 42 0 33Z", alpha(poilo, 0.45)); for i in 0..5 { let k = 7.0 + i as f32 * 6.4; for s in [-1.0, 1.0] { courbe(vec2(s * k, 25.0 + i as f32 * 1.6), vec2(s * (k + 3.0), 31.0 + i as f32), vec2(s * (k + 5.0), 37.0 + i as f32), 0.9, 0.6, alpha(poilo, 0.7)); } } });
        // Le bout du nez s'écrase un peu contre la vitre.
        let e = if colle || voit { 1.12 } else { 1.0 }; ovale(0.0, 13.0, 15.6 * e, 13.6 / e, l.c(0xf0a084)); if e > 1.0 { ovale(0.0, 13.0, 9.0, 7.0, alpha(l.c(0xfcd0b8), 0.7)); } ovale(-5.0, 8.0, 4.6, 3.2, alpha(l.c(0xffffff), 0.5));
        coiffe_de_face(m, l, voit);
    });
}
/// Sa casquette de face, ou son bonnet s'il fait froid.
fn coiffe_de_face(m: &Monde, l: &Lumiere, voit: bool) {
    avec(en(0.0, if voit { -15.0 } else { 0.0 }), || {
        if m.temps.noel() || crate::hiver::est(m) {
            let (c, o, b) = if m.temps.noel() { (l.c(0xea6a5a), l.o(0xd8584c), l.c(0xfff8ec)) } else { (l.c(0x4c8c9c), l.o(0x40788a), l.c(0x5c9cac)) };
            trace("M-50 -34C-50 -84 -26 -98 0 -98C26 -98 50 -84 50 -34Z", c); trace("M22 -34C30 -64 22 -88 0 -98C26 -98 50 -84 50 -34Z", o);
            arrondi(-55.0, -50.0, 110.0, 24.0, 11.0, b); if !m.temps.noel() { for i in 0..13 { let x = -47.0 + i as f32 * 7.8; ligne(x, -46.0, x, -30.0, 1.8, l.o(0x3c7484)); } } rond(0.0, -102.0, 15.0, l.c(0xfff8ec)); rond(4.0, -98.0, 9.0, l.o(0xf0e4d4));
        } else {
            trace("M-58 -58C-64 -94 -30 -102 0 -102C30 -102 64 -94 58 -58Z", l.c(0xfffaf0)); trace("M24 -58C34 -76 26 -94 6 -102C36 -101 63 -92 58 -58Z", l.o(0xe4dcd4)); trace("M-51 -34L-55 -62C-24 -70 24 -70 55 -62L51 -34C20 -42 -20 -42 -51 -34Z", l.c(0x34507c));
            trace("M-50 -38C-24 -48 24 -48 50 -38C44 -22 22 -28 0 -28C-22 -28 -44 -22 -50 -38Z", l.o(0x2a3450)); courbe(vec2(-42.0, -34.0), vec2(0.0, -42.0), vec2(30.0, -37.0), 1.6, 1.0, alpha(WHITE, 0.35));
            let o = l.c(0xffd05c); rond(0.0, -66.0, 4.6, o); rond(0.0, -66.0, 2.0, l.c(0x34507c)); ligne(0.0, -62.0, 0.0, -47.0, 3.4, o); ligne(-6.0, -59.0, 6.0, -59.0, 2.6, o); courbe(vec2(-10.0, -53.0), vec2(0.0, -42.0), vec2(10.0, -53.0), 3.2, 3.2, o);
        }
    });
}

// ---------------------------------------------------------------- Toute l'année, au loin.
/// Un banc de poissons, un phoque, un avion et sa traînée, un ballon perdu. `x` avance de droite à gauche.
pub fn au_loin(m: &Monde, l: &Lumiere, v: &Vue, n: i32, x: f32) {
    let t = m.t;
    match n {
        0 => for i in 0..7 {
            // Ils sautent chacun leur tour, vers la gauche, la tête la première : elle est du côté des x négatifs.
            let k = (t * 0.55 + i as f32 * 0.21).fract(); let (px, base) = (x + i as f32 * 12.0 + (i % 2) as f32 * 4.0, HORIZON + 20.0 + (i % 3) as f32 * 4.0);
            if k < 0.42 { let q = k / 0.42; let y = base - (q * 3.1416).sin() * 11.0; avec(en(px - q * 9.0, y) * ech(0.62, 0.62) * rot(1.0 - q * 2.0), || { trace("M-6 0C-3 -3.600 3 -3.600 5 0L8.600 -3L8.600 3L5 0C3 3.600 -3 3.600 -6 0Z", l.c(0x8cb4d0)); ovale(-1.0, 1.2, 4.0, 1.4, l.c(0xf0f8fa)); rond(-3.9, -0.6, 0.6, l.o(0x20202c)); }); if !(0.12..=0.88).contains(&q) { ovale(px - q * 9.0, base + 1.0, 4.4, 1.0, alpha(l.c(0xffffff), 0.8)); } }
        },
        1 => {
            // Un phoque sur un rocher, qui fait la sieste et se gratte.
            let y = HORIZON + 22.0; let q = (t * 0.5).sin(); trace_petite_roche(l, x, y); avec(en(x, y - 4.0), || { trace("M-9 1C-10 -4 -7 -8 -4 -7.400C0 -6.600 4 -3 10 -2L13 -4.600L13.600 -0.600C8 1 -4 1.600 -9 1Z", l.c(0x8c94a8)); avec(en(-6.0, -5.0) * rot(q * 0.15), || { rond(0.0, -1.6, 2.8, l.c(0x98a0b4)); rond(-1.4, -2.0, 0.5, l.o(0x20202c)); rond(-2.7, -1.0, 0.6, l.o(0x3a3a48)); }); trait_(vec2(-2.0, -2.0), vec2(-2.0 + q * 2.0, 0.6 - q.max(0.0) * 3.0), 1.7, l.o(0x747c90)); }); ecume(m, l, x, y + 2.4, 34.0);
        }
        2 => {
            // Un avion très haut, et sa traînée qui s'élargit.
            let y = 30.0; let fin = v.x1 + 20.0; poly(&[vec2(x + 8.0, y - 0.5), vec2(fin, y - 3.6), vec2(fin, y + 3.6), vec2(x + 8.0, y + 0.5)], P::H(x + 8.0, alpha(WHITE, 0.75), x + 190.0, alpha(WHITE, 0.0))); avec(en(x, y), || { ovale(2.0, 0.0, 6.0, 1.1, l.c(0xffffff)); trace("M0 0L6 -4L7.600 -4L4 0L7.600 3L6 3Z", l.o(0xc8d4e4)); trace("M6.600 0L9 -3L9.600 -3L8.600 0Z", l.c(0xe8604c)); }); if l.nuit > 0.4 && (t * 1.2).fract() < 0.3 { lueur(x, y, 7.0, 7.0, hex(0xff5a4c), 0.9); }
        }
        _ => {
            // Un ballon perdu. Quelqu'un pleure, quelque part.
            let y = 112.0 - (v.x1 - x) * 0.14 + (t * 0.9).sin() * 3.0; let s: Vec<(Vec2, f32)> = (0..=8).map(|i| { let k = i as f32 / 8.0; (vec2(x + (t * 2.0 + k * 5.0).sin() * 2.0 * k, y + 7.0 + k * 17.0), 0.5) }).collect(); ruban(&s, alpha(l.o(0x4a4860), 0.8)); trace_ballon(l, x, y);
        }
    }
}
fn trace_petite_roche(l: &Lumiere, x: f32, y: f32) { avec(en(x, y), || { trace("M-13 2C-12 -2 -7 -4 0 -4C7 -4 13 -1 15 2Z", l.o(0x9a8c94)); trace("M-11 1C-9 -2 -5 -3 0 -3C3 -3 5 -2 6 -1C0 -1 -5 0 -6 1.600Z", l.c(0xc4b0a8)); }); }
fn trace_ballon(l: &Lumiere, x: f32, y: f32) { avec(en(x, y), || { ovale(0.0, 0.0, 5.6, 6.8, l.c(0xf0584c)); ovale(-2.0, -2.6, 1.4, 1.9, alpha(WHITE, 0.6)); trace("M-1.200 8L0 6.400L1.200 8Z", l.o(0xd84840)); }); }

// ---------------------------------------------------------------- Ce qu'on touche du doigt.
/// Ce qui se trouve sous le doigt, ou rien.
pub fn sous_le_doigt(m: &Monde, x: f32, y: f32) -> Option<Touche> {
    let pres = |ax: f32, ay: f32, rx: f32, ry: f32| ((x - ax) / rx).powi(2) + ((y - ay) / ry).powi(2) < 1.0;
    let (ax, ay, _) = astre(m);
    if pres(FEU_X, 196.0, 13.0, 15.0) && !feu_eteint(m) { return Some(Touche::Feu); }
    if pres(141.0, 154.0, 32.0, 14.0) && m.effet(Effet::PinTombe).is_none() { return Some(Touche::Pin); }
    if pres(164.0, 190.0, 27.0, 17.0) && !m.enleves.contains(&Decor::Tente) { return Some(Touche::Tente); }
    if pres(334.0, 191.0, 18.0, 22.0) && !m.enleves.contains(&Decor::Maison) && m.phare.panne != Some(Panne::TombeD) { return Some(Touche::Maison); }
    if pres(ax, ay, 24.0, 24.0) && ay < HORIZON - 4.0 && crate::decor::astre_leve(m) && m.gris() < 0.5 { return Some(Touche::Astre); }
    if y < 130.0 { return Some(Touche::Ciel); }
    None
}
/// La petite réponse. Elle ne coupe jamais ce qu'il fait.
pub fn touche(m: &Monde, l: &Lumiere) {
    let Some((quoi, t, x, y)) = m.touche else { return }; let k = t / quoi.duree();
    match quoi {
        // Le feu crépite d'un coup.
        Touche::Feu => { lueur(FEU_X, 190.0, 44.0, 40.0, hex(0xffb050), 0.6 * (1.0 - k)); for i in 0..18 { let q = (t * 1.3 - hasard(i) * 0.5).clamp(0.0, 1.0); if q > 0.0 && q < 1.0 { let d = (hasard(i + 20) - 0.5) * 2.0; rond(FEU_X + d * 24.0 * q, 194.0 - q * (34.0 + hasard(i + 40) * 34.0) + q * q * 14.0, 1.4 * (1.0 - q) + 0.3, hex([0xffe48a, 0xffb040, 0xff7a3c][i as usize % 3])); } } }
        // Une pomme de pin tombe, et un oiseau s'en va.
        Touche::Pin => {
            let q = (t / 0.55).min(1.0); let y0 = 158.0; let sol_ = sol(x) - 1.6; let r = if t > 0.55 { ((t - 0.55) * 11.0).sin().abs() * 7.0 * (1.0 - (t - 0.55) * 1.6).max(0.0) } else { 0.0 };
            avec(en(x + (t - 0.55).max(0.0) * 6.0, y0 + (sol_ - y0) * q * q - r) * rot(t * 5.0 * (1.0 - k)), || { ovale(0.0, 0.0, 2.2, 3.0, l.o(0x7c5440)); for i in 0..3 { courbe(vec2(-1.8, -1.6 + i as f32 * 1.5), vec2(0.0, -0.6 + i as f32 * 1.5), vec2(1.8, -1.6 + i as f32 * 1.5), 0.5, 0.5, l.c(0xc08c60)); } });
            for i in 0..7 { let q = (t * 0.7 + hasard(i) * 0.2).min(1.0); ligne(x + (hasard(i + 4) - 0.5) * 24.0 + (t * 4.0 + i as f32).sin() * 2.0, 156.0 + q * 34.0, x + (hasard(i + 4) - 0.5) * 24.0 + 2.6, 157.4 + q * 34.0, 0.6, alpha(l.c(0x8cb070), 1.0 - q)); }
            let b = (t * 22.0).sin() * 2.4; let (bx, by) = (144.0 - t * 66.0, 146.0 - t * 34.0); courbe(vec2(bx - 4.0, by - b), vec2(bx - 1.6, by - 2.0), vec2(bx, by), 0.5, 1.2, l.devant); courbe(vec2(bx, by), vec2(bx + 1.6, by - 2.0), vec2(bx + 4.0, by - b), 1.2, 0.5, l.devant);
        }
        // Quelqu'un habitait dessous.
        Touche::Tente => { let q = lisse(t / 0.3) * (1.0 - lisse((t - 1.5) / 0.3)); let y = sol(188.0) + 1.0; avec(en(182.0 + 8.0 * q, y), || { let s = (t * 13.0).sin(); ovale(0.0, -3.0, 4.4, 3.0, l.c(0xf0705c)); for d in [-1.5, 1.7] { ligne(d, -5.4, d, -8.0, 0.6, l.o(0xd8584c)); rond(d, -8.4, 1.1, WHITE); rond(d + 0.3, -8.4, 0.5, l.o(0x20202c)); } for d in [-1.0, 1.0] { avec(en(d * 5.4, -5.0 - s.abs() * 2.0) * ech(d, 1.0), || trace("M-1 1C0 -2.600 3.400 -2.600 3.800 -0.800L1.800 -0.400L3.600 1C2 2 0 2 -1 1Z", l.c(0xf0705c))); } }); for i in 0..3 { let a = -2.4 + i as f32 * 0.8; let u = vec2(a.cos(), a.sin()); let e = (1.0 - t / 0.5).max(0.0); if e > 0.0 { trait_(vec2(164.0, 180.0) + u * 22.0, vec2(164.0, 180.0) + u * 28.0, 1.2, alpha(l.c(0xffffff), e)); } } }
        // La cheminée fait un rond.
        Touche::Maison => for i in 0..3 { let q = (t - i as f32 * 0.35) / 1.5; if (0.0..1.0).contains(&q) { let (px, py) = (340.6 + (q * 4.0).sin() * 4.0, 174.0 - q * 42.0); let r = 2.6 + q * 6.0; let v: Vec<(Vec2, f32)> = (0..=18).map(|j| { let a = j as f32 / 18.0 * std::f32::consts::TAU; (vec2(px + a.cos() * r, py + a.sin() * r * 0.5), 1.8 * (1.0 - q * 0.5)) }).collect(); ruban(&v, alpha(l.c(0xffffff), 0.9 * (1.0 - q))); } },
        // Il fait un clin d'œil. La lune, elle, se remplit le temps de le faire.
        Touche::Astre => { let (ax, ay, jour) = astre(m); let e = lisse(t / 0.25) * (1.0 - lisse((t - 1.7) / 0.3)); let c = alpha(if jour { hex(0xb8702c) } else { hex(0x4a4a70) }, e); let clin = (0.6..1.2).contains(&t); if !jour { rond(ax, ay, 15.0, alpha(hex(0xf6f0dc), e)); } rond(ax - 5.0, ay - 2.0, 1.7, c); if clin { courbe(vec2(ax + 2.6, ay - 2.0), vec2(ax + 5.0, ay - 0.4), vec2(ax + 7.4, ay - 2.0), 1.3, 1.3, c); } else { rond(ax + 5.0, ay - 2.0, 1.7, c); } courbe(vec2(ax - 5.6, ay + 4.0), vec2(ax, ay + 9.0), vec2(ax + 6.0, ay + 3.6), 1.4, 1.4, c); }
        // Dans le ciel, un tout petit nuage. On l'a chatouillé.
        Touche::Ciel => {
            let la = lisse(t / 0.25) * (1.0 - lisse((t - 2.2) / 0.4)); let inspire = lisse((t - 0.45) / 0.55) * (1.0 - lisse((t - 1.05) / 0.08)); let q = t - 1.08; let recul = if q > 0.0 { (-q * 4.0).exp() * (q * 18.0).cos() } else { 0.0 }; let g = la * (1.0 + 0.34 * inspire - 0.16 * recul);
            avec(en(x + 6.0 * recul, y - 5.0 * recul) * ech(1.5 * g, 1.5 * g * (1.0 + 0.1 * inspire)), || {
                for (dx, dy, r, c) in [(-8.0, 2.0, 5.0, l.o(0xd8e2f0)), (8.4, 2.4, 4.6, l.o(0xd8e2f0)), (0.0, 0.0, 8.0, l.c(0xffffff)), (-5.4, 1.0, 5.6, l.c(0xffffff)), (5.8, 1.4, 5.2, l.c(0xffffff))] { rond(dx, dy, r, c); } arrondi(-12.0, 1.6, 24.0, 6.0, 3.0, l.c(0xf4f8fc));
                let n = l.o(0x40406c); let ferme = inspire > 0.4 || (0.0..0.5).contains(&q); for d in [-1.0, 1.0] { if ferme { courbe(vec2(d * 3.0 - 1.5, 0.0), vec2(d * 3.0, -1.4), vec2(d * 3.0 + 1.5, 0.0), 0.8, 0.8, n); } else { rond(d * 3.0, -0.4, 0.95, n); } ovale(d * 5.6, 2.0, 1.4, 0.8, alpha(l.c(0xf4a0a0), 0.7)); }
                ovale(0.0, 3.6, 0.8 + 1.5 * inspire + if (0.0..0.35).contains(&q) { 1.6 } else { 0.0 }, 0.6 + 1.6 * inspire + if (0.0..0.35).contains(&q) { 0.8 } else { 0.0 }, n); if q > 0.6 { ovale(1.6, 2.4 + ((t * 2.0).fract()) * 2.0, 0.6, 0.9, l.c(0x9cd0f0)); }
            });
            if (0.0..1.1).contains(&q) { let k = q / 1.1; for i in 0..34 { let a = 1.57 + (hasard(i) - 0.5) * 1.5; let d = (12.0 + 74.0 * hasard(i + 7)) * (1.0 - (1.0 - k).powi(3)); let p = vec2(x + a.cos() * d, y + 6.0 + a.sin() * d + 26.0 * k * k); ovale(p.x, p.y, 0.9 + hasard(i + 3), 1.4 + hasard(i + 3), alpha(l.c(0xc8ecfa), 0.95 * (1.0 - k))); } }
        }
    }
}

pub fn objet(m: &Monde, l: &Lumiere, o: Objet, a: &Acteur) {
    match o { Objet::Sirene => sirene(m, l, a), Objet::SousMarin => sous_marin(m, l, a), _ => {} }
}
