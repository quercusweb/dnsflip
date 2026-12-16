fn main() {
    // Sous Windows, demande les droits administrateur (nécessaires pour changer le DNS).
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("packaging/app.rc", embed_resource::NONE)
            .manifest_optional()
            .unwrap();
    }
}
