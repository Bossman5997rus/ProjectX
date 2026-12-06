/// Спавн NPC по правилам уровня поверх контрактов LevelGen/WorldSim.
/// Использует World::queryTile и LevelData.

use crate::lifesim::npc::Npc;
use crate::lifesim::needs::Needs;
use crate::lifesim::lifeworld::LifeWorld;
use crate::lifesim::generation_rules::LifeGenerationRules;
use crate::worldsim::world::World;
use crate::worldsim::state::TileType as WorldTileType;
use crate::levelgen::data::LevelData;

/// Спавнить NPC на пустой тайл уровня.
/// Использует World::queryTile и LevelData.
fn spawn_npc_at(world: &mut World, level: &LevelData, x: i32, y: i32, id: u64) -> Option<Npc> {
    // Проверяем тайл через World::queryTile
    let tile = world.query_tile(x, y)?;

    // Спавним только на полу
    if tile.tile_type != WorldTileType::Floor {
        return None;
    }

    // Проверяем, что тайл уровня — пол или спавн
    let level_tile = level.get_tile(x as u32, y as u32)?;
    if *level_tile == crate::levelgen::data::TileType::Wall {
        return None;
    }

    let npc = Npc::new(id, x, y);
    Some(npc)
}

/// Спавнить N NPC на пустых тайлах уровня.
pub fn spawn(world: &mut LifeWorld, level: &LevelData, rules: &LifeGenerationRules) -> Vec<Npc> {
    let count = rules.npc_count(count_floor_tiles(level));
    let mut npcs = Vec::new();

    for y in 0..level.height {
        for x in 0..level.width {
            if npcs.len() >= count as usize {
                break;
            }
            if let Some(npc) = spawn_npc_at(
                world.world_mut(),
                level,
                x as i32,
                y as i32,
                world.next_npc_id,
            ) {
                npcs.push(npc);
                world.add_npc(npc);
            }
        }
    }

    npcs
}

/// Посчитать тайлы пола.
fn count_floor_tiles(level: &LevelData) -> u32 {
    level.tiles.iter()
        .filter(|&&t| t == crate::levelgen::data::TileType::Floor)
        .count() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::levelgen::generator::LevelGen;
    use crate::worldsim::rules::WorldRules;
    use crate::lifesim::rules::LifeRules;

    #[test]
    fn test_spawn_npc_on_floor() {
        let mut world_rules = WorldRules::new(10, 42);
        let mut life_rules = LifeGenerationRules::new(10, LifeRules::new());
        life_rules.min_npcs = 1;
        life_rules.max_npcs = 5;

        let mut life_world = LifeWorld::new(20, 20, world_rules, life_rules);
        let level = LevelGen::generate(42);

        let npcs = spawn(&mut life_world, &level, &life_rules);
        assert!(!npcs.is_empty());
        assert!(npcs.len() <= 5);
    }

    #[test]
    fn test_level_with_seed_npcs() {
        /// Gate этапа 12: уровень с сидом → N NPC с потребностями/распорядком, мир тикает без падения.
        let mut world_rules = WorldRules::new(10, 42);
        let mut life_rules = LifeGenerationRules::new(20, LifeRules::new());
        life_rules.min_npcs = 3;
        life_rules.max_npcs = 10;

        let mut life_world = LifeWorld::new(20, 20, world_rules.clone(), life_rules);
        let level = LevelGen::generate(42);

        let npcs = spawn(&mut life_world, &level, &life_rules);
        assert!(npcs.len() >= 3);

        // NPC имеют потребности
        for npc in &npcs {
            assert_eq!(npc.needs.hunger, 0.0);
            assert_eq!(npc.needs.energy, 0.0);
        }

        // Мир тикает без падения
        for _ in 0..10 {
            life_world.world_mut().tick(Default::default());
        }
    }

    #[test]
    fn test_world_ticks_without_panic() {
        /// Мир тикает без падения.
        let mut world_rules = WorldRules::new(10, 42);
        let life_rules = LifeGenerationRules::new(5, LifeRules::new());
        let mut life_world = LifeWorld::new(20, 20, world_rules, life_rules);

        for _ in 0..100 {
            life_world.world_mut().tick(Default::default());
        }
    }
}
