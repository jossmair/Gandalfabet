//! Optional local collections beside the application. No network and no arbitrary file reads.
use crate::library::Entry;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    path::{Component, Path, PathBuf},
    sync::Arc,
};
#[derive(Deserialize)]
struct Manifest {
    version: u32,
    #[serde(default)]
    notice: String,
    entries: Vec<Entry>,
}
pub fn root() -> PathBuf {
    std::env::var_os("GANDALFABET_LIBRARY_ROOT")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(Path::to_owned))
        })
        .unwrap_or_default()
}
pub fn asset_path(root: &Path, name: &str) -> Result<PathBuf, String> {
    let path = Path::new(name);
    let mut components = path.components();
    let Some(Component::Normal(first)) = components.next() else {
        return Err("Chemin de collection invalide".into());
    };
    if !matches!(
        first.to_str(),
        Some("BanqueCollege" | "INSEI-non-commercial")
    ) || components.any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err("Le fichier ne fait pas partie des collections locales autorisées.".into());
    }
    let base = root.canonicalize().map_err(|e| e.to_string())?;
    let file = root.join(path).canonicalize().map_err(|e| e.to_string())?;
    if !file.starts_with(&base) || !file.is_file() {
        return Err("Illustration locale introuvable ou extérieure au dossier.".into());
    }
    if !matches!(
        file.extension()
            .and_then(|s| s.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("png" | "jpg" | "jpeg")
    ) {
        return Err("Format de collection non autorisé".into());
    }
    Ok(file)
}
pub fn read(root: &Path, entry: &Entry, thumbnail: bool) -> Result<Arc<[u8]>, String> {
    let (name, expected) = if thumbnail {
        (&entry.external_thumbnail, &entry.thumbnail_sha256)
    } else {
        (&entry.external_asset, &entry.sha256)
    };
    let file = asset_path(root, name)?;
    if file.metadata().map_err(|e| e.to_string())?.len() > 64 * 1024 * 1024 {
        return Err("Illustration trop volumineuse".into());
    }
    let bytes = std::fs::read(file).map_err(|e| e.to_string())?;
    let digest = Sha256::digest(&bytes)
        .iter()
        .map(|v| format!("{v:02x}"))
        .collect::<String>();
    if digest != *expected {
        return Err("L’illustration locale a été modifiée ou est endommagée.".into());
    }
    Ok(Arc::from(bytes))
}
pub fn merge(root: &Path, entries: &mut Vec<Entry>) -> (Vec<String>, Vec<String>) {
    let mut notices = vec![];
    let mut issues = vec![];
    for relative in [
        "BanqueCollege/data/ecrinator-catalogue.json",
        "INSEI-non-commercial/ecrinator-catalogue.json",
    ] {
        let file = root.join(relative);
        if !file.is_file() {
            continue;
        }
        let loaded = (|| -> Result<Manifest, String> {
            if file.metadata().map_err(|e| e.to_string())?.len() > 64 * 1024 * 1024 {
                return Err("Catalogue trop volumineux".into());
            }
            let m: Manifest =
                serde_json::from_slice(&std::fs::read(&file).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
            if m.version != 1 || m.entries.len() > 20000 {
                return Err("Version ou taille du catalogue non prise en charge".into());
            }
            Ok(m)
        })();
        let manifest = match loaded {
            Ok(m) => m,
            Err(e) => {
                issues.push(format!("Collection {} : {}", relative, e));
                continue;
            }
        };
        let mut rejected = 0;
        for entry in manifest.entries {
            if entry.id.is_empty()
                || entry.id.len() > 150
                || !entry
                    .id
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
                || entry.width == 0
                || entry.height == 0
                || entry.sha256.len() != 64
                || entry.thumbnail_sha256.len() != 64
                || entry.external_asset.is_empty()
                || asset_path(root, &entry.external_asset).is_err()
                || asset_path(root, &entry.external_thumbnail).is_err()
            {
                rejected += 1;
                continue;
            }
            if let Some(index) = entries.iter().position(|e| e.id == entry.id) {
                entries[index] = entry;
            } else {
                entries.push(entry);
            }
        }
        if !manifest.notice.is_empty() {
            notices.push(manifest.notice);
        }
        if rejected > 0 {
            issues.push(format!(
                "{} illustrations de {} indisponibles ; vérifie le dossier de la banque.",
                rejected, relative
            ));
        }
    }
    (notices, issues)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(root: &Path) -> serde_json::Value {
        let data = crate::library::read_asset(&crate::library::catalog()[0], false).unwrap();
        std::fs::create_dir_all(root.join("BanqueCollege/images")).unwrap();
        std::fs::write(root.join("BanqueCollege/images/test.png"), &data).unwrap();
        let hash = Sha256::digest(&data)
            .iter()
            .map(|v| format!("{v:02x}"))
            .collect::<String>();
        let mut value: serde_json::Value =
            serde_json::from_str(include_str!("../assets/library/catalog.json")).unwrap();
        let mut entry = value.as_array_mut().unwrap().remove(0);
        entry["external_asset"] = "BanqueCollege/images/test.png".into();
        entry["external_thumbnail"] = "BanqueCollege/images/test.png".into();
        entry["sha256"] = hash.clone().into();
        entry["thumbnail_sha256"] = hash.into();
        entry
    }
    #[test]
    fn local_assets_are_checked_and_cannot_escape_the_named_collections() {
        let temp = tempfile::tempdir().unwrap();
        let entry: Entry = serde_json::from_value(fixture(temp.path())).unwrap();
        assert!(!read(temp.path(), &entry, false).unwrap().is_empty());
        for name in [
            "../secret.png",
            "data/recovery.png",
            "BanqueCollege/../data/secret.png",
            "C:/secret.png",
            "/secret.png",
        ] {
            assert!(asset_path(temp.path(), name).is_err(), "{name}");
        }
        std::fs::write(
            temp.path().join("BanqueCollege/images/test.png"),
            b"damaged",
        )
        .unwrap();
        assert!(read(temp.path(), &entry, false).is_err());
    }
    #[test]
    fn both_manifests_merge_by_default_without_duplicate_ids_and_keep_restrictions() {
        let temp = tempfile::tempdir().unwrap();
        let mut a = fixture(temp.path());
        a["id"] = "local-free".into();
        let mut b = a.clone();
        b["id"] = "insei-example".into();
        b["license"] = "INSEI — usage non commercial".into();
        std::fs::create_dir_all(temp.path().join("BanqueCollege/data")).unwrap();
        std::fs::create_dir_all(temp.path().join("INSEI-non-commercial")).unwrap();
        std::fs::write(
            temp.path()
                .join("BanqueCollege/data/ecrinator-catalogue.json"),
            serde_json::to_vec(
                &serde_json::json!({"version":1,"notice":"Collection libre","entries":[a.clone()]}),
            )
            .unwrap(),
        )
        .unwrap();
        std::fs::write(temp.path().join("INSEI-non-commercial/ecrinator-catalogue.json"),serde_json::to_vec(&serde_json::json!({"version":1,"notice":"INSEI — usage non commercial","entries":[b]})).unwrap()).unwrap();
        let mut entries = vec![serde_json::from_value(a).unwrap()];
        let (notices, issues) = merge(temp.path(), &mut entries);
        assert!(issues.is_empty());
        assert_eq!(entries.len(), 2);
        assert_eq!(notices.len(), 2);
        assert!(entries[1].license.contains("non commercial"));
    }
    #[test]
    fn a_damaged_optional_manifest_keeps_the_embedded_collection_available() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(temp.path().join("BanqueCollege/data")).unwrap();
        std::fs::write(
            temp.path()
                .join("BanqueCollege/data/ecrinator-catalogue.json"),
            b"broken",
        )
        .unwrap();
        let mut entries = vec![crate::library::catalog()[0].clone()];
        let (_, issues) = merge(temp.path(), &mut entries);
        assert_eq!(entries.len(), 1);
        assert_eq!(issues.len(), 1);
    }
}
