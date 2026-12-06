# Этап 5 — CameraModes

- **Статус:** done (pending-ci)
- **Сделано:**
  - `src/camera/mod.rs`: публичные экспорты (CameraMode, CameraController)
  - `src/camera/mode.rs`: CameraMode enum (FirstPerson, ThirdPerson, TopDown, SideView) + projection() + all() + 3 unit-теста
  - `src/camera/controller.rs`: CameraController (new, set_mode, cycle_mode, position, look_at, projection) + 5 unit-тестов
  - `tests/contract/camera/mode_changes.rs`: 2 контрактных теста
    - `test_contract_4_mode_changes_same_scene` — 4 смены режима → та же сцена, EntityId не меняется
    - `test_contract_all_modes_accessible` — все 4 режима доступны
  - Реестр `context/symbols.md`: 2 строки CameraModes, статус declared, этап 5
  - Вывод линтера: `GREEN: 0 unknown symbols, 0 implemented без кода`
  - Сборка: не выполнена (cargo недоступен в песочнице, §0.3)
- **Не сделано:** зелёный CI (требует `git push` и CI на ubuntu/macos/windows)
- **Ошибки этапа:** —
- **Открытые вопросы:** —
- **Следующий этап:** 6, запуск: `этап 6: выполни и закрой`
