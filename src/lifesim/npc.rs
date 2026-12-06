/// NPC: сущность с потребностями и распорядком.

use crate::lifesim::needs::Needs;

/// Состояние NPC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NpcState {
    Idle,
    Eating,
    Sleeping,
    Socializing,
    Wandering,
}

/// NPC: сущность с потребностями и поведением.
#[derive(Debug, Clone)]
pub struct Npc {
    /// Уникальный ID.
    pub id: u64,
    /// Потребности.
    pub needs: Needs,
    /// Текущее состояние.
    pub state: NpcState,
    /// Позиция (x, y).
    pub position: (i32, i32),
}

impl Npc {
    /// Создать NPC с заданным ID и позицией.
    pub fn new(id: u64, x: i32, y: i32) -> Self {
        Self {
            id,
            needs: Needs::new(),
            state: NpcState::Idle,
            position: (x, y),
        }
    }

    /// Тик NPC: обновить потребности, решить поведение.
    pub fn tick(&mut self) {
        // Обновить потребности
        self.needs.tick(1.0);

        // Решить поведение на основе потребностей
        if self.needs.is_tired() {
            self.state = NpcState::Sleeping;
            self.needs.sleep();
        } else if self.needs.is_hungry() {
            self.state = NpcState::Eating;
            self.needs.eat();
        } else if self.needs.needs_social() {
            self.state = NpcState::Socializing;
            self.needs.socialize();
        } else {
            self.state = NpcState::Idle;
        }
    }

    /// Поесть.
    pub fn eat(&mut self) {
        self.needs.eat();
        self.state = NpcState::Eating;
    }

    /// Поспать.
    pub fn sleep(&mut self) {
        self.needs.sleep();
        self.state = NpcState::Sleeping;
    }

    /// Переместиться.
    pub fn move_to(&mut self, x: i32, y: i32) {
        self.position = (x, y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let npc = Npc::new(1, 5, 5);
        assert_eq!(npc.id, 1);
        assert_eq!(npc.position, (5, 5));
        assert_eq!(npc.state, NpcState::Idle);
    }

    #[test]
    fn test_tick_grows_needs() {
        let mut npc = Npc::new(1, 0, 0);
        for _ in 0..200 {
            npc.tick();
        }
        assert!(npc.needs.is_hungry() || npc.needs.is_tired() || npc.needs.needs_social());
    }

    #[test]
    fn test_hunger_grows() {
        let mut npc = Npc::new(1, 0, 0);
        for _ in 0..150 {
            npc.tick();
        }
        assert!(npc.needs.is_hungry());
    }

    #[test]
    fn test_eat() {
        let mut npc = Npc::new(1, 0, 0);
        npc.eat();
        assert!(npc.needs.hunger < 10.0);
    }

    #[test]
    fn test_move_to() {
        let mut npc = Npc::new(1, 0, 0);
        npc.move_to(10, 20);
        assert_eq!(npc.position, (10, 20));
    }
}
