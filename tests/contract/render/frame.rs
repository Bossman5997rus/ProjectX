/// Контрактный тест: кадр без падения.
/// Создать IRenderBackend → init → set_projection → draw → present.
///
/// Потребитель: Core (тестирует контракт Render).
/// Этап: 2.

use engine_render::backend::IRenderBackend;
use engine_render::mesh::Mesh;
use engine_render::shader::ShaderHandle;
use engine_render::sprite::SpriteBatch;
use engine_render::camera_proj::CameraProjection;
use engine_render::null_render::NullRenderer;

#[test]
fn test_contract_frame_no_panic() {
    // create
    let mut backend = NullRenderer::new();

    // init
    backend.init(800, 600);

    // set_projection
    let proj = CameraProjection::ortho_2d(800.0, 600.0);
    backend.set_projection(proj);

    // draw_mesh
    let mesh = Mesh::quad();
    backend.draw_mesh(&mesh, ShaderHandle::invalid());

    // draw_sprites
    let mut batch = SpriteBatch::new();
    batch.add(0.0, 0.0, 0.0, 1.0, 1.0);
    backend.draw_sprites(&batch);

    // present — не должен паниковать
    backend.present();
}
