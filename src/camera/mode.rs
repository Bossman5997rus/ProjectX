/// Режимы камеры: 1-е лицо, 3-е, сверху, сбоку.
/// Смена режима НЕ пересоздаёт сцену (через CameraProjection контракта Render).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraMode {
    /// 1-е лицо (FPS).
    FirstPerson,
    /// 3-е лицо (TPS).
    ThirdPerson,
    /// Сверху (top-down).
    TopDown,
    /// Сбоку (side view).
    SideView,
}

impl CameraMode {
    /// Получить проекцию для режима.
    pub fn projection(&self, width: f32, height: f32) -> engine_render::CameraProjection {
        match self {
            CameraMode::FirstPerson => {
                engine_render::CameraProjection::perspective_3d(1.0, width / height, 0.1, 1000.0)
            }
            CameraMode::ThirdPerson => {
                engine_render::CameraProjection::perspective_3d(0.8, width / height, 0.1, 1000.0)
            }
            CameraMode::TopDown => {
                engine_render::CameraProjection::ortho_2d(width, height)
            }
            CameraMode::SideView => {
                engine_render::CameraProjection::ortho_2d(width, height)
            }
        }
    }

    /// Все доступные режимы.
    pub fn all() -> [CameraMode; 4] {
        [
            CameraMode::FirstPerson,
            CameraMode::ThirdPerson,
            CameraMode::TopDown,
            CameraMode::SideView,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_modes() {
        let modes = CameraMode::all();
        assert_eq!(modes.len(), 4);
        assert!(modes.contains(&CameraMode::FirstPerson));
        assert!(modes.contains(&CameraMode::ThirdPerson));
        assert!(modes.contains(&CameraMode::TopDown));
        assert!(modes.contains(&CameraMode::SideView));
    }

    #[test]
    fn test_projection_first_person() {
        let mode = CameraMode::FirstPerson;
        let proj = mode.projection(800.0, 600.0);
        match proj {
            engine_render::CameraProjection::Perspective3D { fov, .. } => {
                assert_eq!(fov, 1.0);
            }
            _ => panic!("expected Perspective3D for FirstPerson"),
        }
    }

    #[test]
    fn test_projection_top_down() {
        let mode = CameraMode::TopDown;
        let proj = mode.projection(800.0, 600.0);
        match proj {
            engine_render::CameraProjection::Ortho2D { .. } => {}
            _ => panic!("expected Ortho2D for TopDown"),
        }
    }
}
