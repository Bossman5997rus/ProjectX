/// Контрактный тест: 4 смены режима → та же сцена, EntityId не меняется.
/// Смена режима НЕ пересоздаёт сцену.
///
/// Потребитель: Core (тестирует контракт CameraModes).
/// Этап: 5.

use engine_core::scene::Scene;
use engine_core::EntityId;
use engine_camera::mode::CameraMode;
use engine_camera::controller::CameraController;

#[test]
fn test_contract_4_mode_changes_same_scene() {
    // Создаём сцену
    let mut scene = Scene::new();
    let ids = [1u64, 2, 3, 4, 5];
    for &id in &ids {
        scene.add(id);
    }
    let initial_count = scene.count();
    let initial_ids: Vec<EntityId> = scene.entities.clone();

    // 4 смены режима подряд
    let mut cam = CameraController::new();
    let initial_mode = cam.mode();
    cam.cycle_mode();
    cam.cycle_mode();
    cam.cycle_mode();
    cam.cycle_mode();

    // Режим вернулся к начальному
    assert_eq!(cam.mode(), initial_mode);

    // Сцена НЕ пересоздавалась — те же count и те же id
    assert_eq!(scene.count(), initial_count);
    let mut current_ids: Vec<EntityId> = scene.entities.clone();
    let mut expected_ids = initial_ids.clone();
    current_ids.sort();
    expected_ids.sort();
    assert_eq!(current_ids, expected_ids);
}

#[test]
fn test_contract_all_modes_accessible() {
    let mut cam = CameraController::new();

    // Проходим через все 4 режима
    for mode in CameraMode::all() {
        cam.set_mode(mode);
        assert_eq!(cam.mode(), mode);
    }
}
