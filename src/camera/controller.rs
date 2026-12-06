/// Контроллер камеры: смена режимов без пересоздания сцены.
/// Смена режима НЕ пересоздаёт сцену — через CameraProjection контракта Render.

use crate::camera::mode::CameraMode;
use crate::render::CameraProjection;

/// Камера: позиция + режим + проекция.
pub struct CameraController {
    /// Текущий режим.
    mode: CameraMode,
    /// Позиция камеры (x, y, z).
    position: [f32; 3],
    /// Направление взгляда (x, y, z).
    look_at: [f32; 3],
}

impl CameraController {
    /// Создать контроллер камеры в режиме FirstPerson.
    pub fn new() -> Self {
        Self {
            mode: CameraMode::FirstPerson,
            position: [0.0, 0.0, 0.0],
            look_at: [0.0, 0.0, -1.0],
        }
    }

    /// Текущий режим.
    pub fn mode(&self) -> CameraMode {
        self.mode
    }

    /// Установить режим (НЕ пересоздаёт сцену).
    pub fn set_mode(&mut self, mode: CameraMode) {
        self.mode = mode;
    }

    /// Переключить на следующий режим.
    pub fn cycle_mode(&mut self) {
        let next = match self.mode {
            CameraMode::FirstPerson => CameraMode::ThirdPerson,
            CameraMode::ThirdPerson => CameraMode::TopDown,
            CameraMode::TopDown => CameraMode::SideView,
            CameraMode::SideView => CameraMode::FirstPerson,
        };
        self.mode = next;
    }

    /// Получить позицию.
    pub fn position(&self) -> [f32; 3] {
        self.position
    }

    /// Установить позицию.
    pub fn set_position(&mut self, x: f32, y: f32, z: f32) {
        self.position = [x, y, z];
    }

    /// Получить направление взгляда.
    pub fn look_at(&self) -> [f32; 3] {
        self.look_at
    }

    /// Установить направление взгляда.
    pub fn set_look_at(&mut self, x: f32, y: f32, z: f32) {
        self.look_at = [x, y, z];
    }

    /// Получить проекцию для текущего режима.
    pub fn projection(&self, width: f32, height: f32) -> CameraProjection {
        self.mode.projection(width, height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_first_person() {
        let cam = CameraController::new();
        assert_eq!(cam.mode(), CameraMode::FirstPerson);
    }

    #[test]
    fn test_set_mode() {
        let mut cam = CameraController::new();
        cam.set_mode(CameraMode::TopDown);
        assert_eq!(cam.mode(), CameraMode::TopDown);
    }

    #[test]
    fn test_cycle_mode_4_times() {
        let mut cam = CameraController::new();
        let initial_mode = cam.mode();

        // 4 смены режима подряд
        cam.cycle_mode();
        cam.cycle_mode();
        cam.cycle_mode();
        cam.cycle_mode();

        // После 4 циклов — тот же режим
        assert_eq!(cam.mode(), initial_mode);
    }

    #[test]
    fn test_position() {
        let mut cam = CameraController::new();
        assert_eq!(cam.position(), [0.0, 0.0, 0.0]);
        cam.set_position(10.0, 20.0, 30.0);
        assert_eq!(cam.position(), [10.0, 20.0, 30.0]);
    }

    #[test]
    fn test_projection() {
        let cam = CameraController::new();
        let proj = cam.projection(800.0, 600.0);
        match proj {
            CameraProjection::Perspective3D { .. } => {}
            _ => panic!("expected Perspective3D for FirstPerson"),
        }
    }
}
