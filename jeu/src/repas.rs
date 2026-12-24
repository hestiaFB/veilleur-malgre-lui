//! Ses repas. Ce qu'il fait cuire, il le mange, bouchée après bouchée. Le poisson, lui, y passe d'un coup.
use crate::lumiere::Lumiere;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Quand il mord. Après la dernière bouchée, il ne reste rien.
const BOUCHEES: [f32; 4] = [0.6, 1.5, 2.4, 3.3];
/// Ce qui dépasse encore de sa main, avant et après chaque bouchée.
const RESTE: [f32; 5] = [9.8, 7.6, 5.4, 3.2, 0.0];
/// Le poisson : lancé en l'air, avalé, puis il en retire l'arête.
const LANCE: f32 = 0.45; const GOBE: f32 = 1.3; const TIRE: f32 = 2.3; const SORTI: f32 = 2.8;
/// Sa taille : du nez à la queue.
const S: f32 = 0.84;

fn va(k: f32, a: f32, b: f32) -> f32 { lisse((k - a) / (b - a)) }
/// Sa bouche, depuis l'épaule, la tête droite. Puis la même, la tête renversée.
const BOUCHE: Vec2 = vec2(4.6, -2.3); const BEE: Vec2 = vec2(5.4, -5.2);
fn mordues(k: f32) -> usize { BOUCHEES.iter().filter(|b| k >= **b).count() }
/// Il porte la main à sa bouche : 1 quand il mord.
fn porte(k: f32) -> f32 { BOUCHEES.iter().map(|b| va(k, b - 0.34, b - 0.04) * (1.0 - va(k, b + 0.08, b + 0.4))).fold(0.0, f32::max) }
/// Il mâche, un peu plus longtemps après la dernière.
pub fn mache(p: Plat, k: f32) -> bool {
    if p == Plat::Poisson { return (GOBE..TIRE).contains(&k) || (SORTI..SORTI + 0.7).contains(&k); }
    BOUCHEES.iter().enumerate().any(|(i, b)| (b + 0.06..b + if i == 3 { 1.1 } else { 0.72 }).contains(&k))
}
/// Il a fini : il en est presque content.
pub fn fini(p: Plat, k: f32) -> bool { k > if p == Plat::Poisson { SORTI + 0.7 } else { BOUCHEES[3] + 1.1 } }
pub fn bouche_bee(p: Plat, k: f32) -> bool { if p == Plat::Poisson { (LANCE + 0.1..GOBE).contains(&k) } else { BOUCHEES.iter().any(|b| (b - 0.26..*b).contains(&k)) } }

/// La main qui tient, depuis l'épaule.
fn main_(p: Plat, k: f32) -> Vec2 {
    if p == Plat::Poisson {
        let elan = va(k, 0.12, 0.3) * 1.8 - va(k, 0.3, LANCE) * 7.0 + va(k, LANCE + 0.1, 0.9) * 5.2;
        return vec2(7.6, 1.8 + elan).lerp(BOUCHE + vec2(1.4, -0.4), va(k, GOBE + 0.6, TIRE - 0.1)).lerp(vec2(10.2, -5.4), va(k, TIRE, SORTI));
    }
    let r = if p == Plat::Glace && mordues(k) < 4 { 8.4 } else { RESTE[mordues(k)] }; let loin = vec2(9.4, 3.6); let pres = BOUCHE + axe(1.0) * -(r + if porte(k) > 0.0 && BOUCHEES.iter().any(|b| k < *b && k > b - 0.4) { -1.6 } else { 0.0 });
    loin.lerp(pres, porte(k)).lerp(vec2(3.6, 7.2 + (k * 7.0).sin() * 0.8), va(k, BOUCHEES[3] + 0.4, BOUCHEES[3] + 0.8))
}
/// Vers où pointe ce qu'il tient : vers sa bouche.
fn axe(e: f32) -> Vec2 { vec2(-0.5 - 0.42 * e, -0.86 + 0.46 * e).normalize() }
/// Ses deux mains, chacune depuis son épaule, et sa tête.
pub fn gestes(p: Plat, k: f32, t: f32) -> ([Vec2; 2], f32) {
    let g = main_(p, k); let seule = if p == Plat::Poisson { va(k, LANCE + 0.2, GOBE) } else { 0.0 };
    let autre = (g + vec2(-1.4, 1.0)).lerp(vec2(3.0, 7.4), seule);
    let renverse = if p == Plat::Poisson { -0.72 * va(k, LANCE - 0.1, LANCE + 0.25) * (1.0 - va(k, GOBE + 0.1, GOBE + 0.5)) } else { 0.1 * porte(k) };
    ([autre - vec2(-1.2, 1.0), g - vec2(1.0, 1.0)], 0.06 + renverse + if mache(p, k) { (t * 15.0).sin() * 0.035 } else { 0.0 })
}

/// La joue pleine, dessinée sur la tête.
pub fn joue(l: &Lumiere, p: Plat, k: f32, t: f32, peau: Color) {
    if !mache(p, k) { return; }
    let (x, y) = (0.3 + (t * 15.0).cos() * 0.35, 2.3 + (t * 15.0).sin() * 0.4);
    ovale(x, y, 2.3, 1.9, peau); ovale(x + 0.3, y - 0.2, 1.4, 1.0, alpha(l.c(0xf08a78), 0.45)); courbe(vec2(x - 1.9, y + 0.5), vec2(x - 0.6, y + 2.2), vec2(x + 1.3, y + 1.5), 0.3, 0.3, alpha(l.o(0xc88868), 0.8));
}

/// Un morceau tenu en (0, 0), qui dépasse de `r` vers +x. Le bord mordu garde la trace des dents.
fn morceau(l: &Lumiere, p: Plat, r: f32, mordu: bool) {
    if p == Plat::Glace { trait_(vec2(-1.0, 0.0), vec2(5.0, 0.0), 0.8, l.o(0x9aa4b4)); ovale(6.4, 0.0, 2.3, 1.5, l.o(0x9aa4b4)); if mordu || r > 9.0 { for d in [-0.9, 0.9] { rond(6.4 + d, -0.9, 1.4, l.c(0xf4fcff)); } ovale(6.4, -2.0, 1.4, 0.8, l.c(0xd02848)); } return; }
    let large = |x: f32| match p { Plat::Crepe => 0.7 + x * 0.56, Plat::Tartine => 2.3, _ => 2.9 };
    let forme = |g: f32, bas: f32, haut: f32, c: Color| {
        let mut v = vec![vec2(-1.2, -large(0.0) * haut - g), vec2(r * 0.9, -large(r * 0.9) * haut - g)];
        for i in 0..=8 { let q = i as f32 / 8.0; let y = large(r) * (-haut + (bas + haut) * q); let creux = if mordu { -1.1 * (q * 3.0 * 3.1416).sin().abs() } else if p == Plat::Crepe { 1.3 * (q * 3.1416).sin() } else { 0.0 }; v.push(vec2(r + creux + g, y)); }
        v.push(vec2(r * 0.9, large(r * 0.9) * bas + g)); v.push(vec2(-1.2, large(0.0) * bas + g)); poly(&v, c);
    };
    match p {
        // Pliée en quatre, comme il faut.
        Plat::Crepe => { forme(0.45, 1.0, 1.0, l.o(0xa8683c)); forme(0.0, 1.0, 1.0, l.c(0xf4cc78)); for (x, y, e) in [(2.6, 0.5, 0.7), (4.2, -1.1, 0.8), (6.0, 1.4, 1.0), (7.2, -1.8, 0.9)] { if x + e < r - 0.6 { ovale(x, y, e, e * 0.8, l.c(0xc88444)); } } ligne(-0.6, 0.3, r - if mordu { 1.2 } else { 0.2 }, r * 0.1, 0.35, l.o(0xc08848)); }
        Plat::Tartine => { forme(0.5, 1.0, 1.0, l.o(0x9c6438)); forme(0.0, 0.8, 0.8, l.c(0xf8e0a8)); forme(-0.2, 0.3, 0.7, l.c(0xd8584c)); }
        _ => { forme(0.3, 1.0, 1.0, l.o(0xc08850)); forme(0.0, 1.0, 1.0, l.c(0xe8b070)); forme(0.0, 0.1, -0.1, l.c(0xd8584c)); forme(0.2, -0.45, 1.05, l.c(0xffe4ec)); }
    }
}
/// Le poisson bien doré, centré, la tête vers -x.
pub fn grille(l: &Lumiere) {
    ovale(0.0, 0.0, 5.6, 2.8, l.o(0x9c6438)); ovale(-0.2, 0.5, 4.9, 1.9, l.c(0xe0a458)); trace("M4.600 0L9 -3L8 0L9 3Z", l.o(0x8a5430)); for x in [-1.4, 0.6, 2.6] { ligne(x - 0.6, -1.7, x + 0.6, 1.7, 0.55, l.o(0x7a4428)); }
    rond(-3.5, -0.7, 0.7, l.c(0xffffff)); rond(-3.5, -0.7, 0.3, l.o(0x2a2436));
}
/// L'arête, propre comme un peigne. La tête vers -x, la queue vers +x.
pub fn arete(l: &Lumiere) {
    let c = l.c(0xfffaf0); let o = l.o(0xb0a898);
    for (e, c, d) in [(1.0, o, 0.35), (0.7, c, 0.0)] { avec(en(d, d), || { ligne(-3.4, 0.0, 5.4, 0.0, e, c); for i in 0..5 { let x = -1.6 + i as f32 * 1.45; let h = 2.6 - i as f32 * 0.35; ligne(x, -h, x + 0.9, 0.0, e * 0.75, c); ligne(x + 0.9, 0.0, x, h, e * 0.75, c); } trace("M-2.600 -2.200C-4.600 -2.200 -6 -0.900 -6.400 0.200C-5.600 1.400 -4.200 2 -2.600 2Z", c); trace("M4.800 0L8.600 -2.900L7.600 0L8.600 2.900Z", c); }); }
    let n = l.o(0x3a3448); for a in [0.8, -0.8] { let u = Vec2::from_angle(a) * 0.7; trait_(vec2(-4.2, -0.4) - u, vec2(-4.2, -0.4) + u, 0.35, n); }
}

/// Ce qu'il mange, devant lui. `y` donne la hauteur à l'écran d'un point de son dessin.
pub fn mange(l: &Lumiere, p: Plat, k: f32, ep: Vec2, t: f32, y: impl Fn(f32) -> f32) {
    let g = ep + main_(p, k);
    if p != Plat::Poisson {
        let n = mordues(k); let e = porte(k);
        if n < 4 { let u = axe(e); avec(en(g.x, g.y) * rot(u.y.atan2(u.x)), || morceau(l, p, RESTE[n], n > 0)); rond(g.x, g.y, 1.5, l.c(0xf6c6a2)); }
        // Les miettes.
        for b in BOUCHEES { let q = (k - b) / 0.55; if (0.0..1.0).contains(&q) { let o = ep + BOUCHE; for i in 0..6 { let d = hasard(i * 5 + (b * 10.0) as i32) - 0.35; rond(o.x + 1.0 + d * 7.0 * q, o.y + 0.6 - 2.0 * q + 13.0 * q * q, 0.5, alpha(l.c(if p == Plat::Gateau && i % 2 == 0 { 0xffe4ec } else { 0xe8b468 }), 1.0 - q * q)); } } }
        return;
    }
    if k < LANCE { avec(en(g.x, g.y - 1.6) * ech(S, S), || grille(l)); }
    else if k < GOBE + 0.2 {
        // Il monte, il fait un tour, et il tombe dedans la tête la première.
        let u = (k - LANCE) / (GOBE - LANCE); let b = ep + BEE; let haut = b - vec2(0.0, 5.6 * S); let depart = ep + vec2(7.6, -5.0);
        let c = if u < 1.0 { depart.lerp(haut, u) - vec2(0.0, 23.0 * 4.0 * u * (1.0 - u)) } else { haut + vec2(0.0, 9.6 * S * (k - GOBE) / 0.2) };
        coupe(y(b.y + 0.4), || avec(en(c.x, c.y) * rot(-1.5708 - 6.2832 * (1.0 - u.min(1.0))) * ech(S, S), || grille(l)));
    } else if k < TIRE {
        // Il n'en dépasse que la queue.
        let b = ep + BEE.lerp(BOUCHE, va(k, GOBE + 0.1, GOBE + 0.5)); let a = -1.4 + 1.2 * va(k, GOBE + 0.1, GOBE + 0.5);
        avec(en(b.x, b.y) * rot(a + (t * 17.0).sin() * 0.16) * ech(S, S) * en(-4.4, 0.0), || trace("M4.600 -0.800L9 -3L8 0L9 3L4.600 0.800Z", l.o(0x8a5430)));
    } else {
        let sort = va(k, TIRE, SORTI); let b = ep + BOUCHE; let pend = va(k, SORTI + 0.05, SORTI + 0.4); let d = g - b;
        // Encore à moitié dans la bouche : on n'en voit que ce qui est sorti.
        let montre = || avec(en(g.x, g.y) * rot(d.y.atan2(d.x) - (1.45 + (t * 5.0).sin() * 0.12 * (1.0 - va(k, SORTI + 0.4, SORTI + 1.4))) * pend) * ech(S, S) * en(-7.6, 0.0), || arete(l));
        if sort < 1.0 { let q = (d.length() / (S * 15.0)).clamp(0.12, 1.0); avec(en(g.x, g.y) * rot(d.y.atan2(d.x)) * ech(S * q, S) * en(-7.6, 0.0), || arete(l)); } else { montre(); }
        rond(g.x, g.y, 1.5, l.c(0xf6c6a2));
    }
}
