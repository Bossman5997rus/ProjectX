/// Проекция камеры — режим, не отдельная система.
/// 2.5D = режим проекции, используемый IRenderBackend.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CameraProjection {
    /// Ортогональная 2D.
    Ortho2D {
        left: f32,
        right: f32,
        top: f32,
        bottom: f32,
    },
    /// Изометрия / 2.5D.
    Iso2_5D {
        aspect: f32,
        fov: f32,
        near: f32,
        far: f32,
    },
    /// Перспективная 3D.
    Perspective3D {
        aspect: f32,
        fov: f32,
        near: f32,
        far: f32,
    },
}

impl CameraProjection {
    pub fn ortho_2d(width: f32, height: f32) -> Self {
        Self::Ortho2D {
            left: -width / 2.0,
            right: width / 2.0,
            top: height / 2.0,
            bottom: -height / 2.0,
        }
    }

    pub fn perspective_3d(fov: f32, aspect: f32, near: f32, far: f32) -> Self {
        Self::Perspective3D {
            aspect,
            fov,
            near,
            far,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ortho_2d() {
        let proj = CameraProjection::ortho_2d(800.0, 600.0);
        match proj {
            CameraProjection::Ortho2D {
                left, right, top, bottom,
            } => {
                assert_eq!(left, -400.0);
                assert_eq!(right, 400.0);
                assert_eq!(top, 300.0);
                assert_eq!(bottom, -300.0);
            }
            _ => panic!("expected Ortho2D"),
        }
    }

    #[test]
    fn test_perspective_3d() {
        let proj = CameraProjection::perspective_3d(1.0, 16.0 / 9.0, 0.1, 100.0);
        match proj {
            CameraProjection::Perspective3D {
                aspect, fov, near, far,
            } => {
                assert_eq!(aspect, 16.0 / 9.0);
                assert_eq!(fov, 1.0);
                assert_eq!(near, 0.1);
                assert_eq!(far, 100.0);
            }
            _ => panic!("expected Perspective3D"),
        }
    }
}
