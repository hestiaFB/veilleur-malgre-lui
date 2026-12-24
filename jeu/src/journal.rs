//! Le journal. Il le tient ouvert sur ses genoux, il suit les lignes, il mouille son doigt, il tourne les pages, il le claque pour le remettre droit.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// La pliure du milieu, loin de lui, de haut en bas. Chaque page revient vers lui : l'une de notre côté, l'autre du côté de la mer.
const PLI: (Vec2, Vec2) = (vec2(17.0, -17.6), vec2(15.4, -5.2));
const LARGE: f32 = 9.6;
/// Le milieu du journal ouvert : c'est autour de lui qu'il le tourne.
const CENTRE: Vec2 = vec2(12.4, -10.6);
/// Où est le crabe quand il vient voir, et où il va lire sa page.
const PRES: f32 = 189.0; const LOIN: f32 = 228.0;

#[derive(Clone, Copy, PartialEq)]
enum Cas { Seul, Crabe, Travers, Arrache }
fn film(m: &Monde) -> Option<(Cas, f32)> {
    [(Gag::Journal, Cas::Seul), (Gag::AEnvers, Cas::Crabe), (Gag::Travers, Cas::Travers), (Gag::PageArrachee, Cas::Arrache)].into_iter().find_map(|(g, c)| m.gag(g).map(|q| (c, q)))
}
fn vers(q: f32, a: f32, b: f32) -> f32 { lisse((q - a) / (b - a)) }
/// Ça monte, ça reste, ça redescend.
fn tant(q: f32, a: f32, b: f32) -> f32 { vers(q, a, a + 0.3) * (1.0 - vers(q, b - 0.3, b)) }

/// Quand il tourne une page, et quand il range tout. Dans l'ordre des histoires ci-dessus.
fn pages(c: Cas) -> (&'static [f32], f32) { match c { Cas::Seul => (&[4.6, 11.2], 15.0), Cas::Crabe => (&[3.6, 16.0], 19.0), Cas::Travers => (&[13.6], 16.6), Cas::Arrache => (&[3.2], 18.4) } }
/// Le temps de ranger, et de sortir : le même geste, à l'envers.
const RANGE: f32 = 1.7;
/// Pour tourner une page : le doigt à la bouche, la main sur le bord, la page qui passe, et le journal qui claque.
const DOIGT: f32 = 0.45; const PRISE: f32 = 0.75; const PASSE: f32 = 1.5; const CLAC: f32 = 1.6; const FINI: f32 = 2.1;

/// Le jeu de l'instant : le journal, puis lui.
#[derive(Clone, Copy)]
struct Jeu { range: f32, page: f32, angle: f32, renverse: f32, envers: bool, decale: Vec2, arrache: bool, cou: f32, pente: f32, regard: Vec2, humeur: Humeur, poing: f32 }
#[derive(Clone, Copy, PartialEq)]
pub enum Humeur { Lit, Marmonne, Fronce, Etonne, Innocent, Mefiant, Crie, Boude }

fn jeu(m: &Monde) -> Option<Jeu> {
    let (cas, q) = film(m)?; let (tours, fin) = pages(cas);
    let debut = tours.iter().copied().filter(|p| q >= p + FINI).fold(1.6, f32::max);
    // Les yeux suivent les lignes, et la tête descend avec la page.
    let page = tours.iter().map(|p| q - p).find(|u| (0.0..FINI).contains(u)).unwrap_or(-1.0);
    let ligne = ((q - debut) / 1.15).max(0.0); let u = ligne.fract(); let x = if u < 0.86 { u / 0.86 } else { 1.0 - (u - 0.86) / 0.14 }; let bas = ((q - debut) / 5.5).clamp(0.0, 1.0);
    let mut j = Jeu { range: (1.0 - q / RANGE).max((q - fin) / RANGE).clamp(0.0, 1.0), page, angle: 0.0, renverse: 0.0, envers: matches!(cas, Cas::Crabe | Cas::Travers), decale: vec2(0.0, (m.t * 1.9).sin() * 0.16), arrache: false,
        cou: 0.14 + 0.1 * bas + 0.035 * x, pente: 0.06, regard: vec2(-0.45 + 0.6 * x, 0.12 + 0.4 * bas), humeur: if (q * 0.31).fract() < 0.45 { Humeur::Marmonne } else { Humeur::Lit }, poing: 0.0 };
    if page >= 0.0 {
        // Il claque les pages : deux petites secousses.
        let u = page - CLAC; if u > 0.0 { j.decale += vec2(1.3, -0.7) * (u * 25.0).sin() * (-u * 6.0).exp(); }
        j.regard = vec2(0.1, 0.3); j.cou = 0.12; j.humeur = Humeur::Lit;
    }
    if j.range > 0.0 { j.regard = vec2(0.0, 0.4); j.humeur = Humeur::Lit; j.cou = 0.2; }
    match cas {
        // Une nouvelle qui ne passe pas : le nez dessus, puis non, non et non.
        Cas::Seul => {
            let a = tant(q, 7.6, 9.2); j.decale += vec2(-2.2, -1.6) * a; j.cou += 0.06 * a; if a > 0.3 { j.humeur = Humeur::Etonne; j.regard = vec2(0.0, 0.25); }
            let n = tant(q, 9.2, 10.7); j.cou -= 0.1 * n; j.cou += n * (q * 13.0).sin() * 0.07; if n > 0.3 { j.humeur = Humeur::Fronce; j.regard = vec2(0.1, -0.1); }
        }
        // Le crabe fait le poirier pour lire la une. Il regarde le crabe. Il regarde son journal. Oh.
        Cas::Crabe => {
            let a = tant(q, 10.4, 12.0); j.decale += vec2(0.6, 4.2) * tant(q, 10.4, 12.7); j.cou += 0.1 * a; if a > 0.3 { j.regard = vec2(0.75, 0.5); j.humeur = Humeur::Mefiant; }
            if (12.0..12.7).contains(&q) { j.regard = vec2(0.2, 0.5); j.humeur = Humeur::Etonne; }
            j.renverse = vers(q, 12.7, 13.2); j.envers = j.renverse < 0.5;
            let b = tant(q, 13.4, 15.2); if b > 0.2 { j.humeur = Humeur::Innocent; j.regard = Vec2::ZERO; j.cou -= 0.24 * b; }
        }
        // Il le tourne d'un côté, de l'autre, comme une carte routière. La mouette a tout vu.
        Cas::Travers => {
            let a = tant(q, 3.0, 4.3); j.decale += vec2(-1.8, -1.2) * a;
            j.angle = -0.95 * tant(q, 4.3, 5.9) + 0.95 * tant(q, 5.8, 7.4); j.cou += 0.3 * j.angle; j.pente += 0.06 * j.angle; if (3.2..7.4).contains(&q) { j.humeur = Humeur::Fronce; j.regard = vec2(0.1, 0.3); }
            let b = tant(q, 7.4, 8.4); j.decale += vec2(1.6, 1.0) * b; if (7.5..8.6).contains(&q) { j.humeur = Humeur::Etonne; j.regard = vec2(0.2, 0.3); }
            j.renverse = vers(q, 8.4, 8.9); j.envers = j.renverse < 0.5;
            if (9.9..11.3).contains(&q) { j.humeur = Humeur::Mefiant; j.regard = vec2(0.5, -0.1); j.cou = -0.1; }
            // Il disparaît derrière la page.
            j.decale += vec2(-4.4, -9.0) * tant(q, 11.2, 13.3);
        }
        // Le crabe tire. Il tire de son côté, sans lever les yeux. Puis ça lâche.
        Cas::Arrache => {
            for (i, a) in TIRE.iter().enumerate() { let u = q - a; if (0.0..0.7).contains(&u) { j.decale += vec2(2.6, 1.4) * (1.0 + 0.3 * i as f32) * if u < 0.25 { lisse(u / 0.25) } else { 1.0 - lisse((u - 0.25) / 0.2) }; j.pente -= 0.1 * lisse((u - 0.25) / 0.2) * (1.0 - lisse((u - 0.5) / 0.2)); j.humeur = Humeur::Fronce; } }
            j.arrache = q >= CEDE; let u = q - CEDE; if u > 0.0 { j.decale += vec2(-3.4, -1.2) * (-u * 3.0).exp() * (u * 12.0).cos(); j.pente -= 0.16 * (-u * 2.4).exp(); }
            if (CEDE..10.9).contains(&q) { j.humeur = Humeur::Etonne; j.regard = vec2(0.1, 0.4); }
            j.poing = tant(q, 10.9, 12.7); j.decale += vec2(0.4, 3.4) * tant(q, 10.9, 13.2); if j.poing > 0.2 { j.humeur = Humeur::Crie; j.cou = -0.04; }
            if (12.7..13.6).contains(&q) { j.humeur = Humeur::Boude; j.regard = vec2(0.0, 0.2); }
            // Par-dessus ce qui lui reste, il lit la page du crabe.
            let b = tant(q, 14.4, 17.4); j.pente += 0.3 * b; j.decale += vec2(0.5, 3.2) * b; if b > 0.3 { j.cou = -0.16 + 0.03 * x; j.regard = vec2(0.45 + 0.25 * x, 0.25); j.humeur = if q > 16.8 { Humeur::Boude } else { Humeur::Marmonne }; }
        }
    }
    Some(j)
}
const TIRE: [f32; 3] = [6.8, 7.5, 8.2]; const CEDE: f32 = 9.1;

// ------------------------------------------------------------------ Le papier

impl Jeu {
    fn ouvert(&self) -> f32 { 1.0 - vers(self.range, 0.0, 0.32) }
    fn plie(&self) -> f32 { vers(self.range, 0.3, 0.56) }
    fn sort(&self) -> f32 { vers(self.range, 0.6, 0.95) }
    /// Pendant qu'il tourne la page, puis qu'il la claque, le journal se referme un peu.
    fn angles(&self) -> (f32, f32) {
        let o = 0.06 + 0.72 * self.ouvert(); let p = self.page; let serre = if p > 0.0 { 0.42 * vers(p, PRISE, PRISE + 0.3) * (1.0 - vers(p, CLAC, CLAC + 0.1)) - 0.16 * ((p - CLAC) * 3.1416 / 0.4).clamp(0.0, 3.1416).sin() } else { 0.0 };
        (o - serre, -o + 0.5 * serre)
    }
    fn place(&self) -> Affine2 {
        let s = self.sort(); let e = 1.0 - 0.45 * s; let f = (self.renverse * 3.1416).cos().abs().max(0.05);
        let c = CENTRE + self.decale + vec2(-9.6, 1.6) * s;
        en(c.x, c.y) * rot(self.angle - 0.5 * s) * ech(e * (1.0 - 0.5 * s), e * f) * en(-CENTRE.x, -CENTRE.y)
    }
    /// Un point d'une page : de la pliure (0) au bord (1), et de haut en bas. Le papier bombe un peu.
    fn point(&self, u: f32, v: f32, a: f32) -> Vec2 {
        let v = v * (1.0 - 0.5 * self.plie()); let o = PLI.0.lerp(PLI.1, v);
        o + (vec2(-a.cos(), 0.0) + vec2(-0.08, 0.44) * a.sin()) * LARGE * u + vec2(0.0, (u * 3.1416).sin() * 0.55 * if a > 0.0 { 1.0 } else { -1.0 })
    }
}
fn feuille(f: impl Fn(f32, f32) -> Vec2, clair: Color, pli: Color) { nappe(7, 1, |i, j| { let u = i as f32 / 7.0; (f(u, j as f32), mix(pli, clair, (u * 2.6).min(1.0))) }); }
/// Un pavé sur la page, qui suit sa courbe.
fn pave(f: &impl Fn(f32, f32) -> Vec2, u: (f32, f32), v: (f32, f32), c: Color) { nappe(3, 1, |i, j| (f(u.0 + (u.1 - u.0) * i as f32 / 3.0, if j == 0 { v.0 } else { v.1 }), c)); }
/// À la une : un phare, évidemment.
fn une(l: &Lumiere, f: &impl Fn(f32, f32) -> Vec2) {
    let (n, g) = (l.o(0x59606e), l.o(0xa8b0c0));
    pave(f, (0.1, 0.92), (0.06, 0.16), n); pave(f, (0.1, 0.92), (0.2, 0.225), g);
    pave(f, (0.1, 0.52), (0.29, 0.66), l.c(0x9cc8e0)); pave(f, (0.1, 0.52), (0.58, 0.66), l.o(0x6a98b8));
    poly(&[f(0.23, 0.6), f(0.27, 0.38), f(0.35, 0.38), f(0.39, 0.6)], l.c(0xe8604c)); pave(f, (0.25, 0.37), (0.46, 0.52), l.c(0xfff6e8)); let p = f(0.31, 0.35); rond(p.x, p.y, 0.55, l.c(0xffe48a));
    for i in 0..5 { let v = 0.3 + i as f32 * 0.078; pave(f, (0.6, if i == 4 { 0.78 } else { 0.92 }), (v, v + 0.03), g); }
    for i in 0..3 { let v = 0.73 + i as f32 * 0.078; pave(f, (0.1, 0.46), (v, v + 0.03), g); pave(f, (0.54, 0.92), (v, v + 0.03), g); }
}
fn texte(l: &Lumiere, f: &impl Fn(f32, f32) -> Vec2) { let g = l.o(0xb0b4bc); for i in 0..10 { let v = 0.07 + i as f32 * 0.09; pave(f, (0.12, 0.48), (v, v + 0.028), g); pave(f, (0.56, 0.92), (v, v + 0.028), g); } }

/// Tout le journal, devant lui, avant son bras : on voit la main qui le tient.
pub fn journal(m: &Monde, l: &Lumiere) {
    let Some(j) = jeu(m) else { return }; if j.sort() >= 0.98 { return; }
    let (pres, loin) = j.angles(); let (blanc, creux) = (l.c(0xfffdf4), l.c(0xe4ddca));
    let sens = |u: f32, v: f32| if j.envers { (1.0 - u, 1.0 - v) } else { (u, v) };
    avec(j.place(), || {
        // La page du fond, vue de l'intérieur : c'est celle qu'il lit.
        let f = |u: f32, v: f32| j.point(u, v, loin); feuille(f, l.c(0xe6dfce), l.c(0xc2baa6));
        if j.plie() < 0.1 { texte(l, &|u, v| { let (u, v) = sens(u, v); f(u, v) }); }
        let p = f(0.95, 0.26); if j.range < 0.5 { rond(p.x, p.y, 1.0, l.o(0xf6c6a2)); }
        // La page qui passe : elle se soulève, elle se bombe, et la main l'accompagne.
        if let Some(k) = j.passe() { let a = pres + (loin - pres) * k; let h = (k * 3.1416).sin(); feuille(|u, v| j.point(u, v, a) + vec2(-1.4 * (u * 3.1416).sin(), -3.4 * u * u) * h, blanc, creux); }
        if j.arrache {
            // Ce qui reste de la page des sports.
            for (i, (u, v)) in [(0.2, 0.0), (0.1, 0.16), (0.26, 0.3), (0.12, 0.46), (0.22, 0.62), (0.08, 0.78), (0.24, 1.0)].windows(2).map(|w| (w[0], w[1])).enumerate() { let g = |u, v| j.point(u, v, pres); poly(&[g(0.0, u.1), g(u.0, u.1), g(v.0, v.1), g(0.0, v.1)], if i % 2 == 0 { blanc } else { l.c(0xf6f0e0) }); }
        } else {
            let f = |u: f32, v: f32| j.point(u, v, pres); feuille(f, blanc, creux); une(l, &|u, v| { let (u, v) = sens(u, v); f(u, v) });
            // La tranche : plusieurs feuilles.
            for d in [0.25, 0.5] { let (a, b) = (f(1.0, 0.0), f(1.0, 1.0)); ligne(a.x - d, a.y - d * 0.5, b.x - d, b.y - d * 0.5, 0.18, l.o(0xc8c0ac)); }
        }
        // Clac.
        let u = (j.page - CLAC) / 0.3; if (0.0..1.0).contains(&u) { for (i, a) in [-2.2f32, -1.57, -0.9].iter().enumerate() { let d = Vec2::from_angle(*a); let o = PLI.0 + vec2(-5.0 + i as f32 * 3.0, -2.0); trait_(o + d * (1.0 + 3.0 * u), o + d * (3.0 + 4.0 * u), 0.5, alpha(l.c(0xffffff), 0.9 * (1.0 - u))); } }
    });
}
impl Jeu { fn passe(&self) -> Option<f32> { (PRISE..PASSE).contains(&self.page).then(|| lisse((self.page - PRISE) / (PASSE - PRISE))) } }

// ------------------------------------------------------------------ Lui

/// Son dos, sa tête et ses deux mains : celle du fond, puis la nôtre.
pub fn tenue(m: &Monde) -> Option<(f32, f32, [Vec2; 2])> {
    let j = jeu(m)?; let (pres, loin) = j.angles(); let t = j.place(); let p = |u: f32, v: f32, a: f32| t.transform_point2(j.point(u, v, a));
    let bord = if j.arrache { vec2(7.2, -5.4) } else { p(0.97, 0.66, pres) }; let mut main = bord; let bouche = vec2(7.6, -16.4);
    if j.page >= 0.0 {
        let q = j.page; let prise = p(0.95, 0.12, pres);
        main = if q < DOIGT { bord.lerp(bouche, lisse(q / 0.3)) } else if q < PRISE { bouche.lerp(prise, lisse((q - DOIGT) / (PRISE - DOIGT))) } else if let Some(k) = j.passe() { p(0.95, 0.12, pres + (loin - pres) * k) + vec2(0.0, -3.0 * (k * 3.1416).sin()) } else { p(0.95, 0.12, loin).lerp(bord, lisse((q - PASSE) / 0.2)) };
    }
    if j.poing > 0.0 { main = main.lerp(vec2(10.4 + (m.t * 17.0).sin(), -19.0 + (m.t * 17.0).cos() * 1.8), j.poing); }
    // Une fois le journal dans son ciré, la main se repose.
    let s = vers(j.range, 0.9, 1.0); Some((j.pente, j.cou, [p(0.95, 0.3, loin).lerp(vec2(5.0, -5.4), j.sort()), main.lerp(vec2(6.4, -5.6), s)]))
}
pub fn humeur(m: &Monde) -> Option<(Humeur, Vec2)> { jeu(m).map(|j| (j.humeur, j.regard)) }

// ------------------------------------------------------------------ Le crabe

/// Il vient lire la une, ou il vient chercher la page des sports.
pub fn devant(m: &Monde, l: &Lumiere) {
    let Some((cas, q)) = film(m) else { return }; let t = m.t;
    let pose = |x: f32, dy: f32, a: f32, marche: bool| avec(en(x, sol(x) + 0.5 + dy) * rot(a), || crate::visiteurs::crabe(l, t, marche));
    let marche = |x0: f32, x1: f32, a: f32, b: f32| x0 + (x1 - x0) * ((q - a) / (b - a)).clamp(0.0, 1.0);
    match cas {
        Cas::Crabe => {
            if q < 5.4 { return; }
            let x = if q < 14.6 { marche(256.0, PRES, 5.4, 8.0) } else { marche(PRES, 262.0, 14.6, 17.6) }; if q > 17.6 { return; }
            // La tête d'un côté, de l'autre. Puis le poirier.
            let penche = 0.4 * tant(q, 8.1, 8.8) - 0.4 * tant(q, 8.7, 9.4); let saute = |a: f32| { let u = (q - a) / 0.4; if (0.0..1.0).contains(&u) { (u * 3.1416).sin() * 6.0 } else { 0.0 } };
            let tete = vers(q, 9.4, 9.8) - vers(q, 13.5, 13.9); let a = penche + 3.1416 * tete + if tete > 0.99 { (t * 3.0).sin() * 0.07 } else { 0.0 };
            pose(x, -saute(9.4) - saute(13.5) - 7.6 * tete, a, !(8.0..14.6).contains(&q));
        }
        Cas::Arrache => {
            if q < 4.0 { return; }
            let tire: f32 = TIRE.iter().map(|a| { let u = q - a; if (0.0..0.7).contains(&u) { if u < 0.25 { lisse(u / 0.25) } else { 1.0 - lisse((u - 0.25) / 0.2) } } else { 0.0 } }).sum();
            let u = (q - CEDE) / 0.6; let vol = u.clamp(0.0, 1.0);
            let x = if q < CEDE { marche(256.0, PRES, 4.0, 6.4) + tire * 2.6 } else if q < 10.0 { PRES + 12.0 * lisse(vol) } else if q < 17.6 { marche(PRES + 12.0, LOIN, 10.0, 11.2) } else { marche(LOIN, 262.0, 17.6, 19.4) }; if q > 19.4 { return; }
            // La feuille arrachée : d'abord au-dessus de lui, puis ouverte devant lui. Il lit aussi.
            let court = (10.0..11.2).contains(&q) || q > 17.6; let lit = vers(q, 11.3, 11.7) * (1.0 - vers(q, 17.3, 17.6)); let tourne = vers(q, 16.4, 16.8) * (1.0 - vers(q, 17.3, 17.6));
            if q >= CEDE {
                let (o, a) = (vec2(x, sol(x)) + vec2(0.0, -13.0).lerp(vec2(-7.4 + 14.8 * tourne, -7.0), lit), (1.0 - lit) * (1.45 + (q * 14.0).sin() * if court { 0.12 } else { 0.02 }) + if vol < 1.0 { (1.0 - vol) * 2.0 } else { 0.0 });
                avec(en(o.x, o.y) * rot(a) * ech(1.0 - 0.28 * lit, 1.0), || { let f = |u: f32, v: f32| vec2(-4.8 + 9.6 * u + (v * 3.0 + t * 5.0).sin() * 0.2, -6.2 + 12.4 * v + (u * 3.1416).sin() * 0.6); feuille(f, l.c(0xfffdf4), l.c(0xf0e9d8)); une(l, &f); });
            }
            let y = if q < CEDE { -1.6 * tire - 2.2 * vers(q, 6.4, 6.7) } else { -(vol * 3.1416).sin() * 6.0 }; pose(x, y, if q < CEDE { 0.32 * tire - 0.2 * vers(q, 6.4, 6.7) } else { 6.2832 * vol }, q < 6.4 || court);
            // Les confettis.
            for i in 0..7 { let u = (q - CEDE) / (0.7 + 0.4 * hasard(i)); if (0.0..1.0).contains(&u) { let c = vec2(m.heros.x + 17.0, m.heros.y - 12.0) + vec2((hasard(i + 9) - 0.4) * 22.0 * u, -9.0 * u + 22.0 * u * u); avec(en(c.x, c.y) * rot(u * 7.0 + i as f32), || rect(-0.7, -0.5, 1.4, 1.0, alpha(l.c(0xfffdf4), 1.0 - u * u))); } }
        }
        _ => {}
    }
}
