/// Правила жизни NPC: распорядок дня, приоритеты потребностей.

use crate::lifesim::npc::NpcState;

/// Приоритет потребности.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum NeedPriority {
    Energy,
    Hunger,
    Social,
}

/// Правила жизни NPC.
#[derive(Debug, Clone)]
pub struct LifeRules {
    /// Приоритет потребностей.
    pub priorities: Vec<NeedPriority>,
    /// Коэффициент роста голода.
    pub hunger_rate: f32,
    /// Коэффициент роста усталости.
    pub energy_rate: f32,
    /// Коэффициент роста социализации.
    pub social_rate: f32,
    /// Распорядок дня (часы сна/еды).
    pub sleep_hours: (u32, u32), // start, end
    pub eat_hours: (u32, u32),   // start, end
}

impl LifeRules {
    pub fn new() -> Self {
        Self {
            priorities: vec![
                NeedPriority::Energy,
                NeedPriority::Hunger,
                NeedPriority::Social,
            ],
            hunger_rate: 0.5,
            energy_rate: 0.3,
            social_rate: 0.2,
            sleep_hours: (22, 6),
            eat_hours: (8, 9),
        }
    }

    /// Получить следующий приоритет для удовлетворения.
    pub fn next_priority(&self, npc: &Npc) -> Option<NeedPriority> {
        self.priorities.iter().find(|p| match p {
            NeedPriority::Energy => npc.needs.is_tired(),
            NeedPriority::Hunger => npc.needs.is_hungry(),
            NeedPriority::Social => npc.needs.needs_social(),
        }).copied()
    }
}
