/// Спавн NPC: только через World::queryTile (реестр, не выдумка).
/// Использует контракт WorldSim, не трогает напрямую.

use super::npc::Npc;
use crate::worldsim::state::TileType;
use crate::worldsim::world::World;

/// Спавнить NPC на пустой тайл.
/// Использует World::queryTile — единственный читаемый символ для LifeSim.
pub fn spawn_npc(world: &mut World, id: u64, x: i32, y: i32) -> Option<Npc> {
    // Проверяем тайл через World::queryTile
    let tile = world.query_tile(x, y)?;

    // Спавним только на пустом тайле (не стена)
    if tile.tile_type != TileType::Floor {
        return None;
    }

    let npc = Npc::new(id, x, y);
    Some(npc)
}

/// Спавнить N NPC на случайных пустых тайлах.
pub fn spawn_npcs(world: &mut World, count: u32, start_id: u64) -> Vec<Npc> {
    let mut npcs = Vec::new();
    let mut id = start_id;
    let count_u64 = count as u64;

    for _ in 0..count {
        // Простой спавн: перебираем тайлы
        for x in 1..world.state().width - 1 {
            for y in 1..world.state().height - 1 {
                if id >= start_id + count_u64 {
                    return npcs;
                }
                if let Some(npc) = spawn_npc(world, id, x, y) {
                    npcs.push(npc);
                    id += 1;
                }
            }
        }
    }
    npcs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldsim::rules::WorldRules;

    #[test]
    fn test_spawn_npc_on_floor() {
        let mut rules = WorldRules::new(10, 42);
        let mut world = World::new(10, 10, rules);
        let npc = spawn_npc(&mut world, 1, 5, 5);
        assert!(npc.is_some());
        assert_eq!(npc.unwrap().position, (5, 5));
    }

    #[test]
    fn test_spawn_npc_on_wall_fails() {
        let mut rules = WorldRules::new(10, 42);
        let mut world = World::new(10, 10, rules);
        // (0, 0) — стена
        let npc = spawn_npc(&mut world, 1, 0, 0);
        assert!(npc.is_none());
    }

    #[test]
    fn test_spawn_npc_on_empty_scene() {
        /// Тест: спавн на пустой сцене не падает.
        let mut rules = WorldRules::new(10, 42);
        let mut world = World::new(10, 10, rules);
        let npcs = spawn_npcs(&mut world, 5, 1);
        assert!(!npcs.is_empty());
        assert!(npcs.len() <= 5);
    }
}
