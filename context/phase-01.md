# Этап 1 — Ядро (Core)

- **Статус:** done (pending-ci)
- **Сделано:**
  - `src/core/mod.rs`: 5 символов (EntityId, Scene, Serializer, IAllocator, Clock) — declared
  - `src/core/scene.rs`: Scene::new/add/remove/count/save/load + 4 unit-теста
  - `tests/contract/core/scene.rs`: контрактный тест create→add 3→save→load→те же id
  - Реестр `context/symbols.md`: 5 строк Core, статус declared, этап 1
  - Вывод линтера: `GREEN: 0 unknown symbols, 0 implemented без кода`
  - Сборка: не выполнена (cargo недоступен в песочнице, §0.3)
- **Не сделано:** зелёный CI (требует `git push` и CI на ubuntu/macos/windows)
- **Ошибки этапа:** —
- **Открытые вопросы:** —
- **Следующий этап:** 2, запуск: `этап 2: выполни и закрой`
