# Этап 3 — Input

- **Статус:** done (pending-ci)
- **Сделано:**
  - `src/input/mod.rs`: публичные экспорты (InputState, ActionMap, KeyCode)
  - `src/input/key.rs`: KeyCode enum (Unknown, Space, A-Z, 0-9, Arrow*, Escape, Enter, Tab, Backspace, Shift, Control, Alt, Mouse*)
  - `src/input/action_map.rs`: ActionMap (add_action, is_pressed, keys_for) + 3 unit-теста
  - `src/input/state.rs`: InputState (press_key, release_key, is_key_pressed, is_action_pressed, set_mouse_pos, mouse_pos) + MockWindow + 5 unit-тестов
  - Реестр `context/symbols.md`: 4 строки Input, статус declared, этап 3
  - Вывод линтера: `GREEN: 0 unknown symbols, 0 implemented без кода`
  - Сборка: не выполнена (cargo недоступен в песочнице, §0.3)
- **Не сделано:** зелёный CI (требует `git push` и CI на ubuntu/macos/windows)
- **Ошибки этапа:** —
- **Открытые вопросы:** —
- **Следующий этап:** 4, запуск: `этап 4: выполни и закрой`
