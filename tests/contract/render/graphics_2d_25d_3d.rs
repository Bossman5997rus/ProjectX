/// Контрактный тест: IRenderBackend рисует спрайт.
/// Один IRenderBackend рисует спрайт, изометрию, меш — 3 теста.
/// 2.5D = режим проекции, не отдельная система.
///
/// Потребитель: Core (тестирует контракт Render).
/// Этап: 4.

use engine_render::backend::IRenderBackend;
use engine_render::sprite::SpriteBatch;
use engine_render::mesh::Mesh;
use engine_render::shader::ShaderHandle;
use engine_render::camera_proj::CameraProjection;
use engine_render::null_render::NullRenderer;

/// Тест: рисует спрайт.
#[test]
fn test_contract_draw_sprite() {
    let mut backend = NullRenderer::new();
    backend.init(800, 600);

    let mut batch = SpriteBatch::new();
    batch.add(10.0, 20.0, 0.0, 1.0, 1.0);
    backend.draw_sprites(&batch);
    backend.present();

    assert_eq!(backend.frame_count(), 1);
}

/// Тест: рисует изометрию (Iso2_5D).
#[test]
fn test_contract_draw_isometric() {
    let mut backend = NullRenderer::new();
    backend.init(800, 600);

    let proj = CameraProjection::Iso2_5D {
        aspect: 16.0 / 9.0,
        fov: 1.0,
        near: 0.1,
        far: 100.0,
    };
    backend.set_projection(proj);

    let mesh = Mesh::quad();
    backend.draw_mesh(&mesh, ShaderHandle::invalid());
    backend.present();

    assert_eq!(backend.frame_count(), 1);
}

/// Тест: рисует 3D меш (Perspective3D).
#[test]
fn test_contract_draw_3d_mesh() {
    let mut backend = NullRenderer::new();
    backend.init(800, 600);

    let proj = CameraProjection::perspective_3d(1.0, 16.0 / 9.0, 0.1, 100.0);
    backend.set_projection(proj);

    let mesh = Mesh::quad();
    backend.draw_mesh(&mesh, ShaderHandle::invalid());
    backend.present();

    assert_eq!(backend.frame_count(), 1);
}
