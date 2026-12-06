/// Абстракция рендер-бэкенда.
/// Выбор бэкенда — факт спайка этапа 2 (ADR-002), словами не выбираем.
/// Свой рендер — бэкенд под тем же интерфейсом. Ядро про рендер не знает.

use crate::mesh::Mesh;
use crate::shader::ShaderHandle;
use crate::sprite::SpriteBatch;
use crate::camera_proj::CameraProjection;

/// Бэкенд рендеринга — единый интерфейс для bgfx/Filament/OpenGL.
pub trait IRenderBackend {
    /// Создать пустой бэкенд.
    fn new() -> Self
    where
        Self: Sized;

    /// Инициализировать бэкенд (размер окна, глубина).
    fn init(&mut self, width: u32, height: u32);

    /// Установить проекцию камеры (2.5D — режим, не отдельная система).
    fn set_projection(&mut self, proj: CameraProjection);

    /// Нарисовать меш.
    fn draw_mesh(&mut self, mesh: &Mesh, handle: ShaderHandle);

    /// Нарисовать пакет спрайтов.
    fn draw_sprites(&mut self, batch: &SpriteBatch);

    /// Зафиксировать кадр (flip buffer).
    fn present(&mut self);

    /// Получить размер кадра.
    fn frame_size(&self) -> (u32, u32);
}

pub mod backend;
pub mod mesh;
pub mod sprite;
pub mod shader;
pub mod camera_proj;
pub mod null_render;

pub use backend::IRenderBackend;
pub use mesh::Mesh;
pub use sprite::SpriteBatch;
pub use shader::ShaderHandle;
pub use camera_proj::CameraProjection;
pub use null_render::NullRenderer;
