/// Контрактный тест на Scene: create → add 3 → save → load → тот же count и те же id.
///
/// Потребитель: Core (тестирует контракт Core).
/// Этап: 1.

use engine_core::scene::Scene;
use engine_core::EntityId;

#[test]
fn test_contract_create_add_save_load() {
    // create
    let mut scene = Scene::new();
    assert_eq!(scene.count(), 0);

    // add 3
    let ids = [100u64, 200, 300];
    for &id in &ids {
        scene.add(id);
    }
    assert_eq!(scene.count(), 3);

    // save
    let data = scene.save().unwrap();

    // load
    let loaded = Scene::load(&data).unwrap();
    assert_eq!(loaded.count(), 3);

    // те же id
    let mut original_ids = ids.to_vec();
    let mut loaded_ids = loaded.entities.clone();
    original_ids.sort();
    loaded_ids.sort();
    assert_eq!(original_ids, loaded_ids);
}
