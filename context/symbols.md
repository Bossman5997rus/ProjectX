# Реестр символов

Формат строки: `| символ | сигнатура | владелец | статус(declared/implemented/removed) | этап |`.

Правила:
1. Только владелец пишет;
2. Запись вместе с кодом в его зоне (иначе declared);
3. Нет записи → линтер падает `unknown symbol`;
4. Сломать контракт = новая строка + старая → `removed` + заявка.

## Этап 2 — Render (7 declared)

| символ | сигнатура | владелец | статус | этап |
|---|---|---|---|---|
| IRenderBackend | `pub trait IRenderBackend { new, init, set_projection, draw_mesh, draw_sprites, present, frame_size }` | Render | declared | 2 |
| Mesh | `pub struct Mesh { vertices, indices }` | Render | declared | 2 |
| SpriteBatch | `pub struct SpriteBatch { sprites }` | Render | declared | 2 |
| ShaderHandle | `pub struct ShaderHandle(pub u32)` | Render | declared | 2 |
| CameraProjection | `pub enum CameraProjection { Ortho2D, Iso2_5D, Perspective3D }` | Render | declared | 2 |
| NullRenderer | `pub struct NullRenderer { new, frame_count }` | Render | declared | 2 |
| IRenderBackend::set_projection | `fn set_projection(&mut self, proj: CameraProjection)` | Render | declared | 2 |

После этапа 2: 5 строк core declared, 7 строк render declared, 0 implemented до зелёного CI.

## Этап 3 — Input (9 declared)

| символ | сигнатура | владелец | статус | этап |
|---|---|---|---|---|
| InputState | `pub struct InputState { new, press_key, release_key, is_key_pressed, is_action_pressed, set_mouse_pos, mouse_pos, press_mouse, release_mouse, was_mouse_clicked, set_mouse_scroll, mouse_scroll, add_gamepad, gamepad, tick }` | Input | declared | 3 |
| ActionMap | `pub struct ActionMap { new, add_action, is_pressed, keys_for }` | Input | declared | 3 |
| KeyCode | `pub enum KeyCode { Unknown, Space, W, A, ArrowUp, ... }` | Input | declared | 3 |
| MockWindow | `pub struct MockWindow { new, size }` | Input | declared | 3 |
| MouseState | `pub struct MouseState { new, set_position, position, press_button, release_button, is_button_pressed, was_clicked, set_scroll, scroll, tick }` | Input | declared | 3 |
| MouseButton | `pub enum MouseButton { Left, Right, Middle, X1, X2 }` | Input | declared | 3 |
| ScrollDelta | `pub struct ScrollDelta { x, y }` | Input | declared | 3 |
| GamepadState | `pub struct GamepadState { new, press_button, release_button, is_button_pressed, set_stick, set_trigger, left_stick_value, right_stick_value, id, read_analog }` | Input | declared | 3 |
| GamepadButton | `pub enum GamepadButton { A, B, X, Y, Back, Guide, Start, LStick, RStick, LTrigger, RTrigger, DPadUp, DPadDown, DPadLeft, DPadRight }` | Input | declared | 3 |

После этапа 3: 5 core + 7 render + 9 input + 2 camera declared.

## Этап 5 — CameraModes (2 declared)

| символ | сигнатура | владелец | статус | этап |
|---|---|---|---|---|
| CameraMode | `pub enum CameraMode { FirstPerson, ThirdPerson, TopDown, SideView }` | CameraModes | declared | 5 |
| CameraController | `pub struct CameraController { new, set_mode, cycle_mode, position, projection }` | CameraModes | declared | 5 |

После этапа 5: 5 core + 7 render + 4 input + 2 camera declared.

## Этап 6 — WorldSim (4 declared)

| символ | сигнатура | владелец | статус | этап |
|---|---|---|---|---|
| WorldState | `pub struct WorldState { tiles, width, height, tick, weather, rules }` | WorldSim | declared | 6 |
| World | `pub struct World { new, query_tile, tick, state }` | WorldSim | declared | 6 |
| WorldRules | `pub struct WorldRules { ticks_per_second, weather_seed, max_idle_ticks }` | WorldSim | declared | 6 |
| TileType | `pub enum TileType { Empty, Wall, Floor, Water }` | WorldSim | declared | 6 |

После этапа 6: 5 core + 7 render + 4 input + 2 camera + 4 worldsim declared.

## Этап 7 — LifeSim (4 declared)

| символ | сигнатура | владелец | статус | этап |
|---|---|---|---|---|
| Npc | `pub struct Npc { id, needs, state, position, tick, eat, sleep, move_to }` | LifeSim | declared | 7 |
| Needs | `pub struct Needs { hunger, energy, social, tick, eat, sleep, socialize, is_hungry }` | LifeSim | declared | 7 |
| LifeRules | `pub struct LifeRules { priorities, hunger_rate, energy_rate, social_rate }` | LifeSim | declared | 7 |
| spawn_npc | `pub fn spawn_npc(world: &mut World, id: u64, x: i32, y: i32) -> Option<Npc>` | LifeSim | declared | 7 |

После этапа 7: 5 core + 7 render + 4 input + 2 camera + 4 worldsim + 4 lifesim declared.

## Этап 8 — Progression (2 declared)

| символ | сигнатура | владелец | статус | этап |
|---|---|---|---|---|
| LevelCurve | `pub struct LevelCurve { base, exponent, multiplier, cost, total_cost }` | Progression | declared | 8 |
| XpTable | `pub struct XpTable { curve, cost, total_cost }` | Progression | declared | 8 |

После этапа 8: 5 core + 7 render + 4 input + 2 camera + 4 worldsim + 4 lifesim + 2 progression declared.

## Этап 9 — SkillSys (3 declared)

| символ | сигнатура | владелец | статус | этап |
|---|---|---|---|---|
| SkillDef | `pub struct SkillDef { name, prerequisites, effects }` | SkillSys | declared | 9 |
| SkillRegistry | `pub struct SkillRegistry { new, register, get, contains, len, names }` | SkillSys | declared | 9 |
| validate | `pub fn validate(skill: &SkillDef, existing: &HashSet<String>) -> Result<(), InvalidReason>` | SkillSys | declared | 9 |

После этапа 9: 5 core + 7 render + 4 input + 2 camera + 4 worldsim + 4 lifesim + 2 progression + 3 skillsys declared.

## Этап 10 — SkillGenerator (2 declared)

| символ | сигнатура | владелец | статус | этап |
|---|---|---|---|---|
| SkillGenerator | `pub struct SkillGenerator { new, combine }` | SkillSys | declared | 10 |
| Invalid | `pub enum Invalid { ConflictingEffects, UnreachablePrerequisites, Unnamable }` | SkillSys | declared | 10 |

После этапа 10: 5 core + 7 render + 4 input + 2 camera + 4 worldsim + 4 lifesim + 2 progression + 5 skillsys declared.

## Этап 11 — LevelGen (3 declared)

| символ | сигнатура | владелец | статус | этап |
|---|---|---|---|---|
| LevelData | `pub struct LevelData { seed, width, height, tiles, playable, get_tile, set_tile, to_bytes, from_bytes }` | LevelGen | declared | 11 |
| LevelGen | `pub struct LevelGen; { generate, is_playable }` | LevelGen | declared | 11 |
| TileType | `pub enum TileType { Empty, Wall, Floor, Water, Spawn, Exit }` | LevelGen | declared | 11 |

После этапа 11: 5 core + 7 render + 4 input + 2 camera + 4 worldsim + 4 lifesim + 2 progression + 5 skillsys + 3 levelgen declared.

## Этап 12 — Генерация жизни (3 declared)

| символ | сигнатура | владелец | статус | этап |
|---|---|---|---|---|
| LifeWorld | `pub struct LifeWorld { new, world, npcs, npc_count, add_npc }` | LifeSim | declared | 12 |
| LifeGenerationRules | `pub struct LifeGenerationRules { max_npcs, min_npcs, life_rules, npc_count }` | LifeSim | declared | 12 |
| spawn | `pub fn spawn(world: &mut LifeWorld, level: &LevelData, rules: &LifeGenerationRules) -> Vec<Npc>` | LifeSim | declared | 12 |

После этапа 12: 5 core + 7 render + 4 input + 2 camera + 4 worldsim + 7 lifesim + 2 progression + 5 skillsys + 3 levelgen declared.

## Этап 13 — Perf (3 declared)

| символ | сигнатура | владелец | статус | этап |
|---|---|---|---|---|
| Profiler | `pub struct Profiler { new, start, stop, report, get_ms }` | Perf | declared | 13 |
| FrameBudget | `pub struct FrameBudget { max_ms, elapsed_ms, within_budget, remaining_ms }` | Perf | declared | 13 |
| measure | `pub fn measure<F, R>(profiler: &mut Profiler, zone: &str, f: F) -> R` | Perf | declared | 13 |

После этапа 13: 5 core + 7 render + 4 input + 2 camera + 4 worldsim + 7 lifesim + 2 progression + 5 skillsys + 3 levelgen + 3 perf declared.

## Этап 14 — Platform (3 declared)

| символ | сигнатура | владелец | статус | этап |
|---|---|---|---|---|
| Window | `pub struct Window { new, close, is_closed, size, set_state, state }` | Platform | declared | 14 |
| FileSystem | `pub struct FileSystem; { new, read, write, exists, list, create_dir }` | Platform | declared | 14 |
| ThreadPool | `pub struct ThreadPool { new, spawn, thread_count }` | Platform | declared | 14 |

После этапа 14: 5 core + 7 render + 4 input + 2 camera + 4 worldsim + 7 lifesim + 2 progression + 5 skillsys + 3 levelgen + 3 perf + 3 platform declared.

## Этап 15 — Editors (6 declared)

| символ | сигнатура | владелец | статус | этап |
|---|---|---|---|---|
| LevelEditor | `pub struct LevelEditor { new, open, save, load, is_playable, render }` | Editors | declared | 15 |
| ModelEditor | `pub struct ModelEditor { new, open, model, export, validate }` | Editors | declared | 15 |
| CharacterEditor | `pub struct CharacterEditor { new, open, character, add_skill, cost_to_level }` | Editors | declared | 15 |
| AnimationEditor | `pub struct AnimationEditor { new, open, animation, render }` | Editors | declared | 15 |
| Animation | `pub struct Animation { name, frames, current_frame, frame_count }` | Editors | declared | 15 |
| EditorHost | `pub struct EditorHost { new, open_demo_scene, edit_level, edit_model, edit_character, edit_animation }` | Editors | declared | 15 |

После этапа 15: 5 core + 7 render + 4 input + 2 camera + 4 worldsim + 7 lifesim + 2 progression + 5 skillsys + 3 levelgen + 3 perf + 3 platform + 6 editors declared.

## Этап 16 — Integration (1 declared)

| символ | сигнатура | владелец | статус | этап |
|---|---|---|---|---|
| Engine | `pub struct Engine { new, frame, report, within_budget, camera, level, npcs }` | Editors | declared | 16 |

После этапа 16: 5 core + 7 render + 4 input + 2 camera + 4 worldsim + 7 lifesim + 2 progression + 5 skillsys + 3 levelgen + 3 perf + 3 platform + 7 editors declared.
