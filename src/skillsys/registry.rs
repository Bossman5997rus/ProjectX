/// Реестр навыков без лимита.
/// Поиск O(1) по имени.

use crate::skillsys::def::SkillDef;
use std::collections::HashMap;

/// Реестр навыков.
#[derive(Debug, Clone)]
pub struct SkillRegistry {
    skills: HashMap<String, SkillDef>,
}

impl SkillRegistry {
    /// Создать пустой реестр.
    pub fn new() -> Self {
        Self {
            skills: HashMap::new(),
        }
    }

    /// Добавить навык (без лимита).
    pub fn register(&mut self, skill: SkillDef) {
        self.skills.insert(skill.name.clone(), skill);
    }

    /// Найти навык по имени. O(1).
    pub fn get(&self, name: &str) -> Option<&SkillDef> {
        self.skills.get(name)
    }

    /// Проверить, зарегистрирован ли навык.
    pub fn contains(&self, name: &str) -> bool {
        self.skills.contains_key(name)
    }

    /// Количество навыков.
    pub fn len(&self) -> usize {
        self.skills.len()
    }

    pub fn is_empty(&self) -> bool {
        self.skills.is_empty()
    }

    /// Получить все имена навыков.
    pub fn names(&self) -> Vec<&String> {
        self.skills.keys().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skillsys::def::Effect;
    use std::collections::HashSet;

    #[test]
    fn test_new_empty() {
        let registry = SkillRegistry::new();
        assert_eq!(registry.len(), 0);
    }

    #[test]
    fn test_register_and_get() {
        let mut registry = SkillRegistry::new();
        let skill = SkillDef::new("fire", HashSet::new(), vec![Effect {
            name: "damage".to_string(),
            value: 10.0,
        }]);
        registry.register(skill);
        assert_eq!(registry.len(), 1);
        assert!(registry.contains("fire"));
    }

    #[test]
    fn test_10k_skills_o1() {
        /// Gate этапа 9: 10k навыков, поиск O(1).
        let mut registry = SkillRegistry::new();
        for i in 0..10_000 {
            let name = format!("skill_{}", i);
            registry.register(SkillDef::new(&name, HashSet::new(), Vec::new()));
        }
        assert_eq!(registry.len(), 10_000);

        // O(1) поиск
        assert!(registry.contains("skill_9999"));
        assert!(registry.contains("skill_0"));
        assert!(!registry.contains("nonexistent"));
    }

    #[test]
    fn test_no_limit() {
        /// Реестр без лимита.
        let mut registry = SkillRegistry::new();
        for i in 0..1_000_000 {
            registry.register(SkillDef::new(
                &format!("skill_{}", i),
                HashSet::new(),
                Vec::new(),
            ));
        }
        assert_eq!(registry.len(), 1_000_000);
    }
}
