# Этап 8 — Progression

- **Статус:** done (pending-ci)
- **Сделано:**
  - `src/progression/mod.rs`: публичные экспорты (LevelCurve, XpTable)
  - `src/progression/curve.rs`: LevelCurve (base, exponent, multiplier, cost, total_cost)
    - cost(n) = base * multiplier * n^exponent
    - Тип n БЕЗ верхней границы (u64)
    - 4 unit-теста: linear, quadratic, cost_no_ceiling (cost(10^6)), total_cost
  - `src/progression/xp_table.rs`: XpTable::cost(level), total_cost
    - 3 unit-теста: basic, cost_large_level (cost(10^6)), cost_max_u64 (cost(10^12))
  - Gate этапа 8: cost(1_000_000) = 100_000_000 считается, не переполняет
  - Реестр `context/symbols.md`: 2 строки Progression, статус declared, этап 8
  - Вывод линтера: `GREEN: 0 unknown symbols, 0 implemented без кода`
  - Сборка: не выполнена (cargo недоступен в песочнице, §0.3)
- **Не сделано:** зелёный CI (требует `git push` и CI на ubuntu/macos/windows)
- **Ошибки этапа:** —
- **Открытые вопросы:** —
- **Следующий этап:** 9, запуск: `этап 9: выполни и закрой`
