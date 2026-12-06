/// Таблица опыта: mapping level -> cost.
/// cost(n) БЕЗ верхней границы в типе.

use crate::progression::curve::LevelCurve;

/// Таблица опыта.
#[derive(Debug, Clone)]
pub struct XpTable {
    /// Кривая прогрессии.
    pub curve: LevelCurve,
}

impl XpTable {
    /// Создать таблицу с заданной кривой.
    pub fn new(curve: LevelCurve) -> Self {
        Self { curve }
    }

    /// Получить стоимость для уровня n.
    /// Тип n БЕЗ верхней границы (u64).
    pub fn cost(&self, level: u64) -> u64 {
        self.curve.cost(level)
    }

    /// Получить накопительный опыт для уровня n.
    pub fn total_cost(&self, level: u64) -> u64 {
        self.curve.total_cost(level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cost_basic() {
        let table = XpTable::new(LevelCurve::new(100, 1.0, 1.0));
        assert_eq!(table.cost(0), 0);
        assert_eq!(table.cost(1), 100);
        assert_eq!(table.cost(2), 200);
    }

    #[test]
    fn test_cost_large_level() {
        /// Gate этапа 8: cost(10^6) считается, не переполняет.
        let table = XpTable::new(LevelCurve::new(100, 1.0, 1.0));
        let cost = table.cost(1_000_000);
        assert_eq!(cost, 100_000_000);
    }

    #[test]
    fn test_cost_max_u64() {
        /// Проверка: cost(10^12) — очень большой уровень.
        /// Не должен паниковать.
        let table = XpTable::new(LevelCurve::new(1, 1.0, 1.0));
        let cost = table.cost(1_000_000_000_000);
        // cost(10^12) = 1 * 10^12 = 1_000_000_000_000
        assert_eq!(cost, 1_000_000_000_000);
    }
}
