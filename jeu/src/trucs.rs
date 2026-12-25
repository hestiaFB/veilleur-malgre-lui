//! Les accessoires : tout petits rôles, dessinés autour de (0, 0). Debout, ils sont posés sur y = 0 ; en main, c'est là qu'on les tient.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

const LAITON: u32 = 0xe8b850;
const ACIER: u32 = 0xb4bcc8;
const BOIS: u32 = 0xb8825a;

/// Un accessoire qui joue tout seul, posé ou en vol.
pub fn objet(m: &Monde, l: &Lumiere, k: Truc, a: &Acteur) {
    let t = m.t; let marche = !a.arrive(); let f = if a.gauche { -1.0 } else { 1.0 };
    let tourne = marche && matches!(k, Truc::Manivelle | Truc::Tartine | Truc::Pain | Truc::Morceau(_) | Truc::PieceRadio | Truc::Botte | Truc::Bouteille | Truc::Poisson | Truc::Casquette | Truc::CasquetteRouge | Truc::Page | Truc::Peigne | Truc::Marteau | Truc::Enveloppe);
    let pose = !marche && a.y > 190.0 && a.y < 216.0;
    if pose && !matches!(k, Truc::Page | Truc::Bouton) { ovale(a.x, a.y + 0.8, 5.0, 0.9, alpha(l.o(0x4c5040), 0.35)); }
    if k == Truc::Passager { let nage = a.y > 212.0; avec(en(a.x, a.y + if nage { (t * 2.2).sin() } else { 0.0 }) * ech(f, 1.0), || passager(l, t, nage, marche)); if nage { crate::visiteurs::ecume(m, l, a.x, a.y + 1.0, 22.0); } return; }
    if k == Truc::Touriste { let nage = a.y > 214.0; avec(en(a.x, a.y + if nage { (t * 2.2).sin() } else { 0.0 }) * ech(f, 1.0), || crate::visites::touriste(l, t, nage, marche, m.gag(Gag::ValiseOuverte).is_some())); if nage { crate::visiteurs::ecume(m, l, a.x, a.y + 1.0, 22.0); } else if m.gag(Gag::ValiseOuverte).is_none() { avec(en(a.x + 5.0 * f, a.y - 3.0), || crate::visiteurs::valise(l)); } return; }
    // La bûche est plus lourde que la hache : elle passe dessous en tombant, et le manche reste en l'air.
    let bascule = if k == Truc::HacheCoincee { let q = lisse(a.age / 0.3); en(0.0, -20.0 * q) * rot(3.1416 * q) } else { Affine2::IDENTITY };
    avec(en(a.x, a.y) * bascule * rot(if tourne { t * 8.0 } else { 0.0 }) * ech(f, 1.0), || if k == Truc::Facture { facture(l, 20.0 + (a.x - 166.0).max(0.0)) } else { dessin(m, l, k, a.age) });
}

/// Un bout de papier, avec ses lignes.
fn papier(l: &Lumiere, w: f32, h: f32, n: usize) { rect(-w / 2.0, -h, w, h, l.c(0xfffaec)); rect(-w / 2.0, -0.7, w, 0.7, l.o(0xd8d0bc)); for i in 0..n { let y = -h + 1.6 + i as f32 * (h - 2.4) / n as f32; ligne(-w * 0.36, y, w * (0.36 - 0.14 * (i % 3) as f32), y, 0.4, l.o(0x7c86a0)); } }

/// Longue comme l'appel : elle se déroule derrière elle.
fn facture(l: &Lumiere, long: f32) { let v: Vec<(Vec2, f32)> = (0..=60).map(|i| { let s = long * i as f32 / 60.0; let p = if s < 20.0 { vec2(0.0, s - 22.0) } else { vec2(-(s - 20.0), -1.6 + (s * 0.35).sin() * 1.2) }; (p, 7.0 * if s < 20.0 { 1.0 } else { 0.42 }) }).collect(); ruban(&v, l.c(0xfffaec)); for (i, (p, e)) in v.iter().enumerate() { if i % 2 == 0 && i > 0 { if p.y < -3.0 { ligne(p.x - 2.4, p.y, p.x + 1.0 + (i % 4) as f32 * 0.5, p.y, 0.5, l.o(0x7c86a0)); } else { ligne(p.x, p.y - e * 0.3, p.x, p.y + e * 0.3, 0.5, l.o(0x7c86a0)); } } } }

pub fn dessin(m: &Monde, l: &Lumiere, k: Truc, age: f32) {
    let t = m.t; let bois = l.c(BOIS);
    match k {
        Truc::Passager => {}
        Truc::PartPizza => avec(en(3.0, -2.0) * ech(0.8, 0.8), || crate::visiteurs::part_pizza(l)),
        Truc::Chiffon => { let b = (t * 4.0).sin() * 0.6; forme(&[vec2(-1.0, -1.0), vec2(4.6, 0.0), vec2(5.0, 6.0 + b), vec2(1.0, 7.6), vec2(-3.4, 6.0 - b)], l.c(0xffd860)); courbe(vec2(0.0, 1.0), vec2(2.0, 3.6), vec2(1.0, 6.4), 0.5, 0.4, l.o(0xd8a838)); }
        Truc::Crayon | Truc::Plume => { trait_(vec2(-3.2, 0.0), vec2(3.0, 0.0), 1.5, l.c(0xf0b848)); trace("M3 -0.800L5 0L3 0.800Z", l.o(0x3a3448)); rect(-4.4, -0.8, 1.4, 1.6, l.c(0xe8708c)); }
        Truc::Manivelle => { trait_(vec2(0.0, 0.0), vec2(0.0, -7.0), 1.3, l.o(0x59606e)); trait_(vec2(0.0, -7.0), vec2(5.0, -7.0), 1.3, l.o(0x59606e)); arrondi(-1.4, -0.6, 2.8, 4.0, 1.0, l.c(0xd8584c)); rond(5.4, -7.0, 1.5, l.o(0x7a8698)); }
        // La bûche est venue avec la hache.
        Truc::HacheCoincee => { trait_(vec2(0.0, 0.0), vec2(0.0, -13.0), 1.4, bois); avec(en(0.0, -15.0) * rot(1.5708), || { arrondi(-5.0, -5.0, 10.0, 10.0, 1.4, l.o(0x8a5c40)); ovale(5.0, 0.0, 1.7, 5.0, l.c(0xe0b888)); ovale(5.0, 0.0, 0.8, 2.7, l.o(0xc89868)); }); trace("M-2 -11.600L2 -11.600L2.800 -9L-2.800 -9Z", l.c(ACIER)); }
        Truc::Beret => { ovale(0.6, -1.4, 7.4, 2.0, l.o(0xd89a4c)); ovale(0.2, -2.2, 7.0, 2.1, l.c(0xf4cc78)); ovale(-1.8, -2.6, 2.4, 0.7, l.c(0xe0a858)); ovale(2.8, -2.0, 1.4, 0.5, l.c(0xe0a858)); trait_(vec2(0.2, -4.0), vec2(0.8, -5.6), 0.8, l.o(0xd89a4c)); }
        Truc::Etoile => { lueur(0.0, 0.0, 12.0, 12.0, hex(0xffe48a), 0.8); eclat(0.0, 0.0, 6.0 + (t * 6.0).sin() * 0.8, hex(0xfff6c0)); rond(0.0, 0.0, 1.8, hex(0xfffce8)); }
        Truc::Haltere => { ligne(-13.0, 0.0, 13.0, 0.0, 1.3, bois); for d in [-13.0, 13.0] { rond(d, 0.0, 4.2, l.o(0x6a6478)); rond(d - 0.6, -0.6, 3.6, l.c(0x9a94a8)); rond(d - 1.6, -1.6, 0.9, alpha(l.c(0xffffff), 0.6)); } }
        Truc::Marguerite => { ligne(0.0, 0.0, 0.0, -6.0, 0.6, l.c(0x6ca060)); for i in 0..6 { let u = Vec2::from_angle(i as f32 * 1.047) * 1.6; rond(u.x, -7.0 + u.y, 1.0, l.c(0xffffff)); } rond(0.0, -7.0, 0.9, l.c(0xffd050)); }
        Truc::Parapluie => { ligne(0.0, 1.0, 0.0, -21.0, 0.8, l.o(0x59606e)); courbe(vec2(0.0, 1.0), vec2(0.4, 4.4), vec2(2.4, 2.2), 0.9, 0.9, bois); avec(en(0.0, -21.0), || crate::visiteurs::toile(l, false)); }
        Truc::Savon => { arrondi(-3.0, -2.6, 6.0, 3.0, 1.3, l.c(0xf7a8c0)); ovale(-0.8, -2.0, 1.4, 0.5, l.c(0xffe0ea)); for i in 0..5 { let q = (t * 0.9 + i as f32 / 5.0).fract(); rond(-3.0 + hasard(i) * 6.0, -3.0 - q * 8.0, 1.4 * (1.0 - q * 0.4), alpha(l.c(0xf0faff), 0.8 * (1.0 - q))); } }
        // Il est dedans.
        Truc::Tonneau => { trace("M-8 -18C-10 -12 -10 -6 -8 0L8 0C10 -6 10 -12 8 -18Z", l.c(0xb07850)); trace("M3 -18C5 -12 5 -6 3 0L8 0C10 -6 10 -12 8 -18Z", l.o(0x96623f)); for x in [-4.6, -1.0, 2.6] { courbe(vec2(x, -17.6), vec2(x * 1.25, -9.0), vec2(x, -0.2), 0.4, 0.4, l.o(0x7c5038)); } for y in [-14.4, -4.0] { arrondi(-9.4, y, 18.8, 1.7, 0.6, l.o(0x59606e)); } ovale(0.0, -18.0, 8.0, 1.8, l.o(0x5c3c30)); }
        Truc::Chaussette => { trace("M-2 -7L2 -7L2 -1.500C3 -0.500 5.500 -1 5.500 1C5.500 2.600 3 2.600 0 2.200C-2.500 1.800 -2.200 -2 -2 -7Z", l.c(0xe8604c)); for y in [-5.6, -3.0] { rect(-2.0, y, 4.0, 1.1, l.c(0xfff3de)); } }
        // Raide comme une planche, avec ses deux jambes et rien dedans.
        Truc::PantalonGele => { let c = mix(l.c(0x4a6690), l.c(0xbfe4f8), 0.45); let o = mix(l.o(0x4a6690), l.o(0x9cc8e0), 0.4); poly(&[vec2(-4.6, -18.0), vec2(4.6, -18.0), vec2(5.4, 0.0), vec2(1.2, 0.0), vec2(0.0, -11.0), vec2(-1.2, 0.0), vec2(-5.4, 0.0)], c); poly(&[vec2(1.8, -18.0), vec2(4.6, -18.0), vec2(5.4, 0.0), vec2(3.0, 0.0)], o); rect(-4.8, -19.0, 9.6, 1.8, l.o(0x8a5c40)); for (x, h) in [(-4.4, 3.0), (-2.6, 4.4), (2.2, 3.6), (4.4, 5.0)] { poly(&[vec2(x - 0.7, -1.0), vec2(x + 0.7, -1.0), vec2(x, h - 1.0)], alpha(l.c(0xe4f6ff), 0.9)); } for (x, y) in [(-2.0, -14.0), (2.6, -7.0)] { eclat(x, y, 1.8 + (t * 3.0 + x).sin() * 0.6, l.c(0xffffff)); } }
        Truc::Chaise => { for x in [-4.0, 4.0] { ligne(x, -7.0, x * 1.1, 0.0, 1.0, l.o(0x8a5c40)); } arrondi(-5.4, -8.0, 10.8, 1.9, 0.6, l.c(0xc8925c)); ligne(-4.6, -8.0, -6.0, -18.0, 1.2, bois); arrondi(-7.0, -18.6, 2.6, 7.0, 0.8, l.c(0xc8925c)); }
        Truc::Serviette => { arrondi(-3.0, -1.0, 6.0, 10.0, 0.6, l.c(0xfff8ec)); for y in [1.6, 6.0] { rect(-3.0, y, 6.0, 1.3, l.c(0x58a8c8)); } }
        Truc::Pancarte(n) => pancarte(l, n, t),
        Truc::Billet => { avec(rot(-0.1), || { arrondi(-4.0, -5.0, 8.0, 4.4, 0.3, l.c(0x9cc890)); rond(0.0, -2.8, 1.3, l.c(0xd8ecc8)); rect(-3.4, -4.4, 1.2, 0.8, l.o(0x5c8858)); rect(2.2, -1.8, 1.2, 0.8, l.o(0x5c8858)); }); }
        Truc::Notice => { papier(l, 9.0, 11.0, 3); trace("M-1.600 -7.400L1.600 -7.400L1 -4.400C1 -3.800 -1 -3.800 -1 -4.400Z", l.c(0xd8584c)); ligne(0.0, -4.0, 0.0, -2.4, 0.5, l.c(0xd8584c)); ligne(-1.4, -2.2, 1.4, -2.2, 0.6, l.c(0xd8584c)); ligne(0.4, -7.2, -0.6, -5.4, 0.35, l.c(0xfffaec)); }
        Truc::Enveloppe | Truc::Lettre => { arrondi(-4.6, -6.0, 9.2, 6.0, 0.3, l.c(0xfff6e0)); trait_(vec2(-4.4, -5.8), vec2(0.0, -2.4), 0.5, l.o(0xc0b090)); trait_(vec2(4.4, -5.8), vec2(0.0, -2.4), 0.5, l.o(0xc0b090)); rond(0.0, -2.4, 0.9, l.c(0xd8584c)); }
        // Elle n'en finit pas de se dérouler.
        Truc::Facture => facture(l, 6.0 + 150.0 * lisse(age / 3.4)),
        Truc::Constat => { papier(l, 10.0, 12.0, 0); ovale(0.4, -8.4, 2.6, 0.9, l.c(0xb4bcc8)); ovale(0.4, -9.1, 1.2, 0.9, l.c(0x8ce0b0)); trace("M-3 -2L-1.400 -6L-0.400 -6L0.600 -2Z", l.c(0xe0705c)); eclat(1.8, -6.0, 2.0, l.c(0xf79a3c)); ligne(1.0, -1.8, 4.0, -1.8, 0.4, l.o(0x7c86a0)); }
        Truc::Mouchoir => { let b = (t * 3.0).sin() * 0.5; forme(&[vec2(0.0, 0.0), vec2(-4.4, 2.0 + b), vec2(-3.4, 8.0), vec2(0.0, 6.6 - b), vec2(3.6, 8.4), vec2(4.6, 2.2 - b)], l.c(0xffffff)); for (x, y) in [(-2.0, 3.0), (1.6, 4.4), (0.0, 1.8)] { rond(x, y, 0.6, l.c(0x7ab0e0)); } }
        Truc::Tasse => { ovale(2.8, -2.6, 1.6, 1.6, l.o(0xd05c50)); ovale(2.8, -2.6, 0.8, 0.8, l.c(0xfff3de)); arrondi(-2.4, -5.0, 4.8, 5.0, 0.8, l.c(0xea6a5a)); ovale(0.0, -4.9, 2.3, 0.7, l.o(0x5c3830)); for i in 0..2 { let k = (t * 0.6 + i as f32 * 0.5).fract(); courbe(vec2(-0.6 + i as f32, -5.6 - k * 4.0), vec2(1.0, -7.6 - k * 4.0), vec2(0.0, -9.4 - k * 4.0), 0.7, 0.3, alpha(l.c(0xffffff), 0.7 * (1.0 - k))); } }
        Truc::Cocktail => { trace("M-3.600 -8L3.600 -8L0 -3.600Z", alpha(l.c(0xf79a6c), 0.95)); ligne(0.0, -3.8, 0.0, 0.0, 0.5, l.c(0xe8f4f8)); ligne(-1.8, 0.0, 1.8, 0.0, 0.7, l.c(0xe8f4f8)); ligne(1.0, -7.0, 3.6, -12.0, 0.4, l.c(0xd8584c)); trace("M0.800 -12L6 -13L3.800 -10.400Z", l.c(0xf47ca0)); }
        Truc::Soupe => { arrondi(-7.0, -1.6, 14.0, 2.0, 0.4, l.c(0xe8d0a4)); trace("M-7 -1.600L7 -1.600L9 -6L-5 -6Z", l.o(0xd8bc8c)); ovale(0.0, -1.8, 6.0, 0.8, l.c(0xf4b440)); for i in 0..3 { let q = (t * 1.4 + i as f32 / 3.0).fract(); ovale(-4.0 + i as f32 * 4.0, 0.6 + q * q * 9.0, 0.8, 1.6, l.c(0xf4b440)); } }
        Truc::ToitPhare => crate::ballon::chapeau(m, l, age),
        Truc::ToitMoulin => toit_de_moulin(l, t),
        Truc::PetitColis => { rect(-2.6, -4.4, 5.2, 4.4, l.c(0xdcb27a)); rect(-0.5, -4.4, 1.0, 4.4, l.c(0xf0ca90)); }
        Truc::PansementGeant => { avec(rot(-0.5), || { arrondi(-11.0, -3.4, 22.0, 6.8, 3.0, l.c(0xf4d0a8)); rect(-3.6, -3.0, 7.2, 6.0, l.c(0xfff0dc)); for (x, y) in [(-7.6, -1.2), (-7.6, 1.2), (7.6, -1.2), (7.6, 1.2), (-5.6, 0.0), (5.6, 0.0)] { rond(x, y, 0.4, l.o(0xd0a880)); } }); }
        Truc::Pain => { ovale(0.0, -1.6, 3.6, 1.7, l.c(0xe0a458)); for x in [-1.6, 0.0, 1.6] { ligne(x - 0.5, -2.6, x + 0.5, -1.4, 0.4, l.c(0xf8dca0)); } }
        Truc::Carotte => { trace("M-5 0C-4 -2.200 0 -2.400 5 0C0 2.400 -4 2.200 -5 0Z", l.c(0xf7863c)); for a in [-0.5, 0.0, 0.5] { avec(en(-4.6, 0.0) * rot(a), || ovale(-2.2, 0.0, 2.4, 0.7, l.c(0x78b060))); } for x in [-2.0, 0.6] { ligne(x, -1.4, x + 0.3, -0.4, 0.3, l.o(0xd06a2c)); } }
        Truc::Ebrechee => crate::cuisine::assiette(l, false, t), Truc::Porcelaine => crate::cuisine::assiette(l, true, t),
        Truc::Poele => crate::jeux::poele(l, crate::jeux::tete_nue(m)),
        Truc::ChapeauPaille => trace_chapeau(l, 0.4), Truc::Touriste => {} Truc::CasquetteCaneton => crate::visites::casquette_caneton(l, t),
        Truc::PetitGateau => { arrondi(-4.4, -4.6, 8.8, 4.8, 0.9, l.c(0xe8b070)); arrondi(-4.4, -5.6, 8.8, 2.4, 1.1, l.c(0xffe4ec)); for i in 0..4 { rond(-3.4 + i as f32 * 2.2, -3.4 + (i % 2) as f32 * 0.6, 0.95, l.c(0xffe4ec)); } rect(-4.4, -2.0, 8.8, 0.6, l.c(0xd8584c)); rect(-0.5, -9.4, 1.0, 4.0, l.c(0x8cc8e0)); let b = (t * 11.0).sin() * 0.3; lueur(0.0, -11.0, 16.0, 16.0, hex(0xffc860), 0.3 + 0.4 * l.nuit); avec(en(b * 0.3, -9.6), || trace("M0 -4C1.500 -2.100 1.400 0 0 0.200C-1.400 0 -1.500 -2.100 0 -4Z", hex(0xffb040))); }
        Truc::Crepe => { let b = (t * 11.0).sin() * 0.5; forme(&[vec2(-1.6, -1.0), vec2(2.0, -1.2), vec2(3.4 + b, 4.0), vec2(1.4, 7.6 - b), vec2(-1.8, 6.6 + b), vec2(-3.2 - b, 3.0)], l.c(0xf4cc78)); for (x, y) in [(-1.0, 2.0), (1.2, 4.2), (0.0, 5.6)] { ovale(x, y, 0.9, 0.6, l.c(0xdca050)); } }
        Truc::PetiteTortue => { let b = (t * 9.0).sin(); for x in [-4.0, 3.6] { ovale(x, -0.6, 1.7, 1.2, l.o(0x6c9c58)); } trace("M4 -3C6 -7 10 -7 10 -4.400C10 -2 6 -1.600 4 -1.600Z", l.c(0x8cbc70)); rond(8.4, -4.9 + b * 0.1, 0.6, l.o(0x2a2436)); trace("M-7 -1.400C-7 -8.600 6 -8.600 6 -1.400Z", l.c(0xb0885c)); trace("M0 -6.800C4 -6.600 6 -4.400 6 -1.400L1 -1.400Z", l.o(0x94704a)); for (x, y) in [(-3.4, -4.0), (0.0, -5.2), (3.0, -3.6)] { ovale(x, y, 1.3, 1.0, l.o(0x7c5c40)); } }
        Truc::Periscope => {}
        Truc::Tartine => { arrondi(-3.6, -1.0, 7.2, 2.0, 0.8, l.c(0xe0b070)); arrondi(-3.4, -1.7, 6.8, 1.2, 0.6, l.c(0xc83c50)); }
        Truc::Assiette => { ovale(0.0, 0.0, 6.4, 1.5, l.o(0xc8d0dc)); ovale(0.0, -0.5, 6.4, 1.4, l.c(0xffffff)); ovale(0.0, -0.5, 4.0, 0.8, l.c(0xe4ecf4)); }
        Truc::GlaconPoisson => { avec(ech(0.8, 0.8), || crate::visiteurs::poisson(l)); arrondi(-8.0, -5.4, 16.4, 10.8, 1.6, alpha(l.c(0xbfe8fc), 0.55)); ligne(-6.0, -3.8, -6.0, 1.0, 0.9, alpha(l.c(0xffffff), 0.9)); ligne(-4.0, -4.2, -1.4, -4.2, 0.6, alpha(l.c(0xffffff), 0.8)); }
        Truc::LigneGelee => { ligne(-4.0, 1.0, 17.0, -13.0, 1.2, bois); ligne(17.0, -13.0, 40.0, -11.0, 1.2, l.c(0xd4f0fc)); for i in 0..8 { let x = 18.6 + i as f32 * 2.8; let h = 3.4 + (i % 3) as f32 * 1.4; poly(&[vec2(x - 0.8, -12.8), vec2(x + 0.8, -12.8), vec2(x, -12.6 + h)], alpha(l.c(0xe4f6ff), 0.95)); } }
        Truc::TenteVole => tente(m, l),
        Truc::TenteRoulee => crate::guet::roulee(l),
        // La corde entière est partie, avec ses deux piquets.
        Truc::CordeLinge => { let p = |x: f32| vec2(x, -20.0 + (t * 6.0 + x * 0.12).sin() * 3.0); for x in [-24.0, 24.0] { let q = p(x); trait_(q, q + vec2(x.signum() * 2.0, 24.0), 1.5, bois); } let v: Vec<(Vec2, f32)> = (0..=12).map(|i| (p(-24.0 + i as f32 * 4.0), 0.5)).collect(); ruban(&v, l.c(0xe8d8b8)); for (i, x) in [-16.0, -4.0, 9.0].into_iter().enumerate() { let q = p(x); avec(en(q.x, q.y) * rot(0.3 + (t * 7.0 + x).sin() * 0.2), || match i { 0 => trace("M-3.500 0L3.500 0L3.500 9L0.800 9L0 3L-0.800 9L-3.500 9Z", l.c(0x5c88b8)), 1 => trace("M-3 0L3 0L5.600 2L4.600 4L3 3.200L3 9L-3 9L-3 3.200L-4.600 4L-5.600 2Z", l.c(0xfff3de)), _ => { arrondi(-3.4, 0.0, 6.8, 5.4, 0.6, l.c(0xf7b0c0)); } }); } }
        Truc::PieceRadio => { rond(0.0, 0.0, 2.6, l.o(0x59606e)); rond(-0.2, -0.2, 2.1, l.c(0xf0c860)); rond(0.0, 0.0, 0.7, l.o(0x59606e)); }
        // Rangées comme dans la boîte, le premier jour.
        Truc::Pieces => { for (i, x) in [-10.0, -5.0, 0.0, 5.0, 10.0].into_iter().enumerate() { let y = (-(age * 3.0 - i as f32 * 0.25).clamp(0.0, 1.0) * 3.1416).sin() * 6.0; avec(en(x, y), || match i { 0 => { arrondi(-1.8, -5.0, 3.6, 5.0, 0.6, l.c(0xb8704c)); } 1 => { rond(0.0, -2.2, 2.2, l.c(0xd8c8a0)); rond(0.0, -2.2, 0.7, l.o(0x59606e)); } 2 => { arrondi(-1.1, -4.6, 2.2, 4.6, 1.0, alpha(l.c(0xd4ecf8), 0.9)); ligne(0.0, -0.4, 0.0, -2.6, 0.5, l.o(0x8a6448)); } 3 => { rond(0.0, -1.6, 1.6, l.c(0xf0c860)); } _ => { ligne(0.0, 0.0, 0.0, -9.0, 0.7, bois); ligne(-1.4, -9.0, 1.4, -9.0, 0.5, l.c(ACIER)); } }); } }
        Truc::Talkie => { ligne(1.0, -3.0, 1.6, -8.0, 0.5, l.o(0x59606e)); arrondi(-1.6, -3.4, 3.4, 6.4, 0.6, l.c(0xf0b83c)); arrondi(-1.0, -2.6, 2.2, 1.8, 0.3, l.o(0x59606e)); }
        Truc::Botte => crate::visiteurs::botte(l),
        Truc::Poisson => crate::visiteurs::poisson(l),
        Truc::Casquette => avec(en(0.0, 3.0), || crate::heros::coiffe_du_jour(m, l)),
        Truc::CasquetteRouge => avec(en(0.0, 3.0), || casquette_rouge(l)),
        Truc::Couronne => { trace("M-4 0L-5 -5L-2.200 -2.600L0 -6L2.200 -2.600L5 -5L4 0Z", l.c(0xffd23c)); for x in [-2.0, 0.0, 2.0] { rond(x, -1.0, 0.5, l.c(0xe85a68)); } }
        Truc::Allumette => { trait_(vec2(0.0, 0.0), vec2(1.6, -5.0), 0.8, l.c(0xf0d8a8)); lueur(1.8, -7.0, 30.0, 30.0, hex(0xffc860), 0.75 + 0.1 * (t * 13.0).sin()); avec(en(1.8, -5.0), || { trace("M0 -5C1.800 -2.600 1.700 0 0 0.300C-1.700 0 -1.800 -2.600 0 -5Z", hex(0xffb040)); ovale(0.0, -1.0, 0.7, 1.2, hex(0xfff4b0)); }); }
        // Le bouton rouge. Il ne faut pas.
        Truc::Bouton => { arrondi(-5.0, -7.0, 10.0, 7.4, 1.0, l.c(0xf4c840)); for i in 0..3 { let x = -4.6 + i as f32 * 3.4; poly(&[vec2(x, 0.0), vec2(x + 1.6, 0.0), vec2(x + 3.0, -1.8), vec2(x + 1.4, -1.8)], l.o(0x3a3448)); } let q = m.heros.pose == Pose::Interrupteur && m.depuis > 0.3; let e = 0.5 + 0.5 * (t * 6.0).sin(); lueur(0.0, -8.0, 11.0, 11.0, hex(0xff5040), 0.45 * e); ovale(0.0, -7.0, 3.4, 1.2, l.o(0x59606e)); arrondi(-2.8, if q { -8.0 } else { -10.0 }, 5.6, if q { 1.6 } else { 3.6 }, 1.4, mix(l.c(0xe83c30), hex(0xff6a50), 0.6 * e)); }
        Truc::Clou => { ligne(0.0, 0.0, 0.0, -8.0, 1.1, l.c(ACIER)); arrondi(-1.8, -9.0, 3.6, 1.4, 0.5, l.c(0xd8dee8)); }
        Truc::Marteau => { trait_(vec2(0.0, 0.0), vec2(3.0, -6.0), 1.2, bois); avec(en(3.2, -6.4) * rot(0.46), || arrondi(-3.4, -1.7, 6.8, 3.4, 0.8, l.c(ACIER))); }
        // Une demi-moustache gelée. Le gâteau en plein vol. Le même, sur le crabe, ravi.
        Truc::Morceau(4) => { trace("M-4 1C-3 -2 0 -2.400 3.400 -1.200L2.600 1C0.400 0.200 -2 1.600 -4 1Z", l.c(0xb49c94)); eclat(0.4, -1.6, 2.6, l.c(0xf0fbff)); }
        Truc::Morceau(5) => { arrondi(-6.0, -4.0, 12.0, 8.0, 1.2, l.c(0xe8b070)); arrondi(-6.0, -5.0, 12.0, 3.0, 1.2, l.c(0xffe4ec)); for i in 0..4 { rond(-4.5 + i as f32 * 3.0, -1.6, 1.4, l.c(0xffe4ec)); } }
        Truc::Morceau(6) => { trace("M-10 -4C-10 -12 -5 -15 0 -14C6 -15 10 -11 10 -4C6 -5.600 4 -2.600 1 -4C-2 -2 -6 -5 -10 -4Z", l.c(0xffe4ec)); for (x, y, r) in [(-6.0, -9.0, 2.0), (3.0, -11.0, 2.4), (7.0, -7.0, 1.6)] { rond(x, y, r, l.c(0xe8b070)); } rect(-0.6, -21.0, 1.2, 6.0, l.c(0x8cc8e0)); rond(-3.0, -8.4, 1.0, l.o(0x2a2436)); rond(2.0, -8.4, 1.0, l.o(0x2a2436)); }
        Truc::Morceau(n) => { let c = [0xe0705c, 0xfff3de, 0xb07c48, ACIER, 0x59606e][n as usize % 5]; poly(&[vec2(-3.0, -2.0), vec2(1.0, -3.4), vec2(3.6, 0.4), vec2(-0.6, 2.8)], l.c(c)); poly(&[vec2(1.0, -3.4), vec2(3.6, 0.4), vec2(-0.6, 2.8), vec2(0.6, 0.0)], l.o(c)); }
        Truc::Lunettes => { for x in [-1.9, 1.9] { ovale(x, 0.0, 1.7, 1.4, l.o(0x20202c)); ligne(x - 0.8, -0.5, x, -0.7, 0.4, alpha(WHITE, 0.8)); } ligne(-4.4, -0.7, 3.4, -0.7, 0.6, l.o(0x20202c)); }
        Truc::Tampon => { arrondi(-2.8, -1.8, 5.6, 1.8, 0.4, l.o(0x59606e)); arrondi(-0.9, -5.0, 1.8, 3.4, 0.6, bois); rond(0.0, -5.6, 1.5, bois); }
        Truc::Bouteille => crate::visiteurs::bouteille(l),
        Truc::PoissonCuit => { avec(ech(1.3, -1.3), || crate::visiteurs::poisson(&l.teinte(0xffb060, 0.6))); for (x, a) in [(-3.0, 0.4), (0.0, 0.4), (3.0, 0.4)] { ligne(x - a, -2.6, x + 1.0, 2.8, 0.9, l.o(0x8a4c2c)); } for i in 0..4 { let k = (t * 0.7 + i as f32 / 4.0).fract(); rond(-4.0 + i as f32 * 2.6 + (k * 5.0).sin() * 1.6, -5.0 - k * 16.0, 1.0 + 2.6 * k, alpha(l.c(0xffffff), 0.6 * (1.0 - k))); } }
        Truc::Ampoule => { rond(0.0, -5.0, 3.0, l.c(0xf4efd8)); rect(-1.2, -2.4, 2.4, 2.4, l.o(0x8a94a4)); rond(-1.0, -6.0, 0.8, l.c(0xffffff)); }
        Truc::Ventouse => { ligne(0.0, 0.0, 0.0, -8.0, 1.0, bois); trace("M-2.600 -8L2.600 -8L1.400 -11L-1.400 -11Z", l.c(0xe8604c)); }
        Truc::Chapeau => { arrondi(-3.0, -5.0, 6.0, 5.0, 0.5, l.o(0x34304a)); rect(-3.0, -1.6, 6.0, 1.0, l.c(0xe8604c)); ligne(-4.8, 0.0, 4.8, 0.0, 0.9, l.o(0x34304a)); }
        Truc::Colis => avec(en(0.0, -10.0) * ech(1.7, 1.7), || crate::visiteurs::caisse(l, false)),
        Truc::Peigne | Truc::PeignePlante => { rect(-2.6, -0.6, 5.0, 0.8, l.o(0x3a3448)); for i in 0..6 { rect(-2.5 + i as f32 * 0.8, 0.1, 0.35, 1.4, l.o(0x3a3448)); } }
        Truc::Journal | Truc::Page => { arrondi(-4.6, -6.0, 9.2, 11.0, 0.4, l.c(0xfffdf4)); rect(-3.8, -5.0, 7.6, 1.4, l.o(0x59606e)); rond(-1.8, -0.6, 1.8, l.c(0xf0f0f0)); rond(-1.8, -0.6, 1.0, l.o(0x59606e)); for i in 0..5 { rect(0.8, -2.6 + i as f32 * 1.4, 3.0, 0.5, l.o(0xa8b0c0)); } }
        Truc::Crabe => {}
        Truc::Bouee => { ovale(0.0, 0.0, 6.0, 5.0, l.c(0xfff8ec)); for a in 0..4 { let u = Vec2::from_angle(a as f32 * 1.5708 + 0.4); trait_(u * vec2(3.4, 2.8), u * vec2(6.0, 5.0), 2.4, l.c(0xe8604c)); } ovale(0.0, 0.0, 3.2, 2.6, l.o(0x3c6c88)); }
        // Le bernard-l'ermite a pris le large, dans la casquette.
        Truc::Barquette => { let b = (t * 2.2).sin(); avec(en(0.0, b * 0.8) * rot(b * 0.08), || { avec(en(0.0, -8.0) * ech(0.8, 0.8), || { ovale(0.0, 2.0, 4.6, 4.0, l.c(0xf0845c)); for d in [-1.6, 1.8] { ligne(d, -1.0, d * 1.3, -5.0, 0.6, l.o(0xc05c40)); rond(d * 1.3, -5.4, 1.1, l.c(0xffffff)); rond(d * 1.3 + 0.2, -5.4, 0.6, l.o(0x2a2436)); } ovale(6.0, -1.0 - b, 2.2, 1.6, l.c(0xf0845c)); }); trace("M-9 -7C-9 1.500 7 2.500 9 -5L9 -7Z", l.c(0xfffaf0)); trace("M2 -7C3 -2 2 1 0 1.400C5 1.600 8.600 -1 9 -7Z", l.o(0xe0dcd0)); rect(-9.2, -8.0, 18.4, 2.4, l.c(0x34507c)); trace("M9 -8L15 -9.600L14 -6L9 -5.800Z", l.o(0x243a5c)); }); crate::visiteurs::ecume(m, l, 0.0, 2.6, 24.0); }
        Truc::ArcEnCiel => {}
        Truc::Vitre => { avec(rot(0.2), || { rect(-3.0, -6.0, 6.0, 6.0, alpha(l.c(0xd4f0fc), 0.5)); ligne(-1.6, -1.6, 1.4, -4.8, 0.6, alpha(WHITE, 0.9)); }); }
        Truc::Oeuf => ovale(0.0, -2.8, 2.4, 3.0, l.c(0xfff6e4)),
        Truc::Sac => { trace("M-4 0C-6 -5 -3 -8 -1.600 -9L1.600 -9C3 -8 6 -5 4 0Z", l.c(0xd8b078)); ligne(-2.0, -8.6, 2.0, -8.6, 0.9, l.o(0x8a5c40)); }
        Truc::Projecteur => { ligne(0.0, 0.0, 0.0, -26.0, 1.0, l.o(0x40404c)); for d in [-4.0, 4.0] { ligne(0.0, -4.0, d, 0.0, 0.8, l.o(0x40404c)); } avec(en(0.0, -28.0) * rot(-0.3), || { arrondi(-5.0, -3.6, 9.0, 7.2, 1.2, l.o(0x40404c)); ovale(-5.0, 0.0, 1.6, 3.8, hex(0xfff4c8)); lueur(-7.0, 0.0, 18.0, 18.0, hex(0xfff0b8), 0.8); }); }
        Truc::Notes => {}
        // Un œuf, une fourchette, tout chaud. Il l'a mérité.
        Truc::Guimauve => { ligne(0.0, 0.0, 9.0, -5.0, 0.7, bois); arrondi(8.0, -7.6, 4.4, 3.6, 1.4, l.c(0xfff3e8)); ovale(10.4, -4.6, 1.8, 0.7, l.o(0xc89060)); }
        Truc::Chrono => { rond(0.0, 0.0, 2.8, l.c(LAITON)); rond(0.0, 0.0, 2.1, l.c(0xfffdf4)); ligne(0.0, 0.0, 0.0, -1.6, 0.4, l.o(0x2a2436)); ligne(0.0, 0.0, 1.2, 0.4, 0.4, l.o(0x2a2436)); }
        Truc::Cornet => { trace("M-2.200 -4L2.200 -4L0 3.400Z", l.c(0xe8b060)); for (x, y) in [(-1.2, -5.0), (1.2, -5.0), (0.0, -6.8)] { rond(x, y, 1.7, l.c(0xf4fbff)); } ovale(0.0, -7.0, 2.0, 0.9, l.c(0xd8405c)); }
        Truc::Confiture => { arrondi(-2.6, -5.4, 5.2, 5.4, 0.9, l.c(0xc83c50)); arrondi(-2.9, -6.8, 5.8, 1.7, 0.5, l.c(0xfff3de)); rect(-1.8, -3.8, 3.6, 2.0, l.c(0xfffaec)); }
    }
}

/// Ce qu'on brandit : 0 occupé (une mouette sur un nid), 1 à 5 une note, 9 la taxe : un poisson.
fn pancarte(l: &Lumiere, n: u8, t: f32) {
    ligne(0.0, 0.0, 0.0, -8.0, 0.9, l.c(BOIS)); arrondi(-6.0, -17.4, 12.0, 10.0, 1.0, l.o(0xc8b890)); arrondi(-5.4, -16.8, 10.8, 8.8, 0.7, l.c(0xfffaec));
    match n {
        // Défense d'entrer, elle est là.
        0 => { rond(0.0, -12.4, 3.6, l.c(0xe0483c)); arrondi(-2.4, -13.3, 4.8, 1.8, 0.4, l.c(0xfffaec)); }
        9 => avec(en(0.0, -12.4) * ech(0.6, 0.6), || crate::visiteurs::poisson(l)),
        n => { let c = l.o(if n < 4 { 0xc03c34 } else { 0x3c8c58 }); crate::decor::chiffres(n as i32, 0.0, -12.4, 5.6, |p, _| rond(p.x, p.y, 0.62, c)); }
    }
    let _ = t;
}
pub fn casquette_rouge(l: &Lumiere) {
    trace("M-5.600 -5.200C-6.600 -9.600 -2 -10.600 1 -10.200C4.600 -9.800 6 -8 5 -5Z", l.c(0xe8483c)); trace("M1 -10.200C4.600 -9.800 6 -8 5 -5L2.400 -5C3.200 -7 2.600 -9 1 -10.200Z", l.o(0xc8382f));
    trace("M-4.900 -2.300L-5.200 -5.400C-2 -6.400 2.600 -6.400 5 -5.200L4.700 -2.300C2 -3.200 -2 -3.200 -4.900 -2.300Z", l.c(0xfff3de)); trace("M1.600 -3.300C5 -3.700 8 -2.900 8.800 -1.300C6.500 -1.800 4 -1.900 1.600 -1.700Z", l.o(0x2a3450));
    rond(2.3, -4.4, 0.9, l.c(0xffd05c));
}
/// La toile de la tente toute seule, dans le vent.
fn tente(m: &Monde, l: &Lumiere) {
    let t = m.t; let haut = |k: f32| -6.0 + (t * 8.0 + k * 5.0).sin() * 4.0;
    for i in 0..8 { let (a, c) = (i as f32 / 8.0, (i + 1) as f32 / 8.0); let xs = |k: f32| (k - 0.5) * 52.0;
        let mut v: Vec<Vec2> = (0..=4).map(|j| { let k = a + (c - a) * j as f32 / 4.0; vec2(xs(k), haut(k)) }).collect();
        v.extend((0..=6).map(|j| { let u = j as f32 / 6.0; let k = c - (c - a) * u; vec2(xs(k), haut(k) + 6.0 + (u * 3.14).sin() * 2.2) }));
        forme(&v, if i > 5 { l.o(if i % 2 == 0 { 0xf79a4c } else { 0xffe6c4 }) } else { l.c(if i % 2 == 0 { 0xf79a4c } else { 0xffe6c4 }) }); }
}

/// Le toit d'un moulin, avec ses ailes. Ce n'est pas le bon.
pub fn toit_de_moulin(l: &Lumiere, t: f32) { trace("M-10 -16.500C-9 -22 -5 -26 0 -28C5 -26 9 -22 10 -16.500Z", l.c(0xa88458)); trace("M2 -16.500C3 -21 2 -25 0 -28C5 -26 9 -22 10 -16.500Z", l.o(0x8c6a46)); avec(en(0.0, -21.0) * rot(t * 0.9), || for i in 0..4 { avec(rot(i as f32 * 1.5708), || { ligne(0.0, 0.0, 0.0, -21.0, 0.9, l.c(0x8a5c40)); poly(&[vec2(0.4, -5.0), vec2(5.0, -5.0), vec2(5.0, -20.4), vec2(0.4, -20.4)], alpha(l.c(0xfff6e0), 0.95)); for k in 0..4 { ligne(0.4, -8.0 - k as f32 * 3.6, 5.0, -8.0 - k as f32 * 3.6, 0.35, l.o(0xa8906c)); } }); }); rond(0.0, -21.0, 1.6, l.o(0x5c4038)); }
/// Oublié par la vague : chapeau de paille, lunettes noires, et son cocktail toujours plein.
fn passager(l: &Lumiere, t: f32, nage: bool, marche: bool) {
    let peau = l.c(0xf4ccb0); let buste = |y: f32| {
        ovale(0.4, y - 7.0, 4.0, 5.0, peau); trace_chapeau(l, y - 9.6); arrondi(1.0, y - 8.8, 4.2, 2.0, 0.7, l.o(0x20202c)); courbe(vec2(0.8, y - 4.6), vec2(2.4, y - 3.6), vec2(3.8, y - 5.0), 0.6, 0.6, l.o(0x8a4c4c));
        let m = vec2(9.0, y - 5.0 + (t * 2.0).sin() * 0.6); courbe(vec2(3.0, y + 1.0), vec2(8.0, y + 1.0), m, 2.4, 2.0, peau); avec(en(m.x, m.y - 0.6), || { poly(&[vec2(-3.6, -8.0), vec2(3.6, -8.0), vec2(0.0, -3.6)], l.c(0xf79a6c)); ligne(0.0, -3.8, 0.0, 0.0, 0.5, l.c(0xe8f4f8)); ligne(1.0, -7.0, 3.6, -12.0, 0.4, l.c(0xd8584c)); poly(&[vec2(0.8, -12.0), vec2(6.0, -13.0), vec2(3.8, -10.4)], l.c(0xf47ca0)); });
    };
    if nage { let b = t * 6.0; courbe(vec2(-3.0, -3.0), vec2(-7.0, -9.0 - 3.0 * b.sin()), vec2(-10.0 + 3.0 * b.cos(), -2.0), 2.4, 2.0, peau); buste(-3.0); ovale(0.0, -1.4, 5.0, 2.0, l.c(0xf6f0dc)); for i in 0..4 { let u = (t * 1.6 + i as f32 * 0.25).fract(); ovale(-9.0 - u * 12.0, 1.0, 2.6 * (1.0 - u), 0.9, l.c(0xffffff)); } return; }
    let w = t * 10.0; for i in 0..2 { let q = if marche { (w + i as f32 * 3.14).sin() * 4.0 } else { i as f32 * 3.6 - 1.8 }; trait_(vec2(i as f32 * 1.6 - 0.8, -13.0), vec2(q, -1.0), 2.6, if i == 0 { l.o(0xe0b498) } else { peau }); arrondi(q - 1.2, -1.4, 4.2, 1.6, 0.7, l.o(0xd8584c)); }
    trace("M-4.600 -30C-4.600 -32 4.600 -32 4.800 -30L4.600 -17L-4.600 -17Z", l.c(0x58b8b0)); for (x, y) in [(-2.4, -27.0), (2.0, -25.0), (-1.0, -21.6), (3.0, -20.4)] { rond(x, y, 1.1, l.c(0xffe48a)); rond(x, y, 0.4, l.c(0xe8604c)); } rect(-4.6, -17.6, 9.2, 5.4, l.c(0xf0e4cc)); courbe(vec2(-3.6, -29.0), vec2(-6.4, -24.0), vec2(-4.6, -18.0), 2.4, 2.0, peau); buste(-30.6);
}
fn trace_chapeau(l: &Lumiere, y: f32) { ovale(0.4, y, 7.4, 1.5, l.c(0xf0d08a)); arrondi(-3.4, y - 4.6, 7.6, 4.8, 2.0, l.c(0xf0d08a)); rect(-3.4, y - 1.8, 7.6, 1.2, l.c(0xd8584c)); }
