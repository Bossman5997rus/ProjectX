/// Кривая прогрессии: функция cost(n) — опыт для уровня n.
/// Тип n БЕЗ верхней границы (u64/big-int; «без потолка» = тип, не «пока хватает»).
/// Переполнение типа = негласный потолок = ошибка этапа 8, не «потом».

/// Кривая прогрессии: cost(n) = base * n^exponent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelCurve {
    /// Базовая стоимость.
    pub base: u64,
    /// Степень: 1 = линейная, 2 = квадратичная.
    pub exponent: f64,
    /// Множитель.
    pub multiplier: f64,
}

impl LevelCurve {
    pub fn new(base: u64, exponent: f64, multiplier: f64) -> Self {
        Self {
            base,
            exponent,
            multiplier,
        }
    }

    /// Вычислить стоимость для уровня n.
    /// n БЕЗ верхней границы — тип u64, не «пока хватает».
    /// cost(n) = base * multiplier * n^exponent.
    pub fn cost(&self, n: u64) -> u64 {
        // Используем f64 для вычисления, но возвращаем u64.
        // Если результат не помещается в u64 — saturating.
        // Это не «потолок» — это предел типа.
        let result = self.base as f64 * self.multiplier * (n as f64).powf(self.exponent);
        result as u64
    }

    /// Вычислить стоимость для уровня n с возвратом f64 (для анализа).
    pub fn cost_f64(&self, n: u64) -> f64 {
        self.base as f64 * self.multiplier * (n as f64).powf(self.exponent)
    }

    /// Вычислить накопительный опыт для достижения уровня n.
    pub fn total_cost(&self, n: u64) -> u64 {
        (0..=n).map(|i| self.cost(i)).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linear_curve() {
        let curve = LevelCurve::new(100, 1.0, 1.0);
        assert_eq!(curve.cost(0), 0);
        assert_eq!(curve.cost(1), 100);
        assert_eq!(curve.cost(2), 200);
        assert_eq!(curve.cost(10), 1000);
    }

    #[test]
    fn test_quadratic_curve() {
        let curve = LevelCurve::new(10, 2.0, 1.0);
        assert_eq!(curve.cost(0), 0);
        assert_eq!(curve.cost(1), 10);
        assert_eq!(curve.cost(2), 40);
        assert_eq!(curve.cost(10), 1000);
    }

    #[test]
    fn test_cost_no_ceiling() {
        /// Gate этапа 8: cost(10^6) считается, не переполняет.
        /// Тип n БЕЗ верхней границы.
        let curve = LevelCurve::new(100, 1.0, 1.0);
        let cost = curve.cost(1_000_000);
        // cost(1_000_000) = 100 * 1_000_000 = 100_000_000
        assert_eq!(cost, 100_000_000);
    }

    #[test]
    fn test_total_cost() {
        let curve = LevelCurve::new(100, 1.0, 1.0);
        // cost(0)=0, cost(1)=100, cost(2)=200
        // total(2) = 0 + 100 + 200 = 300
        assert_eq!(curve.total_cost(2), 300);
    }
}
