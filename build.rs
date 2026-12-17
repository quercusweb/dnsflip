fn main() {
    // Windows : icône de l'exécutable et de la fenêtre (GPUI charge la ressource n°1).
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=packaging/app.rc");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("packaging/app.rc", embed_resource::NONE)
            .manifest_optional()
            .unwrap();
    }
}
