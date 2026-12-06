# Render (зона: src/render/ + бэкенды)

Владелец: Render.
Владеет: IRenderBackend, SpriteBatch, Mesh, ShaderHandle, CameraProjection (2.5D — режим проекции, не отдельная система), выбор бэкенда фактом спайка этапа 2 (ADR-002).
Не может: трогать src/core/ (только контракт), src/editors/.
Контракт обязан дать: IRenderBackend, Mesh, SpriteBatch, ShaderHandle, CameraProjection.
Gate этапа 2: null-рендер зелёный + детерминизм-тест зелёный.
