/// SkillDef: имя, предусловия, эффекты — данные, не код.
/// Рантайм сырые файлы не парсит — только уже проверенный блоб.
/// Генератор навыков порождает данные, НЕ функции/вызовы.

use std::collections::HashSet;

/// Эффект навыка.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Effect {
    /// Название эффекта.
    pub name: String,
    /// Значение эффекта.
    pub value: f32,
}

/// Навык: имя, предусловия, эффекты.
#[derive(Debug, Clone, PartialEq)]
pub struct SkillDef {
    /// Имя навыка (выводимо).
    pub name: String,
    /// Предусловия: имена других навыков.
    pub prerequisites: HashSet<String>,
    /// Эффекты.
    pub effects: Vec<Effect>,
}

impl SkillDef {
    /// Создать новый навык.
    pub fn new(name: &str, prerequisites: HashSet<String>, effects: Vec<Effect>) -> Self {
        Self {
            name: name.to_string(),
            prerequisites,
            effects,
        }
    }

    /// Проверить, есть ли конфликтующие эффекты.
    pub fn has_conflicting_effects(&self) -> bool {
        let mut effect_names = HashSet::new();
        for effect in &self.effects {
            if !effect_names.insert(effect.name.clone()) {
                return true;
            }
        }
        false
    }
}
