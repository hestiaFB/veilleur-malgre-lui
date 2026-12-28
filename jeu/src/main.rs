//! Veilleur malgré lui : une île, un phare, un gardien, et rien qui se passe comme prévu.
// Pas de fenêtre noire derrière le jeu sous Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod air;
mod annee;
mod astres;
mod ardoise;
mod balai;
mod bernard;
mod bulles;
mod canne;
mod chutes;
mod crabe;
mod decor;
mod dehors;
mod dessin;
mod dominos;
mod effets;
mod ennuis;
mod fins;
mod degats;
mod gags;
mod geants;
mod immenses;
mod numeros;
mod bande;
mod greffes;
mod heros;
mod hiver;
mod huissier;
mod journal;
mod meche;
mod nid;
mod soleil;
mod belles;
mod visites;
mod jeux;
mod cuisine;
mod cargo_brume;
mod bricoles;
mod sport;
mod corde;
mod poids;
mod bain;
mod parapluie;
mod tenue;
mod crachat;
mod voleurs;
mod guet;
mod choc;
mod autre_phare;
mod ballon;
mod lumiere;
mod memoire;
mod memorables;
mod monde;
#[cfg(not(target_arch = "wasm32"))]
mod annonce;
#[cfg(not(target_arch = "wasm32"))]
mod bandeau;
#[cfg(not(target_arch = "wasm32"))]
mod meteo;
#[cfg(not(target_arch = "wasm32"))]
mod panneau;
mod pinceau;
mod pingouin;
mod plateforme;
mod rares;
mod repas;
mod sauvegarde;
mod scenes;
mod seau;
mod sieste;
mod temps;
mod trucs;
mod vague;
mod vie;
mod visiteurs;

use macroquad::miniquad::conf::{LinuxBackend, Platform};
use macroquad::prelude::*;
use monde::Monde;
use sauvegarde::Sauvegarde;
use temps::{Meteo, Reglages, Temps};

const AIDE: &str = "Veilleur malgré lui

  veilleur [options]

  --veille            plein écran, se ferme au premier mouvement
  --reglages          ouvre les réglages : la ville, pour la vraie météo, et la durée d'une histoire
  --plein-ecran       plein écran, sans fermeture automatique
  --taille 1280x720   taille de la fenêtre
  --scene NOM         commence par cette carte (sans sauvegarder)
  --heure 21.5        force l'heure
  --date 12-25        force la date (mois-jour)
  --meteo clair|nuages|pluie
  --lieu 48.85,2.35   le lieu, pour le lever et le coucher du soleil (latitude,longitude)
  --ambiance 'neige 1,vent 0.5'   un temps précis : nuages, pluie, neige, grele, brume, vent, orage, chaleur, gel, duree
  --traces Epave,Girafe   ce que l'île a gardé ; --humeur 4, --nid 2 : la mouette et son nid ; --doigt 196,195 : touche l'île
  --greffe 0          impose l'événement qui se greffe sur la carte (0 : le premier)
  --recommencer       oublie ce qui a été vu, et reprend à l'arrivée du gardien
  --capture F.png --apres S   enregistre une image après S secondes simulées
  --capture F.png --pas S     enregistre une image toutes les S secondes, jusqu'à la fin de la carte

En fenêtre : clic pour interagir, Espace scénette suivante, E panne au hasard,
F1 à F12 une grosse catastrophe précise (dans l'ordre de assets/scenes.ron), F plein écran, R réglages, Échap quitter.";

#[derive(Default)]
struct Options {
    veille: bool, plein: bool, panneau: bool, recommencer: bool,
    scene: Option<String>, reglages: Reglages,
    ambiance: Option<air::Ambiance>,
    traces: Vec<scenes::Trace>, humeur: i8, nid: u8, doigt: Option<(f32, f32)>,
    greffe: Option<usize>, capture: Option<String>, apres: f32, pas: Option<f32>, taille: (i32, i32),
}

fn options(mut a: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut o = Options { apres: 1.0, taille: (1280, 720), ..Default::default() };
    while let Some(x) = a.next() {
        let mut v = || a.next().ok_or(format!("{x} attend une valeur"));
        let faux = |v: &str| format!("valeur incorrecte pour {x} : {v}");
        match x.as_str() {
            "--veille" => o.veille = true,
            "--reglages" => o.panneau = true,
            "--plein-ecran" => o.plein = true,
            "--recommencer" => o.recommencer = true,
            "--scene" => o.scene = Some(v()?),
            "--heure" => { let s = v()?; o.reglages.heure = Some(s.parse().ok().filter(|h| (0.0..24.0).contains(h)).ok_or(faux(&s))?); }
            "--date" => {
                let s = v()?;
                let d = s.split_once('-').and_then(|(m, j)| Some((m.parse().ok()?, j.parse().ok()?)));
                o.reglages.date = Some(d.filter(|(m, j)| (1..=12).contains(m) && (1..=31).contains(j)).ok_or(faux(&s))?);
            }
            "--meteo" => { let s = v()?; o.reglages.meteo = Some(match s.as_str() { "clair" => Meteo::Clair, "nuages" => Meteo::Nuages, "pluie" => Meteo::Pluie, _ => return Err(faux(&s)) }); }
            "--lieu" => { let s = v()?; o.reglages.lieu = Some(s.split_once(',').and_then(|(a, b)| Some((a.trim().parse().ok()?, b.trim().parse().ok()?))).filter(|(a, b)| (-90.0..=90.0).contains(a) && (-180.0..=180.0).contains(b)).ok_or(faux(&s))?); }
            "--ambiance" => o.ambiance = Some(air::Ambiance::lire(&v()?)),
            "--traces" => { let s = v()?; o.traces = ron::from_str(&format!("[{s}]")).map_err(|_| faux(&s))?; }
            "--humeur" => { let s = v()?; o.humeur = s.parse().map_err(|_| faux(&s))?; }
            "--greffe" => { let s = v()?; o.greffe = Some(s.parse().map_err(|_| faux(&s))?); }
            "--nid" => { let s = v()?; o.nid = s.parse().map_err(|_| faux(&s))?; }
            "--doigt" => { let s = v()?; o.doigt = Some(s.split_once(',').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).ok_or(faux(&s))?); }
            "--taille" => { let s = v()?; o.taille = s.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).filter(|(a, b)| (100..8000).contains(a) && (100..8000).contains(b)).ok_or(faux(&s))?; }
            "--pas" => { let s = v()?; o.pas = Some(s.parse().ok().filter(|p| *p > 0.0).ok_or(faux(&s))?); }
            "--capture" => o.capture = Some(v()?),
            "--apres" => { let s = v()?; o.apres = s.parse().map_err(|_| faux(&s))?; }
            "-h" | "--help" | "--aide" => { println!("{AIDE}"); std::process::exit(0); }
            _ => return Err(format!("option inconnue : {x}")),
        }
    }
    Ok(o)
}

fn charger_scenes() -> Vec<scenes::Scene> {
    if let Some((nom, t)) = plateforme::scenes_perso() {
        match scenes::lire(&t) {
            Ok(s) => return s,
            Err(e) => eprintln!("{nom} ignoré : {e}"),
        }
    }
    scenes::lire(scenes::INTEGREES).expect("saynètes intégrées")
}

fn main() {
    let o = options(plateforme::arguments().into_iter()).unwrap_or_else(|e| {
        eprintln!("{e}\n\n{AIDE}");
        // Une adresse web mal écrite ne doit pas empêcher de jouer.
        if cfg!(target_arch = "wasm32") { return Options { taille: (1280, 720), ..Default::default() }; }
        std::process::exit(2)
    });
    let conf = Conf {
        window_title: "Veilleur malgré lui".into(),
        window_width: o.taille.0,
        window_height: o.taille.1,
        fullscreen: o.veille || o.plein,
        high_dpi: true,
        sample_count: 4,
        #[cfg(not(target_arch = "wasm32"))]
        icon: Some(macroquad::miniquad::conf::Icon { small: *include_bytes!("../assets/icone-16.rgba"), medium: *include_bytes!("../assets/icone-32.rgba"), big: *include_bytes!("../assets/icone-64.rgba") }),
        platform: Platform { linux_backend: LinuxBackend::X11WithWaylandFallback, linux_wm_class: "veilleur", ..Default::default() },
        ..Default::default()
    };
    let conf = macroquad::conf::Conf { miniquad_conf: conf, draw_call_vertex_capacity: 12000, draw_call_index_capacity: 36000, ..Default::default() };
    macroquad::Window::from_config(conf, jeu(o));
}

/// Relit l'heure et la météo, sauf si la saynète impose son heure.
fn actualiser(m: &mut Monde, r: &Reglages) { m.temps = Temps::maintenant(&Reglages { heure: m.heure_forcee.or(m.ambiance.and_then(|a| a.heure)).or(r.heure), lieu: m.ambiance.and_then(|a| a.lieu).or(r.lieu), date: m.date_forcee.or(r.date), ..*r }); m.redecaler(); }

async fn jeu(o: Options) {
    let essai = o.scene.is_some() || o.capture.is_some();
    let s = if o.recommencer { Sauvegarde::default() } else { Sauvegarde::charger() };
    let graine = if o.capture.is_some() { 7 } else { macroquad::miniquad::date::now() as u64 as u32 };
    let mut m = Monde::new(charger_scenes(), s, Temps::maintenant(&o.reglages), o.ambiance, graine);
    actualiser(&mut m, &o.reglages);
    m.persistant = !essai; m.greffe = o.greffe;
    if let Some(n) = &o.scene { if let Err(e) = m.forcer(n) { eprintln!("{e}"); if !cfg!(target_arch = "wasm32") { std::process::exit(2); } } }
    if !o.traces.is_empty() { m.traces = o.traces.clone(); if m.traces.contains(&scenes::Trace::Etiquettes) && m.arrache == 0 { m.etiquettes = 4; } }
    if o.humeur != 0 { m.sauvegarde.humeur = o.humeur; }
    if o.nid != 0 { m.couvee = o.nid; }
    let atelier = dessin::Atelier::new();
    let peindre = |m: &Monde| {
        let v = dessin::cadrer(screen_width(), screen_height());
        // Un choc fait trembler le plan. Le léger zoom cache les bords pendant ce temps.
        let (d, z) = effets::tremblement(m); let c = dessin::milieu(&v);
        // Le haut de l'image est en haut de l'écran : zoom vertical positif avec macroquad 0.4.
        set_camera(&Camera2D { target: c + d, zoom: vec2(2.0 / (v.x1 - v.x0), 2.0 / (v.y1 - v.y0)) * z, ..Default::default() });
        dessin::tout(m, &atelier, &v);
        set_default_camera();
        v
    };

    // Hors du navigateur, c'est le jeu qui demande la météo et qui montre ses réglages. Un temps ou une scène imposés passent avant.
    #[cfg(not(target_arch = "wasm32"))]
    let mut panneau = {
        let (libre, connu) = (o.ambiance.is_none() && o.reglages.meteo.is_none() && !essai, meteo::Choix::charger());
        let choix = connu.clone().unwrap_or_default();
        if libre { meteo::suivre(&choix); }
        panneau::Panneau::new(o.panneau || (libre && connu.is_none() && !o.veille), choix)
    };

    if let Some(f) = &o.capture {
        let base = f.trim_end_matches(".png").to_string();
        let nom = m.scene().map(|s| s.nom.clone());
        next_frame().await;
        if o.pas.is_none() { for i in 0..(o.apres * 30.0) as u32 { if i == 30 { if let Some((x, y)) = o.doigt { m.touche = rares::sous_le_doigt(&m, x, y).map(|q| (q, 0.0, x, y)); } } m.avancer(1.0 / 30.0); } }
        for n in 0.. {
            peindre(&m);
            #[cfg(not(target_arch = "wasm32"))]
            { panneau.annoncer(); if panneau.ouvert { panneau.jouer(false); } }
            // Force l'envoi du dessin avant de relire l'écran.
            unsafe { get_internal_gl().flush(); }
            // Même orientation que la fenêtre ; la transparence relue n'a pas de sens.
            let mut im = get_screen_data();
            for a in im.bytes.iter_mut().skip(3).step_by(4) { *a = 255; }
            im.export_png(&match o.pas { Some(_) => format!("{base}-{n:03}.png"), None => f.clone() });
            next_frame().await;
            let Some(pas) = o.pas else { return };
            for _ in 0..(pas * 30.0) as u32 { m.avancer(1.0 / 30.0); }
            if m.scene().map(|s| &s.nom) != nom.as_ref() { return; }
        }
    }

    plateforme::publier_menu(&m.menu());
    let evenements: Vec<String> = m.menu().into_iter().filter(|c| c.rayon == scenes::Rayon::Catastrophes).map(|c| c.nom).collect();
    const TOUCHES: [KeyCode; 12] = [KeyCode::F1, KeyCode::F2, KeyCode::F3, KeyCode::F4, KeyCode::F5, KeyCode::F6, KeyCode::F7, KeyCode::F8, KeyCode::F9, KeyCode::F10, KeyCode::F11, KeyCode::F12];
    let mut plein = o.veille || o.plein;
    if o.veille { show_mouse(false); }
    let debut = get_time();
    let mut souris: Option<(f32, f32)> = None;
    let mut maj_temps = 0.0;
    let mut dit = None;
    let mut bande = bande::Bande::default();
    loop {
        #[cfg(not(target_arch = "wasm32"))]
        let t0 = std::time::Instant::now();
        let dt = get_frame_time().min(0.1);
        // La page peut figer l'image, pour chercher un défaut : plus rien n'avance, sauf d'une étape à la fois.
        let bouton = plateforme::commandes();
        let (suivi, fige) = (bouton & 8 != 0, bouton & 16 != 0);
        let dt = if fige { 0.0 } else { dt };
        maj_temps += dt;
        if maj_temps > 1.0 { maj_temps = 0.0; actualiser(&mut m, &o.reglages); }
        if !fige { m.avancer(dt); }
        if suivi {
            bande.suivre(&m);
            if bouton & 32 != 0 { bande.reculer(&mut m); actualiser(&mut m, &o.reglages); }
            if bouton & 64 != 0 { bande.avancer(&mut m); actualiser(&mut m, &o.reglages); }
            if bouton & 128 != 0 { bande.scene_d_avant(&mut m); actualiser(&mut m, &o.reglages); }
            if bouton & 256 != 0 { bande.scene_d_apres(&mut m); actualiser(&mut m, &o.reglages); }
        }
        if bouton & 4 != 0 { if let Some(t) = plateforme::ambiance() { m.recevoir(air::Ambiance::lire(&t)); actualiser(&mut m, &o.reglages); } }
        let v = peindre(&m);
        #[cfg(not(target_arch = "wasm32"))]
        panneau.annoncer();

        let p = mouse_position();
        let clic = is_mouse_button_pressed(MouseButton::Left);
        #[cfg(not(target_arch = "wasm32"))]
        let (clic, saisie) = if o.veille { (clic, false) } else {
            let ecrivait = panneau.ouvert;
            let (geste, pris) = panneau.jouer(plein);
            match geste {
                Some(panneau::Geste::Suivant) => m.passer(),
                Some(panneau::Geste::PleinEcran) => { plein = !plein; set_fullscreen(plein); }
                Some(panneau::Geste::Quitter) => break,
                None => {}
            }
            if !ecrivait && is_key_pressed(KeyCode::R) { panneau.ouvrir(true); }
            (clic && !pris, ecrivait)
        };
        #[cfg(target_arch = "wasm32")]
        let saisie = false;
        if o.veille {
            // Une seconde de grâce, le temps que la fenêtre s'installe.
            if get_time() - debut > 1.0 {
                let r = *souris.get_or_insert(p);
                if (p.0 - r.0).hypot(p.1 - r.1) > 8.0 || clic || get_last_key_pressed().is_some() { break; }
            }
        } else {
            if !saisie && is_key_pressed(KeyCode::Escape) && !cfg!(target_arch = "wasm32") { break; }
            if (!saisie && is_key_pressed(KeyCode::Space)) || bouton & 1 != 0 { m.passer(); }
            if (!saisie && is_key_pressed(KeyCode::E)) || bouton & 2 != 0 { m.evenement(); }
            if !saisie && is_key_pressed(KeyCode::F) && !cfg!(target_arch = "wasm32") { plein = !plein; set_fullscreen(plein); }
            if let Some(n) = plateforme::demande() { m.montrer(&n); actualiser(&mut m, &o.reglages); }
            if !cfg!(target_arch = "wasm32") { for (t, n) in TOUCHES.iter().zip(&evenements) { if is_key_pressed(*t) { m.montrer(n); actualiser(&mut m, &o.reglages); } } }
            if clic && !fige {
                let k = (v.x1 - v.x0) / screen_width();
                let (x, y) = (v.x0 + p.0 * k, v.y0 + p.1 * k);
                match dessin::cible(&m, x, y) {
                    // À force de se faire chasser, la mouette se vexe.
                    Some(n) => { m.appuis = (m.appuis.0 + 1, n); if m.jouer(n) && n == "moquerie" { m.vexer(1); } }
                    None => {
                        let q = rares::sous_le_doigt(&m, x, y);
                        m.appuis = (m.appuis.0 + 1, q.map_or("rien", |q| q.nom()));
                        if m.touche.is_none() { m.touche = q.map(|q| (q, 0.0, x, y)); }
                    }
                }
            }
            // La page qui montre ce qui se joue est prévenue à chaque changement, et seulement là.
            if suivi { let r = Some(m.repere()); if r != dit { dit = r; plateforme::publier_maintenant(&m.maintenant()); } }
        }
        // 60 images par seconde au plus, et le ventilateur reste calme.
        #[cfg(not(target_arch = "wasm32"))]
        { let reste = 1.0 / 60.0 - t0.elapsed().as_secs_f32(); if reste > 0.0 { std::thread::sleep(std::time::Duration::from_secs_f32(reste)); } }
        next_frame().await;
    }
}
