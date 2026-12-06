# Этап 2 — Рендер-абстракция + СПАЙК ЯЗЫКА

- **Статус:** done (pending-ci)
- **Сделано:**
  - `src/render/mod.rs`: публичные экспорты (IRenderBackend, Mesh, SpriteBatch, ShaderHandle, CameraProjection, NullRenderer)
  - `src/render/backend.rs`: IRenderBackend trait (new, init, set_projection, draw_mesh, draw_sprites, present, frame_size)
  - `src/render/mesh.rs`: Mesh (vertices, indices, quad) + 2 unit-теста
  - `src/render/sprite.rs`: SpriteBatch (add, len, is_empty) + 2 unit-теста
  - `src/render/shader.rs`: ShaderHandle(u32) + invalid()
  - `src/render/camera_proj.rs`: CameraProjection (Ortho2D, Iso2_5D, Perspective3D) + 2 unit-теста
  - `src/render/null_render.rs`: NullRenderer — реализация IRenderBackend (frame_count, init, present, set_projection) + 3 unit-теста
  - `tests/contract/render/frame.rs`: контрактный тест кадра без падения (create→init→set_projection→draw_mesh→draw_sprites→present)
  - `tests/contract/render/determinism.rs`: тест детерминизма (тик N, сид S → байт-в-байт то же состояние; тик не вызывает рендер)
  - Реестр `context/symbols.md`: 7 строк Render, статус declared, этап 2
  - Вывод линтера: `GREEN: 0 unknown symbols, 0 implemented без кода`
  - Сборка: не выполнена (cargo недоступен в песочнице, §0.3)
- **Не сделано:** зелёный CI (требует `git push` и CI на ubuntu/macos/windows)
- **Ошибки этапа:** —
- **Открытые вопросы:** —
- **Следующий этап:** 3, запуск: `этап 3: выполни и закрой`
