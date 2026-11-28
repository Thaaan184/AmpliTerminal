use ampli_terminal_lib::presets::{factory_presets, PresetStore};

#[test]
fn factory_presets_ship_five_distinct_rigs_and_user_crud_persists() {
    let factories = factory_presets();
    assert_eq!(factories.len(), 5);
    assert_eq!(factories[0].name, "Clean Sparkle");
    assert_eq!(factories[3].name, "Modern High-Gain");

    let dir = std::env::temp_dir().join("ampliterminal_presets_test");
    let _ = std::fs::remove_dir_all(&dir);
    let store = PresetStore::new(dir);
    let mut custom = factories[2].clone();
    custom.id = "user-test-1".into();
    custom.name = "My Crunch".into();
    custom.factory = false;
    store.save(&custom).unwrap();
    let all = store.list().unwrap();
    assert_eq!(all.len(), 6);
    store.delete("user-test-1").unwrap();
    assert_eq!(store.list().unwrap().len(), 5);
    assert!(store.delete(&factories[0].id).is_err());
}
