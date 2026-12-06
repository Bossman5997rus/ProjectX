/// Мир жизни: объединяет WorldSim + LifeSim для генерации.

use super::npc::Npc;
use super::generation_rules::LifeGenerationRules;
use crate::worldsim::world::World;
use crate::worldsim::rules::WorldRules;

/// Мир жизни: мир + NPC.
pub struct LifeWorld {
    world: World,
    npcs: Vec<Npc>,
    pub next_npc_id: u64,
}

impl LifeWorld {
    /// Создать мир жизни.
    pub fn new(width: i32, height: i32, world_rules: WorldRules, life_rules: LifeGenerationRules) -> Self {
        Self {
            world: World::new(width, height, world_rules),
            npcs: Vec::new(),
            next_npc_id: 1,
        }
    }

    /// Получить мир.
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Получить мир (для мута).
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// Получить NPC.
    pub fn npcs(&self) -> &[Npc] {
        &self.npcs
    }

    /// Количество NPC.
    pub fn npc_count(&self) -> usize {
        self.npcs.len()
    }

    /// Добавить NPC.
    pub fn add_npc(&mut self, npc: Npc) {
        self.npcs.push(npc);
        self.next_npc_id += 1;
    }
}
