/// Правила мира: время, погода, «мир меняет состояние без игрока».
#[derive(Debug, Clone)]
pub struct WorldRules {
    /// Тиков в секунду.
    pub ticks_per_second: u32,
    /// Случайный сид для погоды.
    pub weather_seed: u64,
    /// Максимальное количество тиков без игрока для проверки изменения состояния.
    pub max_idle_ticks: u32,
}

impl WorldRules {
    pub fn new(ticks_per_second: u32, weather_seed: u64) -> Self {
        Self {
            ticks_per_second,
            weather_seed,
            max_idle_ticks: 100,
        }
    }
}
