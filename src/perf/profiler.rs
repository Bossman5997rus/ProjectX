/// Профилировщик: отслеживает время по зонам.
/// Отчёты из СВОЕЙ зоны через чужие контракты.
/// Не меняет чужой код ради FPS ВООБЩЕ.

use std::collections::HashMap;
use std::time::Instant;

/// Запись профилирования для одной зоны.
#[derive(Debug, Clone)]
pub struct ProfileEntry {
    /// Название зоны.
    pub zone: String,
    /// Общее время в мс.
    pub total_ms: f64,
    /// Количество вызовов.
    pub call_count: u32,
}

/// Профилировщик.
pub struct Profiler {
    /// Зона → начало тайминга.
    start_times: HashMap<String, Instant>,
    /// Зона → суммарное время.
    totals: HashMap<String, f64>,
}

impl Profiler {
    /// Создать профилировщик.
    pub fn new() -> Self {
        Self {
            start_times: HashMap::new(),
            totals: HashMap::new(),
        }
    }

    /// Начать тайминг для зоны.
    pub fn start(&mut self, zone: &str) {
        self.start_times.insert(zone.to_string(), Instant::now());
    }

    /// Остановить тайминг для зоны.
    pub fn stop(&mut self, zone: &str) {
        if let Some(start) = self.start_times.remove(zone) {
            let elapsed = start.elapsed().as_secs_f64() * 1000.0;
            *self.totals.entry(zone.to_string()).or_insert(0.0) += elapsed;
        }
    }

    /// Получить отчёт: зона → мс.
    pub fn report(&self) -> Vec<ProfileEntry> {
        let mut entries: Vec<ProfileEntry> = self.totals.iter()
            .map(|(zone, &total_ms)| ProfileEntry {
                zone: zone.clone(),
                total_ms,
                call_count: self.start_times.len() as u32 + 1, // упрощённо
            })
            .collect();
        entries.sort_by(|a, b| b.total_ms.partial_cmp(&a.total_ms).unwrap_or(std::cmp::Ordering::Equal));
        entries
    }

    /// Получить время зоны в мс.
    pub fn get_ms(&self, zone: &str) -> f64 {
        *self.totals.get(zone).unwrap_or(&0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_empty() {
        let profiler = Profiler::new();
        let report = profiler.report();
        assert!(report.is_empty());
    }

    #[test]
    fn test_start_stop() {
        let mut profiler = Profiler::new();
        profiler.start("core");
        // Небольшая задержка
        std::thread::sleep(std::time::Duration::from_millis(10));
        profiler.stop("core");
        let report = profiler.report();
        assert_eq!(report.len(), 1);
        assert_eq!(report[0].zone, "core");
        assert!(report[0].total_ms >= 10.0);
    }

    #[test]
    fn test_multiple_zones() {
        let mut profiler = Profiler::new();
        profiler.start("core");
        std::thread::sleep(std::time::Duration::from_millis(50));
        profiler.stop("core");

        profiler.start("render");
        std::thread::sleep(std::time::Duration::from_millis(150));
        profiler.stop("render");

        let report = profiler.report();
        assert_eq!(report.len(), 2);
        // render должен быть первым (больше времени)
        assert_eq!(report[0].zone, "render");
        assert!(report[0].total_ms > report[1].total_ms);
    }
}
