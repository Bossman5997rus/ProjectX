/// Бюджет кадра: максимальное время на кадр в мс.

/// Бюджет кадра.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameBudget {
    /// Максимальное время кадра в мс.
    pub max_ms: f64,
    /// Текущее затраченное время.
    pub elapsed_ms: f64,
}

impl FrameBudget {
    /// Создать бюджет с заданным временем кадра.
    pub fn new(max_ms: f64) -> Self {
        Self {
            max_ms,
            elapsed_ms: 0.0,
        }
    }

    /// Добавить время.
    pub fn add_ms(&mut self, ms: f64) {
        self.elapsed_ms += ms;
    }

    /// Проверить, укладываемся ли в бюджет.
    pub fn within_budget(&self) -> bool {
        self.elapsed_ms <= self.max_ms
    }

    /// Оставшееся время.
    pub fn remaining_ms(&self) -> f64 {
        (self.max_ms - self.elapsed_ms).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let budget = FrameBudget::new(16.67); // 60 FPS
        assert_eq!(budget.max_ms, 16.67);
        assert_eq!(budget.elapsed_ms, 0.0);
        assert!(budget.within_budget());
    }

    #[test]
    fn test_within_budget() {
        let mut budget = FrameBudget::new(16.67);
        budget.add_ms(10.0);
        assert!(budget.within_budget());
        budget.add_ms(10.0);
        assert!(!budget.within_budget());
    }

    #[test]
    fn test_remaining() {
        let mut budget = FrameBudget::new(16.67);
        budget.add_ms(5.0);
        assert!((budget.remaining_ms() - 11.67).abs() < 0.01);
    }
}
