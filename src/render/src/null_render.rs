/// Null-рендер — бэкенд, который не делает ничего, кроме подсчёта кадров.
/// Используется для детерминизма и проверки контракта IRenderBackend.
/// Выбран фактом спайка этапа 2 (ADR-002).

use crate::render::backend::IRenderBackend;
use crate::render::mesh::Mesh;
use crate::render::shader::ShaderHandle;
use crate::render::sprite::SpriteBatch;
use crate::render::camera_proj::CameraProjection;

/// NullRenderer: не рисует, но считает кадры и хранит состояние.
pub struct NullRenderer {
    width: u32,
    height: u32,
    frame_count: u32,
    last_projection: Option<CameraProjection>,
}

impl NullRenderer {
    pub fn new() -> Self {
        Self {
            width: 0,
            height: 0,
            frame_count: 0,
            last_projection: None,
        }
    }

    pub fn frame_count(&self) -> u32 {
        self.frame_count
    }
}

impl IRenderBackend for NullRenderer {
    fn new() -> Self {
        Self::new()
    }

    fn init(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
    }

    fn set_projection(&mut self, proj: CameraProjection) {
        self.last_projection = Some(proj);
    }

    fn draw_mesh(&mut self, _mesh: &Mesh, _handle: ShaderHandle) {
        // null: ничего не делаем
    }

    fn draw_sprites(&mut self, _batch: &SpriteBatch) {
        // null: ничего не делаем
    }

    fn present(&mut self) {
        self.frame_count += 1;
    }

    fn frame_size(&self) -> (u32, u32) {
        (self.width, self.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_null_render_init() {
        let mut render = NullRenderer::new();
        render.init(800, 600);
        assert_eq!(render.frame_size(), (800, 600));
    }

    #[test]
    fn test_null_render_frame_count() {
        let mut render = NullRenderer::new();
        render.init(640, 480);
        assert_eq!(render.frame_count(), 0);
        render.present();
        assert_eq!(render.frame_count(), 1);
        render.present();
        assert_eq!(render.frame_count(), 2);
    }

    #[test]
    fn test_null_render_set_projection() {
        let mut render = NullRenderer::new();
        render.init(800, 600);
        let proj = CameraProjection::ortho_2d(800.0, 600.0);
        render.set_projection(proj);
        assert_eq!(render.last_projection, Some(proj));
    }
}
