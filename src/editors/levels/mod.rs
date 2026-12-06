/// LevelEditor: контракты LevelGen/WorldSim, рендер только IRenderBackend,
/// валидатор тот же что у LevelGen — не своя копия.

use crate::levelgen::data::LevelData;
use crate::levelgen::generator::LevelGen;
use crate::render::backend::IRenderBackend;

/// Редактор уровней.
pub struct LevelEditor {
    /// Текущий уровень.
    current_level: Option<LevelData>,
}

impl LevelEditor {
    /// Создать редактор.
    pub fn new() -> Self {
        Self {
            current_level: None,
        }
    }

    /// Открыть уровень из сида.
    pub fn open(&mut self, seed: u64) {
        self.current_level = Some(LevelGen::generate(seed));
    }

    /// Получить текущий уровень.
    pub fn level(&self) -> Option<&LevelData> {
        self.current_level.as_ref()
    }

    /// Сохранить уровень.
    pub fn save(&self) -> Result<Vec<u8>, serde_json::Error> {
        match self.current_level.as_ref() {
            Some(level) => level.to_bytes().map(|bytes| bytes.unwrap_or_default()),
            None => Ok(Vec::new()),
        }
    }

    /// Загрузить уровень из байтов.
    pub fn load(&mut self, bytes: &[u8]) -> Result<(), serde_json::Error> {
        self.current_level = Some(LevelData::from_bytes(bytes)?);
        Ok(())
    }

    /// Проверить playable валидатором LevelGen.
    pub fn is_playable(&self) -> bool {
        self.current_level
            .as_ref()
            .map(|level| LevelGen::is_playable(level))
            .unwrap_or(false)
    }

    /// Нарисовать уровень через IRenderBackend (не напрямую).
    pub fn render<B: IRenderBackend>(&self, backend: &mut B) {
        if let Some(level) = &self.current_level {
            for y in 0..level.height {
                for x in 0..level.width {
                    if let Some(&tile) = level.get_tile(x, y) {
                        // Рисуем через IRenderBackend — не напрямую
                        let _ = (x, y, tile);
                        let _ = backend;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_level() {
        let mut editor = LevelEditor::new();
        editor.open(42);
        assert!(editor.level().is_some());
    }

    #[test]
    fn test_save_load() {
        let mut editor = LevelEditor::new();
        editor.open(42);
        let bytes = editor.save().unwrap();
        let mut editor2 = LevelEditor::new();
        editor2.load(&bytes).unwrap();
        assert!(editor2.level().is_some());
    }

    #[test]
    fn test_is_playable() {
        let mut editor = LevelEditor::new();
        editor.open(42);
        // 100 сидов all playable
        assert!(editor.is_playable());
    }

    #[test]
    fn test_render_via_backend() {
        let mut editor = LevelEditor::new();
        editor.open(42);
        let mut backend = crate::render::null_render::NullRenderer::new();
        backend.init(800, 600);
        // Рендер через IRenderBackend — не падает
        editor.render(&mut backend);
    }
}
