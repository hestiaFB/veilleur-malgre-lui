//! Les boutons et le cadre des réglages, dessinés par-dessus l'île dans les applications Linux et Windows. La page web a les siens.
use crate::meteo::{self, Choix, Lieu};
use macroquad::prelude::*;
use std::sync::mpsc::{channel, Receiver, TryRecvError};

const PAPIER: Color = Color::new(1.0, 0.992, 0.965, 1.0);
const ENCRE: Color = Color::new(0.204, 0.251, 0.361, 1.0);
const SABLE: Color = Color::new(1.0, 0.933, 0.839, 1.0);
const PECHE: Color = Color::new(1.0, 0.851, 0.675, 1.0);
const FOCUS: Color = Color::new(0.969, 0.604, 0.298, 1.0);

/// Ce que l'appui sur un bouton demande au jeu.
#[derive(Clone, Copy, PartialEq)]
pub enum Geste { Suivant, PleinEcran, Quitter }

pub struct Panneau {
    pub ouvert: bool,
    choix: Choix,
    saisie: String, resultats: Vec<Lieu>, choisi: usize, message: String,
    recherche: Option<Receiver<Result<Vec<Lieu>, String>>>,
    vue: f64, souris: (f32, f32),
    fort: Font, moyen: Font,
}

fn plaque(r: Rect, rayon: f32, c: Color) {
    draw_rectangle(r.x + rayon, r.y, r.w - 2.0 * rayon, r.h, c);
    for x in [r.x, r.x + r.w - rayon] { draw_rectangle(x, r.y + rayon, rayon, r.h - 2.0 * rayon, c); }
    for (x, y, a) in [(r.x + rayon, r.y + rayon, 180.0), (r.right() - rayon, r.y + rayon, 270.0), (r.right() - rayon, r.bottom() - rayon, 0.0), (r.x + rayon, r.bottom() - rayon, 90.0)] {
        let p = |i: f32| { let a = (a + i * 90.0 / 12.0_f32).to_radians(); vec2(x + a.cos() * rayon, y + a.sin() * rayon) };
        for i in 0..12 { draw_triangle(vec2(x, y), p(i as f32), p(i as f32 + 1.0), c); }
    }
}

impl Panneau {
    pub fn new(ouvert: bool, choix: Choix) -> Panneau {
        let police = |o: &[u8]| load_ttf_font_from_bytes(o).expect("police du panneau");
        Panneau {
            ouvert, saisie: choix.lieu.as_ref().map_or(String::new(), |l| l.nom.clone()), choix,
            resultats: vec![], choisi: 0, message: String::new(), recherche: None, vue: -10.0, souris: mouse_position(),
            fort: police(include_bytes!("../../custom_components/hestia_keeper/frontend/manrope-700.ttf")),
            moyen: police(include_bytes!("../../custom_components/hestia_keeper/frontend/manrope-500.ttf")),
        }
    }
    fn mot(&self, t: &str, x: f32, y: f32, taille: f32, gras: bool, c: Color) -> f32 {
        let f = if gras { &self.fort } else { &self.moyen };
        draw_text_ex(t, x, y, TextParams { font: Some(f), font_size: taille as u16, color: c, ..Default::default() }).width
    }
    fn large(&self, t: &str, taille: f32) -> f32 { measure_text(t, Some(&self.fort), taille as u16, 1.0).width }
    /// Un bouton. Répond vrai si on vient d'appuyer dessus.
    fn bouton(&self, r: Rect, t: &str, plein: bool, clic: bool) -> bool {
        let dessus = r.contains(mouse_position().into());
        let (fond, encre) = match (plein, dessus) { (true, false) => (ENCRE, PAPIER), (true, true) => (Color::new(0.275, 0.333, 0.478, 1.0), PAPIER), (false, false) => (SABLE, ENCRE), (false, true) => (PECHE, ENCRE) };
        plaque(r, 14.0, fond);
        self.mot(t, r.x + (r.w - self.large(t, 16.0)) / 2.0, r.y + r.h / 2.0 + 5.5, 16.0, true, encre);
        dessus && clic
    }
    pub fn ouvrir(&mut self, oui: bool) {
        self.ouvert = oui; self.resultats.clear(); self.message.clear(); self.recherche = None;
        self.saisie = self.choix.lieu.as_ref().map_or(String::new(), |l| l.nom.clone());
        // Les lettres tapées avant l'ouverture ne sont pas pour le champ.
        while get_char_pressed().is_some() {}
        if !oui { self.choix.garder(); }
    }
    fn changer(&mut self) { self.choix.garder(); meteo::suivre(&self.choix); }
    fn chercher(&mut self) {
        let q = self.saisie.trim().to_string();
        self.resultats.clear(); self.choisi = 0;
        if q.chars().count() < 2 { self.message = "Écrivez au moins deux lettres.".into(); return; }
        self.message = "Je cherche…".into();
        let (tx, rx) = channel();
        std::thread::spawn(move || tx.send(meteo::chercher(&q)));
        self.recherche = Some(rx);
    }
    fn prendre(&mut self, i: usize) {
        let Some(l) = self.resultats.get(i).cloned() else { return };
        self.saisie = l.nom.clone(); self.choix.lieu = Some(l); self.resultats.clear(); self.message.clear();
        self.changer();
    }
    fn clavier(&mut self) {
        while let Some(c) = get_char_pressed() { if !c.is_control() && self.saisie.chars().count() < 60 { self.saisie.push(c); self.resultats.clear(); self.message.clear(); } }
        if is_key_pressed(KeyCode::Backspace) { self.saisie.pop(); self.resultats.clear(); self.message.clear(); }
        if is_key_pressed(KeyCode::Delete) { self.saisie.clear(); self.resultats.clear(); }
        if is_key_pressed(KeyCode::Down) { self.choisi = (self.choisi + 1).min(self.resultats.len().saturating_sub(1)); }
        if is_key_pressed(KeyCode::Up) { self.choisi = self.choisi.saturating_sub(1); }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) { if self.resultats.is_empty() { self.chercher(); } else { self.prendre(self.choisi); } }
        if is_key_pressed(KeyCode::Escape) { self.ouvrir(false); }
    }
    /// Dessine ce qu'il faut et répond : le geste demandé, et si l'appui était pour le panneau et pas pour l'île.
    pub fn jouer(&mut self, plein: bool) -> (Option<Geste>, bool) {
        let clic = is_mouse_button_pressed(MouseButton::Left);
        let p = mouse_position();
        if p != self.souris || clic { self.souris = p; self.vue = get_time(); }
        if let Some(rx) = &self.recherche {
            match rx.try_recv() {
                Ok(Ok(l)) => { self.message = if l.is_empty() { "Aucune ville trouvée. Essayez la plus grande à côté.".into() } else { String::new() }; self.resultats = l; self.recherche = None; }
                Ok(Err(e)) => { eprintln!("Recherche : {e}"); self.message = "La recherche ne répond pas. Vérifiez la connexion.".into(); self.recherche = None; }
                Err(TryRecvError::Disconnected) => self.recherche = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        if self.ouvert { self.clavier(); }
        let mut geste = None;
        let mut pris = false;
        // La barre du bas : elle s'efface quand la souris ne bouge plus.
        if self.ouvert || get_time() - self.vue < 3.2 {
            // Sous Linux, la fenêtre ne sait pas revenir du plein écran.
            let revient = !plein || cfg!(windows);
            let l: Vec<&str> = ["Suivant", "Réglages"].into_iter().chain(revient.then_some(if plein { "Fenêtre" } else { "Plein écran" })).chain(["Quitter"]).collect();
            let larges: Vec<f32> = l.iter().map(|t| self.large(t, 16.0) + 32.0).collect();
            let w = larges.iter().sum::<f32>() + 12.0 + 4.0 * (l.len() - 1) as f32;
            let barre = Rect::new((screen_width() - w) / 2.0, screen_height() - 74.0, w, 56.0);
            plaque(barre, 28.0, PAPIER);
            pris |= barre.contains(p.into());
            let mut x = barre.x + 6.0;
            for (t, w) in l.iter().zip(larges) {
                let r = Rect::new(x, barre.y + 6.0, w, 44.0); x += w + 4.0;
                if r.contains(p.into()) { plaque(r, 22.0, SABLE); }
                self.mot(t, r.x + 16.0, r.y + 27.5, 16.0, true, ENCRE);
                if clic && r.contains(p.into()) {
                    match *t { "Suivant" => geste = Some(Geste::Suivant), "Réglages" => { let o = !self.ouvert; self.ouvrir(o); return (None, true); }, "Quitter" => geste = Some(Geste::Quitter), _ => geste = Some(Geste::PleinEcran) }
                }
            }
        }
        if self.ouvert {
            let h = 306.0 + self.resultats.len() as f32 * 48.0;
            let r = Rect::new((screen_width() - 460.0) / 2.0, (screen_height() - 86.0 - h).max(8.0), 460.0, h);
            plaque(Rect::new(r.x - 3.0, r.y + 3.0, r.w + 6.0, r.h + 6.0), 26.0, Color::new(0.1, 0.1, 0.15, 0.18));
            plaque(r, 24.0, PAPIER);
            let x = r.x + 20.0; let mut y = r.y + 40.0;
            self.mot("Quel temps fait-il chez vous ?", x, y, 21.0, true, ENCRE); y += 24.0;
            self.mot("Il fera le même sur l'île, avec le même jour et la même nuit.", x, y, 14.0, false, ENCRE); y += 16.0;
            // Le champ de la ville.
            let champ = Rect::new(x, y, 310.0, 44.0);
            plaque(Rect::new(champ.x - 2.0, champ.y - 2.0, champ.w + 4.0, champ.h + 4.0), 16.0, FOCUS);
            plaque(champ, 14.0, WHITE);
            if self.saisie.is_empty() { self.mot("Votre ville", x + 14.0, y + 28.0, 16.0, false, Color::new(0.204, 0.251, 0.361, 0.65)); }
            let mut visible = self.saisie.as_str();
            while self.large(visible, 16.0) > champ.w - 32.0 { let mut i = visible.chars(); i.next(); visible = i.as_str(); }
            self.mot(visible, x + 14.0, y + 28.0, 16.0, true, ENCRE);
            if get_time().fract() < 0.55 { draw_rectangle(x + 15.0 + self.large(visible, 16.0), y + 12.0, 2.0, 20.0, ENCRE); }
            if self.bouton(Rect::new(x + 318.0, y, 102.0, 44.0), "Chercher", true, clic) { self.chercher(); return (None, true); }
            y += 52.0;
            let mut voulu = None;
            for (i, l) in self.resultats.iter().enumerate() {
                let b = Rect::new(x, y, 420.0, 44.0); y += 48.0;
                if b.contains(p.into()) || i == self.choisi { plaque(b, 14.0, PECHE); } else { plaque(b, 14.0, SABLE); }
                self.mot(&l.nom, x + 14.0, b.y + 19.0, 15.0, true, ENCRE);
                self.mot(&l.detail, x + 14.0, b.y + 36.0, 13.0, false, ENCRE);
                if clic && b.contains(p.into()) { voulu = Some(i); }
            }
            if let Some(i) = voulu { self.prendre(i); return (None, true); }
            let etat = if !self.message.is_empty() || !self.resultats.is_empty() { self.message.clone() } else {
                self.choix.lieu.as_ref().map_or(String::new(), |l| match meteo::dernier(l) {
                    Some(Ok(d)) => format!("{} : {:.0} °C en ce moment.", l.nom, if d.abs() < 0.5 { 0.0 } else { d }),
                    Some(Err(())) => "La météo ne répond pas. Nouvel essai dans quelques minutes.".into(),
                    None => "Je regarde dehors…".into(),
                })
            };
            self.mot(&etat, x, y + 16.0, 14.0, false, ENCRE); y += 44.0;
            self.mot("Durée d'une histoire", x, y, 14.0, true, ENCRE); y += 10.0;
            for n in 1..=5u8 {
                if self.bouton(Rect::new(x + (n - 1) as f32 * 84.8, y, 80.8, 44.0), &format!("{n} min"), self.choix.duree == n, clic) { self.choix.duree = n; self.changer(); return (None, true); }
            }
            y += 68.0;
            for (i, t) in ["Météo : Open-Meteo.com (CC BY 4.0).", "Il ne reçoit que la ville cherchée", "et l'endroit choisi, arrondi à un kilomètre."].iter().enumerate() { self.mot(t, x, y + i as f32 * 16.0, 12.0, false, ENCRE); }
            if self.bouton(Rect::new(r.right() - 106.0, y - 8.0, 86.0, 44.0), "Fermer", true, clic) { self.ouvrir(false); return (None, true); }
            // Un appui à côté ferme le cadre, sans toucher l'île.
            if clic && !r.contains(p.into()) && !pris { self.ouvrir(false); }
            pris = true;
        }
        (geste, pris)
    }
}
