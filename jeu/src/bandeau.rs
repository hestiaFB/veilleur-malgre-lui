//! La météo au-dessus de l'île dans les applications Linux et Windows : l'heure, le bulletin et le temps du moment.
//! Le même dessin que la page web (web/dehors.html) et que la carte Home Assistant. Et les lettres du panneau des réglages.
use crate::annonce::{self, Annonce};
use chrono::{DateTime, Datelike, Timelike};
use macroquad::prelude::*;

const NUIT: Color = Color::new(0.047, 0.067, 0.125, 1.0);

#[derive(Clone, Copy, PartialEq)]
pub enum Graisse { Fine, Moyenne, Forte }

pub struct Lettres { polices: [Font; 3], ombre: Texture2D, voile: Texture2D }

fn avec(c: Color, a: f32) -> Color { Color { a, ..c } }
/// Entre deux repères : (place, valeur), dans l'ordre.
fn entre(l: &[(f32, f32)], x: f32) -> f32 {
    l.windows(2).find(|p| x <= p[1].0).map_or(0.0, |p| p[0].1 + (p[1].1 - p[0].1) * ((x - p[0].0) / (p[1].0 - p[0].0)).clamp(0.0, 1.0))
}
pub fn plaque(r: Rect, rayon: f32, c: Color) {
    draw_rectangle(r.x + rayon, r.y, r.w - 2.0 * rayon, r.h, c);
    for x in [r.x, r.x + r.w - rayon] { draw_rectangle(x, r.y + rayon, rayon, r.h - 2.0 * rayon, c); }
    for (x, y, a) in [(r.x + rayon, r.y + rayon, 180.0), (r.right() - rayon, r.y + rayon, 270.0), (r.right() - rayon, r.bottom() - rayon, 0.0), (r.x + rayon, r.bottom() - rayon, 90.0)] {
        let p = |i: f32| { let a = (a + i * 90.0 / 12.0_f32).to_radians(); vec2(x + a.cos() * rayon, y + a.sin() * rayon) };
        for i in 0..12 { draw_triangle(vec2(x, y), p(i as f32), p(i as f32 + 1.0), c); }
    }
}
/// Une icône de assets/temps.json, dans un carré de côté `taille`.
pub fn icone(nom: &str, x: f32, y: f32, taille: f32) {
    let k = taille / 24.0;
    for forme in annonce::icone(nom) {
        let v = |i: usize| forme[i].as_f64().unwrap_or(0.0) as f32 * k;
        let c = match forme[1].as_str() { Some("soleil") => hexa(0xffd05c), Some("lune") => hexa(0xffe9b0), Some("gris") => hexa(0xb9c3da), Some("eau") => hexa(0x8fd0ff), _ => hexa(0xf4f6fc) };
        let rond = |x: f32, y: f32, r: f32| draw_poly(x, y, 32, r, 0.0, c);
        if forme[0] == "rond" { rond(x + v(2), y + v(3), v(4)); continue; }
        let points: Vec<Vec2> = (3..forme.as_array().map_or(3, |l| l.len())).step_by(2).map(|i| vec2(x + v(i), y + v(i + 1))).collect();
        for p in &points { rond(p.x, p.y, v(2) / 2.0); }
        for p in points.windows(2) { draw_line(p[0].x, p[0].y, p[1].x, p[1].y, v(2), c); }
    }
}
fn hexa(c: u32) -> Color { Color::from_hex(c) }

impl Lettres {
    pub fn new() -> Lettres {
        let police = |o: &[u8]| load_ttf_font_from_bytes(o).expect("police du panneau");
        let degrade = |w: u16, h: u16, f: &dyn Fn(f32, f32) -> f32| {
            let mut im = Image::gen_image_color(w, h, avec(NUIT, 0.0));
            for y in 0..h { for x in 0..w { im.set_pixel(x as u32, y as u32, avec(NUIT, f(x as f32 / (w - 1) as f32, y as f32 / (h - 1).max(1) as f32))); } }
            let t = Texture2D::from_image(&im); t.set_filter(FilterMode::Linear); t
        };
        Lettres {
            polices: [police(include_bytes!("../../custom_components/hestia_keeper/frontend/manrope-400.ttf")), police(include_bytes!("../../custom_components/hestia_keeper/frontend/manrope-500.ttf")), police(include_bytes!("../../custom_components/hestia_keeper/frontend/manrope-700.ttf"))],
            ombre: degrade(128, 128, &|x, y| entre(&[(0.0, 0.62), (0.25, 0.56), (0.5, 0.42), (0.8, 0.14), (1.0, 0.0)], x.hypot(y))),
            voile: degrade(2, 128, &|_, y| entre(&[(0.0, 0.6), (0.6, 0.45), (1.0, 0.0)], y)),
        }
    }
    /// Écrit et répond la largeur. Les lettres sont dessinées à la finesse de l'écran.
    pub fn mot(&self, t: &str, x: f32, y: f32, taille: f32, g: Graisse, c: Color) -> f32 {
        let d = screen_dpi_scale();
        draw_text_ex(t, x, y, TextParams { font: Some(&self.polices[g as usize]), font_size: (taille * d).round() as u16, font_scale: 1.0 / d, color: c, ..Default::default() }).width
    }
    pub fn large(&self, t: &str, taille: f32, g: Graisse) -> f32 {
        let d = screen_dpi_scale();
        measure_text(t, Some(&self.polices[g as usize]), (taille * d).round() as u16, 1.0 / d).width
    }
    /// Coupe un texte en lignes d'au plus `large`. Une espace insécable ne se coupe pas.
    pub fn replier(&self, t: &str, taille: f32, g: Graisse, large: f32) -> Vec<String> {
        let mut l: Vec<String> = vec![];
        for m in t.split(' ').filter(|m| !m.is_empty()) {
            match l.last_mut() {
                Some(d) if self.large(&format!("{d} {m}"), taille, g) <= large => { d.push(' '); d.push_str(m); }
                _ => l.push(m.into()),
            }
        }
        l
    }
    /// En blanc sur le ciel, avec une ombre douce qui garde les lettres lisibles.
    fn clair(&self, t: &str, x: f32, y: f32, taille: f32, g: Graisse) -> f32 {
        for (dx, dy, a) in [(-1.2, 0.4, 0.16), (1.2, 0.4, 0.16), (0.0, -0.8, 0.12), (0.0, 1.0, 0.45)] { self.mot(t, x + dx, y + dy, taille, g, avec(NUIT, a)); }
        self.mot(t, x, y, taille, g, WHITE)
    }

    /// La météo au-dessus de l'île. Rien d'autre que l'heure tant qu'aucun temps n'est relevé.
    pub fn bandeau(&self, lieu: Option<&str>, a: Option<&Annonce>) {
        use Graisse::*;
        let (w, h) = (screen_width(), screen_height());
        let (debout, petit) = (w / h <= 0.8, h <= 300.0);
        let u = if petit { 12.0 } else if debout { (w * 0.037).clamp(13.0, 26.0) } else { (w.min(h) * 0.019).clamp(12.0, 36.0) };
        let (jour, heure) = maintenant(a.and_then(|a| a.decalage));
        let bulletin = a.filter(|_| !petit).map_or("", |a| &a.bulletin);
        let bulletin = self.replier(bulletin, u, Moyenne, if debout { w - 3.2 * u } else { (25.0 * u).min(w * 0.55) });
        let (x, grande) = (if petit { u } else { 1.6 * u }, if petit { 2.6 } else { 4.0 });
        // La fin des lettres de gauche, pour l'ombre derrière elles.
        let ligne_heure = if petit { 0.8 } else { 1.25 } * u + if debout { 3.3 } else { 2.2 } * u + grande * 0.84 * u;
        let bas = ligne_heure + if bulletin.is_empty() { 0.6 * u } else { (2.4 + 1.5 * bulletin.len() as f32) * u + if debout { 1.6 * u } else { 0.0 } };
        let voir = |t: &Texture2D, l: f32, h: f32| draw_texture_ex(t, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(l, h)), ..Default::default() });
        if debout { voir(&self.voile, w, bas * 1.4); } else { voir(&self.ombre, w * 0.72, (bas + 3.5 * u) * 1.4); }

        let tete = if petit { 1.9 } else { 2.55 } * u;
        let fin = lieu.map_or(x, |l| x + self.clair(l, x, tete, 1.3 * u, Forte) + 0.7 * u);
        if debout && lieu.is_some() { self.clair(&jour, x, tete + 1.5 * u, u, Moyenne); } else { self.clair(&jour, fin, tete, u, Moyenne); }
        self.clair(&heure, x, ligne_heure, grande * u, Fine);
        if !bulletin.is_empty() {
            let y = ligne_heure + if debout { 3.4 } else { 1.8 } * u;
            self.clair("BULLETIN DU JOUR", x, y, 0.8 * u, Forte);
            for (i, l) in bulletin.iter().enumerate() { self.clair(l, x, y + (1.7 + 1.5 * i as f32) * u, u, Moyenne); }
        }

        // Le cadre « En ce moment », accroché en haut à droite.
        let Some(a) = a else { return };
        let mots = self.replier(&a.mots, u, Forte, 10.0 * u);
        let large_mots = mots.iter().map(|l| self.large(l, u, Forte)).fold(0.0, f32::max) + 2.0 * u;
        let (gros, signe) = (if petit { 2.5 } else { 3.6 } * u, if petit { 1.0 } else { 1.01 } * u);
        let large_degres = self.large(&a.degres, gros, Fine);
        let titre = if petit { "" } else { "EN CE MOMENT" };
        let dedans = large_mots.max(self.large(titre, 0.8 * u, Forte)).max(large_degres + 3.0 * u).max(self.large(&a.etendue, 0.92 * u, Moyenne) + 1.0 * u);
        let droite = w - x - 1.0 * u;
        let mut y = if petit { 0.2 } else { 1.75 } * u;
        let haut_cadre = y + (1.55 + 1.3 * (mots.len() - 1) as f32) * u + gros * 0.98 + if a.etendue.is_empty() { 0.9 } else { 2.3 } * u;
        let cadre = Rect::new(droite - dedans - 1.2 * u, -20.0, dedans + 2.2 * u, haut_cadre + 20.0);
        plaque(Rect::new(cadre.x - 1.0, cadre.y, cadre.w + 2.0, cadre.h + 1.0), 17.0, avec(WHITE, 0.08));
        plaque(cadre, 16.0, avec(NUIT, 0.5));
        if !titre.is_empty() { self.clair(titre, droite - self.large(titre, 0.8 * u, Forte), y, 0.8 * u, Forte); }
        icone(&a.icone, droite - large_mots, y + 0.4 * u, 1.6 * u);
        for l in &mots { y += 1.55 * u; self.clair(l, droite - self.large(l, u, Forte), y, u, Forte); y -= 0.25 * u; }
        y += 0.25 * u + gros * 0.98;
        let milieu = droite - 1.5 * u - large_degres / 2.0;
        self.clair(&a.degres, milieu - large_degres / 2.0, y, gros, Fine);
        self.clair("°C", milieu + large_degres / 2.0 + 0.2 * u, y - gros * 0.52, signe, Moyenne);
        if !a.etendue.is_empty() { self.clair(&a.etendue, milieu - self.large(&a.etendue, 0.92 * u, Moyenne) / 2.0, y + 1.5 * u, 0.92 * u, Moyenne); }
    }
}

/// « Dimanche 27 décembre » et « 18:45 », à l'heure du lieu, sinon à celle de l'ordinateur.
fn maintenant(decalage: Option<i64>) -> (String, String) {
    let t = match decalage { Some(d) => chrono::Utc::now().timestamp() + d, None => crate::plateforme::horloge().0 };
    ecrire_heure(t)
}
fn ecrire_heure(t: i64) -> (String, String) {
    let t = DateTime::from_timestamp(t, 0).unwrap_or_default();
    let jour = ["Lundi", "Mardi", "Mercredi", "Jeudi", "Vendredi", "Samedi", "Dimanche"][t.weekday().num_days_from_monday() as usize];
    let mois = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"][t.month0() as usize];
    (format!("{jour} {} {mois}", t.day()), format!("{:02}:{:02}", t.hour(), t.minute()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn l_heure_en_toutes_lettres() { assert_eq!(ecrire_heure(1_798_397_100 + 3600), ("Dimanche 27 décembre".into(), "19:45".into())); }
}
