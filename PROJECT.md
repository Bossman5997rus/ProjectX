# PROJECTX — Игровой движок

## Кратко

Rust-движок для 2D/2.5D/3D игры с системой навыков, NPC-жизнью, генерацией уровней и редакторами.
Единый crate `engine` (не workspace). 12 зон, 58 файлов .rs, 136+ тестов.

## Архитектура

```
engine/
├── src/
│   ├── lib.rs              # Корень: pub mod для всех 12 зон
│   ├── core/               # Сцены, EntityId, Serializer, Allocator, Clock
│   ├── render/             # IRenderBackend, Mesh, SpriteBatch, NullRenderer
│   ├── input/              # InputState, ActionMap, Mouse, Gamepad
│   ├── camera/             # CameraMode (4 режима), CameraController
│   ├── worldsim/           # WorldState, World (тик, тайлы, погода)
│   ├── lifesim/            # Npc, Needs, LifeWorld, NPC-жизнь
│   ├── progression/        # LevelCurve, XpTable (без потолка)
│   ├── skillsys/           # SkillDef, Registry, Generator, Invalid
│   ├── levelgen/           # LevelData, LevelGen (детерминированная генерация)
│   ├── platform/           # Window, FileSystem, ThreadPool
│   ├── perf/               # Profiler, FrameBudget, measure
│   └── editors/            # LevelEditor, ModelEditor, CharacterEditor, AnimationEditor, EditorHost
├── tests/contract/         # Контрактные тесты
├── demo/src/lib.rs         # Интеграция Engine
├── tools/symbol-lint.py    # Врата «unknown symbol»
└── context/symbols.md      # Реестр 55 символов
```

## Зоны (12 штук)

### 1. core — ядро
- `EntityId` — тип `u64`, потолка нет
- `Scene` — CRUD сущностей + сериализация
- `Serializer` — trait (TODO:unimplemented)
- `IAllocator` — trait (TODO:unimplemented)
- `Clock` — elapsed time, tick(dt)

### 2. render — рендеринг
- `IRenderBackend` — trait (new, init, set_projection, draw_mesh, draw_sprites, present, frame_size)
- `Mesh` — vertices Vec<[f32;3]>, indices Vec<u32>
- `SpriteBatch` — sprites collection
- `ShaderHandle` — u32 handle
- `CameraProjection` — Ortho2D, Iso2_5D, Perspective3D
- `NullRenderer` — заглушка, frame_count()

### 3. input — ввод (обновлён 2025-01)
- `InputState` — клавиши, мышь, геймпад, action_map, tick()
- `ActionMap` — name → Vec<KeyCode>
- `KeyCode` — W,A,S,D, цифры, стрелки, Shift, Ctrl, Alt, Escape, Enter, Tab, Backspace
- `MouseState` — position, buttons (Left/Right/Middle/X1/X2), scroll, was_clicked(), tick()
- `MouseButton` — Left, Right, Middle, X1, X2
- `GamepadState` — 16 кнопок, 2 стика (AnalogInput), 2 триггера (0.0-1.0), read_analog()
- `GamepadButton` — A,B,X,Y, Back, Guide, Start, LStick, RStick, LTrigger, RTrigger, DPad×4
- `AnalogInput` — x,y f32 (-1.0..1.0)
- `ScrollDelta` — x,y f32

### 4. camera — камеры
- `CameraMode` — FirstPerson, ThirdPerson, TopDown, SideView
- `CameraController` — new, set_mode, cycle_mode, position, projection

### 5. worldsim — мир
- `WorldState` — tiles Vec<(i32,i32,Tile)>, width, height, tick, weather, rules
- `World` — new, query_tile, tick, state
- `WorldRules` — ticks_per_second, weather_seed, max_idle_ticks
- `TileType` — Empty, Wall, Floor, Water
- `Tile` — tile_type, changed flag

### 6. lifesim — жизнь NPC
- `Npc` — id, needs, state (NpcState), position, tick, eat, sleep, move_to
- `NpcState` — Idle, Eating, Sleeping, Socializing, Wandering
- `Needs` — hunger/energy/social (0.0-100.0), tick(dt), eat, sleep, socialize, is_hungry, is_tired, needs_social
- `LifeRules` — priorities (NeedPriority), hunger_rate, energy_rate, social_rate, sleep_hours, eat_hours
- `LifeWorld` — world, npcs, next_npc_id, add_npc, npc_count
- `LifeGenerationRules` — max_npcs, min_npcs, life_rules, npc_count(floor_tiles)
- `spawn_npc` — world, id, x, y → Option<Npc>
- `spawn` — world, level, rules → Vec<Npc>

### 7. progression — прогрессия
- `LevelCurve` — base, exponent, multiplier, cost(n), total_cost
- `XpTable` — curve, cost(level), total_cost
- Без потолка (u64, cost(10^6) считается)

### 8. skillsys — система навыков
- `SkillDef` — name, prerequisites HashSet<String>, effects Vec<Effect>
- `Effect` — name, value f32
- `SkillRegistry` — HashMap<String, SkillDef>, new, register, get, contains, len, names (O(1) поиск)
- `validate` — skill, existing_names → Result<(), InvalidReason>
- `InvalidReason` — EmptyName, DuplicateName, ConflictingEffects, SelfReferencingPrerequisite, TooManyPrerequisites, InvalidNameCharacters
- `SkillGenerator` — known_skills HashMap, combine(a, b) → Result<SkillDef, Invalid>
- `Invalid` — ConflictingEffects(effect_name, values), UnreachablePrerequisites(missing), Unnamable

### 9. levelgen — генерация уровней
- `LevelData` — seed, width, height, tiles Vec<TileType>, playable, get_tile, set_tile, to_bytes, from_bytes
- `TileType` — Empty, Wall, Floor, Water, Spawn, Exit
- `LevelGen` — generate(seed) → LevelData (детерминированная, 40% пола, L-образный путь spawn→exit), is_playable (BFS)
- 100% сидов playable

### 10. platform — платформа
- `Window` — new, close, is_closed, size, set_state, state
- `FileSystem` — read, write, exists, list, create_dir (кроссплатформенный, temp_dir)
- `ThreadPool` — new, spawn, thread_count

### 11. perf — производительность
- `Profiler` — zones HashMap<String, (start, elapsed)>, start, stop, report, get_ms
- `FrameBudget` — max_ms, elapsed_ms, within_budget, remaining_ms
- `measure` — profiler, zone, closure → R (замер + бюджет)

### 12. editors — редакторы
- `LevelEditor` — current_level, open(seed), save, load, is_playable, render(backend)
- `ModelEditor` — current_model, open, model, export, validate
- `CharacterEditor` — character, add_skill, cost_to_level
- `AnimationEditor` — animation, render
- `Animation` — name, frames Vec<Frame>, current_frame, frame_count
- `EditorHost` — open_demo_scene, edit_level, edit_model, edit_character, edit_animation, edit_own_subsystems, is_level_playable

## Реестр символов (55 total)

| Этап | Зона | Символов | Статус |
|---|---|---|---|
| 2 | Render | 7 | declared |
| 3 | Input | 9 | declared |
| 5 | Camera | 2 | declared |
| 6 | WorldSim | 4 | declared |
| 7 | LifeSim | 4 | declared |
| 8 | Progression | 2 | declared |
| 9 | SkillSys | 3 | declared |
| 10 | SkillGenerator | 2 | declared |
| 11 | LevelGen | 3 | declared |
| 12 | LifeGeneration | 3 | declared |
| 13 | Perf | 3 | declared |
| 14 | Platform | 3 | declared |
| 15 | Editors | 6 | declared |
| 16 | Engine | 1 | declared |

**Итого:** 55 символов, все declared.

## CI/CD

- **GitHub Actions**: ubuntu-latest, macos-latest, windows-latest
- **Шаги**: cargo test, symbol-lint.py
- **Статус:** GREEN ✅ на всех 3 ОС
- **Тесты:** 136 passed, 0 failed

## Зависимости

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

## Тесты

- **Unit-тесты:** в каждом модуле `#[cfg(test)] mod tests`
- **Контрактные:** tests/contract/core/, tests/contract/render/, tests/contract/camera/
- **Demo:** demo/src/lib.rs — 11 unit-тестов Engine

## Паттерны

1. **Zone-based ownership** — каждая зона пишет только свои файлы
2. **Symbol registry** — все публичные символы в context/symbols.md
3. **Symbol lint** — tools/symbol-lint.py gate (GREEN: 0 unknown)
4. **Determinism** — LevelGen: same seed → same bytes (детерминированный хеш)
5. **Pure functions** — World::tick, LevelGen::generate (не читают файлы/рендер)
6. **Backend abstraction** — IRenderBackend, не прямой доступ к рендеру
7. **No ceiling** — EntityId u64, XpTable cost(u64), SkillRegistry без лимита

## История исправлений CI

1. Workspace → single crate
2. 35 compilation errors (imports, types, borrows)
3. 13 type mismatches (u64/u32 casts)
4. 8 logic test failures (levelgen path, hunger growth)
5. 1 platform test (Windows /tmp → temp_dir)
6. 1 Unicode error (Windows console UTF-8)

## Файлы проекта

- `GIGACODE-PLAN.md` — план 17 этапов (0-16)
- `RULES.md` — 7 правил (immutable)
- `context/symbols.md` — реестр символов
- `context/phase-XX.md` — статусы этапов
- `tools/symbol-lint.py` — врата symbol gate
- `demo/src/lib.rs` — интеграция Engine
- `tests/contract/` — контрактные тесты
