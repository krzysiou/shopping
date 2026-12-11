use std::os::unix::fs::PermissionsExt;

use shopping_lib::storage::{paths, settings::Settings};

#[test]
fn keeps_everything_in_a_private_folder_that_can_be_moved() {
    // One test, because the environment is shared by the whole process.
    std::env::remove_var("SHOPPING_HOME");
    assert_eq!(paths::data_dir(), paths::home_dir().join(".shopping"));

    let temp = tempfile::tempdir().unwrap();
    std::env::set_var("SHOPPING_HOME", temp.path().join("data"));
    let root = paths::ensure_data_dir().unwrap();
    assert_eq!(root, temp.path().join("data"));
    assert_eq!(
        std::fs::metadata(&root).unwrap().permissions().mode() & 0o777,
        0o700
    );
    std::env::remove_var("SHOPPING_HOME");
}

#[test]
fn replaces_unknown_settings_with_defaults() {
    let settings = Settings {
        theme: "neon".into(),
        language: "de".into(),
        palette: "x\"; drop".into(),
        density: "huge".into(),
        ..Settings::default()
    }
    .sanitize();

    assert_eq!(settings.theme, "system");
    assert_eq!(settings.language, "system");
    assert_eq!(settings.palette, "emerald");
    assert_eq!(settings.density, "comfortable");
}
