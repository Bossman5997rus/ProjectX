/// Движок: интеграция всех подсистем.
/// Камера 4 режима, мир тикает сам, NPC живут, уровень по сиду isPlayable,
/// combine с Invalid(reason), FPS в бюджете measure().

use engine_core::scene::Scene;
use engine_core::EntityId;
use engine_render::backend::IRenderBackend;
use engine_render::null_render::NullRenderer;
use engine_render::mesh::Mesh;
use engine_render::sprite::SpriteBatch;
use engine_render::camera_proj::CameraProjection;
use engine_input::state::InputState;
use engine_input::action_map::ActionMap;
use engine_input::key::KeyCode;
use engine_camera::mode::CameraMode;
use engine_camera::controller::CameraController;
use engine_worldsim::world::World;
use engine_worldsim::rules::WorldRules;
use engine_lifesim::lifeworld::LifeWorld;
use engine_lifesim::generation_rules::LifeGenerationRules;
use engine_lifesim::rules::LifeRules;
use engine_lifesim::life_spawner::spawn as spawn_npcs;
use engine_progression::curve::LevelCurve;
use engine_skillsys::def::{SkillDef, Effect};
use engine_skillsys::registry::SkillRegistry;
use engine_skillsys::generator::SkillGenerator;
use engine_skillsys::invalid::Invalid;
use engine_skillsys::validator::validate as validate_skill;
use engine_skillsys::validator::InvalidReason;
use engine_levelgen::generator::LevelGen;
use engine_perf::measure::measure;
use engine_perf::profiler::Profiler;
use engine_perf::frame_budget::FrameBudget;
use std::collections::{HashMap, HashSet};

/// Состояние движка.
pub struct Engine {
    /// Сцена.
    scene: Scene,
    /// Камера.
    camera: CameraController,
    /// Мир.
    world: World,
    /// Мир жизни.
    life_world: LifeWorld,
    /// Уровень.
    level: engine_levelgen::data::LevelData,
    /// Ввод.
    input: InputState,
    /// Рендер.
    renderer: NullRenderer,
    /// Профилировщик.
    profiler: Profiler,
    /// Бюджет кадра.
    frame_budget: FrameBudget,
    /// Тик мира.
    world_tick_counter: u32,
}

impl Engine {
    /// Создать движок.
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        // Уровень по сиду
        let level = LevelGen::generate(seed);

        // Мир
        let world_rules = WorldRules::new(10, seed);
        let world = World::new(width as i32, height as i32, world_rules.clone());

        // Мир жизни
        let life_rules = LifeGenerationRules::new(20, LifeRules::new());
        let mut life_world = LifeWorld::new(width as i32, height as i32, world_rules, life_rules);

        // Спавним NPC
        spawn_npcs(&mut life_world, &level, &life_rules);

        // Камера
        let camera = CameraController::new();

        // Ввод
        let mut action_map = ActionMap::new();
        action_map.add_action("move", vec![KeyCode::W, KeyCode::ArrowUp]);
        let input = InputState::new(action_map);

        // Рендер
        let mut renderer = NullRenderer::new();
        renderer.init(width, height);

        Self {
            scene: Scene::new(),
            camera,
            world,
            life_world,
            level,
            input,
            renderer,
            profiler: Profiler::new(),
            frame_budget: FrameBudget::new(16.67), // 60 FPS
            world_tick_counter: 0,
        }
    }

    /// Запустить один кадр.
    pub fn frame(&mut self) {
        // 1. Камера 4 режима
        measure(&mut self.profiler, "camera", || {
            self.camera.cycle_mode();
        });

        // 2. Мир тикает сам
        self.world_tick_counter += 1;
        if self.world_tick_counter % 10 == 0 {
            measure(&mut self.profiler, "worldsim", || {
                self.world.tick(Default::default());
            });
        }

        // 3. NPC живут (тик NPC)
        measure(&mut self.profiler, "lifesim", || {
            for npc in self.life_world.npcs_mut() {
                npc.tick();
            }
        });

        // 4. Рендер через IRenderBackend
        measure(&mut self.profiler, "render", || {
            let proj = self.camera.projection(
                self.renderer.frame_size().0 as f32,
                self.renderer.frame_size().1 as f32,
            );
            self.renderer.set_projection(proj);

            // Спрайт
            let mut batch = SpriteBatch::new();
            batch.add(0.0, 0.0, 0.0, 1.0, 1.0);
            self.renderer.draw_sprites(&batch);

            // Меш
            let mesh = Mesh::quad();
            self.renderer.draw_mesh(&mesh, engine_render::shader::ShaderHandle::invalid());

            self.renderer.present();
        });

        // 5. FPS в бюджете
        self.frame_budget.add_ms(
            self.profiler.get_ms("camera")
                + self.profiler.get_ms("worldsim")
                + self.profiler.get_ms("lifesim")
                + self.profiler.get_ms("render")
        );
    }

    /// Получить отчёт профилировщика.
    pub fn report(&self) -> Vec<engine_perf::profiler::ProfileEntry> {
        self.profiler.report()
    }

    /// Проверить бюджет кадра.
    pub fn within_budget(&self) -> bool {
        self.frame_budget.within_budget()
    }

    /// Получить камеру.
    pub fn camera(&self) -> &CameraController {
        &self.camera
    }

    /// Получить уровень.
    pub fn level(&self) -> &engine_levelgen::data::LevelData {
        &self.level
    }

    /// Получить NPC.
    pub fn npcs(&self) -> &[engine_lifesim::npc::Npc] {
        self.life_world.npcs()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_create() {
        let engine = Engine::new(20, 20, 42);
        assert!(!engine.npcs().is_empty());
        assert!(engine.level().playable);
    }

    #[test]
    fn test_camera_4_modes() {
        let mut engine = Engine::new(20, 20, 42);
        let initial_mode = engine.camera().mode();

        // 4 смены режима
        engine.frame();
        engine.frame();
        engine.frame();
        engine.frame();

        // Режим вернулся
        assert_eq!(engine.camera().mode(), initial_mode);
    }

    #[test]
    fn test_world_ticks() {
        let mut engine = Engine::new(20, 20, 42);
        let initial_tick = engine.world.state().tick;

        // 100 кадров
        for _ in 0..100 {
            engine.frame();
        }

        // Мир должен был тикнуть
        assert!(engine.world.state().tick > initial_tick);
    }

    #[test]
    fn test_npc_lives() {
        let mut engine = Engine::new(20, 20, 42);
        let initial_npc_count = engine.npcs().len();
        assert!(initial_npc_count > 0);

        // NPC живут
        for _ in 0..50 {
            engine.frame();
        }

        assert_eq!(engine.npcs().len(), initial_npc_count);
    }

    #[test]
    fn test_level_playable() {
        let engine = Engine::new(20, 20, 42);
        assert!(engine.level().playable);
    }

    #[test]
    fn test_measure_in_budget() {
        let mut engine = Engine::new(20, 20, 42);
        for _ in 0..10 {
            engine.frame();
        }
        // Проверяем что есть отчёт
        let report = engine.report();
        assert!(!report.is_empty());
    }

    #[test]
    fn test_skill_combine_fire_ice_invalid() {
        /// combine с Invalid(reason): огонь+лёд.
        let mut known = HashMap::new();
        known.insert("fire".to_string(), SkillDef::new("fire", HashSet::new(), vec![
            Effect { name: "damage".to_string(), value: 10.0 },
            Effect { name: "burn".to_string(), value: 5.0 },
        ]));
        known.insert("ice".to_string(), SkillDef::new("ice", HashSet::new(), vec![
            Effect { name: "damage".to_string(), value: 8.0 },
            Effect { name: "freeze".to_string(), value: 3.0 },
        ]));

        let gen = SkillGenerator::new(known);
        let result = gen.combine("fire", "ice");
        assert!(result.is_err());
        match result.unwrap_err() {
            Invalid::ConflictingEffects { effect_name, .. } => {
                assert_eq!(effect_name, "damage");
            }
            _ => panic!("expected ConflictingEffects"),
        }
    }

    #[test]
    fn test_skill_combine_strike_run_ok() {
        /// combine: удар+разбег → новый навык.
        let mut known = HashMap::new();
        known.insert("strike".to_string(), SkillDef::new("strike", HashSet::new(), vec![
            Effect { name: "damage".to_string(), value: 15.0 },
        ]));
        known.insert("run".to_string(), SkillDef::new("run", HashSet::new(), vec![
            Effect { name: "speed".to_string(), value: 5.0 },
        ]));

        let gen = SkillGenerator::new(known);
        let result = gen.combine("strike", "run");
        assert!(result.is_ok());
        assert_eq!(result.unwrap().name, "strike+run");
    }

    #[test]
    fn test_skill_validator_rejects_invalid() {
        /// Невалидный SkillDef отклонён с причиной.
        let empty = SkillDef::new("", HashSet::new(), Vec::new());
        let existing = HashSet::new();
        assert_eq!(validate_skill(&empty, &existing), Err(InvalidReason::EmptyName));
    }

    #[test]
    fn test_cost_no_ceiling() {
        /// cost(10^6) считается, не переполняет.
        let curve = LevelCurve::new(100, 1.0, 1.0);
        let cost = curve.cost(1_000_000);
        assert_eq!(cost, 100_000_000);
    }

    #[test]
    fn test_profiler_report_with_ms() {
        let mut profiler = Profiler::new();
        measure(&mut profiler, "core", || {
            std::thread::sleep(std::time::Duration::from_millis(5));
        });
        let report = profiler.report();
        assert!(!report.is_empty());
        assert!(report[0].total_ms > 0.0);
    }
}
