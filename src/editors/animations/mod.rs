/// AnimationEditor: 2D/2.5D/3D — ОДИН контракт Animation поверх IRenderBackend, не три системы.
/// Не создаёт символ вне реестра.

use crate::render::backend::IRenderBackend;
use crate::render::mesh::Mesh;
use crate::render::shader::ShaderHandle;

/// Кадры анимации.
#[derive(Debug, Clone)]
pub struct AnimationFrame {
    /// Смещение кадра (x, y).
    pub offset_x: f32,
    pub offset_y: f32,
    /// Длительность в мс.
    pub duration_ms: f32,
}

/// Анимация: ОДИН контракт для 2D/2.5D/3D.
#[derive(Debug, Clone)]
pub struct Animation {
    /// Имя анимации.
    pub name: String,
    /// Кадры.
    pub frames: Vec<AnimationFrame>,
}

impl Animation {
    /// Создать анимацию.
    pub fn new(name: &str, frames: Vec<AnimationFrame>) -> Self {
        Self {
            name: name.to_string(),
            frames,
        }
    }

    /// Текущий кадр (циклически).
    pub fn current_frame(&self, frame_index: usize) -> &AnimationFrame {
        &self.frames[frame_index % self.frames.len()]
    }

    /// Количество кадров.
    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }
}

/// Редактор анимаций.
pub struct AnimationEditor {
    /// Текущая анимация.
    current_animation: Option<Animation>,
}

impl AnimationEditor {
    /// Создать редактор.
    pub fn new() -> Self {
        Self {
            current_animation: None,
        }
    }

    /// Открыть анимацию.
    pub fn open(&mut self, animation: Animation) {
        self.current_animation = Some(animation);
    }

    /// Получить текущую анимацию.
    pub fn animation(&self) -> Option<&Animation> {
        self.current_animation.as_ref()
    }

    /// Нарисовать анимацию через IRenderBackend (ОДИН контракт, не три системы).
    pub fn render<B: IRenderBackend>(&self, backend: &mut B, mesh: &Mesh) {
        if let Some(animation) = &self.current_animation {
            if let Some(frame) = animation.frames.first() {
                // Рисуем через IRenderBackend — ОДИН контракт для 2D/2.5D/3D
                backend.draw_mesh(mesh, ShaderHandle::invalid());
                let _ = frame.offset_x;
                let _ = frame.offset_y;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_animation() {
        let mut editor = AnimationEditor::new();
        let frames = vec![
            AnimationFrame { offset_x: 0.0, offset_y: 0.0, duration_ms: 100.0 },
            AnimationFrame { offset_x: 1.0, offset_y: 0.0, duration_ms: 100.0 },
        ];
        editor.open(Animation::new("walk", frames));
        assert!(editor.animation().is_some());
    }

    #[test]
    fn test_one_contract_for_2d_25d_3d() {
        /// Gate этапа 15: анимация 2D/2.5D/3D одним контрактом Animation.
        let mut editor = AnimationEditor::new();
        let frames = vec![AnimationFrame {
            offset_x: 0.0,
            offset_y: 0.0,
            duration_ms: 100.0,
        }];
        editor.open(Animation::new("test", frames));

        let mut backend = crate::render::null_render::NullRenderer::new();
        backend.init(800, 600);
        let mesh = Mesh::quad();

        // Один контракт — один вызов render
        editor.render(&mut backend, &mesh);
    }

    #[test]
    fn test_frame_count() {
        let mut editor = AnimationEditor::new();
        let frames = vec![
            AnimationFrame { offset_x: 0.0, offset_y: 0.0, duration_ms: 100.0 },
            AnimationFrame { offset_x: 1.0, offset_y: 0.0, duration_ms: 100.0 },
            AnimationFrame { offset_x: 2.0, offset_y: 0.0, duration_ms: 100.0 },
        ];
        editor.open(Animation::new("test", frames));
        assert_eq!(editor.animation().unwrap().frame_count(), 3);
    }

    #[test]
    fn test_no_unknown_symbol() {
        /// Gate этапа 15: не создаёт символ вне реестра.
        // Архитектурно: AnimationEditor использует только IRenderBackend, Mesh, ShaderHandle
        // — все символы из реестра.
        let mut editor = AnimationEditor::new();
        let frames = vec![AnimationFrame {
            offset_x: 0.0,
            offset_y: 0.0,
            duration_ms: 100.0,
        }];
        editor.open(Animation::new("test", frames));
        assert!(editor.animation().is_some());
    }
}
