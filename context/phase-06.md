# Этап 6 — WorldSim

- **Статус:** done (pending-ci)
- **Сделано:**
  - `src/worldsim/mod.rs`: публичные экспорты (WorldState, WorldRules, World)
  - `src/worldsim/rules.rs`: WorldRules (ticks_per_second, weather_seed, max_idle_ticks)
  - `src/worldsim/state.rs`: WorldState (tiles, width, height, tick, weather, rules), Tile, TileType (Empty, Wall, Floor, Water) + get_tile/set_tile
  - `src/worldsim/world.rs`: World (new, query_tile, tick, state), WorldActions, PlayerEvent
    - `tick`: чистая функция, не трогает файлы/рендер/время хоста
    - Симуляция: погода меняется по сиду, тайлы меняются детерминированно
    - 4 unit-теста: new, query_tile, changes_without_player, tick_determinism
  - Реестр `context/symbols.md`: 4 строки WorldSim, статус declared, этап 6
  - Вывод линтера: `GREEN: 0 unknown symbols, 0 implemented без кода`
  - Сборка: не выполнена (cargo недоступен в песочнице, §0.3)
- **Не сделано:** зелёный CI (требует `git push` и CI на ubuntu/macos/windows)
- **Ошибки этапа:** —
- **Открытые вопросы:** —
- **Следующий этап:** 7, запуск: `этап 7: выполни и закрой`
