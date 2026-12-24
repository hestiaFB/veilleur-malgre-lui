//! Les douze scènes rares : ce qu'on a envie de raconter. Ici ce qui les relie, et les visites ; les géants sont dans geants.rs.
//! Quatre règles : on le sent venir, ça remplit l'écran, toute l'île le subit, il en reste une trace.
use crate::decor::{Vue, HORIZON};
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Où se pose le regard : le point du décor au centre de l'image, le grossissement (moins de 1 : on recule), et l'angle.
type Regard = (Vec2, f32, f32);
fn milieu(v: &Vue) -> Vec2 { vec2((v.x0 + v.x1) * 0.5, (v.y0 + v.y1) * 0.5) }
fn passer(a: Regard, b: Regard, k: f32) -> Regard { let k = lisse(k); (a.0.lerp(b.0, k), a.1 + (b.1 - a.1) * k, a.2 + (b.2 - a.2) * k) }
/// Le repère de tout le décor, et la partie du monde qu'il faut alors dessiner.
pub fn regard(m: &Monde, v: &Vue) -> (Affine2, Vue) {
    let c = milieu(v); let normal = (c, 1.0, 0.0);
    let r = if m.gag(Gag::Cousine).is_some() { regard_cousine(m, normal) } else { crate::geants::regard(m, normal) };
    if r == normal { return (Affine2::IDENTITY, *v); }
    let (p, k, a) = r; let (w, h) = ((v.x1 - v.x0) * 0.5 / k, (v.y1 - v.y0) * 0.5 / k);
    (en(c.x, c.y) * rot(a) * ech(k, k) * en(-p.x, -p.y), Vue { x0: p.x - w, y0: p.y - h, x1: p.x + w, y1: p.y + h })
}
/// Ce que toute l'île subit.
pub fn ile(m: &Monde) -> Affine2 {
    if let Some(q) = m.gag(Gag::GirafeCaisse) { let q = q - GIRAFE_POSE; let a = if q > 0.0 { -0.055 * (q * 6.0).cos() * (-q * 1.5).exp() } else { 0.0 }; return en(240.0, 246.0) * rot(a) * en(-240.0, -246.0); }
    if let Some(q) = m.gag(Gag::Cousine) { let q = q - TOUCHE; if q > 0.0 { return en(6.0 * (q * 7.0).sin() * (-q * 2.2).exp(), 0.0); } }
    crate::geants::ile(m)
}
pub fn sans_ile(m: &Monde) -> bool { crate::geants::sans_ile(m) }
/// Vrai quand le gardien est dessiné ailleurs que sur son île.
pub fn a_part(m: &Monde) -> bool { crate::geants::a_part(m) }
pub fn sans_premier_plan(m: &Monde) -> bool { m.gag(Gag::Cousine).is_some() || crate::geants::sans_premier_plan(m) }
/// Ce que son corps subit : aplati, puis regonflé.
pub fn corps(m: &Monde) -> Affine2 { crate::geants::corps(m) }

pub fn derriere(m: &Monde, l: &Lumiere, v: &Vue) { crate::geants::derriere(m, l, v); }
pub fn apres_ile(m: &Monde, l: &Lumiere, v: &Vue) { crate::geants::apres_ile(m, l, v); }
pub fn sur_l_ile(m: &Monde, l: &Lumiere) { crate::geants::sur_l_ile(m, l); }
pub fn devant(m: &Monde, l: &Lumiere, v: &Vue) {
    if let Some(q) = m.gag(Gag::GirafeCaisse) { girafe(m, l, v, q); }
    if let Some(q) = m.gag(Gag::Montagne) { montagne(m, l, v, q); }
    if let Some(q) = m.gag(Gag::Retournee) { retournee(l, v, q); }
    echange(m, l); crate::geants::devant(m, l, v);
}
/// Hors du décor : ce qui tient la boule de verre.
pub fn autour(m: &Monde, l: &Lumiere, v: &Vue) { crate::geants::autour(m, l, v); }
/// Sur notre écran.
pub fn ecran(m: &Monde, l: &Lumiere, v: &Vue) { crate::rares::felure(m, l, v); crate::geants::ecran(m, l, v); }

// ------------------------------------------------------------------ L'île d'en face
/// Elle met six secondes à arriver, et elle frotte.
pub const TOUCHE: f32 = 6.0;
/// Où en est l'île jumelle : son x, son y, sa taille.
pub fn cousine(m: &Monde) -> Option<(f32, f32, f32)> {
    let q = m.gag(Gag::Cousine)?; let k = lisse(q / TOUCHE).powf(1.3) * (1.0 - lisse(m.gag(Gag::CousinePart).map_or(0.0, |r| (r - 0.4) / 7.0)));
    Some((-46.0 + 26.0 * k - 60.0 * (1.0 - k) * lisse(m.gag(Gag::CousinePart).unwrap_or(0.0) / 7.0) + 100.0 * (1.0 - k), HORIZON + 16.0 + (228.0 - HORIZON - 16.0) * k + (m.t * 1.4).sin() * 0.8 * k, 0.16 + 0.84 * k))
}
fn regard_cousine(m: &Monde, n: Regard) -> Regard {
    let q = m.gag(Gag::Cousine).unwrap_or(0.0); let large = (vec2(150.0, 142.0), 0.8, 0.0); let nez = (vec2(108.0, 186.0), 2.2, 0.0);
    let r = passer(n, large, (q - 2.0) / 3.5); let r = passer(r, nez, (q - TOUCHE - 1.6) / 1.4);
    match m.gag(Gag::CousinePart) { Some(p) => passer(passer(r, large, p / 1.6), n, (p - 3.2) / 3.5), None => r }
}
thread_local!(static VOISINE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
/// Dessine l'autre île : même gardien, mêmes gestes, mais la casquette d'en face est rouge.
pub fn en_voisine(f: impl FnOnce()) { VOISINE.set(true); f(); VOISINE.set(false); }
pub fn est_voisine() -> bool { VOISINE.get() }
/// Les casquettes passent d'une île à l'autre.
fn echange(m: &Monde, l: &Lumiere) {
    let (Some(q), Some((x, y, k))) = (m.gag(Gag::Echange), cousine(m)) else { return };
    let moi = vec2(m.heros.x - 2.0, m.heros.y - 44.0); let lui = vec2(x - k * (moi.x - 240.0), y + k * (moi.y - 228.0)); let u = lisse(q / 0.8);
    for (a, b, rouge) in [(moi, lui, false), (lui, moi, true)] { let p = a.lerp(b, u) - vec2(0.0, 4.0 * u * (1.0 - u) * if rouge { 16.0 } else { 7.0 }); avec(en(p.x, p.y) * rot(u * 6.2832) * ech(1.14, 1.14), || if rouge { crate::trucs::dessin(m, l, Truc::CasquetteRouge, 9.0) } else { crate::heros::casquette(l) }); }
}
/// La grimace. L'autre la fait avant lui : c'est bien le problème.
pub fn grimace(m: &Monde, l: &Lumiere) {
    let Some(q) = m.gag(Gag::Grimace) else { return }; let d = if est_voisine() { 0.3 } else { 1.5 }; let k = lisse((q - d) / 0.15) * (1.0 - lisse((q - 3.4) / 0.2)); if k <= 0.0 { return; }
    for (x, d) in [(1.0, 0.7), (4.6, -0.7)] { rond(x, -1.6, 2.0 * k, l.c(0xffffff)); rond(x + d, -1.4, 0.8 * k, l.o(0x20202c)); }
    trait_(vec2(3.6, 4.4), vec2(4.2, 4.4 + (4.6 + (m.t * 17.0).sin() * 0.5) * k), 2.6, l.c(0xf0607c)); ligne(3.8, 4.8, 4.2, 7.0 * k, 0.5, l.o(0xc84460));
}

// ------------------------------------------------------------------ La girafe
pub const GIRAFE_POSE: f32 = 3.4;
const PATTES: f32 = 4.2; const COU: f32 = 5.4; const VISITE: f32 = 6.8; const REPART: f32 = 10.0; const CROQUE: f32 = 11.4; const OUVRE: f32 = 13.6; const EN_ROUTE: f32 = 18.4;
/// Un cou qui ne finit pas, sorti d'une caisse. Tout suit le même minutage que les étapes de la scène.
fn girafe(m: &Monde, l: &Lumiere, v: &Vue, q: f32) {
    let t = m.t; let (b, s, tache) = (l.c(0xf0c484), l.o(0xd8a468), l.o(0xb0744c));
    let marche = (q - EN_ROUTE).max(0.0); let x = 232.0 - marche * 62.0; let sol_ = if x > 116.0 { sol(x) + 1.0 } else { (sol(116.0) + (116.0 - x) * 0.9).min(268.0) };
    let chute = (q / GIRAFE_POSE).min(1.0); let debout = lisse((q - PATTES) / 0.5); let rebond = if q > PATTES { 3.0 * (-(q - PATTES) * 4.0).exp() * ((q - PATTES) * 19.0).sin() } else { 0.0 };
    let pas = |i: f32| if marche > 0.0 { (t * 7.0 + i * 1.7).sin() * 8.0 } else { 0.0 };
    let y = if q < GIRAFE_POSE { -60.0 + (sol_ + 60.0) * chute } else { sol_ } - 42.0 * debout - rebond + if marche > 0.0 { (t * 14.0).sin().abs() * -1.2 } else { 0.0 };
    let bal = if q < GIRAFE_POSE { (t * 1.6).sin() * 0.05 } else { 0.0 };
    // La lumière : dans la lampe, puis dans le cou, puis dans le ventre.
    let avale = lisse((q - CROQUE - 0.4) / 1.5); let plein = lisse((q - CROQUE - 1.7) / 0.4); let ouvre = lisse((q - OUVRE) / 0.3);
    if q > GIRAFE_POSE { ovale(x, sol_ + 0.8, 32.0, 3.0, alpha(l.o(0x4c5040), 0.4)); }
    coupe(if x < 112.0 { 236.0 } else { 1e4 }, || {
        // Trois parachutes, puis plus rien.
        if q < GIRAFE_POSE + 0.9 {
            let mou = lisse((q - GIRAFE_POSE) / 0.8); avec(en(x, y - 44.0) * rot(bal), || for (d, h, r) in [(-34.0, -30.0, -0.26), (34.0, -30.0, 0.26), (0.0, -42.0, 0.0)] {
                for (a, e) in [(-24.0, -20.0), (0.0, 0.0), (24.0, 20.0)] { ligne(d + a * 0.75, h + 40.0 * mou, e, 0.0, 0.6, alpha(l.o(0x6a5870), 1.0 - mou)); }
                avec(en(d, h + 74.0 * mou) * rot(r + mou * r * 3.0) * ech(1.35, 1.35 * (1.0 - 0.8 * mou)), || crate::visiteurs::voile_parachute(l, if d == 0.0 { 0xf0b840 } else { 0xe8604c }, 0xfff3de, 1.0 - 0.6 * mou));
            });
        }
        // Quatre pattes à travers le fond.
        if debout > 0.0 { for (i, (px, c)) in [(-15.0, s), (17.0, s), (-20.0, b), (12.0, b)].into_iter().enumerate() { let d = pas(i as f32); let leve = if marche > 0.0 { (t * 7.0 + i as f32 * 1.7).cos().max(0.0) * 5.0 } else { 0.0 }; let pied = vec2(x + px + d, y + 1.0 + 41.0 * debout + rebond - leve); let h = vec2(x + px, y - 8.0); courbe(h, (h + pied) * 0.5 + vec2(2.0, 0.0), pied, 8.0, 5.0, c); rond((h.x + pied.x) * 0.5 + 1.0, (h.y + pied.y) * 0.5, 3.6, c); arrondi(pied.x - 3.4, pied.y - 5.0, 7.0, 5.4, 1.2, l.o(0x6a4c40)); } }
        // Le cou : de la caisse vers le haut de l'écran, puis jusqu'à la lampe.
        let e = vec2(x + 12.0, y - 38.0); let haut = vec2(x + 34.0, v.y0 - 60.0); let lampe = vec2(PHARE_X - 14.0, GALERIE_Y - 10.0); let marcheuse = vec2(x - 30.0, 62.0 + (t * 3.0).sin() * 2.0); let regarde = vec2(PHARE_X - 58.0, 58.0 + (t * 1.1).sin() * 3.0);
        let mord = if (CROQUE - 0.5..CROQUE + 0.3).contains(&q) { vec2(((q - CROQUE) * 24.0).sin() * 1.6, 0.0) } else { vec2(0.0, 0.0) };
        let tete = if q < COU { e } else if q < REPART { e.lerp(haut, lisse((q - COU) / 0.7)) } else if q < CROQUE + 0.5 { haut.lerp(lampe, lisse((q - REPART) / 0.9)) + mord } else if marche == 0.0 { lampe.lerp(regarde, lisse((q - CROQUE - 0.5) / 0.9)) } else { regarde.lerp(marcheuse, lisse(marche / 0.8)) };
        let c = (e + tete) * 0.5 + vec2(if tete.x < e.x { 12.0 } else { -12.0 }, -6.0); let cou = |k: f32| e * (1.0 - k) * (1.0 - k) + c * 2.0 * k * (1.0 - k) + tete * k * k;
        if q > COU {
            courbe(e + vec2(0.0, 8.0), c, tete, 19.0, 11.0, b);
            for k in 0..16 { let k = k as f32 / 16.0; let (p, d) = (cou(k), (cou(k + 0.02) - cou(k)).normalize_or_zero()); let n = vec2(d.y, -d.x) * (8.6 - 3.4 * k) * if tete.x < e.x { -1.0 } else { 1.0 }; trait_(p - n, p - n * 1.35 - d * 2.0, 3.0, l.o(0x9c5c3c)); rond(p.x + (k * 37.0).sin() * 4.0, p.y, 3.3 - k * 1.2, tache); }
            if q < REPART + 0.2 && q > COU + 0.7 {} else {
                let f = if tete.x < e.x - 4.0 || marche > 0.0 { -1.0 } else { 1.0 };
                avec(en(tete.x, tete.y) * ech(f * 1.7, 1.7) * rot(if ouvre > 0.0 { -0.1 } else { 0.08 }), || tete_de_girafe(l, tache, b, s, ouvre, t));
            }
        }
        // Ce qu'elle a mangé.
        if q > CROQUE + 0.1 && avale < 1.0 { let p = cou(1.0 - avale); lueur(p.x, p.y, 30.0, 30.0, hex(0xffe48a), 0.95); rond(p.x, p.y, 7.0, alpha(hex(0xfff6c0), 0.95)); }
        if plein > 0.0 { let v: Vec<(Vec2, f32)> = (0..=14).map(|i| { let k = i as f32 / 14.0; (cou(k), 8.0 - 3.0 * k) }).collect(); ruban(&v, alpha(hex(0xfff0a0), 0.42 * plein)); for i in 0..5 { let p = cou(i as f32 / 5.0); lueur(p.x, p.y, 26.0, 26.0, hex(0xffe48a), 0.4 * plein); } lueur(x, y - 20.0, 62.0, 46.0, hex(0xffd870), 0.8 * plein); }
        // La caisse, qui lui sert maintenant de corps.
        avec(en(x, y) * rot(bal), || caisse_poste(l, plein, q > COU, q));
        // Les planches du fond et du couvercle volent.
        for (d0, n, o) in [(PATTES, 7, vec2(x, sol_ - 4.0)), (COU, 9, vec2(x + 10.0, sol_ - 86.0))] { let u = q - d0; if (0.0..1.3).contains(&u) { for i in 0..n { let (vx, vy) = ((hasard(i * 3 + n) - 0.5) * 150.0, -50.0 - hasard(i * 3 + 1) * 90.0); let p = o + vec2(vx * u, vy * u + 130.0 * u * u); if p.y < sol(p.x) + 3.0 { avec(en(p.x, p.y) * rot(u * 9.0 + i as f32), || arrondi(-6.0, -1.6, 12.0, 3.2, 0.4, l.c(0xf0ca90))); } } } }
        // Le faisceau sort de sa bouche, et balaie la mer.
        if ouvre > 0.0 { let f = if tete.x < e.x - 4.0 || marche > 0.0 { -1.0 } else { 1.0 }; let o = tete + vec2(f * 19.0, 4.0); let a = ((q - OUVRE) * 0.75 + 0.5).sin(); let cote = if a.abs() < 0.05 { 0.05 } else { a } * -1.0; let vif = hex(0xfff2c0); lueur(o.x, o.y, 40.0, 40.0, vif, 0.9 * ouvre); lueur(o.x, o.y, 110.0, 90.0, vif, 0.35 * ouvre); for (e, op) in [(1.0, 0.34), (0.5, 0.4)] { let long = 470.0 * cote; let w = (20.0 + 26.0 * (1.0 - cote.abs())) * e; let bas = 40.0 * cote.abs(); poly(&[vec2(o.x, o.y - 2.5), vec2(o.x + long, o.y - w + bas), vec2(o.x + long, o.y + w + bas), vec2(o.x, o.y + 2.5)], P::H(o.x, alpha(vif, op * ouvre), o.x + long, alpha(vif, 0.0))); } }
    });
    if marche > 0.0 && x < 118.0 { crate::visiteurs::ecume(m, l, x, 236.0, 60.0); }
    if ouvre > 0.0 { bateau_poli(l, t, q - OUVRE - 0.8); }
    if (VISITE..REPART).contains(&q) { let k = lisse((q - VISITE) / 0.7) * (1.0 - lisse((q - REPART + 0.7) / 0.6)); girafe_de_face(l, v, t, q - VISITE, k); }
}
/// Une grande caisse de la poste, avec ses flèches et son étiquette. `h` : elle est ouverte.
fn caisse_poste(l: &Lumiere, plein: f32, ouverte: bool, q: f32) {
    let (w, h) = (32.0, 44.0); rect(-w, -h, w * 2.0, h, l.c(0xdcb27a)); rect(w * 0.45, -h, w * 0.55, h, l.o(0xcfa26c));
    for i in 1..6 { let y = -h + i as f32 * h / 6.0; ligne(-w, y, w, y, 0.8, if plein > 0.0 { mix(l.o(0x9c6c48), hex(0xfff0a0), plein) } else { l.o(0xa87c50) }); }
    for (x, y, a, b) in [(-w - 1.0, -h - 1.0, 5.0, h + 2.0), (w - 4.0, -h - 1.0, 5.0, h + 2.0)] { rect(x, y, a, b, l.c(0xf0ca90)); } rect(-w - 1.0, -4.0, w * 2.0 + 2.0, 5.0, l.c(0xf0ca90)); if !ouverte { rect(-w - 2.0, -h - 3.0, w * 2.0 + 4.0, 5.4, l.c(0xf4d49c)); } else { for (x, a) in [(-w + 2.0, -0.9), (w - 2.0, 0.8)] { avec(en(x, -h) * rot(a), || rect(-2.0, -14.0, 4.0, 14.0, l.o(0xd8a870))); } }
    avec(en(-13.0, -23.0), || { rect(-10.0, -7.5, 21.0, 15.0, l.c(0xfff6e4)); rect(4.6, -5.6, 4.6, 5.4, l.c(0xe8604c)); for y in [-3.0, 0.4, 3.8] { ligne(-7.6, y, 1.6, y, 0.8, l.o(0x8a94b4)); } });
    for x in [9.0, 18.0] { ligne(x, -14.0, x, -25.0, 1.8, l.o(0x8a5c40)); poly(&[vec2(x - 3.4, -24.0), vec2(x, -30.0), vec2(x + 3.4, -24.0)], l.o(0x8a5c40)); }
    let _ = q;
}
fn tete_de_girafe(l: &Lumiere, tache: Color, b: Color, s: Color, ouvre: f32, t: f32) {
    for x in [-2.6, 1.0] { ligne(x, -3.6, x - 0.4, -8.6, 1.2, s); rond(x - 0.4, -9.2, 1.5, l.o(0x6a4c40)); } trait_(vec2(-3.0, -2.0), vec2(-7.4, -3.6 + (t * 2.0).sin() * 0.4), 2.6, s);
    if ouvre > 0.0 { avec(en(3.0, 2.0) * rot(0.42 * ouvre), || trace("M-1 -0.500C3 0 7 0.600 9 0.200C10 1.600 8 3 3 2.600C1 2.600 -1 1.600 -1 -0.500Z", s)); ovale(8.0, 2.6, 3.6, 2.4 * ouvre, hex(0xfffbe0)); }
    trace("M-5 -3.600C-3 -5.600 3 -5.200 6 -2.600C10 -1.600 13.500 0.200 13 2.400C12.500 3.400 8 3 3 2.800C-2 4 -6 1 -5 -3.600Z", b); ovale(10.6, 1.0, 3.2, 2.1, l.c(0xf8dcb0)); rond(11.8, 0.2, 0.5, tache);
    ovale(1.6, -1.8, 1.6, 1.9, WHITE); rond(2.1, -1.6, 0.95, l.o(0x20202c)); rond(1.8, -2.1, 0.3, WHITE); ligne(0.0, -3.7, 3.4, -4.0, 0.9, tache); for i in 0..3 { ligne(0.6 + i as f32 * 1.1, -3.8, -0.2 + i as f32 * 1.2, -5.0, 0.4, tache); }
}
/// Au loin, quelqu'un répond : un petit vapeur, sa fumée, son pavillon qu'il abaisse et remonte.
fn bateau_poli(l: &Lumiere, t: f32, q: f32) {
    if q < 0.0 { return; } let x = 60.0 + q * 3.0; let y = HORIZON + 11.0; let salue = ((q * 1.4).sin() * 0.5 + 0.5) * lisse(q);
    avec(en(x, y + (t * 1.6).sin() * 0.4) * ech(1.5, 1.5), || { trace("M-15 -3L15 -3L11 3L-12 3Z", l.o(0x34507c)); rect(-15.0, -4.4, 30.0, 1.6, l.c(0xfff3de)); rect(-6.0, -9.0, 13.0, 4.8, l.c(0xfff3de)); for i in 0..3 { rond(-3.4 + i as f32 * 3.6, -6.8, 0.9, l.o(0x34507c)); } rect(1.0, -14.0, 3.6, 5.2, l.c(0xe8604c)); rect(1.0, -14.0, 3.6, 1.4, l.o(0x2a2436)); ligne(-11.0, -4.0, -11.0, -17.0, 0.6, l.o(0x59606e)); rect(-11.0, -16.6 + 8.0 * salue, 6.0, 3.8, l.c(0xf0b840)); });
    for i in 0..3 { let k = ((q - 0.3 - i as f32 * 0.7) / 1.8).clamp(0.0, 1.0); if k > 0.0 && k < 1.0 { rond(x + 4.0 - 10.0 * k, y - 23.0 - 26.0 * k, 2.4 + 6.0 * k, alpha(l.c(0xffffff), 0.8 * (1.0 - k))); } }
}
/// Tout près de nous. Elle mâche, elle nous regarde, elle bat des cils. Nous ne sommes pas une lampe.
fn girafe_de_face(l: &Lumiere, v: &Vue, t: f32, q: f32, k: f32) {
    let l = &l.pres(0.15); let c = milieu(v); let (b, o, tache, n) = (l.c(0xf0c484), l.o(0xd8a468), l.o(0xb0744c), l.o(0x2a2436)); let y = c.y + 12.0 - 260.0 * (1.0 - k) + (t * 1.7).sin() * 1.5; let x = c.x - 22.0;
    courbe(vec2(x + 86.0, v.y0 - 40.0), vec2(x + 60.0, y - 60.0), vec2(x + 6.0, y - 20.0), 84.0, 66.0, o); for (i, (dx, dy, r)) in [(58.0, -84.0, 13.0), (74.0, -116.0, 14.0), (38.0, -66.0, 10.0), (92.0, -86.0, 9.0)].into_iter().enumerate() { let _ = i; ovale(x + dx, y + dy, r, r * 0.8, tache); }
    avec(en(x, y) * rot(-0.06 + (t * 0.8).sin() * 0.03) * ech(1.06, 1.06), || {
        for d in [-1.0, 1.0] { avec(en(d * 40.0, -48.0) * rot(d * (0.18 + (t * 2.3 + d).sin().max(0.6) * 0.1 - 0.06)) * ech(d, 1.0), || { trace("M0 8C12 -12 38 -16 52 -6C44 10 20 20 0 18Z", b); trace("M8 9C18 -4 34 -8 44 -4C36 6 20 13 8 13Z", l.o(0xe8a890)); }); ruban(&[(vec2(d * 15.0, -66.0), 12.0), (vec2(d * 18.0, -96.0), 9.0)], b); ovale(d * 18.4, -101.0, 9.0, 8.4, l.o(0x6a4c40)); }
        trace("M-44 -40C-44 -74 44 -74 44 -40C44 -14 34 16 30 40C26 62 -26 62 -30 40C-34 16 -44 -14 -44 -40Z", b); trace("M20 -64C44 -58 44 -44 44 -40C44 -14 34 16 30 40C28 52 16 56 4 57C26 30 34 -20 20 -64Z", alpha(o, 0.55));
        for (x, y, rx, ry) in [(0.0, -48.0, 13.0, 9.0), (-14.0, -28.0, 6.0, 7.0), (13.0, -26.0, 6.0, 7.0), (0.0, -8.0, 7.0, 9.0), (-27.0, -58.0, 7.0, 5.0), (27.0, -58.0, 7.0, 5.0)] { ovale(x, y, rx, ry, tache); }
        // Le mufle mâche, de côté.
        let j = (t * 5.2).sin() * 5.0; ovale(j, 52.0, 25.0, 15.0, l.o(0xe4bc90)); ovale(j * 0.3, 40.0, 31.0, 21.0, l.c(0xf8dcb0)); for d in [-1.0, 1.0] { ovale(d * 13.0 + j * 0.3, 32.0, 4.0, 5.6, tache); } courbe(vec2(-17.0 + j * 0.5, 50.0), vec2(j, 57.0), vec2(18.0 + j * 0.5, 49.0), 2.0, 2.0, tache);
        let suit = if q < 1.2 { 0.0 } else { ((q - 1.2) * 1.6).sin() * 4.0 }; let clin = (q - 1.7).abs() < 0.1 || (q - 2.05).abs() < 0.08;
        for d in [-1.0, 1.0] { let (ex, ey) = (d * 35.0, -26.0); if clin { courbe(vec2(ex - 12.0, ey), vec2(ex, ey + 8.0), vec2(ex + 12.0, ey), 3.0, 3.0, n); } else { ovale(ex, ey, 13.6, 14.6, o); ovale(ex, ey, 12.4, 13.4, n); ovale(ex + suit * 0.6 - d * 2.0, ey + 1.0, 9.0, 10.4, l.o(0x7a4a30)); ovale(ex + suit * 0.8 - d * 2.0, ey + 1.0, 5.6, 7.6, n); rond(ex - 4.0 + suit * 0.4, ey - 5.0, 3.4, WHITE); rond(ex + 4.0 + suit * 0.4, ey + 5.0, 1.5, alpha(WHITE, 0.7)); }
            for i in 0..5 { let a = -1.57 + d * (0.1 + i as f32 * 0.24); let u = Vec2::from_angle(a); let y0 = if clin { 4.0 } else { 0.0 }; courbe(vec2(ex, ey + y0) + u * 13.0, vec2(ex, ey + y0) + u * 18.0, vec2(ex + d * 2.6, ey + y0 - 1.0) + u * 21.0, 1.8, 0.5, n); } }
    });
}

// ------------------------------------------------------------------ Le monde entier répond
const RECOUVRE: f32 = 7.0;
/// Le haut du tas à cet endroit. `k` : de rien à tout.
fn tas(x: f32, k: f32) -> f32 {
    let b = |c: f32, w: f32, h: f32, d: f32| h * lisse((k - d) / (1.0 - d)) * (-((x - c) / w).powi(2)).exp();
    207.0 - b(162.0, 46.0, 66.0, 0.0).max(b(134.0, 44.0, 74.0, 0.18)).max(b(236.0, 60.0, 84.0, 0.1)).max(b(302.0, 40.0, 156.0, 0.3)).max(b(330.0, 34.0, 70.0, 0.05)) - 2.0
}
fn montagne(m: &Monde, l: &Lumiere, v: &Vue, q: f32) {
    let t = m.t; let fond = m.gag(Gag::Avalanche2).map_or(0.0, |r| (r / 2.6).min(1.0)); let k = (q / RECOUVRE).min(1.0);
    // Le ciel noir d'avions.
    let monte = lisse((q - 0.4) / 4.0) * (1.0 - lisse((q - RECOUVRE - 0.6) / 2.0));
    for i in 0..26 { if hasard(i + 3) > monte { continue; } let w = v.x1 - v.x0 + 90.0; let y = 10.0 + (i % 6) as f32 * 13.0 + hasard(i) * 6.0; let x = v.x1 + 45.0 - (hasard(i * 3) * w + t * (88.0 + 30.0 * hasard(i + 40))).rem_euclid(w); petit_avion(l, x, y, 0.55 + 0.4 * hasard(i + 9), t + i as f32); }
    // La pluie de verre.
    if q < RECOUVRE + 0.4 { for i in 0..(110.0 * lisse(q / 3.0)) as i32 { let u = (t * 1.15 + hasard(i)).fract(); let g = (t * 1.15 + hasard(i)) as i32 * 31 + i; let x = 96.0 + hasard(g) * 280.0; let bas = tas(x, k); let y = -14.0 + (bas + 14.0) * u; avec(en(x, y) * rot(u * 9.0 + i as f32), || verre(l, i, 0.0)); if u > 0.93 { eclat(x, bas, 3.0, alpha(WHITE, 0.8)); } } }
    if q < 0.3 { return; }
    // Le tas, éclairé par la lampe qui est dessous. À la fin, il coule vers la mer.
    let allume = m.eclaire(); let lampe = vec2(PHARE_X, GALERIE_Y - 8.0); let cache = lisse((k - 0.7) / 0.3) * (1.0 - fond); let glisse = |p: Vec2, i: i32| { let u = (fond * 1.5 - hasard(i) * 0.5).clamp(0.0, 1.0); let cote = if p.x < 296.0 { -1.0 } else { 1.0 }; p + vec2(cote * u * u * (90.0 + 130.0 * hasard(i + 7)), u * u * (70.0 + (234.0 - p.y).max(0.0) * 0.9)) };
    if fond < 1.0 {
        let dos = lisse(fond * 1.7); let pts: Vec<Vec2> = (0..=64).map(|i| { let x = 96.0 + i as f32 * 4.4; vec2(x, tas(x, k) + (207.0 - tas(x, k)) * dos) }).chain([vec2(378.0, 211.0), vec2(96.0, 211.0)]).collect(); forme(&pts, P::V(60.0, l.c(0x6cb498), 210.0, l.o(0x4c8c80)));
        if allume && cache > 0.0 { lueur(lampe.x, lampe.y + 20.0, 120.0, 110.0, hex(0xffe890), 0.95 * cache); lueur(lampe.x, lampe.y, 44.0, 44.0, hex(0xfffbe0), cache); }
    }
    let n = 26; for j in 0..20 { for i in 0..n {
        let g = j * n + i; let p = vec2(98.0 + (i as f32 + 0.5 * (j % 2) as f32 + hasard(g) * 0.7) * 10.5, 210.0 - j as f32 * 8.4 - hasard(g + 900) * 5.0); if p.y < tas(p.x, k) + 1.0 { continue; }
        let p = glisse(p, g); if p.y > 246.0 { continue; } let feu = if allume { cache * (1.0 - (p.distance(lampe) / 120.0)).max(0.0) } else { 0.0 }; avec(en(p.x, p.y) * rot(hasard(g + 300) * 6.28 + fond * 5.0 * (hasard(g) - 0.5)) * ech(1.35, 1.35), || verre(l, g, feu));
    } }
    if allume && cache > 0.0 { for i in 0..14 { let a = hasard(i + 60) * 6.28; let r = 20.0 + hasard(i + 80) * 60.0; let s = (t * (1.0 + hasard(i)) * 2.0 + i as f32).sin(); let p = lampe + vec2(a.cos() * r, 20.0 + a.sin() * r); if s > 0.3 && p.y > tas(p.x, k) { eclat(p.x, p.y, 5.0 * s * cache, hex(0xfffbe0)); } } }
    // Il descend en luge, sur les bouteilles.
    if fond > 0.0 && m.heros.pose == Pose::Assis { for i in 0..16 { let k = i as f32 / 16.0; let p = vec2(m.heros.x, m.heros.y) + vec2(-16.0 + hasard(i) * 34.0 + 34.0 * k * k, 2.0 + hasard(i + 20) * 7.0 - 30.0 * k * k); avec(en(p.x, p.y) * rot(1.4 + hasard(i + 40) + t * 2.0 * k) * ech(1.35, 1.35), || verre(l, i, 0.3)); } }
    if (0.05..0.95).contains(&fond) { for i in 0..30 { let u = (t * 1.6 + hasard(i)).fract(); let x = if i % 4 == 0 { 372.0 } else { 92.0 } + (hasard(i + 9) - 0.5) * 60.0; ovale(x, 234.0 - (u * 3.1416).sin() * (14.0 + 26.0 * hasard(i + 5)), 1.8, 2.4, alpha(l.c(0xf0fbff), 1.0 - u)); } }
    // Une main sort tout en haut, puis la casquette, puis lui.
    let sort = q - RECOUVRE; if (0.6..2.9).contains(&sort) && fond == 0.0 {
        let (x, y) = (300.0, tas(300.0, k)); let u = lisse((sort - 0.6) / 0.3); let w = (t * 7.0).sin() * 0.18 * (1.0 - lisse((sort - 1.6) / 0.3)); let c = lisse((sort - 1.8) / 0.5);
        coupe(y + 4.0, || { if c > 0.0 { avec(en(x - 5.0, y + 24.0 - 28.0 * c) * ech(1.14, 1.14), || crate::heros::buste(m, &l.pres(0.4), Pose::Surprise, 1.0)); } avec(en(x + 8.0, y + 20.0) * rot(w), || { trait_(vec2(0.0, 6.0), vec2(0.0, -14.0 * u), 4.8, l.c(0xf4b83c)); rond(0.0, -17.0 * u, 2.8, l.c(0xf6c6a2)); for a in [-0.7, -0.2, 0.3, 0.8] { let d = Vec2::from_angle(a - 1.57); trait_(vec2(0.0, -17.0 * u), vec2(0.0, -17.0 * u) + d * 5.0, 1.4, l.c(0xf6c6a2)); } }); });
    }
}
/// Une bouteille couchée, en trois coups de pinceau. `feu` : la lampe brille à travers.
fn verre(l: &Lumiere, i: i32, feu: f32) {
    let c = [0x9ccfa8, 0x7cc0b0, 0xb8d890, 0x88b8c8][i as usize % 4]; let c = mix(l.c(c), hex(0xfff0a0), feu * 0.85);
    poly(&[vec2(-2.0, -1.0), vec2(-0.9, -2.2), vec2(-0.8, -4.8), vec2(0.8, -4.8), vec2(0.9, -2.2), vec2(2.0, -1.0), vec2(2.0, 4.0), vec2(-2.0, 4.0)], c); rect(-0.7, -5.8, 1.4, 1.2, l.c(0xc89660)); rect(-0.9, -0.4, 1.9, 3.6, mix(l.c(0xfff6e4), hex(0xfffbe0), feu)); rect(-1.7, -0.6, 0.5, 4.0, alpha(WHITE, 0.55));
}
fn petit_avion(l: &Lumiere, x: f32, y: f32, e: f32, t: f32) {
    avec(en(x, y + (t * 2.0).sin()) * ech(-e, e), || { trace("M-24 -2L-29 -11L-23.500 -11L-17 -3Z", l.o(0xc89a3c)); trace("M-26 -3C-14 -6 2 -8 12 -6.500C17 -5.500 19.500 -3 19.500 0C19.500 3.500 15 5.500 8 5.500C-4 5.500 -18 2 -26 -1Z", l.o(0xb84c40)); arrondi(-6.0, -15.0, 21.0, 2.8, 1.2, l.o(0xd8a840)); arrondi(-6.0, 2.6, 21.0, 2.8, 1.2, l.o(0xc09030)); ovale(20.6, -0.6, 1.4, 11.0, alpha(l.c(0xffffff), 0.35)); });
}
/// La lettre en grand : sa propre casquette dessinée dessus, et une flèche qui fait demi-tour.
fn retournee(l: &Lumiere, v: &Vue, q: f32) {
    let k = crate::gags::passage(q, 3.6); let l = &l.pres(0.3); let x = (milieu(v).x - 96.0).max(v.x0 + 74.0);
    avec(en(x, v.y0 + 84.0 + 20.0 * (1.0 - k)) * rot(-0.06) * ech(k, k), || {
        arrondi(-61.0, -39.0, 126.0, 84.0, 3.0, alpha(BLACK, 0.18)); arrondi(-64.0, -42.0, 126.0, 84.0, 3.0, l.c(0xfff8ea)); for (i, x) in (0..16).map(|i| (i, -62.0 + i as f32 * 8.0)) { for y in [-42.0, 37.6] { poly(&[vec2(x, y), vec2(x + 4.6, y), vec2(x + 2.6, y + 4.4), vec2(x - 2.0, y + 4.4)], l.c(if i % 2 == 0 { 0xe8604c } else { 0x5c8cc0 })); } }
        rect(34.0, -31.0, 20.0, 24.0, l.c(0xb8dcec)); avec(en(44.0, -15.0) * ech(0.13, 0.13), || { trace("M-15 50L-9 -60L9 -60L15 50Z", l.c(0xe0705c)); rect(-13.0, -20.0, 26.0, 20.0, l.c(0xfff3de)); trace("M-13 -62L0 -84L13 -62Z", l.c(0x34507c)); });
        // Lui, tout craché, de sa propre main.
        let e = hex(0x34507c); avec(en(-22.0, 2.0) * ech(1.5, 1.5), || { let tour: Vec<(Vec2, f32)> = (0..=20).map(|i| { let a = i as f32 * 0.3142; (vec2(a.cos() * 11.0, 4.0 + a.sin() * 12.0), 0.9) }).collect(); ruban(&tour, e); trace("M-12.500 -3.500C-15 -14 15 -14 12.500 -3.500C6 -6.500 -6 -6.500 -12.500 -3.500Z", e); for x in [-4.0, 4.0] { rond(x, 1.6, 1.1, e); } trace("M0 7C4 4 9 6 11 10C7 9 3 9.500 0 9C-3 9.500 -7 9 -11 10C-9 6 -4 4 0 7Z", e); });
        // Retour à l'envoyeur.
        let r = lisse((q - 0.9) / 0.14); if r > 0.0 { let g = 1.8 - 0.8 * r; avec(en(36.0, 18.0) * rot(-0.16) * ech(g, g), || { let c = alpha(hex(0xd8342c), 0.9 * r); let f: Vec<(Vec2, f32)> = (0..=16).map(|i| { let a = -1.57 + i as f32 / 16.0 * 3.14; (vec2(4.0 + a.cos() * 9.0, a.sin() * 9.0), 4.0) }).chain([(vec2(-9.0, 9.0), 4.0)]).collect(); ruban(&[(vec2(-13.0, -9.0), 4.0), (vec2(4.0, -9.0), 4.0)], c); ruban(&f, c); poly(&[vec2(-9.0, 1.4), vec2(-9.0, 16.6), vec2(-19.0, 9.0)], c); }); }
    });
}
