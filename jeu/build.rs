//! Sous Windows, le programme porte son icône et son nom : c'est lui que la liste des écrans de veille affiche.
fn main() {
    println!("cargo:rerun-if-changed=assets/veilleur.ico");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new().set_icon("assets/veilleur.ico").set("FileDescription", "Veilleur malgré lui").set("ProductName", "Veilleur malgré lui").compile().expect("ressources Windows");
    }
}
