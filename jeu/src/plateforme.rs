//! Ce qui change entre Linux et le navigateur : l'heure, la sauvegarde, les options.
#[cfg(not(target_arch = "wasm32"))]
mod ici {
    use crate::monde::Choix;
    use std::path::PathBuf;
    fn dossier(var: &str, defaut: &str) -> Option<PathBuf> {
        std::env::var_os(var).map(PathBuf::from).filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(defaut)))
            .map(|p| p.join("veilleur"))
    }
    fn fichier() -> Option<PathBuf> { dossier("XDG_DATA_HOME", ".local/share").map(|d| d.join("sauvegarde.ron")) }
    /// Secondes depuis 1970 en heure locale, et décalage avec UTC en heures.
    pub fn horloge() -> (i64, f32) {
        let n = chrono::Local::now();
        let d = n.offset().local_minus_utc();
        (n.timestamp() + d as i64, d as f32 / 3600.0)
    }
    pub fn lire_sauvegarde() -> Option<String> { std::fs::read_to_string(fichier()?).ok() }
    pub fn ecrire_sauvegarde(t: &str) {
        let Some(f) = fichier() else { return };
        // Écriture à côté puis renommage : jamais de fichier à moitié écrit.
        let tmp = f.with_extension("tmp");
        let r = std::fs::create_dir_all(f.parent().unwrap()).and_then(|_| std::fs::write(&tmp, t)).and_then(|_| std::fs::rename(&tmp, &f));
        if let Err(e) = r { eprintln!("Sauvegarde impossible : {e}"); }
    }
    /// Saynètes personnelles : (nom du fichier, contenu).
    pub fn scenes_perso() -> Option<(String, String)> {
        let f = dossier("XDG_CONFIG_HOME", ".config")?.join("scenes.ron");
        Some((f.display().to_string(), std::fs::read_to_string(&f).ok()?))
    }
    pub fn arguments() -> Vec<String> { std::env::args().skip(1).collect() }
    pub fn commandes() -> u32 { 0 }
    pub fn publier_menu(_: &[Choix]) {}
    pub fn publier_maintenant(_: &str) {}
    pub fn demande() -> Option<String> { None }
    pub fn ambiance() -> Option<String> { None }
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
