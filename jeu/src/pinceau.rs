//! Un petit moteur de dessin vectoriel : tracés façon SVG, dégradés, halos, traits arrondis.
//! Tout passe par un tampon de triangles envoyé à la carte graphique en quelques fois.
use lyon_tessellation::math::point;
use lyon_tessellation::path::Path;
use lyon_tessellation::{BuffersBuilder, FillOptions, FillTessellator, FillVertex, VertexBuffers};
use macroquad::models::{draw_mesh, Mesh, Vertex};
use macroquad::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub fn hex(c: u32) -> Color { Color::from_rgba((c >> 16) as u8, (c >> 8) as u8, c as u8, 255) }
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}
pub fn alpha(c: Color, a: f32) -> Color { Color::new(c.r, c.g, c.b, c.a * a) }
pub fn hasard(n: i32) -> f32 {
    let x = (n as u32).wrapping_mul(0x9E37_79B1);
    let x = (x ^ (x >> 15)).wrapping_mul(0x85EB_CA77);
    ((x ^ (x >> 13)) & 0xffff) as f32 / 65535.0
}
pub fn lisse(k: f32) -> f32 { let k = k.clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }

/// Couleur unie, ou dégradé vertical / horizontal dans le repère de la forme.
#[derive(Clone, Copy)]
pub enum P { U(Color), V(f32, Color, f32, Color), H(f32, Color, f32, Color) }
impl From<Color> for P { fn from(c: Color) -> P { P::U(c) } }
impl P {
    fn en(&self, p: Vec2) -> Color {
        match *self {
            P::U(c) => c,
            P::V(a, ca, b, cb) => mix(ca, cb, (p.y - a) / (b - a)),
            P::H(a, ca, b, cb) => mix(ca, cb, (p.x - a) / (b - a)),
        }
    }
}

type Forme = Rc<(Vec<Vec2>, Vec<u16>)>;
struct Etat { m: Affine2, w: Affine2, coupe: f32, v: Vec<Vertex>, i: Vec<u16>, cache: HashMap<(usize, usize), Forme>, tess: FillTessellator }
thread_local!(static E: RefCell<Etat> = RefCell::new(Etat {
    m: Affine2::IDENTITY, w: Affine2::IDENTITY, coupe: f32::MAX, v: vec![], i: vec![], cache: HashMap::new(), tess: FillTessellator::new(),
}));

pub fn vider() {
    let (v, i) = E.with(|e| { let mut e = e.borrow_mut(); (std::mem::take(&mut e.v), std::mem::take(&mut e.i)) });
    if !i.is_empty() { draw_mesh(&Mesh { vertices: v, indices: i, texture: None }); }
}
fn ajouter(pts: &[Vec2], idx: &[u16], c: impl Fn(usize, Vec2) -> Color) {
    if pts.is_empty() { return; }
    if E.with(|e| { let e = e.borrow(); e.v.len() + pts.len() > 9000 || e.i.len() + idx.len() > 28000 }) { vider(); }
    E.with(|e| {
        let mut e = e.borrow_mut();
        let base = e.v.len() as u16;
        let (m, w, coupe) = (e.m, e.w, e.coupe);
        for (k, p) in pts.iter().enumerate() {
            let q = m.transform_point2(*p); let q = w.transform_point2(vec2(q.x, q.y.min(coupe)));
            e.v.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, c(k, *p)));
        }
        e.i.extend(idx.iter().map(|i| i + base));
    });
}

/// Tout le décor d'un bloc : la vue recule, s'approche ou se retourne. Les coupes suivent.
pub fn decor_entier(w: Affine2, f: impl FnOnce()) {
    let av = E.with(|e| std::mem::replace(&mut e.borrow_mut().w, w));
    f();
    E.with(|e| e.borrow_mut().w = av);
}
/// Dessine dans un repère déplacé, tourné ou agrandi.
pub fn avec(m: Affine2, f: impl FnOnce()) {
    let av = E.with(|e| { let mut e = e.borrow_mut(); let a = e.m; e.m = a * m; a });
    f();
    E.with(|e| e.borrow_mut().m = av);
}
pub fn en(x: f32, y: f32) -> Affine2 { Affine2::from_translation(vec2(x, y)) }
pub fn ech(x: f32, y: f32) -> Affine2 { Affine2::from_scale(vec2(x, y)) }
pub fn rot(a: f32) -> Affine2 { Affine2::from_angle(a) }
/// Aplatit tout ce qui dépasse sous cette ligne : base plate d'un nuage, corps qui sort de l'eau.
pub fn coupe(y: f32, f: impl FnOnce()) {
    let av = E.with(|e| std::mem::replace(&mut e.borrow_mut().coupe, y));
    f();
    E.with(|e| e.borrow_mut().coupe = av);
}

fn trianguler(b: &Path) -> (Vec<Vec2>, Vec<u16>) {
    let mut g: VertexBuffers<Vec2, u16> = VertexBuffers::new();
    E.with(|e| {
        let _ = e.borrow_mut().tess.tessellate_path(b, &FillOptions::tolerance(0.04), &mut BuffersBuilder::new(&mut g, |v: FillVertex| { let p = v.position(); vec2(p.x, p.y) }));
    });
    (g.vertices, g.indices)
}

/// Lit un tracé SVG (M L H V C Q Z, majuscules ou minuscules).
fn lire(d: &str) -> Path {
    let mut b = Path::builder();
    let (mut c, mut o, mut ouvert) = (vec2(0.0, 0.0), vec2(0.0, 0.0), false);
    let (mut cmd, mut n): (char, Vec<f32>) = (' ', vec![]);
    let mut s = d.chars().peekable();
    loop {
        while s.peek().is_some_and(|k| k.is_whitespace() || *k == ',') { s.next(); }
        let Some(&k) = s.peek() else { break };
        if k.is_ascii_alphabetic() {
            s.next(); cmd = k; n.clear();
            if k == 'Z' || k == 'z' { if ouvert { b.end(true); ouvert = false; } c = o; }
            continue;
        }
        let mut t = String::new();
        while let Some(&k) = s.peek() {
            if k.is_ascii_digit() || (k == '-' && t.is_empty()) || (k == '.' && !t.contains('.')) { t.push(k); s.next(); } else { break; }
        }
        n.push(t.parse().unwrap_or_else(|_| panic!("tracé illisible : {d}")));
        let r = cmd.is_ascii_lowercase();
        let p = |i: usize, n: &[f32]| { let q = vec2(n[i], n[i + 1]); if r { q + c } else { q } };
        let pt = |v: Vec2| point(v.x, v.y);
        let fait = match (cmd.to_ascii_uppercase(), n.len()) {
            ('M', 2) => { if ouvert { b.end(false); } c = p(0, &n); o = c; b.begin(pt(c)); ouvert = true; cmd = if r { 'l' } else { 'L' }; true }
            ('L', 2) => { c = p(0, &n); b.line_to(pt(c)); true }
            ('H', 1) => { c.x = if r { c.x + n[0] } else { n[0] }; b.line_to(pt(c)); true }
            ('V', 1) => { c.y = if r { c.y + n[0] } else { n[0] }; b.line_to(pt(c)); true }
            ('Q', 4) => { let q = p(0, &n); let f = p(2, &n); b.quadratic_bezier_to(pt(q), pt(f)); c = f; true }
            ('C', 6) => { let q = p(0, &n); let q2 = p(2, &n); let f = p(4, &n); b.cubic_bezier_to(pt(q), pt(q2), pt(f)); c = f; true }
            _ => false,
        };
        if fait { n.clear(); }
    }
    if ouvert { b.end(true); }
    b.build()
}

/// Remplit un tracé SVG. Les triangles sont calculés une fois pour toutes.
pub fn trace(d: &'static str, p: impl Into<P>) {
    let cle = (d.as_ptr() as usize, d.len());
    let f = E.with(|e| e.borrow().cache.get(&cle).cloned());
    let f = f.unwrap_or_else(|| { let f = Rc::new(trianguler(&lire(d))); E.with(|e| e.borrow_mut().cache.insert(cle, f.clone())); f });
    let p = p.into();
    ajouter(&f.0, &f.1, |_, q| p.en(q));
}
/// Polygone quelconque, recalculé à chaque image.
pub fn forme(pts: &[Vec2], p: impl Into<P>) {
    if pts.len() < 3 { return; }
    let mut b = Path::builder();
    b.begin(point(pts[0].x, pts[0].y));
    for q in &pts[1..] { b.line_to(point(q.x, q.y)); }
    b.end(true);
    let (v, i) = trianguler(&b.build());
    let p = p.into();
    ajouter(&v, &i, |_, q| p.en(q));
}
/// Polygone convexe : rapide.
pub fn poly(pts: &[Vec2], p: impl Into<P>) {
    let p = p.into();
    let i: Vec<u16> = (1..pts.len() as u16 - 1).flat_map(|k| [0, k, k + 1]).collect();
    ajouter(pts, &i, |_, q| p.en(q));
}
pub fn rect(x: f32, y: f32, l: f32, h: f32, p: impl Into<P>) { poly(&[vec2(x, y), vec2(x + l, y), vec2(x + l, y + h), vec2(x, y + h)], p); }
pub fn arrondi(x: f32, y: f32, l: f32, h: f32, r: f32, p: impl Into<P>) {
    let r = r.min(l / 2.0).min(h / 2.0);
    let mut v = Vec::with_capacity(28);
    for (k, (cx, cy)) in [(x + l - r, y + h - r), (x + r, y + h - r), (x + r, y + r), (x + l - r, y + r)].into_iter().enumerate() {
        for j in 0..=6 { let a = (k as f32 + j as f32 / 6.0) * std::f32::consts::FRAC_PI_2; v.push(vec2(cx + a.cos() * r, cy + a.sin() * r)); }
    }
    poly(&v, p);
}
pub fn ovale(cx: f32, cy: f32, rx: f32, ry: f32, p: impl Into<P>) {
    let n = (12.0 + rx.abs().max(ry.abs()).sqrt() * 7.0).min(90.0) as usize;
    let v: Vec<Vec2> = (0..n).map(|k| { let a = k as f32 / n as f32 * std::f32::consts::TAU; vec2(cx + a.cos() * rx, cy + a.sin() * ry) }).collect();
    poly(&v, p);
}
pub fn rond(x: f32, y: f32, r: f32, p: impl Into<P>) { ovale(x, y, r, r, p); }

/// Une nappe de couleur d'un seul tenant, de `n` colonnes et `r` rangs : les points sont partagés, donc aucun raccord ne se voit, même transparent.
pub fn nappe(n: usize, r: usize, f: impl Fn(usize, usize) -> (Vec2, Color)) {
    let (v, c): (Vec<Vec2>, Vec<Color>) = (0..=n).flat_map(|i| (0..=r).map(move |j| (i, j))).map(|(i, j)| f(i, j)).unzip();
    let mut t: Vec<u16> = Vec::with_capacity(n * r * 6);
    for i in 0..n { for j in 0..r { let a = (i * (r + 1) + j) as u16; let b = a + r as u16 + 1; t.extend([a, b, b + 1, a, b + 1, a + 1]); } }
    ajouter(&v, &t, |k, _| c[k]);
}

/// Lueur qui s'éteint en douceur vers le bord.
pub fn lueur(x: f32, y: f32, rx: f32, ry: f32, c: Color, force: f32) {
    const N: usize = 40;
    let paliers = [(0.0, 1.0), (0.18, 0.78), (0.4, 0.42), (0.68, 0.13), (1.0, 0.0)];
    let mut v = vec![vec2(x, y)];
    let mut i: Vec<u16> = vec![];
    for (k, (r, _)) in paliers.iter().enumerate().skip(1) {
        for j in 0..N { let a = j as f32 / N as f32 * std::f32::consts::TAU; v.push(vec2(x + a.cos() * rx * r, y + a.sin() * ry * r)); }
        let (b, n) = ((1 + (k - 1) * N) as u16, N as u16);
        for j in 0..n {
            let s = (j + 1) % n;
            if k == 1 { i.extend([0, b + j, b + s]); } else { let a = b - n; i.extend([a + j, b + j, b + s, a + j, b + s, a + s]); }
        }
    }
    ajouter(&v, &i, |k, _| alpha(c, force * if k == 0 { 1.0 } else { paliers[1 + (k - 1) / N].1 }));
}

/// Trait à bouts ronds passant par des points, d'épaisseur variable.
pub fn ruban(pts: &[(Vec2, f32)], c: impl Into<P>) {
    let p = c.into();
    let n = pts.len();
    if n < 2 { return; }
    let (mut v, mut i): (Vec<Vec2>, Vec<u16>) = (vec![], vec![]);
    for k in 0..n {
        let d = (pts[(k + 1).min(n - 1)].0 - pts[k.max(1) - 1].0).normalize_or_zero();
        let o = vec2(-d.y, d.x) * pts[k].1 * 0.5;
        v.push(pts[k].0 + o); v.push(pts[k].0 - o);
        if k > 0 { let b = (k * 2) as u16; i.extend([b - 2, b - 1, b, b - 1, b + 1, b]); }
    }
    for (k, d) in [(0, -1.0), (n - 1, 1.0)] {
        let t = if k == 0 { pts[1].0 - pts[0].0 } else { pts[n - 1].0 - pts[n - 2].0 };
        let a = t.y.atan2(t.x) + if d < 0.0 { std::f32::consts::PI } else { 0.0 };
        let b = v.len() as u16;
        v.push(pts[k].0);
        for j in 0..=8 { let a = a - 1.5708 + j as f32 / 8.0 * 3.1416; v.push(pts[k].0 + vec2(a.cos(), a.sin()) * pts[k].1 * 0.5); if j > 0 { i.extend([b, b + j, b + j + 1]); } }
    }
    ajouter(&v, &i, |_, q| p.en(q));
}
pub fn trait_(a: Vec2, b: Vec2, e: f32, c: impl Into<P>) { ruban(&[(a, e), (b, e)], c); }
pub fn ligne(x0: f32, y0: f32, x1: f32, y1: f32, e: f32, c: impl Into<P>) { trait_(vec2(x0, y0), vec2(x1, y1), e, c); }
/// Courbe de Bézier quadratique, de l'épaisseur e0 à e1.
pub fn courbe(a: Vec2, b: Vec2, c: Vec2, e0: f32, e1: f32, p: impl Into<P>) {
    let v: Vec<(Vec2, f32)> = (0..=12).map(|i| { let k = i as f32 / 12.0; (a * (1.0 - k) * (1.0 - k) + b * 2.0 * k * (1.0 - k) + c * k * k, e0 + (e1 - e0) * k) }).collect();
    ruban(&v, p);
}
/// Bande horizontale dont le bord haut suit une fonction, jusqu'à la ligne `bas`.
pub fn bande(x0: f32, x1: f32, pas: f32, haut: impl Fn(f32) -> f32, bas: impl Fn(f32) -> f32, p: impl Into<P>) {
    let p = p.into();
    let n = ((x1 - x0) / pas).ceil() as usize;
    let (mut v, mut i): (Vec<Vec2>, Vec<u16>) = (vec![], vec![]);
    for k in 0..=n {
        let x = (x0 + k as f32 * pas).min(x1);
        v.push(vec2(x, haut(x))); v.push(vec2(x, bas(x)));
        if k > 0 { let b = (k * 2) as u16; i.extend([b - 2, b - 1, b, b - 1, b + 1, b]); }
    }
    ajouter(&v, &i, |_, q| p.en(q));
}
/// Étoile à quatre branches.
pub fn eclat(x: f32, y: f32, r: f32, c: Color) {
    let v: Vec<Vec2> = (0..8).map(|k| { let a = k as f32 * 0.7854 - 1.5708; let r = if k % 2 == 0 { r } else { r * 0.2 }; vec2(x + a.cos() * r, y + a.sin() * r) }).collect();
    forme(&v, c);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn un_carre_svg() {
        let (v, i) = trianguler(&lire("M0 0h10v10H0Z"));
        let s: f32 = i.chunks(3).map(|t| { let (a, b, c) = (v[t[0] as usize], v[t[1] as usize], v[t[2] as usize]); ((b - a).perp_dot(c - a) / 2.0).abs() }).sum();
        assert!((s - 100.0).abs() < 0.01, "{s}");
    }
}
