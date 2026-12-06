/// Потребности NPC: голод, энергия, социализация.
/// Меняются со временем, влияют на поведение.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Needs {
    /// Голод: 0 = сыт, 100 = голоден.
    pub hunger: f32,
    /// Энергия: 0 = бодр, 100 = устал.
    pub energy: f32,
    /// Социализация: 0 = одиночка, 100 = хочет общения.
    pub social: f32,
}

impl Needs {
    /// Создать начальные потребности (все 0).
    pub fn new() -> Self {
        Self {
            hunger: 0.0,
            energy: 0.0,
            social: 0.0,
        }
    }

    /// Увеличить все потребности за тик.
    pub fn tick(&mut self, dt: f32) {
        self.hunger += dt * 0.5;
        self.energy += dt * 0.3;
        self.social += dt * 0.2;
        // Ограничиваем 0..100
        self.hunger = self.hunger.min(100.0).max(0.0);
        self.energy = self.energy.min(100.0).max(0.0);
        self.social = self.social.min(100.0).max(0.0);
    }

    /// Поесть: уменьшить голод.
    pub fn eat(&mut self) {
        self.hunger = self.hunger.max(0.0) - 30.0;
    }

    /// Поспать: уменьшить усталость.
    pub fn sleep(&mut self) {
        self.energy = self.energy.max(0.0) - 40.0;
    }

    /// Общаться: уменьшить социальную потребность.
    pub fn socialize(&mut self) {
        self.social = self.social.max(0.0) - 25.0;
    }

    /// Голоден ли?
    pub fn is_hungry(&self) -> bool {
        self.hunger > 70.0
    }

    /// Устал ли?
    pub fn is_tired(&self) -> bool {
        self.energy > 70.0
    }

    /// Хочет общения?
    pub fn needs_social(&self) -> bool {
        self.social > 70.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_zero() {
        let needs = Needs::new();
        assert_eq!(needs.hunger, 0.0);
        assert_eq!(needs.energy, 0.0);
        assert_eq!(needs.social, 0.0);
    }

    #[test]
    fn test_tick_grows() {
        let mut needs = Needs::new();
        needs.tick(10.0);
        assert!(needs.hunger > 0.0);
        assert!(needs.energy > 0.0);
        assert!(needs.social > 0.0);
    }

    #[test]
    fn test_eat_reduces_hunger() {
        let mut needs = Needs::new();
        needs.hunger = 80.0;
        needs.eat();
        assert!(needs.hunger < 80.0);
    }

    #[test]
    fn test_sleep_reduces_energy() {
        let mut needs = Needs::new();
        needs.energy = 90.0;
        needs.sleep();
        assert!(needs.energy < 90.0);
    }

    #[test]
    fn test_hunger_grows() {
        let mut needs = Needs::new();
        for _ in 0..150 {
            needs.tick(1.0);
        }
        assert!(needs.is_hungry());
    }

    #[test]
    fn test_clamp_0_100() {
        let mut needs = Needs::new();
        needs.hunger = 150.0;
        needs.tick(0.0);
        assert_eq!(needs.hunger, 100.0);
        needs.hunger = -50.0;
        needs.tick(0.0);
        assert_eq!(needs.hunger, 0.0);
    }
}
