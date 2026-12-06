/// CharacterEditor: контракты Progression/SkillSys.
/// Навыки из реестра без лимита, прокачка без потолка теми же типами.

use crate::progression::curve::LevelCurve;
use crate::skillsys::registry::SkillRegistry;
use crate::skillsys::def::SkillDef;
use std::collections::HashSet;

/// Данные персонажа.
#[derive(Debug, Clone)]
pub struct CharacterData {
    /// Имя.
    pub name: String,
    /// Уровень (без потолка: u64).
    pub level: u64,
    /// Навыки.
    pub skills: Vec<String>,
}

impl CharacterData {
    /// Создать персонажа.
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            level: 1,
            skills: Vec::new(),
        }
    }

    /// Добавить навык.
    pub fn add_skill(&mut self, skill_name: &str) {
        if !self.skills.contains(&skill_name.to_string()) {
            self.skills.push(skill_name.to_string());
        }
    }
}

/// Редактор персонажей.
pub struct CharacterEditor {
    /// Текущий персонаж.
    current_character: Option<CharacterData>,
    /// Реестр навыков.
    skill_registry: SkillRegistry,
    /// Кривая прогрессии.
    progression_curve: LevelCurve,
}

impl CharacterEditor {
    /// Создать редактор.
    pub fn new(progression_curve: LevelCurve) -> Self {
        Self {
            current_character: None,
            skill_registry: SkillRegistry::new(),
            progression_curve,
        }
    }

    /// Открыть персонажа.
    pub fn open(&mut self, character: CharacterData) {
        self.current_character = Some(character);
    }

    /// Получить текущего персонажа.
    pub fn character(&self) -> Option<&CharacterData> {
        self.current_character.as_ref()
    }

    /// Зарегистрировать навык в реестре.
    pub fn register_skill(&mut self, skill: SkillDef) {
        self.skill_registry.register(skill);
    }

    /// Добавить навык персонажу (из реестра без лимита).
    pub fn add_skill(&mut self, skill_name: &str) -> Result<(), &'static str> {
        if !self.skill_registry.contains(skill_name) {
            return Err("skill not in registry");
        }
        if let Some(ref mut character) = self.current_character {
            character.add_skill(skill_name);
        }
        Ok(())
    }

    /// Получить стоимость прокачки (без потолка: тип u64).
    pub fn cost_to_level(&self, level: u64) -> u64 {
        self.progression_curve.cost(level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_character() {
        let mut editor = CharacterEditor::new(LevelCurve::new(100, 1.0, 1.0));
        editor.open(CharacterData::new("hero"));
        assert!(editor.character().is_some());
    }

    #[test]
    fn test_add_skill_from_registry() {
        let mut editor = CharacterEditor::new(LevelCurve::new(100, 1.0, 1.0));
        editor.open(CharacterData::new("hero"));
        editor.register_skill(SkillDef::new("fire", HashSet::new(), Vec::new()));
        assert!(editor.add_skill("fire").is_ok());
        assert_eq!(editor.character().unwrap().skills.len(), 1);
    }

    #[test]
    fn test_add_skill_not_in_registry() {
        let mut editor = CharacterEditor::new(LevelCurve::new(100, 1.0, 1.0));
        editor.open(CharacterData::new("hero"));
        assert_eq!(editor.add_skill("unknown"), Err("skill not in registry"));
    }

    #[test]
    fn test_cost_no_ceiling() {
        let editor = CharacterEditor::new(LevelCurve::new(100, 1.0, 1.0));
        // cost(10^6) — без потолка
        let cost = editor.cost_to_level(1_000_000);
        assert_eq!(cost, 100_000_000);
    }
}
