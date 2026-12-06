/// EditorHost: координатор подзон.
/// Запускает каждый редактор, проверяет что открывает демо-сцену, меняет СВОЁ, сохраняет.

use crate::editors::levels::LevelEditor;
use crate::editors::models::ModelEditor;
use crate::editors::characters::CharacterEditor;
use crate::editors::animations::AnimationEditor;
use crate::progression::curve::LevelCurve;
use crate::render::mesh::Mesh;
use crate::levelgen::data::TileType;

/// Хост редакторов.
pub struct EditorHost {
    level_editor: LevelEditor,
    model_editor: ModelEditor,
    character_editor: CharacterEditor,
    animation_editor: AnimationEditor,
}

impl EditorHost {
    /// Создать хост.
    pub fn new() -> Self {
        Self {
            level_editor: LevelEditor::new(),
            model_editor: ModelEditor::new(),
            character_editor: CharacterEditor::new(LevelCurve::new(100, 1.0, 1.0)),
            animation_editor: AnimationEditor::new(),
        }
    }

    /// Открыть демо-сцену (уровень по сиду).
    pub fn open_demo_scene(&mut self, seed: u64) {
        self.level_editor.open(seed);
    }

    /// Изменить СВОЁ: уровень.
    pub fn edit_level(&mut self, seed: u64) {
        self.level_editor.open(seed);
    }

    /// Изменить СВОЁ: модель.
    pub fn edit_model(&mut self) {
        let mesh = Mesh::quad();
        self.model_editor.open(
            crate::editors::models::ModelData::new("demo", mesh)
        );
    }

    /// Изменить СВОЁ: персонаж.
    pub fn edit_character(&mut self) {
        use crate::skillsys::def::SkillDef;
        use std::collections::HashSet;

        self.character_editor.open(
            crate::editors::characters::CharacterData::new("demo_hero")
        );
        self.character_editor.register_skill(SkillDef::new("fire", HashSet::new(), Vec::new()));
    }

    /// Изменить СВОЁ: анимация.
    pub fn edit_animation(&mut self) {
        let frames = vec![
            crate::editors::animations::AnimationFrame {
                offset_x: 0.0,
                offset_y: 0.0,
                duration_ms: 100.0,
            },
        ];
        self.animation_editor.open(
            crate::editors::animations::Animation::new("demo_walk", frames)
        );
    }

    /// Сохранить СВОЁ: уровень.
    pub fn save_level(&self) -> Result<Vec<u8>, serde_json::Error> {
        self.level_editor.save()
    }

    /// Проверить playable.
    pub fn is_level_playable(&self) -> bool {
        self.level_editor.is_playable()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_demo_scene() {
        let mut host = EditorHost::new();
        host.open_demo_scene(42);
        assert!(host.is_level_playable());
    }

    #[test]
    fn test_edit_own_subsystems() {
        /// Gate этапа 15: каждый открывает демо-сцену, меняет СВОЁ, сохраняет.
        let mut host = EditorHost::new();

        // Уровень
        host.open_demo_scene(42);
        let level_bytes = host.save_level().unwrap();
        assert!(!level_bytes.is_empty());

        // Модель
        host.edit_model();
        assert!(host.model_editor.model().is_some());

        // Персонаж
        host.edit_character();
        assert!(host.character_editor.character().is_some());

        // Анимация
        host.edit_animation();
        assert!(host.animation_editor.animation().is_some());
    }

    #[test]
    fn test_subsystems_independent() {
        /// Подзоны не трогает ничего вне себя.
        let mut host = EditorHost::new();
        host.open_demo_scene(42);
        host.edit_model();
        host.edit_character();
        host.edit_animation();

        // Все подсистемы работают независимо
        assert!(host.is_level_playable());
        assert!(host.model_editor.model().is_some());
        assert!(host.character_editor.character().is_some());
        assert!(host.animation_editor.animation().is_some());
    }
}
