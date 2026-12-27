//! L'ardoise : avant de réparer, il efface le dessin d'avant, croque la nouvelle panne et ajoute un bâton au compte.
//! Le dessin est celui de la panne, le trait n'est jamais deux fois le même, et la manière change à chaque fois.
use crate::lumiere::Lumiere;
use crate::monde::*;
use crate::pinceau::*;
use crate::scenes::*;
use macroquad::prelude::*;

/// Le milieu du dessin, et la craie sur sa tablette, dans le repère de l'ardoise.
const DESSIN: Vec2 = vec2(1.6, -22.7);
const TABLETTE: Vec2 = vec2(0.6, -9.6);
/// Au-delà, l'ardoise est pleine : il dessine encore, il ne compte plus.
const PLEINE: u8 = 10;
const MANIERES: u32 = 6;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Maniere { Normal, Vite, Applique, Casse, Trompe, Souffle }

/// Ce qui est écrit, ce qui l'était avant, et où en est le geste.
#[derive(Clone, Copy)]
pub struct Note { panne: Option<Panne>, graine: u32, avant: (Option<Panne>, u32), pub n: u8, serie: u32, age: f32 }

#[derive(Clone, Copy, PartialEq, Debug)]
enum Geste { Approche, Efface, Prend, Vers(Vec2), Dessine, Recule, Fioriture, Baton(f32, f32), Rate, Hesite, Gomme, Casse, Repose, Souffle }

fn de(g: u32, i: i32) -> f32 { hasard((g % 100_000) as i32 * 13 + i * 131) }
fn v(x: f32, y: f32) -> Vec2 { vec2(x, y) }
fn suite(p: &[(f32, f32)]) -> Vec<Vec2> { p.iter().map(|p| v(p.0, p.1)).collect() }
fn arc(cx: f32, cy: f32, rx: f32, ry: f32, a: f32, b: f32) -> Vec<Vec2> { (0..=14).map(|i| { let q = a + (b - a) * i as f32 / 14.0; v(cx + q.cos() * rx, cy + q.sin() * ry) }).collect() }
/// Un petit phare : la tour, la lanterne, le toit. Tourné autour de son pied.
fn phare(x: f32, y: f32, a: f32) -> Vec<Vec<Vec2>> {
    [suite(&[(-1.7, 0.0), (-1.1, -5.2), (1.1, -5.2), (1.7, 0.0), (-1.7, 0.0)]), suite(&[(-0.8, -5.2), (-0.8, -6.8), (0.8, -6.8), (0.8, -5.2)]), suite(&[(-1.3, -6.8), (0.0, -8.2), (1.3, -6.8)])]
        .into_iter().map(|t| t.into_iter().map(|p| Vec2::from_angle(a).rotate(p) + v(x, y)).collect()).collect()
}

/// Le croquis, trait par trait, dans l'ordre où il le fait. Il tient dans dix unités sur huit.
fn croquis(p: Option<Panne>) -> Vec<Vec<Vec2>> {
    // Rien n'a encore cassé dans cette histoire : il s'était ennuyé, il a dessiné la mouette. Le bec, la tête et le dos, le ventre, l'aile, l'œil, les pattes.
    let Some(p) = p else { return vec![
        suite(&[(-2.7, -2.9), (-5.4, -2.0), (-5.5, -1.4), (-2.6, -1.7)]),
        suite(&[(-2.6, -1.7), (-2.7, -2.9), (-2.0, -3.8), (-0.9, -3.8), (-0.2, -3.0), (-0.2, -1.7), (1.0, -1.0), (3.0, -0.4), (5.6, 0.3)]),
        suite(&[(-2.3, -1.4), (-2.6, 0.2), (-1.8, 1.6), (-0.2, 2.2), (1.8, 1.8), (3.6, 1.0), (5.6, 0.3)]),
        suite(&[(-0.6, -0.1), (0.4, 0.9), (2.0, 0.9), (4.0, 0.2)]),
        suite(&[(-2.2, -3.0), (-1.1, -3.1)]), suite(&[(-1.6, -2.6), (-1.5, -2.4)]),
        suite(&[(-0.5, 2.4), (-0.6, 3.9), (-1.5, 4.0)]), suite(&[(1.0, 2.2), (0.9, 3.9), (0.0, 4.0)]),
    ] };
    let sol = |a: f32, b: f32| suite(&[(a, 4.0), (b, 4.0)]);
    match p {
        // L'ampoule fendue, son culot.
        Panne::Ampoule => vec![arc(0.0, -1.2, 2.9, 2.9, 2.2, 7.22), suite(&[(-1.5, 2.2), (1.5, 2.2)]), suite(&[(-1.2, 3.4), (1.2, 3.4)]), suite(&[(0.4, -3.9), (-0.8, -2.0), (0.7, -1.0), (-0.3, 0.8)])],
        // Une vitre, et ce qui a coulé dessus.
        Panne::Vitres => vec![suite(&[(-3.4, -3.8), (3.4, -3.8), (3.4, 3.8), (-3.4, 3.8), (-3.4, -3.8)]), suite(&[(0.0, -3.8), (0.0, 3.8)]), suite(&[(-2.7, -2.5), (-0.8, -2.9), (-2.6, -1.5), (-0.8, -1.7), (-2.4, -0.3), (-1.0, -0.5)]), suite(&[(1.3, -2.8), (1.3, 0.6)]), suite(&[(2.4, -2.2), (2.4, 2.4)])],
        Panne::Courant => vec![suite(&[(1.4, -4.0), (-2.2, 0.6), (0.2, 0.4), (-1.4, 4.2), (2.6, -1.0), (0.3, -0.8), (1.4, -4.0)])],
        // Le toit s'envole, le phare reste nu.
        Panne::Toit => { let mut t = phare(-1.2, 4.0, 0.0); t.truncate(2); t.push(suite(&[(1.4, -2.4), (3.6, -4.2), (4.2, -1.6), (1.4, -2.4)])); t.push(suite(&[(0.4, -1.4), (1.4, -1.9)])); t.push(suite(&[(1.0, -0.4), (2.2, -1.0)])); t }
        // Un gros trou, gribouillé.
        Panne::Trou => { let mut t = phare(0.0, 4.0, 0.0); t[0] = suite(&[(-2.4, 0.0), (-1.7, -5.2), (1.7, -5.2), (2.4, 0.0), (-2.4, 0.0)]).into_iter().map(|p| p + v(0.0, 4.0)).collect(); t.push((0..=26).map(|i| { let a = i as f32 * 0.75; v(a.cos(), a.sin()) * (0.2 + i as f32 * 0.042) + v(0.0, 1.4) }).collect()); t }
        Panne::Penche => { let mut t = phare(-1.6, 3.8, 0.52); t.push(sol(-4.2, 3.6)); t.push(arc(-1.6, 3.8, 6.4, 6.4, -1.5, -1.05)); t }
        // Cassé en deux, le haut de travers.
        Panne::Casse => vec![suite(&[(-0.9, 0.8), (-1.6, 4.0), (1.6, 4.0), (1.1, 0.8), (0.4, 1.6), (-0.2, 0.6), (-0.9, 0.8)]), suite(&[(0.2, -0.4), (0.6, -3.0), (2.6, -2.5), (2.3, 0.2), (1.4, -0.6), (0.2, -0.4)]), suite(&[(0.8, -3.0), (2.1, -4.6), (2.8, -2.4)]), sol(-3.4, 3.4)],
        // Un tas de cailloux, et la lanterne au sommet.
        Panne::Ecroule => vec![arc(-2.8, 2.8, 1.6, 1.2, 3.1, 9.4), arc(0.6, 2.7, 1.7, 1.3, 3.1, 9.4), arc(3.4, 3.0, 1.2, 1.0, 3.1, 9.4), arc(-1.0, 0.6, 1.5, 1.1, 3.1, 9.4), arc(1.9, 0.6, 1.2, 1.0, 3.1, 9.4), suite(&[(-0.4, -0.8), (-0.1, -2.6), (1.5, -2.3), (1.2, -0.6)]), suite(&[(-0.6, -2.7), (1.0, -3.9), (2.0, -2.2)])],
        Panne::TombeG => { let mut t = phare(3.8, 2.2, -1.5); t.push(sol(-4.6, 4.6)); t }
        Panne::TombeD => { let mut t = phare(-3.8, 2.2, 1.5); t.push(sol(-4.6, 4.6)); t }
        Panne::Explose => vec![(0..=18).map(|i| { let a = i as f32 * 0.349; Vec2::from_angle(a) * if i % 2 == 0 { v(4.6, 4.1) } else { v(2.2, 2.0) } }).collect(), suite(&[(0.0, -1.4), (0.0, 0.4)]), suite(&[(0.0, 1.2), (0.0, 1.5)])],
        // Tout mou.
        Panne::Degonfle => vec![suite(&[(-3.8, 4.0), (-3.2, 2.2), (-1.4, 1.6), (-0.8, -0.6), (0.6, -2.4), (2.4, -2.2), (3.4, -0.6), (3.0, 1.0), (2.2, -0.2), (1.4, -0.6), (1.2, 1.4), (2.6, 2.6), (3.6, 4.0), (-3.8, 4.0)]), suite(&[(3.2, 1.8), (3.4, 2.6)]), suite(&[(4.2, 1.2), (4.6, 2.0)])],
        Panne::Carton => vec![suite(&[(-3.4, -0.8), (-3.4, 4.0), (3.4, 4.0), (3.4, -0.8), (-3.4, -0.8)]), suite(&[(-3.4, -0.8), (-4.6, -2.8), (-0.4, -2.6), (0.0, -0.8)]), suite(&[(3.4, -0.8), (4.6, -2.8), (0.6, -2.6), (0.0, -0.8)]), suite(&[(-1.0, 1.6), (1.0, 1.6)])],
        // Un cadenas.
        Panne::Saisi => vec![suite(&[(-2.9, -0.6), (2.9, -0.6), (2.9, 4.0), (-2.9, 4.0), (-2.9, -0.6)]), arc(0.0, -0.8, 1.9, 3.2, 3.14, 6.28), arc(0.0, 1.2, 0.6, 0.6, 0.0, 6.28), suite(&[(0.0, 1.8), (0.0, 3.0)])],
    }
}
/// Ce qu'il ajoute, ou rien : un point d'exclamation, une rature, deux traits dessous, ou il l'entoure.
fn fioriture(g: u32) -> Vec<Vec<Vec2>> {
    match (de(g, 3) * 6.0) as u32 {
        0 => vec![suite(&[(6.0, -3.4), (5.8, 1.2)]), suite(&[(5.7, 2.9), (5.7, 3.3)])],
        1 => vec![suite(&[(-5.2, 3.4), (5.2, -3.4)])],
        2 => vec![suite(&[(-4.4, 4.8), (4.2, 4.6)]), suite(&[(-3.0, 5.7), (3.6, 5.5)])],
        3 => vec![(0..=20).map(|i| { let a = -2.4 + i as f32 * 0.335; v(a.cos() * (5.5 + i as f32 * 0.03), a.sin() * 4.2) }).collect()],
        _ => vec![],
    }
}
/// À main levée : un peu tourné, un peu plus grand ou plus petit, un peu à côté, et le trait tremble.
fn a_main_levee(t: Vec<Vec<Vec2>>, g: u32) -> Vec<Vec<Vec2>> {
    let (a, e, o) = (Vec2::from_angle((de(g, 5) - 0.5) * 0.2), 0.78 + 0.1 * de(g, 6), v(de(g, 7) - 0.5, (de(g, 8) - 0.5) * 0.5));
    let mut i = 20;
    t.into_iter().map(|t| t.into_iter().map(|p| { i += 2; a.rotate(p) * e + o + v(de(g, i) - 0.5, de(g, i + 1) - 0.5) * 0.42 + DESSIN }).collect()).collect()
}
fn longueur(t: &[Vec2]) -> f32 { t.windows(2).map(|w| w[0].distance(w[1])).sum() }
/// Les traits jusqu'à `q` de 0 à 1, et où en est la craie. D'un trait à l'autre, elle se lève et va un peu plus vite.
fn jusque(t: &[Vec<Vec2>], q: f32) -> (Vec<Vec<Vec2>>, Vec2, bool) {
    let saut = |i: usize| if i == 0 { 0.0 } else { t[i - 1][t[i - 1].len() - 1].distance(t[i][0]) * 0.6 };
    let total: f32 = (0..t.len()).map(|i| saut(i) + longueur(&t[i])).sum();
    let (mut reste, mut fait) = (total * q.clamp(0.0, 1.0), vec![]);
    for i in 0..t.len() {
        let s = saut(i); if reste < s { return (fait, t[i - 1][t[i - 1].len() - 1].lerp(t[i][0], reste / s), false); } reste -= s;
        let mut trait_ = vec![t[i][0]];
        for w in t[i].windows(2) { let d = w[0].distance(w[1]); if reste < d { let p = w[0].lerp(w[1], reste / d); trait_.push(p); fait.push(trait_); return (fait, p, true); } reste -= d; trait_.push(w[1]); }
        fait.push(trait_);
    }
    let fin = t.last().and_then(|t| t.last()).copied().unwrap_or(DESSIN); (fait, fin, false)
}

impl Note {
    /// Au début d'une histoire. La mouette, elle aussi, change un peu à chaque fois.
    pub fn vierge(graine: u32) -> Self { Note { panne: None, graine, avant: (None, graine), n: 0, serie: 0, age: 99.0 } }
    /// La note suivante. Jamais deux fois de suite la même manière.
    pub fn suivante(&self, panne: Option<Panne>, n: u8, graine: u32) -> Self {
        let mut g = graine; while self.n > 0 && Self::sorte(g) == Self::sorte(self.graine) { g = g.wrapping_add(7919); }
        Note { panne, graine: g, avant: (self.panne, self.graine), n, serie: if self.n == 0 { g } else { self.serie }, age: 0.0 }
    }
    fn sorte(g: u32) -> Maniere { use Maniere::*; [Normal, Vite, Applique, Casse, Trompe, Souffle][(de(g, 1) * MANIERES as f32) as usize % MANIERES as usize] }
    pub fn maniere(&self) -> Maniere { Self::sorte(self.graine) }
    pub fn duree(&self) -> f32 { self.gestes().iter().map(|g| g.0).sum() }
    /// Il avance avec le geste. S'il est dérangé, la note est finie quand on y revient.
    pub fn vieillir(&mut self, dt: f32, ecrit: bool) { if ecrit { self.age += dt; } else if self.age > 0.0 { self.age = 99.0; } }
    fn traits(&self) -> Vec<Vec<Vec2>> { a_main_levee(croquis(self.panne), self.graine) }
    fn plus(&self) -> Vec<Vec<Vec2>> { if self.panne.is_none() { vec![] } else { a_main_levee(fioriture(self.graine), self.graine) } }
    /// Le haut et le bas d'un bâton. Le cinquième barre les quatre autres.
    fn baton(&self, k: u8) -> (Vec2, Vec2) {
        let h = |i: i32| de(self.serie, 200 + k as i32 * 5 + i) - 0.5; let x = if k < 5 { -5.4 } else { 2.6 };
        let k = k % 5; if k == 4 { return (v(x - 1.3 + h(0) * 0.6, -12.2 + h(1)), v(x + 6.2 + h(2) * 0.6, -16.4 + h(3))); }
        let x = x + k as f32 * 1.6; (v(x + h(0) * 0.6, -17.6 + h(1) * 1.1), v(x + h(2) * 0.9, -11.8 + h(3) * 1.1))
    }
    /// Raté : bien trop penché.
    fn rate(&self) -> (Vec2, Vec2) { let (a, b) = self.baton(self.n - 1); (a + v(-1.6, 0.4), b + v(2.4, -1.4)) }
    fn gestes(&self) -> Vec<(f32, Geste)> {
        use Geste::*; use Maniere as M;
        let man = self.maniere(); let t = self.traits(); let p = self.plus(); let compte = (1..=PLEINE).contains(&self.n);
        let mut g = vec![(0.3, Approche), (0.75, Efface), (0.36, Prend)];
        if let Some(d) = t.first() { g.push((0.24, Vers(d[0]))); g.push(((t.iter().map(|t| longueur(t)).sum::<f32>() / 23.0).clamp(0.8, 1.7), Dessine)); }
        if man == M::Applique { g.push((0.8, Recule)); }
        if let (Some(d), true) = (p.first(), man != M::Vite) { g.push((0.2, Vers(d[0]))); g.push((0.4, Fioriture)); }
        if compte {
            let a = self.baton(self.n - 1).0;
            match man {
                M::Trompe => { let r = self.rate(); g.extend([(0.22, Vers(r.0)), (0.2, Rate), (0.5, Hesite), (0.45, Gomme), (0.2, Vers(a)), (0.3, Baton(0.0, 1.0))]); }
                M::Casse => g.extend([(0.22, Vers(a)), (0.16, Baton(0.0, 0.5)), (0.62, Casse), (0.24, Baton(0.5, 1.0))]),
                _ => g.extend([(0.22, Vers(a)), (0.24, Baton(0.0, 1.0))]),
            }
        }
        if man == M::Souffle { g.push((0.85, Souffle)); }
        g.push((0.36, Repose));
        let e = match man { M::Vite => 0.62, M::Applique => 0.9, _ => 0.8 }; for g in &mut g { g.0 *= e; }
        g
    }
    /// Le geste en cours, où il en est de 0 à 1, et tous les gestes.
    fn ou(&self) -> (usize, f32, Vec<(f32, Geste)>) {
        let g = self.gestes(); let mut a = self.age;
        for (i, (d, _)) in g.iter().enumerate() { if a < *d { return (i, a / d, g); } a -= d; }
        (g.len(), 1.0, g)
    }
    /// Où en est un geste : 0 pas commencé, 1 fini.
    fn fait(&self, o: &(usize, f32, Vec<(f32, Geste)>), quoi: impl Fn(Geste) -> bool) -> f32 {
        match o.2.iter().position(|g| quoi(g.1)) { Some(i) if i < o.0 => 1.0, Some(i) if i == o.0 => o.1, _ => 0.0 }
    }
    /// La pointe de la craie, ou le poing qui efface, dans le repère de l'ardoise. Et si elle touche.
    fn pointe(&self, i: usize, q: f32, g: &[(f32, Geste)]) -> (Vec2, bool) {
        let avant = |i: usize| if i == 0 { DESSIN } else { self.pointe(i - 1, 1.0, g).0 };
        let vers = |c: Vec2| { let k = lisse(q); (avant(i).lerp(c, k), false) };
        let frotte = |c: Vec2, r: f32| (c + v((q * 19.0).sin() * r, (q - 0.5) * r * 1.5), true);
        match g[i].1 {
            Geste::Approche => (DESSIN + v(0.0, -3.0), false),
            Geste::Efface => frotte(DESSIN, 4.2),
            Geste::Prend | Geste::Repose => vers(TABLETTE),
            Geste::Vers(p) => vers(p),
            Geste::Dessine => { let (_, p, c) = jusque(&self.traits(), q); (p, c) }
            Geste::Fioriture => { let (_, p, c) = jusque(&self.plus(), q); (p, c) }
            Geste::Baton(a, b) => { let (h, d) = self.baton(self.n - 1); (h.lerp(d, a + (b - a) * q), true) }
            Geste::Rate => { let (h, d) = self.rate(); (h.lerp(d, q), true) }
            Geste::Gomme => { let (h, d) = self.rate(); frotte((h + d) * 0.5, 2.2) }
            // La main redescend un peu, il regarde.
            Geste::Recule | Geste::Souffle => { let p = avant(i); (p.lerp(v(-5.0, -14.0), lisse(q / 0.25)), false) }
            // Le temps de comprendre, puis il y retourne : au bâton cassé, ou à effacer le raté.
            Geste::Hesite | Geste::Casse => {
                let p = avant(i); let apres = if g[i].1 == Geste::Casse { p } else { self.pointe(i + 1, 0.0, g).0 };
                (p.lerp(p + v(-3.4, 1.0), lisse(q / 0.3)).lerp(apres, lisse((q - 0.7) / 0.3)), false)
            }
        }
    }
}

fn repere() -> Affine2 { en(271.0, sol(271.0) + 1.0) * rot(-0.02) }
fn encours(m: &Monde) -> bool { m.note.n > 0 && m.heros.pose == Pose::Craie && m.note.age < m.note.duree() }

/// Ce que fait son corps pendant qu'il note.
pub struct Tenue { pub main: Vec2, pub pas: f32, pub recul: f32, pub souffle: f32, pub grogne: bool, pub tremble: f32 }
/// Combien il laisse entre sa main et la pointe.
const PRISE: Vec2 = vec2(-1.9, 1.3);
fn a_la_craie(g: Geste) -> bool { !matches!(g, Geste::Approche | Geste::Efface) }
pub fn tenue(m: &Monde) -> Option<Tenue> {
    if !encours(m) { return None; }
    let (i, q, g) = m.note.ou(); let geste = g[i].1; let (p, _) = m.note.pointe(i, q, &g);
    let p = repere().transform_point2(p) + if a_la_craie(geste) && geste != Geste::Gomme { PRISE } else { Vec2::ZERO };
    let fin = m.note.duree() - m.note.age;
    let bosse = |b: bool| if b { lisse(q / 0.22) * (1.0 - lisse((q - 0.8) / 0.2)) } else { 0.0 };
    Some(Tenue { main: p, pas: lisse(m.note.age / 0.4) * lisse(fin / 0.3), recul: bosse(geste == Geste::Recule), souffle: bosse(geste == Geste::Souffle), grogne: matches!(geste, Geste::Hesite | Geste::Casse | Geste::Gomme), tremble: if matches!(geste, Geste::Efface | Geste::Gomme) { (q * 19.0).cos() } else { 0.0 } })
}

/// La craie entre ses doigts. Quand elle casse, il lui en reste un bout.
pub fn en_main(m: &Monde, l: &Lumiere, main: Vec2, f: f32, ech_: f32) {
    if m.heros.pose != Pose::Craie { return; }
    let blanc = l.c(0xfffdf0);
    if !encours(m) { if m.note.n == 0 || m.note.age > m.note.duree() + 0.3 { ligne(main.x, main.y, main.x + 1.8, main.y - 1.2, 1.1, blanc); } return; }
    let o = m.note.ou(); let geste = o.2[o.0].1; if !a_la_craie(geste) || geste == Geste::Gomme || geste == Geste::Prend && o.1 < 0.8 { return; }
    let court = if m.note.maniere() == Maniere::Casse { m.note.fait(&o, |g| g == Geste::Casse) > 0.0 } else { false };
    let u = v(-PRISE.x * f, -PRISE.y) / ech_; let b = main + v(u.x * f, u.y);
    trait_(main, if court { main.lerp(b, 0.6) } else { b }, 1.1, blanc);
}

fn craie(l: &Lumiere) -> Color { mix(l.c(0xfffdf0), hex(0xfffdf0), 0.4) }
/// Un trait de craie : il appuie plus ou moins.
fn tracer(t: &[Vec2], g: u32, c: Color) {
    if t.len() < 2 { return; }
    ruban(&t.iter().enumerate().map(|(i, p)| (*p, 0.5 + 0.24 * de(g, 400 + i as i32))).collect::<Vec<_>>(), c);
}
fn un_croquis(l: &Lumiere, panne: Option<Panne>, g: u32, a: f32) {
    if a <= 0.0 { return; }
    let n = Note { panne, graine: g, ..Note::vierge(0) }; let c = alpha(craie(l), a);
    for t in n.traits() { tracer(&t, g, c); }
    if n.maniere() != Maniere::Vite { for t in n.plus() { tracer(&t, g, c); } }
}

/// L'ardoise en bois et sa tablette. La mouette habite dessus.
pub fn dessiner(m: &Monde, l: &Lumiere) {
    // Le phare lui est tombé dessus.
    if m.phare.panne == Some(Panne::TombeG) && m.phare.depuis > 0.93 { return; }
    let tremble = if m.phare.panne == Some(Panne::Ecroule) && m.phare.depuis < 1.6 { (m.t * 50.0).sin() * 0.6 } else { 0.0 };
    let n = &m.note; let o = n.ou(); let c = craie(l);
    avec(en(tremble, 0.0) * repere(), || {
        ovale(1.5, 0.4, 11.0, 1.5, alpha(l.o(0x4c5040), 0.4));
        for d in [-8.0, 8.0] { ligne(d, 0.6, d, -27.0, 1.6, l.o(0xa87c54)); }
        arrondi(-11.0, -28.5, 22.0, 20.0, 1.4, l.c(0xc8966a)); arrondi(-9.6, -27.1, 19.2, 17.2, 0.8, l.o(0x3f5a52)); arrondi(-9.6, -27.1, 19.2, 17.2, 0.8, alpha(l.c(0x55776a), 0.8));
        trace("M-13 -28L0 -34.500L13 -28L13 -26.200L0 -32.400L-13 -26.200Z", l.c(0xe1907a));
        let efface = n.fait(&o, |g| g == Geste::Efface);
        // Ce qui reste d'un coup de manche : un voile, jamais tout à fait parti.
        if n.n > 0 { for i in 0..3 { let k = ((efface * 3.0) - i as f32).clamp(0.0, 1.0); if k > 0.0 { let y = -25.0 + i as f32 * 2.4; courbe(v(-3.6, y), v(1.6, y - 1.4 + 2.0 * de(n.graine, 90 + i)), v(-3.6 + 10.4 * k, y + 0.6), 2.2, 2.6, alpha(c, 0.09)); } } }
        un_croquis(l, n.avant.0, n.avant.1, if n.n == 0 { 1.0 } else { 1.0 - lisse(efface) });
        if n.n > 0 {
            for t in jusque(&n.traits(), n.fait(&o, |g| g == Geste::Dessine)).0 { tracer(&t, n.graine, c); }
            let f = n.fait(&o, |g| g == Geste::Fioriture); if f > 0.0 { for t in jusque(&n.plus(), f).0 { tracer(&t, n.graine, c); } }
            for k in 0..n.n.min(PLEINE) {
                let (a, b) = n.baton(k); let der = k + 1 == n.n;
                let q = if !der { 1.0 } else if n.maniere() == Maniere::Casse { 0.5 * (n.fait(&o, |g| g == Geste::Baton(0.0, 0.5)) + n.fait(&o, |g| g == Geste::Baton(0.5, 1.0))) } else { n.fait(&o, |g| g == Geste::Baton(0.0, 1.0)) };
                if q > 0.0 { trait_(a, a.lerp(b, q), 0.9, c); }
            }
            // Le bâton raté, et la trace qu'il laisse.
            let r = n.fait(&o, |g| g == Geste::Rate); if r > 0.0 { let (a, b) = n.rate(); let e = n.fait(&o, |g| g == Geste::Gomme); trait_(a, a.lerp(b, r), 0.9 + e, alpha(c, 1.0 - 0.9 * e)); }
        }
        // La tablette, et la craie quand il ne l'a pas.
        arrondi(-9.0, -9.4, 18.0, 1.5, 0.6, l.c(0xd8a878));
        let prise = m.heros.pose == Pose::Craie && !encours(m) || n.n > 0 && n.fait(&o, |g| g == Geste::Prend) >= 0.8 && n.fait(&o, |g| g == Geste::Repose) < 0.9;
        if !prise { let court = n.n > 0 && n.maniere() == Maniere::Casse && o.0 > 2; arrondi(TABLETTE.x - 1.0, -10.4, if court { 1.6 } else { 2.8 }, 1.1, 0.5, l.c(0xfffdf0)); }
    });
    poussiere(m, l, &o);
}

/// La poudre qui tombe sous la craie, le nuage quand il souffle, et le bout cassé, qui reste dans l'herbe.
fn poussiere(m: &Monde, l: &Lumiere, o: &(usize, f32, Vec<(f32, Geste)>)) {
    let n = &m.note; if n.n == 0 { return; }
    let r = repere(); let c = l.c(0xfffdf0);
    if let Some((_, geste)) = o.2.get(o.0) {
        let (p, touche) = n.pointe(o.0, o.1, &o.2);
        if touche && encours(m) { let p = r.transform_point2(p); for j in 0..5 { let k = (m.t * 1.9 + j as f32 * 0.2).fract(); rond(p.x + (de(n.graine, 500 + j) - 0.5) * 3.0, p.y + 0.6 + k * k * 8.0, 0.32, alpha(c, 0.75 * (1.0 - k))); } }
        if *geste == Geste::Souffle { let q = o.1; for i in 0..9 { let k = ((q - 0.36) * 1.9 - i as f32 * 0.03).clamp(0.0, 1.0); if k > 0.0 && k < 1.0 { let h = de(n.graine, 520 + i); let p = r.transform_point2(DESSIN); rond(p.x + 1.0 + k * (8.0 + h * 9.0), p.y + (h - 0.5) * 8.0 - k * 5.0, 1.0 + k * 2.6, alpha(c, 0.42 * (1.0 - k))); } } }
    }
    if n.maniere() == Maniere::Casse {
        let k = n.fait(o, |g| g == Geste::Casse); if k <= 0.0 { return; }
        let i = o.2.iter().position(|g| g.1 == Geste::Casse).unwrap_or(0); let d = o.2[i].0; let s = k * d;
        // Il tombe, il rebondit une fois, il roule.
        let a = r.transform_point2(n.baton(n.n - 1).0.lerp(n.baton(n.n - 1).1, 0.5)); let bas = sol(a.x) + 1.2; let h = bas - a.y;
        let (y, x) = if s < 0.34 { (a.y + h * (s / 0.34).powi(2), s * 5.0) } else if s < 0.6 { let u = (s - 0.34) / 0.26; (bas - 12.0 * u * (1.0 - u), 1.7 + u * 2.4) } else { (bas, 4.1 + 0.8 * lisse((s - 0.6) / 0.15)) };
        avec(en(a.x + x, y) * rot(s.min(0.6) * 14.0), || trait_(v(-0.8, 0.0), v(0.8, 0.0), 1.1, c));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const TOUTES: [Panne; 14] = [Panne::Ampoule, Panne::Vitres, Panne::Courant, Panne::Toit, Panne::Trou, Panne::Penche, Panne::Casse, Panne::Ecroule, Panne::TombeG, Panne::TombeD, Panne::Explose, Panne::Degonfle, Panne::Carton, Panne::Saisi];

    #[test]
    fn les_notes() {
        let mut n = Note::vierge(0); let (mut vues, mut durees) = (vec![], vec![]);
        for i in 0..400u32 {
            let avant = n; n = n.suivante(Some(TOUTES[i as usize % 14]), (i % 12) as u8 + 1, i * 977 + 5);
            assert!(i == 0 || n.maniere() != avant.maniere(), "deux fois {:?}", n.maniere());
            if !vues.contains(&n.maniere()) { vues.push(n.maniere()); }
            assert!((1.6..5.4).contains(&n.duree()), "{} s, {:?}", n.duree(), n.maniere());
            durees.push(n.duree());
            // Tout tient sur l'ardoise, et la main ne saute jamais.
            for t in n.traits().iter().chain(&n.plus()).flatten() { assert!(t.x.abs() < 9.6 && (-27.1..-17.3).contains(&t.y), "{:?} {t}", n.panne); }
            for k in 0..n.n.min(PLEINE) { let (a, b) = n.baton(k); assert!(a.x.abs().max(b.x.abs()) < 9.4 && a.y.max(b.y) < -10.4, "{k} {a} {b}"); }
            let mut p: Option<Vec2> = None;
            while n.age < n.duree() - 0.02 { let (i, q, g) = n.ou(); let (ici, _) = n.pointe(i, q, &g); if let Some(p) = p { assert!(p.distance(ici) < 3.2, "{:?} {:?} {}", n.maniere(), g[i].1, p.distance(ici)); } p = Some(ici); n.vieillir(1.0 / 60.0, true); }
        }
        println!("{:.1} s en moyenne, {:.1} au plus", durees.iter().sum::<f32>() / 400.0, durees.iter().fold(0.0f32, |a, b| a.max(*b)));
        assert_eq!(vues.len(), 6);
        // Dérangé au milieu, tout est écrit quand on revient.
        let mut n = Note::vierge(0).suivante(Some(Panne::Toit), 1, 3); n.vieillir(0.5, true); n.vieillir(0.1, false); let o = n.ou(); assert_eq!(n.fait(&o, |g| g == Geste::Repose), 1.0);
    }
}
