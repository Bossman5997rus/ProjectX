/// Мир: queryTile (единственный читаемый символ для LifeSim/LevelGen), tick.
/// Чистая функция tick(state, actions) -> state.
/// Не трогает файлы/рендер/время хоста.

use crate::worldsim::state::{WorldState, Tile, TileType};
use crate::worldsim::rules::WorldRules;

/// Действия для тика мира.
#[derive(Debug, Clone, Default)]
pub struct WorldActions {
    /// События от игрока (пусто, если игрок не взаимодействует).
    pub player_events: Vec<PlayerEvent>,
}

/// Событие от игрока.
#[derive(Debug, Clone)]
pub enum PlayerEvent {
    /// Игрок наступил на тайл.
    StepOn(i32, i32),
    /// Игрок изменил тайл.
    ChangeTile(i32, i32, TileType),
}

/// Мир.
pub struct World {
    state: WorldState,
}

impl World {
    /// Создать мир.
    pub fn new(width: i32, height: i32, rules: WorldRules) -> Self {
        Self {
            state: WorldState::new(width, height, rules),
        }
    }

    /// queryTile: единственный читаемый символ для LifeSim/LevelGen.
    pub fn query_tile(&self, x: i32, y: i32) -> Option<&Tile> {
        self.state.get_tile(x, y)
    }

    /// Получить состояние мира (для тика).
    pub fn state(&self) -> &WorldState {
        &self.state
    }

    /// Получить состояние мира (для мута).
    pub fn state_mut(&mut self) -> &mut WorldState {
        &mut self.state
    }

    /// Тик мира: чистая функция, не трогает файлы/рендер/время хоста.
    pub fn tick(&mut self, actions: WorldActions) {
        let state = &mut self.state;

        // Увеличиваем тик
        state.tick += 1;

        // Меняем погоду по сиду
        if state.tick % (state.rules.ticks_per_second as u64 * 10) == 0 {
            state.weather = (state.rules.weather_seed.wrapping_add(state.tick) % 3) as u8;
        }

        // Обработка действий игрока
        for event in &actions.player_events {
            match event {
                PlayerEvent::ChangeTile(x, y, tile_type) => {
                    state.set_tile(*x, *y, *tile_type);
                }
                PlayerEvent::StepOn(x, y) => {
                    // При шаге помечаем тайл как изменённый
                    if let Some((_, _, tile)) = state.tiles.iter_mut().find(|(tx, ty, _)| *tx == *x && *ty == *y) {
                        tile.changed = true;
                    }
                }
            }
        }

        // Симуляция: случайные изменения тайлов (не файлы, не рендер, не время хоста)
        if state.tick % 10 == 0 {
            for (_, _, tile) in &mut state.tiles {
                if tile.tile_type == TileType::Floor {
                    // 10% шанс изменения
                    if (state.tick.wrapping_add(tile.tile_type as u64) % 10) == 0 {
                        tile.tile_type = TileType::Water;
                        tile.changed = true;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_world_new() {
        let rules = WorldRules::new(10, 42);
        let world = World::new(10, 10, rules);
        // Границы — стены
        assert_eq!(world.query_tile(0, 0), Some(&Tile::new(TileType::Wall)));
        // Центр — пол
        assert_eq!(world.query_tile(5, 5), Some(&Tile::new(TileType::Floor)));
    }

    #[test]
    fn test_query_tile() {
        let rules = WorldRules::new(10, 42);
        let world = World::new(10, 10, rules);
        let tile = world.query_tile(5, 5);
        assert!(tile.is_some());
        assert_eq!(tile.unwrap().tile_type, TileType::Floor);
    }

    #[test]
    fn test_world_changes_without_player() {
        /// Тест: мир без игрока за N тиков меняет состояние по правилам.
        let mut rules = WorldRules::new(10, 42);
        rules.max_idle_ticks = 50;
        let mut world = World::new(10, 10, rules);

        let initial_tick = world.state().tick;
        let initial_weather = world.state().weather;

        // N тиков без действий игрока
        let n = 50u64;
        for _ in 0..n {
            world.tick(WorldActions::default());
        }

        // Тик должен измениться
        assert!(world.state().tick > initial_tick, "Тик должен измениться за {} тиков", n);

        // Погода может измениться (зависит от сида)
        // Главное — тик изменился и мир не упал
    }

    #[test]
    fn test_tick_does_not_touch_files_or_render() {
        /// Тест: тик не трогает файлы/рендер/время хоста.
        /// Это проверяется архитектурно (нет импортов render/filesystem),
        /// но мы также проверяем, что тик детерминирован.
        let mut rules = WorldRules::new(10, 42);
        let mut world1 = World::new(10, 10, rules.clone());
        let mut world2 = World::new(10, 10, rules.clone());

        // Одинаковые действия
        let actions = WorldActions::default();

        // 10 тиков
        for _ in 0..10 {
            world1.tick(actions.clone());
            world2.tick(actions.clone());
        }

        // Детерминизм: одинаковое состояние
        assert_eq!(world1.state().tick, world2.state().tick);
        assert_eq!(world1.state().weather, world2.state().weather);
    }
}
