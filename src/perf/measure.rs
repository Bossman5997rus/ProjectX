/// measure(): измерение времени работы кода.
/// Отчёты из СВОЕЙ зоны через чужие контракты.
/// Не меняет чужой код ради FPS ВООБЩЕ.

use crate::perf::profiler::Profiler;
use crate::perf::frame_budget::FrameBudget;

/// Измерить время выполнения closure.
pub fn measure<F, R>(profiler: &mut Profiler, zone: &str, f: F) -> R
where
    F: FnOnce() -> R,
{
    profiler.start(zone);
    let result = f();
    profiler.stop(zone);
    result
}

/// Проверить, укладываемся ли в бюджет кадра.
pub fn check_budget(budget: &FrameBudget) -> bool {
    budget.within_budget()
}

/// Получить отчёт профилировщика.
pub fn get_report(profiler: &Profiler) -> Vec<crate::perf::profiler::ProfileEntry> {
    profiler.report()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_measure() {
        let mut profiler = Profiler::new();
        let result = measure(&mut profiler, "test", || {
            std::thread::sleep(std::time::Duration::from_millis(10));
            42
        });
        assert_eq!(result, 42);
        let report = profiler.report();
        assert_eq!(report.len(), 1);
        assert!(report[0].total_ms >= 10.0);
    }

    #[test]
    fn test_budget_within() {
        let mut budget = FrameBudget::new(16.67);
        budget.add_ms(10.0);
        assert!(check_budget(&budget));
    }

    #[test]
    fn test_budget_exceeded() {
        let mut budget = FrameBudget::new(16.67);
        budget.add_ms(20.0);
        assert!(!check_budget(&budget));
    }

    #[test]
    fn test_report_with_ms() {
        let mut profiler = Profiler::new();
        measure(&mut profiler, "core", || {
            std::thread::sleep(std::time::Duration::from_millis(5));
        });
        measure(&mut profiler, "render", || {
            std::thread::sleep(std::time::Duration::from_millis(10));
        });

        let report = get_report(&profiler);
        assert_eq!(report.len(), 2);
        // render должен быть первым
        assert_eq!(report[0].zone, "render");
    }
}
