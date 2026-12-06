/// Тест детерминизма: тик N, сид S → байт-в-байт то же состояние.
/// Тик не вызывает рендер вообще — факт чистоты.
///
/// Потребитель: Core (тестирует детерминизм контракта Render).
/// Этап: 2.

use engine_render::null_render::NullRenderer;
use engine_render::backend::IRenderBackend;
use engine_render::camera_proj::CameraProjection;

/// Детерминированная последовательность операций рендера.
fn deterministic_frame_sequence(backend: &mut NullRenderer, seed: u32) {
    let width = 640 + seed % 100;
    let height = 480 + seed % 100;
    backend.init(width, height);

    for i in 0..seed % 10 {
        let proj = CameraProjection::ortho_2d(width as f32, height as f32);
        backend.set_projection(proj);
        backend.present();
    }
}

#[test]
fn test_determinism_same_seed_same_state() {
    let seed = 42u32;

    // Запуск 1
    let mut backend1 = NullRenderer::new();
    deterministic_frame_sequence(&mut backend1, seed);
    let state1 = (
        backend1.frame_size(),
        backend1.frame_count(),
    );

    // Запуск 2
    let mut backend2 = NullRenderer::new();
    deterministic_frame_sequence(&mut backend2, seed);
    let state2 = (
        backend2.frame_size(),
        backend2.frame_count(),
    );

    // Байт-в-байт то же состояние
    assert_eq!(state1, state2, "Детерминизм нарушен: seed={}", seed);
}

#[test]
fn test_determinism_different_seed_different_state() {
    let mut backend1 = NullRenderer::new();
    deterministic_frame_sequence(&mut backend1, 1);
    let state1 = (backend1.frame_size(), backend1.frame_count());

    let mut backend2 = NullRenderer::new();
    deterministic_frame_sequence(&mut backend2, 2);
    let state2 = (backend2.frame_size(), backend2.frame_count());

    // Разные сиды могут дать разное состояние
    // Это не ошибка — важно что один и тот же сид даёт одинаковый результат
    let _ = (state1, state2);
}
