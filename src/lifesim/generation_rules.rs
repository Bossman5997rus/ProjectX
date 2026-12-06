/// Правила генерации жизни: сколько NPC, распределение по тайлам.

use crate::lifesim::rules::LifeRules;

/// Правила генерации жизни.
#[derive(Debug, Clone)]
pub struct LifeGenerationRules {
    /// Максимум NPC на уровне.
    pub max_npcs: u32,
    /// Минимум NPC на уровне.
    pub min_npcs: u32,
    /// Правила жизни NPC.
    pub life_rules: LifeRules,
}

impl LifeGenerationRules {
    pub fn new(max_npcs: u32, life_rules: LifeRules) -> Self {
        Self {
            max_npcs,
            min_npcs: max_npcs / 2,
            life_rules: life_rules.clone(),
        }
    }

    /// Определить количество NPC для уровня.
    pub fn npc_count(&self, floor_count: u32) -> u32 {
        // ~1 NPC на каждые 10 тайлов пола, но в диапазоне min..max
        let count = floor_count / 10;
        count.clamp(self.min_npcs, self.max_npcs)
    }
}
