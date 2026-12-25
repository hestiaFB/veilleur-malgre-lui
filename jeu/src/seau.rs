//! Son seau. Il n'y en a qu'un : il attend au pied de l'ardoise, il le prend, il le pose, et il le retrouve où il l'a laissé.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Sa place, au pied de l'ardoise.
pub const CHEZ_LUI: f32 = 264.0;
/// À quelle distance devant lui il le pose, et d'où il le ramasse.
pub const BRAS_TENDU: f32 = 10.0;

#[derive(Clone)]
pub struct Seau { pub x: f32, pub plein: bool,
    /// Ce qu'il a pêché.
    pub poissons: u8,
    /// Depuis combien de temps quelqu'un l'a renversé.
    pub renverse: Option<f32> }
impl Seau { pub fn neuf() -> Self { Seau { x: CHEZ_LUI, plein: false, poissons: 0, renverse: None } } }

/// Le seau, posé en (0, 0), l'anse en l'air (`haut`) ou rabattue. Partout le même.
pub fn trace_seau(l: &Lumiere, plein: bool, haut: bool, t: f32) {
    if haut { courbe(vec2(-5.2, -10.2), vec2(0.0, -20.6), vec2(5.2, -10.2), 0.6, 0.6, l.o(0x59606e)); arrondi(-1.6, -16.2, 3.2, 1.3, 0.6, l.c(0xc8966a)); }
    trace("M-5.600 -10.400L5.600 -10.400L4.200 0L-4.200 0Z", l.c(0x6cb0c8)); trace("M1.800 -10.400L5.600 -10.400L4.200 0L1.400 0Z", l.o(0x5494ac));
    ligne(-4.9, -5.2, 4.9, -5.2, 0.7, l.o(0x5494ac)); arrondi(-4.4, -0.9, 8.8, 1.1, 0.5, l.o(0x4a849c));
    ovale(0.0, -10.4, 5.9, 1.5, l.c(0x90ccdc)); ovale(0.0, -10.3, 4.9, 1.0, if plein { l.c(0xb4e6f4) } else { l.o(0x3c6c80) });
    if plein { ovale((t * 2.3).sin() * 1.2, -10.4, 2.4, 0.4, alpha(l.c(0xffffff), 0.7)); }
    if !haut { courbe(vec2(-5.6, -10.0), vec2(-1.0, -3.0), vec2(5.6, -10.0), 0.6, 0.6, l.o(0x59606e)); }
}
/// Le même, sans rien autour.
pub fn seul(l: &Lumiere) { trace_seau(l, false, false, 0.0); }
/// La queue du poisson qu'il a ramené sans le savoir.
fn queue(l: &Lumiere, t: f32) { avec(en(1.6, -10.6) * rot(0.2 + (t * 13.0).sin() * 0.25), || { trait_(vec2(0.0, 0.4), vec2(0.0, -3.2), 2.2, l.c(0x5c94cc)); trace("M0 -2.400L-3.200 -7L0 -5.800L3.200 -7Z", l.c(0x4a7cb0)); }); }
/// Les queues qui dépassent, une par poisson. La dernière bouge encore.
fn peches(m: &Monde, l: &Lumiere) { let n = m.seau.poissons.saturating_sub(m.vol_au_seau().is_some_and(|q| q > crate::canne::PRIS) as u8).min(4) as i32; for i in 0..n { let k = i as f32 - (n - 1) as f32 * 0.5; avec(en(k * 2.7 - 1.6, 1.0 - (i % 2) as f32) * en(1.6, -10.6) * rot(k * 0.3) * en(-1.6, 10.6), || queue(l, if i == n - 1 { m.t } else { i as f32 * 0.1 + (m.t * 1.3 + i as f32).sin() * 0.02 })); } }
/// Le devant du seau, par-dessus la tête de la mouette qui fouille dedans.
pub fn devant(m: &Monde, l: &Lumiere) {
    let x = m.seau.x; avec(en(x, sol(x) + 1.4), || {
        trace("M-5.900 -10.400C-4 -8.700 4 -8.700 5.900 -10.400L4.200 0L-4.200 0Z", l.c(0x6cb0c8)); trace("M1.800 -9.100C3.600 -9.300 5 -9.700 5.700 -10.300L4.200 0L1.400 0Z", l.o(0x5494ac));
        ligne(-4.9, -5.2, 4.9, -5.2, 0.7, l.o(0x5494ac)); arrondi(-4.4, -0.9, 8.8, 1.1, 0.5, l.o(0x4a849c)); courbe(vec2(-5.8, -10.3), vec2(0.0, -7.6), vec2(5.8, -10.3), 0.7, 0.7, l.c(0x90ccdc));
    });
}
/// Renversé, le fond en l'air : la maison du bernard-l'ermite.
pub fn retourne(l: &Lumiere) { avec(en(0.0, -10.6) * ech(1.0, -1.0), || trace_seau(l, false, false, 0.0)); }

/// Un poisson est tombé dedans.
fn poisson(m: &Monde) -> bool { m.objets.get(&Objet::Poisson).is_some_and(|a| (a.x - m.seau.x).abs() < 3.0 && a.y > 190.0 && a.arrive() && a.sous.is_none()) }
pub fn dans_le_seau(m: &Monde, o: Objet) -> bool { o == Objet::Poisson && m.charge != Some(Charge::Seau) && poisson(m) }
/// Il en ramène un avec l'eau, dans la saynète où il doit en tomber un.
fn passager(m: &Monde) -> bool { m.seau.plein && !m.objets.contains_key(&Objet::Poisson) && m.scene().is_some_and(|s| s.etapes.iter().any(|e| matches!(e, Etape::Montrer(Objet::Poisson, ..)))) }

/// Posé par terre. Tout le monde passe devant.
pub fn pose(m: &Monde, l: &Lumiere) {
    if crate::immenses::a_pris_le_seau(m) || m.charge == Some(Charge::Seau) || m.objets.contains_key(&Objet::Bernard(1)) || m.effet(Effet::SeauEnTete).is_some() || m.heros.pose == Pose::Evente { return; }
    // Le phare est tombé dessus.
    if m.phare.panne == Some(Panne::TombeG) && m.phare.depuis > 0.93 { return; }
    let x = m.seau.x; let y = sol(x) + 1.4;
    ovale(x + 0.8, y, 6.4, 1.1, alpha(l.o(0x4c5040), 0.4));
    let k = m.seau.renverse.map_or(0.0, |q| lisse(q / 0.36));
    avec(en(x, y - 5.3 - (k * 3.1416).sin() * 5.0) * rot(-3.1416 * k) * en(0.0, 5.3), || { if dans_le_seau(m, Objet::Poisson) { queue(l, m.t); } peches(m, l); trace_seau(l, m.seau.plein, false, m.t); });
}
/// Au bout de ses bras quand il marche. L'origine est entre ses mains.
pub fn porte(m: &Monde, l: &Lumiere, ech_: f32) {
    let s = 1.0 / ech_; let b = (m.heros.chemin * 0.12).sin() * 0.1;
    avec(ech(s, s) * rot(b) * en(0.0, 16.4), || { if passager(m) { queue(l, m.t); } peches(m, l); trace_seau(l, m.seau.plein, true, m.t); });
}

/// Il lance le seau au bout d'une corde : il tombe, il se remplit, il remonte par à-coups.
const TOUCHE: f32 = 0.55; const HISSE: f32 = 1.1; const LA: f32 = 2.7;
pub fn puiser(m: &Monde, l: &Lumiere, mains: [Vec2; 2], ech_: f32) {
    let k = m.depuis; let s = 1.0 / ech_; let o = (mains[0] + mains[1]) * 0.5; let f = if m.heros.gauche { -1.0 } else { 1.0 };
    let eau = vec2((106.0 - m.heros.x) / (f * ech_), (229.0 - m.heros.y) / ech_); let bas = o + vec2(1.4, 14.0);
    let p = if k < TOUCHE { let q = k / TOUCHE; bas.lerp(eau, q) - vec2(0.0, (q * 3.1416).sin() * 13.0) }
        else if k < HISSE { eau + vec2(0.0, 3.4 * lisse((k - TOUCHE) / 0.3)) }
        else { let q = ((k - HISSE) / (LA - HISSE)).min(1.0); let n = q * 3.0; let q = ((n.floor() + lisse(n.fract() * 1.5)) / 3.0).min(1.0); (eau + vec2(0.0, 3.4)).lerp(bas, q) + vec2((k * 9.0).sin() * 0.6 * (1.0 - q), 0.0) };
    let penche = if k < TOUCHE { 1.1 * k / TOUCHE } else { 1.1 * (1.0 - lisse((k - 0.8) / 0.3)) };
    let anse = p + Vec2::from_angle(penche).rotate(vec2(0.0, -15.4 * s)); let creux_ = if k < HISSE { 5.0 } else { 0.0 };
    courbe(mains[0], (mains[0] + anse) * 0.5 + vec2(0.0, creux_), anse, 0.7, 0.7, l.c(0xe8d0a0)); courbe(mains[1], mains[1] + vec2(-4.0, 6.0), mains[1] + vec2(-6.4, 13.0 + (m.t * 3.0).sin()), 0.7, 0.6, l.c(0xe8d0a0));
    let dessin = || avec(en(p.x, p.y) * ech(s, s) * rot(penche), || { if passager(m) && k > HISSE { queue(l, m.t); } trace_seau(l, m.seau.plein, true, m.t); });
    // Sous la surface, on ne le voit plus.
    if k > TOUCHE && k < HISSE + 0.6 { coupe(225.0, dessin); } else { dessin(); }
    if k > HISSE { for i in 0..5 { let q = (m.t * 1.6 + i as f32 / 5.0).fract(); ovale(p.x - 3.0 + i as f32 * 1.5, p.y + q * q * 16.0, 0.5, 0.9, alpha(l.c(0xa8dcf4), 1.0 - q)); } }
}
/// Il le vide sur la lavande.
pub fn verser(m: &Monde, l: &Lumiere, mains: [Vec2; 2], ech_: f32) {
    let k = m.depuis; let s = 1.0 / ech_; let o = (mains[0] + mains[1]) * 0.5; let a = 2.05 * lisse(k / 0.5) + if k > FINI { (m.t * 26.0).sin() * 0.12 } else { 0.0 };
    let bord = o + Vec2::from_angle(a).rotate(vec2(4.4, -5.4)) * s;
    let (debut, fin) = (0.3, FINI);
    if k > debut && k < fin + 0.3 {
        let sol_ = vec2(15.0, 1.4); let (tete, traine) = (lisse((k - debut) / 0.22), lisse((k - fin) / 0.3));
        let v: Vec<(Vec2, f32)> = (0..=12).map(|i| { let q = traine + (tete - traine) * i as f32 / 12.0; (vec2(bord.x + (sol_.x - bord.x) * q.sqrt(), bord.y + (sol_.y - bord.y) * q * q) + vec2((m.t * 21.0 + q * 9.0).sin() * 0.3, 0.0), 3.4 - q * 1.2) }).collect();
        ruban(&v, alpha(l.c(0xa8dcf4), 0.92)); let w: Vec<(Vec2, f32)> = v.iter().map(|(p, _)| (*p + vec2(-0.5, 0.0), 0.8)).collect(); ruban(&w, alpha(l.c(0xffffff), 0.75));
        if tete > 0.9 { ovale(sol_.x, sol_.y + 0.6, 7.0, 1.3, alpha(l.c(0xa8dcf4), 0.6)); for i in 0..9 { let q = (m.t * 2.4 + i as f32 / 9.0).fract(); let d = (hasard(i) - 0.5) * 2.0; rond(sol_.x + d * 9.0 * q, sol_.y - (q * 3.1416).sin() * (3.0 + 5.0 * hasard(i + 9)), 0.8, alpha(l.c(0xd4f0fc), 1.0 - q)); } }
    }
    avec(en(o.x, o.y) * ech(s, s) * rot(a) * en(0.0, 5.4), || trace_seau(l, m.seau.plein && k < fin, false, m.t));
}
/// Il a fini de verser : il secoue les dernières gouttes.
const FINI: f32 = 2.3;

impl Monde {
    /// Ce que ses gestes font au seau.
    pub fn suivre_le_seau(&mut self, dt: f32) {
        if let Some(q) = &mut self.seau.renverse { *q += dt; }
        for t in [&mut self.fleurie, &mut self.aplatie] { if let Some(q) = t { *q += dt; } }
        match self.heros.pose { Pose::Puise if self.depuis > HISSE => self.seau.plein = true, Pose::Verse if self.depuis > FINI => self.seau.plein = false, _ => {} }
    }
    pub fn poser_le_seau(&mut self) { self.seau.x = (self.heros.x + if self.heros.gauche { -BRAS_TENDU } else { BRAS_TENDU }).clamp(112.0, 366.0); self.seau.renverse = None; }
    /// Il le rapporte au pied de l'ardoise, s'il n'y est pas déjà.
    pub fn a_ranger(&self) -> Vec<Etape> {
        let mut v = vec![];
        if self.charge != Some(Charge::Seau) {
            if (self.seau.x - CHEZ_LUI).abs() < 1.0 && self.seau.renverse.is_none() { return v; }
            v.extend([Etape::Marcher(Lieu::Seau), Etape::Regarder(Cote::Droite), Etape::Pose(Pose::Accroupi, 0.4), Etape::Porter(Charge::Seau)]);
        }
        v.extend([Etape::Marcher(Lieu::Ardoise), Etape::Regarder(Cote::Droite), Etape::Pose(Pose::Accroupi, 0.4), Etape::Poser]); v
    }
}

/// La lavande arrosée : (elle se redresse et refleurit, elle est écrasée), de 0 à 1.
pub fn lavande(m: &Monde, x: f32) -> (f32, f32) {
    if x != 326.0 { return (0.0, 0.0); }
    (m.fleurie.map_or(0.0, |q| lisse((q - 0.8) / 1.6)), m.aplatie.map_or(0.0, |q| lisse(q / 0.12) * (1.0 - 0.45 * lisse((q - 5.0) / 2.0))))
}
