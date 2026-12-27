//! Ce qui change entre un ordinateur (Linux, Windows) et le navigateur : l'heure, la sauvegarde, les options.
#[cfg(not(target_arch = "wasm32"))]
mod ici {
    use crate::monde::Choix;
    use std::path::{Path, PathBuf};
    /// Le dossier du Veilleur. Windows : AppData. Linux : les dossiers XDG, ou leur place habituelle dans le dossier personnel.
    fn dossier(var: &str, defaut: &str) -> Option<PathBuf> {
        let absolu = |v: &str| std::env::var_os(v).map(PathBuf::from).filter(|p| p.is_absolute());
        if cfg!(windows) { return absolu(if var == "XDG_CONFIG_HOME" { "APPDATA" } else { "LOCALAPPDATA" }).map(|p| p.join("Veilleur")); }
        absolu(var).or_else(|| absolu("HOME").map(|h| h.join(defaut))).map(|p| p.join("veilleur"))
    }
    pub fn fichier_donnees(nom: &str) -> Option<PathBuf> { dossier("XDG_DATA_HOME", ".local/share").map(|d| d.join(nom)) }
    pub fn fichier_config(nom: &str) -> Option<PathBuf> { dossier("XDG_CONFIG_HOME", ".config").map(|d| d.join(nom)) }
    /// Écriture à côté puis renommage : jamais de fichier à moitié écrit.
    pub fn ecrire(f: &Path, t: &str) {
        let tmp = f.with_extension("tmp");
        let r = std::fs::create_dir_all(f.parent().unwrap()).and_then(|_| std::fs::write(&tmp, t)).and_then(|_| std::fs::rename(&tmp, f));
        if let Err(e) = r { eprintln!("{} : {e}", f.display()); }
    }
    /// Secondes depuis 1970 en heure locale, et décalage avec UTC en heures.
    pub fn horloge() -> (i64, f32) {
        let n = chrono::Local::now();
        let d = n.offset().local_minus_utc();
        (n.timestamp() + d as i64, d as f32 / 3600.0)
    }
    pub fn lire_sauvegarde() -> Option<String> { std::fs::read_to_string(fichier_donnees("sauvegarde.ron")?).ok() }
    pub fn ecrire_sauvegarde(t: &str) { if let Some(f) = fichier_donnees("sauvegarde.ron") { ecrire(&f, t); } }
    /// Saynètes personnelles : (nom du fichier, contenu).
    pub fn scenes_perso() -> Option<(String, String)> {
        let f = fichier_config("scenes.ron")?;
        Some((f.display().to_string(), std::fs::read_to_string(&f).ok()?))
    }
    pub fn arguments() -> Vec<String> {
        let l: Vec<String> = std::env::args().skip(1).collect();
        let scr = std::env::current_exe().is_ok_and(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("scr")));
        if scr { ecran_de_veille(&l) } else { l }
    }
    /// Windows lance un écran de veille avec /s, demande ses réglages avec /c (ou rien) et son aperçu, minuscule, avec /p.
    fn ecran_de_veille(l: &[String]) -> Vec<String> {
        let ordre = l.first().map(|x| x.trim_start_matches(['/', '-']).to_lowercase()).unwrap_or_default();
        match ordre.chars().next() {
            Some('s') => vec!["--veille".into()],
            // Pas d'aperçu : le petit écran dessiné par Windows reste vide.
            Some('p') => std::process::exit(0),
            _ => vec!["--reglages".into()],
        }
    }
    /// Une nouvelle météo attend (voir meteo.rs).
    pub fn commandes() -> u32 { if crate::meteo::attend() { 4 } else { 0 } }
    pub fn publier_menu(_: &[Choix]) {}
    pub fn publier_maintenant(_: &str) {}
    pub fn demande() -> Option<String> { None }
    pub fn ambiance() -> Option<String> { crate::meteo::prendre() }

    #[cfg(test)]
    #[test]
    fn les_ordres_de_windows() {
        let f = |t: &[&str]| ecran_de_veille(&t.iter().map(|x| x.to_string()).collect::<Vec<_>>());
        assert_eq!(f(&["/s"]), ["--veille"]);
        assert_eq!(f(&["/S"]), ["--veille"]);
        assert_eq!(f(&["/c:12345"]), ["--reglages"]);
        assert_eq!(f(&[]), ["--reglages"]);
    }
}

#[cfg(target_arch = "wasm32")]
mod ici {
    use crate::monde::Choix;
    // Fournies par web/veilleur.js
    extern "C" {
        fn veilleur_heure() -> f64;
        fn veilleur_decalage() -> f64;
        fn veilleur_lire(quoi: i32, p: *mut u8, max: i32) -> i32;
        fn veilleur_ecrire(p: *const u8, n: i32);
        fn veilleur_commandes() -> i32;
        fn veilleur_menu(p: *const u8, n: i32);
        fn veilleur_maintenant(p: *const u8, n: i32);
    }
    fn texte(quoi: i32) -> Option<String> {
        let mut b = vec![0u8; 65536];
        let n = unsafe { veilleur_lire(quoi, b.as_mut_ptr(), b.len() as i32) };
        if n <= 0 { return None; }
        b.truncate(n as usize);
        String::from_utf8(b).ok()
    }
    pub fn horloge() -> (i64, f32) { unsafe { (veilleur_heure() as i64, veilleur_decalage() as f32) } }
    pub fn lire_sauvegarde() -> Option<String> { texte(0) }
    pub fn ecrire_sauvegarde(t: &str) { unsafe { veilleur_ecrire(t.as_ptr(), t.len() as i32) } }
    pub fn scenes_perso() -> Option<(String, String)> { None }
    /// Les options viennent de l'adresse : ?heure=22&scene=le_poulpe
    pub fn arguments() -> Vec<String> { texte(1).map(|t| t.split('\n').map(String::from).collect()).unwrap_or_default() }
    pub fn commandes() -> u32 { unsafe { veilleur_commandes() as u32 } }
    /// Donne à la page la liste des saynètes : une par ligne, « nom, titre, rayon, numéro, événements ». Les événements : le temps que
    /// chacun demande, ou « - », séparés par des virgules.
    pub fn publier_menu(l: &[Choix]) {
        let t: String = l.iter().map(|c| {
            let e: Vec<String> = c.temps.iter().map(|t| t.map_or("-".into(), |t| format!("{t:?}"))).collect();
            format!("{}\t{}\t{}\t{}\t{}\n", c.nom, c.titre, c.rayon as u8, c.numero, e.join(","))
        }).collect();
        unsafe { veilleur_menu(t.as_ptr(), t.len() as i32) }
    }
    /// Ce qui se joue en ce moment, pour une page qui le demande.
    pub fn publier_maintenant(t: &str) { unsafe { veilleur_maintenant(t.as_ptr(), t.len() as i32) } }
    /// La saynète choisie dans le menu, s'il y en a une.
    pub fn demande() -> Option<String> { texte(2) }
    /// La vraie météo, envoyée par la carte Home Assistant. À lire quand commandes() le signale.
    pub fn ambiance() -> Option<String> { texte(3) }
}
pub use ici::*;
