//! Les scènes rares où quelque chose d'énorme s'en mêle : la main, la lune, les phares qui marchent, la boule de verre.
use crate::decor::{fut, lanterne, porte, Vue, HORIZON};
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

type Regard = (Vec2, f32, f32);
pub fn regard(m: &Monde, n: Regard) -> Regard { if let Some(q) = m.gag(Gag::Boule) { return regard_boule(q, n); } crate::immenses::regard(m, n) }
pub fn ile(m: &Monde) -> Affine2 {
    if let Some(q) = m.gag(Gag::Passage) { return en(0.0, -5.0 * saut(q)); }
    crate::immenses::ile(m)
}
pub fn sans_ile(m: &Monde) -> bool { crate::immenses::sans_ile(m) }
pub fn a_part(m: &Monde) -> bool { m.gag(Gag::Pichenette).is_some_and(|q| q > CHIQUE) || m.gag(Gag::Boule).is_some_and(|q| (EMMELE..RANGE).contains(&q)) || crate::immenses::a_part(m) }
pub fn sans_premier_plan(m: &Monde) -> bool { m.gag(Gag::Boule).is_some() || crate::immenses::sans_premier_plan(m) }
/// L'astre lui roule dessus : une crêpe, puis un gardien.
pub fn corps(m: &Monde) -> Affine2 {
    let Some(t) = m.effet(Effet::Extinction) else { return Affine2::IDENTITY }; let q = t - ROULE; if q < 0.62 { return Affine2::IDENTITY; }
    let k = lisse((q - 3.1) / 0.16); let e = 0.14 + 0.86 * k + if k >= 1.0 { 0.12 * (-(q - 3.26) * 5.0).exp() * ((q - 3.26) * 22.0).sin() } else { 0.0 };
    en(m.heros.x, m.heros.y) * ech(1.0 + 1.1 * (1.0 - k), e) * en(-m.heros.x, -m.heros.y)
}
pub fn derriere(m: &Monde, l: &Lumiere, v: &Vue) { mer_allumee(m, l, v); file(m, l); crate::immenses::derriere(m, l, v); }
pub fn apres_ile(m: &Monde, l: &Lumiere, v: &Vue) { crate::immenses::apres_ile(m, l, v); }
pub fn sur_l_ile(m: &Monde, l: &Lumiere) { claque(m, l); range(m, l); crate::immenses::sur_l_ile(m, l); }
pub fn devant(m: &Monde, l: &Lumiere, v: &Vue) {
    ricochets(m, l); bras_du_phare(m, l, v); passage(m, l, v); valse(m, l);
    if let Some(q) = m.gag(Gag::Pichenette) { doigt(l, q); }
    crate::immenses::devant(m, l, v);
}
pub fn autour(m: &Monde, l: &Lumiere, v: &Vue) { if let Some(q) = m.gag(Gag::Boule) { chambre(m, l, v, q); } }
pub fn ecran(m: &Monde, l: &Lumiere, v: &Vue) { if let Some(q) = m.gag(Gag::Pichenette) { ecrase(m, l, v, q - CHIQUE - 0.75); } crate::immenses::ecran(m, l, v); }

/// Le phare tout seul, d'une pièce, la galerie en (0, 0) et les pieds 113 plus bas.
pub fn phare_seul(m: &Monde, l: &Lumiere, feu: f32) { fut(m, l, 0, 6); porte(l); lanterne(m, l, feu); }
/// Un tout petit phare, pour l'horizon. Les pieds en (0, 0), haut de vingt.
pub fn petit_phare(l: &Lumiere, c: u32, feu: f32) {
    trace("M-3.200 0L-2 -14L2 -14L3.200 0Z", l.c(0xfff3de)); for (y, w) in [(-4.6, 2.9), (-10.6, 2.4)] { rect(-w, y, w * 2.0, 3.0, l.c(c)); } rect(-1.7, -17.4, 3.4, 3.4, if feu > 0.0 { hex(0xfff2b0) } else { l.o(0x4c5468) }); trace("M-2.800 -17.200L0 -20.600L2.800 -17.200Z", l.o(c)); rect(-2.8, -14.4, 5.6, 0.9, l.o(0x4c5468));
    if feu > 0.0 { lueur(0.0, -15.6, 26.0, 20.0, hex(0xffe48a), 0.9 * feu); rond(0.0, -15.6, 1.5, WHITE); }
}

// ------------------------------------------------------------------ La pichenette
/// Le phare part, puis lui.
pub const PART: f32 = 4.9; pub const CHIQUE: f32 = 11.0;
/// Un doigt replié contre le pouce, qui se détend d'un coup. `tendu` : de 0 à 1.
fn main_qui_vise(l: &Lumiere, bout: Vec2, tendu: f32, g: f32) {
    let l = &l.pres(0.2); let (p, ongle) = (l.c(0xf8caa8), l.c(0xffe4d0)); let o = mix(p, l.o(0xe8a88c), 0.5);
    avec(en(bout.x, bout.y) * ech(g, g), || {
        // La manche, vers le haut à droite, puis le dos de la main.
        avec(en(112.0, -34.0) * rot(-0.42), || { rect(8.0, -29.0, 420.0, 58.0, P::V(-29.0, l.c(0x8fb4e0), 29.0, l.o(0x7aa0d4))); for i in 0..5 { rect(8.0, -25.0 + i as f32 * 12.0, 420.0, 4.6, alpha(l.c(0xffffff), 0.65)); } arrondi(-3.0, -32.0, 15.0, 64.0, 5.0, l.c(0xfff6e8)); rond(4.0, 22.0, 2.4, l.c(0xf79a4c)); });
        // Trois doigts en éventail, derrière.
        for (a, long) in [(-1.06, 58.0), (-0.78, 62.0), (-0.48, 58.0)] { let b = vec2(76.0, -34.0); let d = vec2(-f32::cos(a), f32::sin(a)); courbe(b, b + d * long * 0.55 + vec2(0.0, -7.0), b + d * long, 21.0, 15.0, o); }
        trace("M58 -40C68 -62 104 -62 122 -44C128 -28 120 -6 100 4C82 12 60 4 54 -12C52 -24 54 -34 58 -40Z", P::V(-60.0, p, 12.0, o));
        // L'index : replié, puis raide comme une règle.
        let k = lisse(tendu); let a = vec2(66.0, -30.0); let c = vec2(40.0, -40.0).lerp(vec2(38.0, -22.0), k); let e = vec2(30.0, -8.0).lerp(vec2(2.0, -4.0), k);
        ruban(&[(a, 24.0), ((a + c) * 0.5 + vec2(0.0, -2.0), 22.0), (c, 20.0), ((c + e) * 0.5 + vec2(-2.0 * (1.0 - k), 0.0), 18.0), (e, 15.0)], p); let u = (e - c).normalize_or_zero(); let n = vec2(u.y, -u.x) * -4.0; avec(en(e.x, e.y) * rot(u.y.atan2(u.x)), || ovale(1.0, if k > 0.5 { -3.6 } else { 3.6 }, 6.0, 3.6, ongle)); let _ = n;
        // Le pouce le retient, puis le lâche.
        let t = vec2(36.0, 3.0).lerp(vec2(48.0, 14.0), k); courbe(vec2(86.0, -2.0), vec2(62.0, 18.0), t, 23.0, 16.0, p); courbe(vec2(84.0, 4.0), vec2(62.0, 24.0), t + vec2(3.0, 5.0), 7.0, 4.0, alpha(o, 0.8)); ovale(t.x - 2.0, t.y - 2.6, 5.4, 3.4, ongle);
    });
}
fn doigt(l: &Lumiere, q: f32) {
    // L'ombre d'abord.
    let ombre = lisse(q / 1.4) * (1.0 - lisse((q - PART - 0.4) / 0.6)) + lisse((q - CHIQUE + 1.9) / 0.6) * (1.0 - lisse((q - CHIQUE - 0.3) / 0.5));
    if ombre > 0.0 { avec(en(240.0, 210.0), || { ovale(20.0, 0.0, 150.0, 25.0, alpha(BLACK, 0.26 * ombre)); }); lueur(290.0, 150.0, 210.0, 130.0, hex(0x10101c), 0.34 * ombre); }
    for (depart, but, loin, debut, g) in [(PART, vec2(PHARE_X + 15.0, 118.0), vec2(330.0, -190.0), 1.3, 1.15), (CHIQUE, vec2(258.0, 184.0), vec2(330.0, -210.0), CHIQUE - 2.0, 0.92)] {
        let r = q - depart; if q < debut || r > 1.6 { continue; }
        let arrive = lisse((q - debut) / 0.7); let part = lisse((r - 0.35) / 1.0);
        // Il vise, ferme un œil qu'on ne voit pas, recule, hésite, et prend son élan.
        let vise = if r < 0.0 { vec2((q * 5.0).sin() * 1.4 + 12.0 * lisse((r + 1.0) / 0.5) + 10.0 * lisse((r + 2.2) / 0.3) * (1.0 - lisse((r + 1.7) / 0.3)), (q * 3.2).sin() * 5.0 * (1.0 - lisse((r + 1.0) / 0.4))) } else { vec2(-9.0, 0.0) };
        main_qui_vise(l, but + vise + loin * (1.0 - arrive + part), if r < 0.0 { 0.0 } else { (r / 0.07).min(1.0) }, g);
        if (0.0..0.3).contains(&r) { let k = r / 0.3; for i in 0..12 { let u = Vec2::from_angle(i as f32 * 0.5236); trait_(but + u * (12.0 + 30.0 * k), but + u * (22.0 + 56.0 * k), 4.0 * (1.0 - k), alpha(hex(0xfff0b0), 1.0 - k)); } }
    }
}
/// Le phare ricoche trois fois, comme un galet, et disparaît à l'horizon.
fn ricochets(m: &Monde, l: &Lumiere) {
    let Some(q) = m.gag(Gag::Pichenette) else { return }; let r = q - PART; if !(0.0..4.4).contains(&r) { return; }
    let p = [(0.0, vec2(PHARE_X, 146.0), 1.0, 0.0), (0.8, vec2(128.0, 226.0), 0.62, 44.0), (1.4, vec2(66.0, 194.0), 0.34, 46.0), (1.9, vec2(36.0, 176.0), 0.18, 26.0), (2.35, vec2(20.0, HORIZON + 6.0), 0.08, 14.0)];
    for w in p.windows(2) { let ((t0, a, e0, _), (t1, b, e1, h)) = (w[0], w[1]); if (t0..t1).contains(&r) { let k = (r - t0) / (t1 - t0); let c = a.lerp(b, k) - vec2(0.0, 4.0 * k * (1.0 - k) * h); let e = e0 + (e1 - e0) * k; for i in 1..4 { let u = (k - i as f32 * 0.07).max(0.0); let d = a.lerp(b, u) - vec2(0.0, 4.0 * u * (1.0 - u) * h); rond(d.x, d.y, 26.0 * e * (1.0 - i as f32 * 0.2), alpha(l.c(0xfff3de), 0.16)); } avec(en(c.x, c.y) * rot(-r * 13.0) * ech(e, e) * en(0.0, -46.0), || phare_seul(m, l, 0.0)); } }
    for (t0, c, e, _) in &p[1..] { let k = (r - t0) / 1.2; if (0.0..1.0).contains(&k) { for i in 0..3 { let s = (k * 1.3 - i as f32 * 0.18).clamp(0.0, 1.0); if s > 0.0 { ruban(&(0..=20).map(|j| { let a = j as f32 * 0.31416; (vec2(c.x + a.cos() * 74.0 * s * e, c.y + a.sin() * 17.0 * s * e), 1.8 * e.max(0.3)) }).collect::<Vec<_>>(), alpha(WHITE, 0.8 * (1.0 - s))); } }
        for i in 0..16 { let d = (hasard(i) - 0.5) * 2.0; ovale(c.x + d * 40.0 * k * e, c.y - (k * 3.1416).sin() * (24.0 + 56.0 * hasard(i + 9)) * e, 3.6 * e, 4.8 * e, alpha(l.c(0xf0fbff), 1.0 - k)); } } }
    let k = (r - 2.35) / 0.9; if (0.0..1.0).contains(&k) { eclat(20.0, HORIZON + 2.0, 9.0 * (k * 3.1416).sin(), hex(0xfff6d0)); }
}
/// Il arrive sur nous, il s'écrase, et il glisse. `q` : depuis le choc.
fn ecrase(m: &Monde, l: &Lumiere, v: &Vue, q: f32) {
    let l = &l.pres(0.2); let c = vec2((v.x0 + v.x1) * 0.5, (v.y0 + v.y1) * 0.5 - 14.0);
    if q < -0.75 { return; }
    if q < 0.0 { let k = 1.0 + q / 0.75; let e = 1.0 + 4.4 * k * k; let p = vec2(244.0, 180.0).lerp(c, lisse(k)); avec(en(p.x, p.y) * rot(k * 19.0) * ech(e, e) * en(-m.heros.x, 20.0 - m.heros.y), || crate::heros::dessiner(m, l)); return; }
    let glisse = (q - 1.5).max(0.0); let y = c.y + 8.0 * glisse + 7.0 * glisse * glisse + (glisse * 9.0).sin() * 1.2 * lisse(glisse); let e = 1.0 + 0.16 * (-q * 7.0).exp() * (q * 34.0).cos();
    // Ce qu'il laisse sur la vitre.
    if glisse > 0.0 { nappe(8, 2, |i, r| (vec2(c.x - 46.0 + i as f32 * 13.0, if r == 0 { c.y - 20.0 } else { y + 10.0 }), alpha(WHITE, if r == 0 || i == 0 || i == 7 { 0.0 } else { 0.16 }))); }
    let (jaune, ombre, peau, botte) = (l.c(0xffcf44), l.o(0xf0ac40), l.c(0xf6c6a2), l.o(0x34507c));
    avec(en(c.x, y) * rot(-0.06) * ech(e, 2.0 - e), || {
        // Les jambes et les bottes, à plat, semelles vers nous.
        for s in [-1.0, 1.0] { courbe(vec2(s * 24.0, 92.0), vec2(s * 44.0, 124.0), vec2(s * 62.0, 122.0), 28.0, 24.0, l.o(0x4c6c94)); avec(en(s * 78.0, 122.0) * rot(s * 0.5), || { ovale(0.0, 0.0, 17.0, 24.0, botte); ovale(0.0, 0.0, 13.0, 20.0, l.o(0x2a2436)); for i in 0..4 { ligne(-9.0, -12.0 + i as f32 * 8.0, 9.0, -12.0 + i as f32 * 8.0, 2.4, l.o(0x5c6478)); } }); }
        trace("M-48 26C-60 70 -40 98 0 98C40 98 60 70 48 26Z", P::H(-50.0, jaune, 54.0, ombre)); for y in [62.0, 80.0] { rond(0.0, y, 3.6, l.c(0x34507c)); }
        // Les bras écartés, les paumes collées.
        for s in [-1.0, 1.0] { courbe(vec2(s * 38.0, 44.0), vec2(s * 76.0, 38.0), vec2(s * 98.0, -8.0), 26.0, 20.0, if s < 0.0 { jaune } else { ombre }); avec(en(s * 103.0, -26.0) * rot(s * 0.18) * ech(s, 1.0), || { for (i, a) in [-0.62f32, -0.2, 0.16, 0.5].into_iter().enumerate() { let d = Vec2::from_angle(a - 1.57); trait_(vec2(0.0, 0.0), d * [25.0, 30.0, 29.0, 24.0][i], 9.4, peau); let b = d * [24.0, 29.0, 28.0, 23.0][i]; ovale(b.x, b.y, 4.0, 4.6, alpha(l.c(0xfff0e0), 0.9)); } courbe(vec2(-8.0, 4.0), vec2(-20.0, 0.0), vec2(-23.0, -9.0), 10.0, 8.6, peau); ovale(0.0, 2.0, 16.0, 15.0, peau); ovale(0.0, 4.0, 10.0, 8.0, alpha(l.c(0xffe4d0), 0.9)); }); }
        // La figure, plus large que d'habitude.
        avec(ech(1.0, 0.86), || crate::rares::visage(m, l, &crate::rares::Visage { regard: (q * 5.0).sin() * 2.0, voit: true, colle: true, cligne: (2.6..2.75).contains(&q), ..Default::default() }));
        // La joue et le nez, aplatis : deux ronds pâles.
        for x in [-31.0, 31.0] { ovale(x, 18.0, 12.0, 9.0, alpha(l.c(0xfff0e0), 0.6)); }
    });
    // Le choc fait des étoiles.
    if q < 1.6 { for i in 0..6 { let a = i as f32 * 1.047 + q * 2.6; eclat(c.x + a.cos() * 92.0, c.y - 66.0 + a.sin() * 17.0, 8.0 * (1.0 - q / 1.6), hex(0xffe08a)); } }
    // Couic.
    if glisse > 0.0 { for s in [-1.0, 1.0] { for i in 0..3 { ligne(c.x + s * (116.0 + i as f32 * 4.0), y - 74.0 - i as f32 * 5.0, c.x + s * (116.0 + i as f32 * 4.0), y - 58.0 - i as f32 * 5.0, 1.4, alpha(WHITE, 0.5)); } } }
}

// ------------------------------------------------------------------ C'est l'heure
/// L'astre lâche, puis il roule sur l'île, puis il est dans l'eau.
pub const TOMBE: f32 = 5.4; pub const ROULE: f32 = 7.6; const COULE: f32 = 10.0; pub const VISSE: f32 = 17.0;
const GROS: f32 = 104.0;
/// Il éteint, et les étoiles s'éteignent aussi, une par une. `i` : son rang, de 0 à 1.
pub fn etoile(m: &Monde, i: f32) -> f32 { m.effet(Effet::Extinction).map_or(1.0, |t| (1.0 - lisse((t - 0.7 - i * 2.3) / 0.12)).max(lisse((t - VISSE - 0.6 - i) / 0.3))) }
/// Une vieille ampoule qui grésille. 1 : allumé.
pub fn gresille(t: f32) -> f32 { if t < 3.4 { return 1.0; } if t > TOMBE { return 1.0; } if hasard((t * 15.0) as i32) > 0.25 + (t - 3.4) * 0.28 { 1.0 } else { 0.22 } }
pub fn balancier(t: f32) -> f32 { let k = ((t - 3.6) / 1.8).clamp(0.0, 1.0); (k * 22.0).sin() * 6.0 * k }
pub fn etincelles(x: f32, y: f32, t: f32) { if !(3.4..TOMBE + 0.2).contains(&t) { return; } for i in 0..10 { let u = (t * 2.2 + hasard(i)).fract(); let a = hasard(i + (t * 2.2 + hasard(i)) as i32 * 13) * 6.28; if gresille(t) < 0.5 || u < 0.3 { let p = vec2(x + a.cos() * (15.0 + 26.0 * u), y + a.sin() * (15.0 + 18.0 * u) + 34.0 * u * u); trait_(p, p - vec2(a.cos() * 5.0, a.sin() * 5.0 - 2.0), 1.3 * (1.0 - u), hex(0xfff0a0)); } } }
pub fn heure(m: &Monde, l: &Lumiere, v: &Vue) {
    let Some(t) = m.effet(Effet::Extinction) else { return };
    let jour = lisse((t - VISSE - 0.2) / 0.7); let noir = (0.42 * lisse((t - 0.4) / 0.15) + 0.26 * (1.0 - gresille(t)) - 0.3 * lisse((t - TOMBE) / 0.8) + 0.34 * lisse((t - COULE - 0.4) / 1.4)) * (1.0 - jour);
    rect(v.x0 - 8.0, v.y0 - 8.0, v.x1 - v.x0 + 16.0, v.y1 - v.y0 + 16.0, alpha(hex(0x0e0e1c), noir.max(0.0)));
    // Dans le noir, il reste ses yeux.
    if (0.5..TOMBE).contains(&t) || (COULE + 1.0..VISSE).contains(&t) { let f = if m.heros.gauche { -1.0 } else { 1.0 }; if (t * 0.4).fract() > 0.05 && corps(m) == Affine2::IDENTITY { for d in [2.4, 5.8] { rond(m.heros.x + f * d, m.heros.y - 32.4, 1.5, alpha(WHITE, 0.7)); rond(m.heros.x + f * (d + 0.5), m.heros.y - 32.6, 0.7, BLACK); } } }
    // L'ampoule toute neuve, vissée dans le ciel. Elle ne grésille pas.
    let clair = l.pres(0.7); if t > VISSE - 1.6 { let (x, y) = AMPOULE; let on = lisse((t - VISSE) / 0.15); let tourne = if t < VISSE { (t * 9.0).sin() } else { 0.0 }; lueur(x, y, 150.0, 130.0, hex(0xfff0b8), 0.7 * on); lueur(x, y, 46.0, 46.0, hex(0xfffbe0), on); arrondi(x - 6.0, y - 17.0, 12.0, 6.0, 1.6, clair.o(0x6a6478)); avec(en(x, y) * rot(3.1416) * ech(1.5 + 0.12 * tourne, 1.5), || crate::fins::ampoule(&clair)); if on > 0.0 { for i in 0..8 { let a = i as f32 * 0.785 + 0.3; let u = Vec2::from_angle(a); let p = vec2(x, y + 4.0); trait_(p + u * 15.0, p + u * (21.0 + (m.t * 3.0 + i as f32).sin() * 2.0), 1.6, alpha(hex(0xfff0b0), 0.8 * on)); } } }
    if t < TOMBE || t > COULE + 1.4 { return; }
    let (x0, y0, soleil) = crate::decor::astre(m); let bas = sol(240.0) - GROS + 4.0;
    // Il grossit jusqu'à remplir le ciel, écrase le phare, et roule.
    let grand = lisse((t - TOMBE) / (ROULE - TOMBE - 0.5)); let r = 15.0 + (GROS - 15.0) * grand; let u = ((t - ROULE) / (COULE - ROULE)).max(0.0); let e = if (ROULE - 0.5..ROULE).contains(&t) { let k = (t - ROULE + 0.5) / 0.5; 1.0 - 0.13 * (k * 3.1416).sin() } else { 1.0 };
    let haut = vec2(x0 + balancier(TOMBE), y0).lerp(vec2(PHARE_X - 6.0, 26.0), lisse((t - TOMBE) / 1.2)); let p = if t < ROULE - 0.5 { let k = ((t - TOMBE - 1.0) / (ROULE - TOMBE - 1.5)).clamp(0.0, 1.0); haut.lerp(vec2(PHARE_X - 8.0, bas), k * k) } else if u <= 1.0 { vec2(PHARE_X - 8.0 - (PHARE_X + 24.0) * u * u.sqrt(), bas + 70.0 * lisse((u - 0.68) / 0.32)) } else { let k = (t - COULE) / 1.4; vec2(-32.0 - 14.0 * k, bas + 70.0 + 190.0 * k) };
    let (a, b, h) = if soleil { (hex(0xfff6c0), hex(0xf7a13e), hex(0xffc060)) } else { (hex(0xfffcf0), hex(0xd8d0b8), hex(0xc8ccff)) };
    let fond = if u > 0.7 { 236.0 } else { 1e4 };
    let c = t - ROULE + 0.02; if (0.0..0.7).contains(&c) { for i in 0..18 { let k = c / 0.7; let d = (hasard(i) - 0.5) * 2.0; let p = vec2(PHARE_X - 8.0 + d * (40.0 + 120.0 * k), 206.0 - (k * 3.1416).sin() * 40.0 * hasard(i + 7)); lueur(p.x, p.y, 14.0 + 26.0 * k, 10.0 + 18.0 * k, l.c(0xe8dcc8), 0.55 * (1.0 - k)); } }
    lueur(p.x, p.y, r * 2.4, r * 2.2, h, 0.6);
    coupe(fond, || avec(en(p.x, p.y + r) * ech(2.0 - e, e) * en(0.0, -r) * rot(-u * 3.6), || {
        rond(0.0, 0.0, r + 5.0, alpha(h, 0.5)); rond(0.0, 0.0, r, if soleil { P::V(-r, a, r, b) } else { P::V(-r, a, r, hex(0xe8e2cc)) });
        for (x, y, s) in [(-0.42, -0.3, 0.2), (0.3, -0.5, 0.13), (0.46, 0.2, 0.22), (-0.2, 0.44, 0.17), (-0.62, 0.24, 0.1), (0.08, 0.02, 0.1), (0.16, 0.7, 0.09)] { let c = if soleil { alpha(hex(0xffe48a), 0.7) } else { alpha(b, 0.9) }; ovale(x * r, y * r, s * r, s * r * 0.92, c); ovale(x * r + 0.03 * r, y * r + 0.03 * r, s * r * 0.8, s * r * 0.74, alpha(if soleil { a } else { hex(0xe6e0ca) }, 0.8)); }
        // Son culot, dévissé.
        avec(en(0.0, -r) * ech(r / 60.0, r / 60.0), || { rect(-15.0, -19.0, 30.0, 21.0, hex(0x9aa4b4)); for i in 0..4 { ligne(-16.5, -16.0 + i as f32 * 5.4, 16.5, -14.0 + i as f32 * 5.4, 2.6, hex(0x6c7484)); } trace("M-9 -19L-5 -26L5 -26L9 -19Z", hex(0x4c5468)); });
    }));
    if u > 0.75 { for i in 0..34 { let k = ((t - COULE + 0.5) * 0.8 + hasard(i) * 0.4 - 0.2).clamp(0.0, 1.0); if k > 0.0 && k < 1.0 { ovale(50.0 + (hasard(i + 3) - 0.6) * 170.0 * k, 234.0 - (k * 3.1416).sin() * (30.0 + 110.0 * hasard(i + 5)), 3.0, 4.0, alpha(hex(0xf0fbff), 1.0 - k)); } } }
}
pub const AMPOULE: (f32, f32) = (313.0, 133.0);
/// La mer éclairée par en dessous : on voit enfin qui habite là.
fn mer_allumee(m: &Monde, l: &Lumiere, v: &Vue) {
    let Some(t) = m.effet(Effet::Extinction) else { return }; let k = lisse((t - COULE - 0.5) / 1.2) * (1.0 - 0.55 * lisse((t - VISSE - 0.5) / 2.0)); if k <= 0.0 { return; }
    let bas = v.y1.max(270.0); rect(v.x0, HORIZON + 1.0, v.x1 - v.x0, bas - HORIZON - 1.0, P::V(HORIZON + 1.0, alpha(hex(0x4cc8d8), 0.35 * k), bas, alpha(hex(0xc8fff0), 0.95 * k)));
    lueur(70.0, bas, 260.0, 104.0, hex(0xfffbe0), 0.95 * k); for i in 0..5 { let x = 20.0 + i as f32 * 26.0; poly(&[vec2(x - 4.0, bas), vec2(x + (m.t * 0.4 + i as f32).sin() * 12.0 - 14.0 + i as f32 * 14.0, HORIZON + 6.0), vec2(x + 18.0 + i as f32 * 14.0, HORIZON + 6.0), vec2(x + 10.0, bas)], P::V(HORIZON + 6.0, alpha(hex(0xf0fff8), 0.0), bas, alpha(hex(0xf0fff8), 0.3 * k))); }
    let c = alpha(hex(0x1c5470), 0.75 * k);
    for i in 0..16 { let s = if i % 3 == 0 { -1.0 } else { 1.0 }; let w = v.x1 - v.x0 + 80.0; let x = v.x0 - 40.0 + (hasard(i) * w + m.t * s * (9.0 + 12.0 * hasard(i + 4))).rem_euclid(w); let y = HORIZON + 22.0 + hasard(i + 8) * 84.0; let e = 0.5 + (y - HORIZON) / 80.0; avec(en(x, y + (m.t * 1.6 + i as f32).sin() * 1.6) * ech(s * e, e), || { trace("M-6 0C-3 -3.600 4 -3.600 8 0C4 3.600 -3 3.600 -6 0Z", c); let q = (m.t * 9.0 + i as f32).sin() * 1.4; poly(&[vec2(-5.0, 0.0), vec2(-10.0, -3.6 + q), vec2(-9.0, 0.0), vec2(-10.0, 3.6 + q)], c); rond(5.0, -0.8, 0.6, alpha(WHITE, k)); }); }
    // Une baleine passe, un poulpe attend, un sous-marin n'est pas à sa place.
    let x = v.x0 - 90.0 + (m.t * 13.0 + 340.0).rem_euclid(v.x1 - v.x0 + 200.0); avec(en(x, 196.0 + (m.t * 0.7).sin() * 3.0), || { trace("M-46 2C-30 -20 20 -24 40 -4C46 4 40 14 22 16C-6 20 -30 14 -46 2Z", c); trace("M-44 2C-56 -2 -62 -14 -58 -16C-52 -14 -48 -10 -46 -6C-46 -12 -42 -18 -36 -18C-36 -8 -38 0 -44 2Z", c); rond(30.0, 0.0, 1.4, alpha(WHITE, k)); });
    avec(en(424.0, 226.0) * ech(0.8, 0.8), || { trace("M-13 0C-16 -26 16 -26 13 0Z", c); for i in 0..5 { let x = -11.0 + i as f32 * 5.5; courbe(vec2(x, -3.0), vec2(x * 1.6, 10.0), vec2(x * 2.2 + (m.t * 2.0 + i as f32).sin() * 4.0, 18.0), 5.0, 1.4, c); } for x in [-4.0, 4.0] { rond(x, -9.0, 2.2, alpha(WHITE, k)); } });
    let _ = l;
}

// ------------------------------------------------------------------ Le phare s'en va
/// Il lui claque la porte au nez, avant de partir. Le battant est dessiné par-dessus la vraie porte.
fn claque(m: &Monde, l: &Lumiere) {
    let (Some(t), Some((x, y, a, _))) = (m.effet(Effet::Depart), m.promenade()) else { return }; let q = t - 1.75; if !(0.0..2.0).contains(&q) { return; }
    let ouvre = lisse(q / 0.35) * (1.0 - ((q - 0.75) / 0.09).clamp(0.0, 1.0)); avec(en(PHARE_X + x, GALERIE_Y + y) * en(0.0, 113.0) * rot(a), || {
        if ouvre > 0.0 { trace("M-5.700 0L-5.700 -12.600C-5.700 -20.500 5.700 -20.500 5.700 -12.600L5.700 0Z", hex(0x2a2436)); avec(en(5.2, 0.0) * ech(-(1.0 - 1.9 * ouvre).clamp(-1.0, 1.0), 1.0), || { trace("M0 1L0 -13C0 -19 5 -20 10.500 -14L10.500 1Z", P::H(0.0, l.c(0x6f9db4), 10.5, l.o(0x5c8aa4))); rond(8.0, -7.0, 0.9, l.c(0xffd878)); }); }
        let c = q - 0.84; if (0.0..0.4).contains(&c) { let k = c / 0.4; for i in 0..9 { let u = Vec2::from_angle(1.7 + i as f32 * 0.36); let o = vec2(-8.0, -11.0); trait_(o + u * (6.0 + 20.0 * k), o + u * (12.0 + 34.0 * k), 2.6 * (1.0 - k), alpha(hex(0xfff0b0), 1.0 - k)); } }
    });
}
const PAS: f32 = 0.62; const TRAVERSE: f32 = 4.4;
fn saut(q: f32) -> f32 { if !(0.3..TRAVERSE).contains(&q) { return 0.0; } let u = (q / PAS).fract(); (u * 3.1416 * 1.6).sin().max(0.0) * (1.0 - u) }
/// Il passe juste devant nous. On ne voit plus que ses rayures.
fn passage(m: &Monde, l: &Lumiere, v: &Vue) {
    let Some(q) = m.gag(Gag::Passage) else { return }; if q > TRAVERSE { return; }
    let l = &l.teinte(0x2a2436, 0.22); let k = q / TRAVERSE; let w = v.x1 - v.x0; let x = v.x0 - 150.0 + (w + 300.0) * k; let u = q / PAS; let y = -6.0 * (u * 3.1416).sin().abs(); let pen = (u * 3.1416).sin() * 0.035;
    avec(en(x, v.y1) * rot(pen) * en(0.0, y), || {
        let larg = |h: f32| 84.0 + h * 0.1; for i in 0..8 { let (a, b) = (v.y0 - v.y1 - 40.0 + i as f32 * 62.0, v.y0 - v.y1 - 40.0 + (i + 1) as f32 * 62.0); let (wa, wb) = (larg(a + 300.0), larg(b + 300.0)); let c = if i % 2 == 0 { 0xe0705c } else { 0xfff3de }; poly(&[vec2(-wa, a), vec2(wa, a), vec2(wb, b), vec2(-wb, b)], P::H(-wa, l.c(c), wa, l.o(c))); poly(&[vec2(wa * 0.35, a), vec2(wa, a), vec2(wb, b), vec2(wb * 0.35, b)], alpha(l.o(c), 0.5)); }
        avec(en(-10.0, -150.0), || { trace("M-26 34L-26 -10C-26 -46 26 -46 26 -10L26 34Z", l.o(0xe6d4b6)); trace("M-19 28L-19 -10C-19 -36 19 -36 19 -10L19 28Z", hex(0xffe9a8)); for (a, b) in [(vec2(0.0, -30.0), vec2(0.0, 28.0)), (vec2(-19.0, -2.0), vec2(19.0, -2.0))] { trait_(a, b, 3.0, l.o(0x8a7060)); } });
        // La valise au bout du bras.
        avec(en(-66.0 - 5.0 * (u * 3.1416).sin(), -22.0) * ech(7.0, 7.0), || crate::visiteurs::valise(l)); courbe(vec2(-30.0, -150.0), vec2(-92.0, -110.0), vec2(-66.0 - 5.0 * (u * 3.1416).sin(), -70.0), 40.0, 32.0, l.c(0xf4b83c));
    });
}
/// Il avait oublié la mouette : une longue manche jaune revient la chercher.
fn bras_du_phare(m: &Monde, l: &Lumiere, v: &Vue) {
    let Some(q) = m.gag(Gag::Bras) else { return }; let Some(g) = m.objets.get(&Objet::Goeland) else { return };
    let k = lisse(q / 1.0); let part = (q - 1.9).max(0.0); let e = vec2(v.x0 - 30.0, 96.0); let h = if part > 0.0 { vec2(g.x - 2.0, g.y + 5.0) } else { e.lerp(vec2(g.x - 7.0, g.y - 9.0 + if q > 1.1 { (q * 16.0).sin() * 3.0 } else { 0.0 }), k) }; if h.x < v.x0 - 20.0 { return; }
    courbe(e, (e + h) * 0.5 + vec2(0.0, -26.0 + (m.t * 2.0).sin() * 3.0), h, 22.0, 12.0, l.o(0xf0ac40)); courbe(e + vec2(0.0, -3.0), (e + h) * 0.5 + vec2(0.0, -29.0 + (m.t * 2.0).sin() * 3.0), h + vec2(0.0, -1.6), 14.0, 8.0, l.c(0xffcf44));
    rond(h.x, h.y, 6.0, l.c(0xf4ccb0)); for i in 0..4 { let a = -0.7 + i as f32 * 0.5; let d = Vec2::from_angle(if part > 0.0 { a - 0.9 } else { a }); trait_(h, h + d * 10.0, 3.0, l.c(0xf4ccb0)); }
}
/// Au loin, dans le soir, toute une file de phares. `Gag::File` : ils marchent. Le dernier répond.
pub const REPOND: f32 = 13.0;
fn file(m: &Monde, l: &Lumiere) {
    let Some(q) = m.gag(Gag::File) else { return }; let l = &l.teinte(0xb4c4dc, 0.18);
    for i in 0..11 { let sien = i == 10; let x = 236.0 - q * 6.2 + i as f32 * 24.0 + if sien { 90.0 * (1.0 - lisse(q / 5.5)) } else { 0.0 }; if x < -40.0 { continue; } let e = 1.35 + 0.35 * hasard(i * 7 + 2) + if sien { 0.35 } else { 0.0 }; let pas = q * if sien && q < 5.5 { 5.6 } else { 3.6 } + i as f32 * 0.9; let saut = (pas * 3.1416).sin().abs();
        let c = [0xe0705c, 0x5c8cc0, 0x58906c, 0xd89a3c, 0x8a6cb0][i as usize % 5]; let c = if sien { 0xe0705c } else { c };
        let clin = if sien && q > REPOND { let u = q - REPOND; if (u * 2.2).fract() < 0.5 { 1.0 } else { 0.0 } } else { 0.75 + 0.25 * (m.t * 1.4 + i as f32).sin() };
        let y = HORIZON + 14.0; avec(en(x, y) * ech(e, e), || {
            for s in 0..2 { let u = (pas / 2.0 + s as f32 * 0.5).fract(); let (dx, leve) = if u < 0.5 { (-3.0 + 12.0 * u, 0.0) } else { let k = (u - 0.5) * 2.0; (3.0 - 6.0 * k, (k * 3.1416).sin() * 2.4) }; ruban(&[(vec2(s as f32 * 2.4 - 1.2, -8.0 - saut * 0.6), 2.0), (vec2((s as f32 * 2.4 - 1.2 + dx) * 0.5 - 1.0, -4.0 - leve * 0.5), 1.8), (vec2(dx, -0.4 - leve), 1.7)], if s == 0 { l.o(0x4f7396) } else { l.c(0x4f7396) }); }
            avec(en(0.0, -8.0 - saut * 0.6) * rot((pas * 3.1416).sin() * 0.05), || { petit_phare(l, c, clin); arrondi(-6.4, -3.6, 4.4, 3.4, 0.7, l.o(0x8a5c40)); });
        });
        if sien && q > REPOND && clin > 0.5 { let (x, y) = (x, y - 23.0 * e); lueur(x, y, 90.0, 60.0, hex(0xffe48a), 0.95); for s in [-1.0, 1.0] { poly(&[vec2(x, y - 1.0), vec2(x + s * 170.0, y - 12.0), vec2(x + s * 170.0, y + 12.0), vec2(x, y + 1.0)], P::H(x, alpha(hex(0xfff2c0), 0.7), x + s * 170.0, alpha(hex(0xfff2c0), 0.0))); } }
        ovale(x, y + 0.6, 6.0 * e, 0.9 * e, alpha(WHITE, 0.16)); if clin > 0.4 { rect(x - 1.4, y + 2.0, 2.8, 11.0, P::V(y + 2.0, alpha(hex(0xffe48a), 0.5), y + 13.0, alpha(hex(0xffe48a), 0.0))); }
    }
}

// ------------------------------------------------------------------ La boule de verre
const RECULE: f32 = 2.4; const PREND: f32 = 3.6; pub const EMMELE: f32 = 5.0; const REND: f32 = 8.4; pub const RANGE: f32 = 9.4; const REVIENT: f32 = 11.0;
const CENTRE: Vec2 = Vec2::new(240.0, 146.0); const TAILLE: f32 = 0.56;
/// Le mouvement de la boule dans la main : le décalage et l'angle.
fn secoue(q: f32) -> (Vec2, f32) {
    let prise = lisse((q - PREND) / 0.9) * (1.0 - lisse((q - REND) / 0.8)); let t = (q - EMMELE).max(0.0); let fort = lisse(t / 0.3) * (1.0 - lisse((q - REND + 0.4) / 0.4));
    (vec2((q * 16.0).sin() * 20.0 * fort, -26.0 * prise + (q * 21.0).sin() * 14.0 * fort), 3.1416 * lisse((q - EMMELE + 0.8) / 0.8) + (q * 13.0).sin() * 0.35 * fort + 3.1416 * lisse((q - REND + 0.5) / 0.8))
}
/// De combien on a reculé.
fn recul(q: f32) -> f32 { lisse(q / RECULE) * (1.0 - lisse((q - REVIENT) / 1.8)) }
fn regard_boule(q: f32, n: Regard) -> Regard { let k = recul(q); let (d, a) = secoue(q); let e = 1.0 + (TAILLE - 1.0) * k; let d = d + vec2(0.0, -12.0) * k; (n.0.lerp(CENTRE, k) - rot(-a).transform_vector2(d) / e, e, a) }
/// Ce qu'il y a autour : une étagère, d'autres boules, et une main qu'on connaît.
fn chambre(m: &Monde, l: &Lumiere, v: &Vue, q: f32) {
    let k = recul(q); let e = 1.0 + (TAILLE - 1.0) * k; let r = (330.0 + (208.0 - 330.0) * k) * e; let (d, _) = secoue(q); let c = vec2((v.x0 + v.x1) * 0.5, (v.y0 + v.y1) * 0.5) + (d + vec2(0.0, -12.0)) * k; if k <= 0.02 { return; }
    let l = &l.pres(0.35); let (mur, mur2, bois, boiso) = (l.c(0x7c5c74), l.o(0x5c4460), l.c(0xb07c54), l.o(0x8a5c40)); let table = (v.y0 + v.y1) * 0.5 + 112.0; let repos = table - 6.0;
    // Le mur est un anneau : tout sauf la boule. Un angle à la fois, jusqu'au bord de l'image.
    let n = 96; let loin = 460.0; for i in 0..n { let (a, b) = (i as f32 / n as f32 * 6.2832, (i + 1) as f32 / n as f32 * 6.2832); let p = |a: f32, r: f32| c + vec2(a.cos() * r, a.sin() * r); poly(&[p(a, r - 0.5), p(a, loin), p(b, loin), p(b, r - 0.5)], P::V(v.y0, mur, v.y1, mur2)); }
    let hors = |x: f32| { let dx: f32 = x - c.x; if dx.abs() < r { (r * r - dx * dx).sqrt() } else { 0.0 } };
    // Le papier peint, puis la table, découpés autour du verre.
    let mut x = v.x0; while x < v.x1 { let h = hors(x + 3.0); for (y0, y1) in [(v.y0, c.y - h), (c.y + h, table)] { if y1 > y0 { rect(x, y0, 6.0, y1 - y0, alpha(l.c(0x94708a), 0.4)); } } x += 26.0; }
    // Un coin de table, et les autres boules de la collection.
    rect(v.x0, table, v.x1 - v.x0, v.y1 - table + 4.0, P::V(table, bois, v.y1, boiso)); rect(v.x0, table, v.x1 - v.x0, 2.4, l.c(0xd0986c)); for i in 0..3 { ligne(v.x0, table + 9.0 + i as f32 * 8.0, v.x1, table + 8.0 + i as f32 * 9.0, 0.8, alpha(l.o(0x6a4438), 0.5)); }
    for (x, g, c0) in [(v.x0 + 42.0, 36.0, 0x5c8cc0), (v.x1 - 46.0, 40.0, 0x58906c)] { let y = table - 6.0 - g; if (x - c.x).hypot(y - c.y) < r + g * 0.7 { continue; } trace_socle(l, x, table + 3.0, g * 0.72, 11.0); rond(x, y, g, P::V(y - g, l.c(0xa8d0e4), y + g, l.o(0x5c94b4))); coupe(y + g * 0.62, || ovale(x, y + g * 0.62, g * 0.62, g * 0.26, l.c(0xb8a884))); avec(en(x, y + g * 0.4) * ech(g / 19.0, g / 19.0), || petit_phare(l, c0, 0.6)); verre(x, y, g); for i in 0..10 { let u = (m.t * 0.1 + hasard(i)).fract(); let a = hasard(i + 3) * 1.6 - 0.8; rond(x + a * g * 0.8, y - g * 0.6 + u * g * 1.1, 0.9, alpha(WHITE, 0.8)); } }
    // Le socle de la nôtre : la main l'emporte avec.
    let dans = q > PREND + 0.2 && q < REND + 0.8; if !dans { trace_socle(l, c.x, repos + 9.0, r * 0.72, 17.0); } else { let (_, a) = secoue(q); avec(en(c.x, c.y) * rot(a) * en(-c.x, -c.y), || trace_socle(l, c.x, c.y + r + 8.0, r * 0.72, 17.0)); ovale(c.x, table + 6.0, r * 0.7, 6.0, alpha(BLACK, 0.2)); }
    // La boule : un bord, un reflet, une fenêtre.
    verre(c.x, c.y, r); if k > 0.3 { flocons(m, c, r - 6.0, q); }
    // La main arrive par le haut, à droite, pouce devant.
    let main = lisse((q - RECULE + 0.2) / 0.9) * (1.0 - lisse((q - REND - 0.7) / 0.9)); if main > 0.0 { avec(en(260.0 * (1.0 - main), -210.0 * (1.0 - main)), || grande_main(l, c, r)); }
}
fn trace_socle(l: &Lumiere, x: f32, y: f32, w: f32, h: f32) { poly(&[vec2(x - w * 0.82, y - h), vec2(x + w * 0.82, y - h), vec2(x + w, y), vec2(x - w, y)], P::H(x - w, l.c(0x8a5444), x + w, l.o(0x5c3438))); arrondi(x - w * 0.88, y - h - 2.0, w * 1.76, 4.0, 1.6, l.c(0xa86c54)); arrondi(x - w * 0.3, y - h * 0.72, w * 0.6, h * 0.46, 1.4, l.c(0xf0c860)); }
fn verre(x: f32, y: f32, r: f32) {
    ruban(&(0..=60).map(|i| { let a = i as f32 * 0.10472; (vec2(x + a.cos() * r, y + a.sin() * r), 2.4 + r * 0.012) }).collect::<Vec<_>>(), alpha(WHITE, 0.55)); ruban(&(0..=14).map(|i| { let a = 3.5 + i as f32 * 0.07; let e = (i as f32 / 14.0 * 3.1416).sin(); (vec2(x + a.cos() * r * 0.88, y + a.sin() * r * 0.88), r * 0.06 * e) }).collect::<Vec<_>>(), alpha(WHITE, 0.6)); ovale(x + r * 0.55, y + r * 0.62, r * 0.12, r * 0.05, alpha(WHITE, 0.35));
}
/// Les paillettes, qui retombent toujours vers le bas de l'écran.
fn flocons(m: &Monde, c: Vec2, r: f32, q: f32) {
    let vif = lisse((q - EMMELE + 0.5) / 0.4); let calme = 1.0 - lisse((q - REND - 0.2) / 2.0); if vif <= 0.0 { return; }
    for i in 0..170 { let a = hasard(i) * 6.2832 + q * (0.6 + 3.4 * hasard(i + 5)) * calme; let d = r * hasard(i + 11).sqrt(); let p = vec2(a.cos() * d, a.sin() * d); let p = if calme < 1.0 { vec2(p.x, p.y + (1.0 - calme) * (r * 1.3 * hasard(i + 23) + (m.t * 7.0) * 0.0)) } else { p }; if p.length() > r { continue; } let s = 0.5 + 0.5 * (m.t * 6.0 + i as f32).sin(); let e = 0.8 + 1.5 * hasard(i + 31); if i % 5 == 0 { eclat(c.x + p.x, c.y + p.y, 3.0 * s * e, alpha(hex(0xfff0a0), vif)); } else { rond(c.x + p.x, c.y + p.y, e, alpha(if i % 2 == 0 { WHITE } else { hex(0xffe08a) }, vif * (0.4 + 0.6 * s))); } }
}
fn grande_main(l: &Lumiere, c: Vec2, r: f32) {
    let (p, o) = (l.c(0xf8caa8), l.o(0xe8a88c)); let g = r / 116.0;
    avec(en(c.x, c.y) * ech(g, g), || {
        avec(en(104.0, -112.0) * rot(-0.8), || { rect(20.0, -42.0, 400.0, 84.0, P::V(-42.0, l.c(0x8fb4e0), 42.0, l.o(0x7aa0d4))); for i in 0..5 { rect(20.0, -36.0 + i as f32 * 17.0, 400.0, 6.6, alpha(l.c(0xffffff), 0.65)); } arrondi(4.0, -46.0, 22.0, 92.0, 7.0, l.c(0xfff6e8)); rond(15.0, 30.0, 3.4, l.c(0xf79a4c)); });
        trace("M52 -104C74 -140 122 -136 136 -104C142 -78 130 -56 108 -52C84 -52 58 -74 52 -104Z", P::V(-136.0, p, -50.0, o));
        // Quatre doigts sur le dessus, le pouce sur le côté.
        for (i, (x, y)) in [(-46.0, -92.0), (-26.0, -76.0), (0.0, -64.0), (28.0, -58.0)].into_iter().enumerate() { let b = vec2(72.0 + i as f32 * 9.0, -112.0 + i as f32 * 11.0); courbe(b, vec2((b.x + x) * 0.5 - 6.0, y - 38.0 + i as f32 * 6.0), vec2(x, y), 27.0, 21.0, if i % 2 == 0 { p } else { mix(p, o, 0.45) }); avec(en(x, y) * rot(2.5 - i as f32 * 0.16), || ovale(1.0, 0.0, 8.0, 6.4, l.c(0xffe4d0))); }
        courbe(vec2(122.0, -76.0), vec2(136.0, -26.0), vec2(102.0, 6.0), 32.0, 25.0, p); avec(en(100.0, 8.0) * rot(-0.8), || ovale(-1.0, 1.0, 9.0, 7.4, l.c(0xffe4d0)));
    });
}
/// Dans la boule, tout ce qui n'est pas vissé s'envole.
fn valse(m: &Monde, l: &Lumiere) {
    let Some(q) = m.gag(Gag::Boule) else { return }; if !(EMMELE..RANGE).contains(&q) { return; } let t = q - EMMELE; let k = lisse(t / 0.5); let fin = lisse((q - RANGE + 0.7) / 0.7);
    let vol = |depart: Vec2, but: Vec2, a: f32, r: f32| depart.lerp(CENTRE + vec2(-20.0, -26.0) + vec2((t * 2.6 + a).cos() * r, (t * 3.1 + a).sin() * r * 0.66), k).lerp(but, fin);
    let p = vol(vec2(164.0, 200.0), vec2(PHARE_X, 62.0), 0.0, 96.0); avec(en(p.x, p.y) * rot(-t * 4.0 * (1.0 - fin)), || crate::trucs::dessin(m, l, Truc::TenteVole, q));
    let p = vol(vec2(FEU_X, 200.0), vec2(334.0, 176.0), 1.7, 74.0); avec(en(p.x, p.y) * rot(t * 5.0 * (1.0 - fin)), || buches(l));
    let p = vol(vec2(271.0, 167.0), vec2(m.seau.x, 192.0), 3.3, 88.0); avec(en(p.x, p.y) * rot(t * 6.0 * (1.0 - fin)) * ech(1.35, 1.35), || crate::visiteurs::goeland(l, m.t));
    let p = vol(vec2(m.heros.x, m.heros.y - 20.0), vec2(142.0, 150.0), 4.8, 60.0); avec(en(p.x, p.y) * rot(-t * 3.4 * (1.0 - fin)) * en(-m.heros.x, 20.0 - m.heros.y), || crate::heros::dessiner(m, l));
}
fn buches(l: &Lumiere) { trait_(vec2(-6.0, 2.0), vec2(5.0, -2.0), 2.6, l.o(0x9a6c4c)); trait_(vec2(6.0, 2.0), vec2(-5.0, -2.0), 2.6, l.c(0x8a5c40)); for i in 0..3 { let h = 9.0 - i as f32 * 2.4; ovale(0.0, -3.0 - h * 0.4, h * 0.42, h * 0.6, hex([0xf0702c, 0xf8a83c, 0xffe48a][i])); } }
/// Tout est retombé, au mauvais endroit.
fn range(m: &Monde, l: &Lumiere) {
    let q = m.gag(Gag::Boule).unwrap_or(0.0); if q < RANGE { return; }
    avec(en(PHARE_X, 62.0) * rot(0.09), || crate::trucs::dessin(m, l, Truc::TenteVole, q)); avec(en(334.0, 176.0), || buches(l)); for i in 0..4 { let u = (m.t * 0.5 + i as f32 / 4.0).fract(); rond(334.0 + (u * 5.0 + i as f32).sin() * 3.0, 166.0 - u * 24.0, 1.4 + u * 4.0, alpha(l.c(0xd8d4e0), 0.5 * (1.0 - u))); }
    crate::seau::devant(m, l);
}
