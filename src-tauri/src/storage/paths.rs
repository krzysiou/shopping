use std::path::PathBuf;

use anyhow::{Context, Result};

pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

/// Root of everything Shopping stores: `~/.shopping`.
/// `SHOPPING_HOME` overrides it (useful for development and tests).
pub fn data_dir() -> PathBuf {
    match std::env::var_os("SHOPPING_HOME") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => home_dir().join(".shopping"),
    }
}

/// Product pictures cut from leaflet pages.
pub fn pictures_dir() -> PathBuf {
    data_dir().join("pictures")
}

/// Lists written out to be shared with another device.
pub fn shared_dir() -> PathBuf {
    data_dir().join("shared")
}

/// Creates the data folder, readable by its owner only: the MySQL socket in it
/// accepts connections without a password.
pub fn ensure_data_dir() -> Result<PathBuf> {
    use std::os::unix::fs::PermissionsExt;

    let root = data_dir();
    std::fs::create_dir_all(&root).with_context(|| format!("creating {}", root.display()))?;
    std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700))
        .with_context(|| format!("securing {}", root.display()))?;
    Ok(root)
}
