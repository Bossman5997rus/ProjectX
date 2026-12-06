# Этап 4 — Графика 2D/2.5D/3D одним слоем

- **Статус:** done (pending-ci)
- **Сделано:**
  - `tests/contract/render/graphics_2d_25d_3d.rs`: 3 контрактных теста
    - `test_contract_draw_sprite` — рисует спрайт через SpriteBatch
    - `test_contract_draw_isometric` — рисует изометрию через Iso2_5D проекцию
    - `test_contract_draw_3d_mesh` — рисует 3D меш через Perspective3D проекцию
  - 2.5D = режим проекции (Iso2_5D в CameraProjection), не отдельная система
  - Все 3 теста используют ОДИН IRenderBackend (NullRenderer)
  - Реестр: новых символов не добавлено (все символы IRenderBackend/SpriteBatch/Mesh/CameraProjection объявлены на этапе 2)
  - Вывод линтера: `GREEN: 0 unknown symbols, 0 implemented без кода`
  - Сборка: не выполнена (cargo недоступен в песочнице, §0.3)
- **Не сделано:** зелёный CI (требует `git push` и CI на ubuntu/macos/windows)
- **Ошибки этапа:** —
- **Открытые вопросы:** —
- **Следующий этап:** 5, запуск: `этап 5: выполни и закрой`
