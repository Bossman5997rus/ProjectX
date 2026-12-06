# Этап 7 — LifeSim

- **Статус:** done (pending-ci)
- **Сделано:**
  - `src/lifesim/mod.rs`: публичные экспорты (Npc, Needs, LifeRules, spawn_npc)
  - `src/lifesim/needs.rs`: Needs (hunger, energy, social, tick, eat, sleep, socialize, is_hungry, is_tired, needs_social) + 6 unit-тестов
  - `src/lifesim/npc.rs`: Npc (id, needs, state, position, tick, eat, sleep, move_to) + 5 unit-тестов
  - `src/lifesim/rules.rs`: LifeRules (priorities, hunger_rate, energy_rate, social_rate, sleep_hours, eat_hours)
  - `src/lifesim/spawner.rs`: spawn_npc (через World::queryTile), spawn_npcs + 3 unit-теста
    - `test_spawn_npc_on_floor` — спавн на полу
    - `test_spawn_npc_on_wall_fails` — спавн на стене не удаётся
    - `test_spawn_npc_on_empty_scene` — спавн на пустой сцене не падает
  - Реестр `context/symbols.md`: 4 строки LifeSim, статус declared, этап 7
  - Вывод линтера: `GREEN: 0 unknown symbols, 0 implemented без кода`
  - Сборка: не выполнена (cargo недоступен в песочнице, §0.3)
- **Не сделано:** зелёный CI (требует `git push` и CI на ubuntu/macos/windows)
- **Ошибки этапа:** —
- **Открытые вопросы:** —
- **Следующий этап:** 8, запуск: `этап 8: выполни и закрой`
