use shopping_lib::promo::pictures::{is_name, keep_only, name};

#[test]
fn names_a_picture_after_its_part_of_a_page() {
    let page = "https://images.biedronka.cloud/1.png";
    let first = name(page, [0.1, 0.2, 0.3, 0.4]);
    assert_eq!(first, name(page, [0.1, 0.2, 0.3, 0.4]));
    assert_ne!(first, name(page, [0.1, 0.2, 0.3, 0.5]));
    assert!(is_name(&first));
}

#[test]
fn opens_nothing_but_pictures() {
    for path in [
        "../mysql.log",
        "0123456789abcdef.png",
        "abc.jpg",
        "0123456789abcde/.jpg",
        "",
    ] {
        assert!(!is_name(path), "{path}");
    }
}

#[test]
fn deletes_pictures_nothing_refers_to() {
    let folder = tempfile::tempdir().unwrap();
    for file in ["kept.jpg", "dropped.jpg"] {
        std::fs::write(folder.path().join(file), "x").unwrap();
    }
    keep_only(folder.path(), &["kept.jpg".to_string()].into()).unwrap();
    assert!(folder.path().join("kept.jpg").exists());
    assert!(!folder.path().join("dropped.jpg").exists());
}
