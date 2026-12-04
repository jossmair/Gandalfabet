//! Offline export fixtures for the newly curated collections.
use gandalfabet::{exporters, library};
use std::path::PathBuf;
use wordcraft_doc::Document;
use wordcraft_engine::Session;

fn main() -> Result<(), String> {
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "test-output/library-exports-v012".into()),
    );
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    for (name, id) in [
        ("france-relief", "reference-map-4899458"),
        ("alliance-1914", "reference-map-1721864"),
        ("foie-sans-legende", "bio-a94900c7ea36eaa5"),
        ("appareil-respiratoire", "siyavula-9a8a01ef39ac7fd7"),
        ("circuit-intensite", "siyavula-918932c66965f7b8"),
        ("fleur-coupe", "siyavula-bbe570ba7f4e6d5c"),
        ("terre-coupe", "siyavula-522f0b3123fc0f5b"),
        ("angles-paralleles", "sesamath-cahier_2026_5e_B3_s2-142"),
        ("patron-pyramide", "sesamath-manuel_exercice_2016_C4_D6-48"),
        ("empire-carolingien", "reference-map-10478326"),
        ("provinces-1789", "reference-map-84511390"),
    ] {
        let entry = library::catalog().iter().find(|e| e.id == id).ok_or(id)?;
        export(&out, name, entry)?;
    }
    let entry = library::catalog()
        .iter()
        .find(|e| e.id.starts_with("dore-fable-"))
        .ok_or("Fable absente")?;
    export(&out, "fable-dore", entry)?;
    Ok(())
}

fn export(out: &std::path::Path, name: &str, entry: &library::Entry) -> Result<(), String> {
    let mut session = Session::new(Document::new());
    library::insert(&mut session, entry)?;
    for ext in ["odt", "pdf"] {
        let filename = format!("{name}.{ext}");
        let bytes = exporters::bytes(&filename, &session.doc)?;
        std::fs::write(out.join(&filename), bytes).map_err(|e| e.to_string())?;
    }
    println!("{name}: ODT et PDF exportés");
    Ok(())
}
