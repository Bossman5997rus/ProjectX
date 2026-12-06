/// Валидатор навыков: проверяет SkillDef перед регистрацией.
/// Невалидный SkillDef отклонён с причиной.

use crate::skillsys::def::SkillDef;
use std::collections::HashSet;

/// Причина отклонения.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvalidReason {
    /// Пустое имя.
    EmptyName,
    /// Дублирующее имя.
    DuplicateName,
    /// Конфликтующие эффекты.
    ConflictingEffects,
    /// Предусловие ссылается на само себя.
    SelfReferencingPrerequisite,
    /// Слишком много предусловий (>1000).
    TooManyPrerequisites,
    /// Имя содержит недопустимые символы.
    InvalidNameCharacters,
}

impl std::fmt::Display for InvalidReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InvalidReason::EmptyName => write!(f, "empty name"),
            InvalidReason::DuplicateName => write!(f, "duplicate name"),
            InvalidReason::ConflictingEffects => write!(f, "conflicting effects"),
            InvalidReason::SelfReferencingPrerequisite => write!(f, "self-referencing prerequisite"),
            InvalidReason::TooManyPrerequisites => write!(f, "too many prerequisites"),
            InvalidReason::InvalidNameCharacters => write!(f, "invalid name characters"),
        }
    }
}

/// Результат валидации.
pub type ValidationResult = Result<(), InvalidReason>;

/// Проверить SkillDef.
pub fn validate(skill: &SkillDef, existing_names: &HashSet<String>) -> ValidationResult {
    // Пустое имя
    if skill.name.is_empty() {
        return Err(InvalidReason::EmptyName);
    }

    // Недопустимые символы в имени
    if !skill.name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
        return Err(InvalidReason::InvalidNameCharacters);
    }

    // Дублирующее имя
    if existing_names.contains(&skill.name) {
        return Err(InvalidReason::DuplicateName);
    }

    // Конфликтующие эффекты
    if skill.has_conflicting_effects() {
        return Err(InvalidReason::ConflictingEffects);
    }

    // Самореференция
    if skill.prerequisites.contains(&skill.name) {
        return Err(InvalidReason::SelfReferencingPrerequisite);
    }

    // Слишком много предусловий
    if skill.prerequisites.len() > 1000 {
        return Err(InvalidReason::TooManyPrerequisites);
    }

    Ok(())
}

/// Валидировать и зарегистрировать навык.
pub fn validate_and_register(
    skill: &SkillDef,
    registry: &mut crate::skillsys::registry::SkillRegistry,
) -> Result<(), InvalidReason> {
    let existing: HashSet<String> = registry.names().into_iter().cloned().collect();
    validate(skill, &existing)?;
    registry.register(skill.clone());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skillsys::def::Effect;

    #[test]
    fn test_valid_skill() {
        let skill = SkillDef::new("fire", HashSet::new(), vec![Effect {
            name: "damage".to_string(),
            value: 10.0,
        }]);
        let existing = HashSet::new();
        assert!(validate(&skill, &existing).is_ok());
    }

    #[test]
    fn test_empty_name() {
        let skill = SkillDef::new("", HashSet::new(), Vec::new());
        let existing = HashSet::new();
        assert_eq!(validate(&skill, &existing), Err(InvalidReason::EmptyName));
    }

    #[test]
    fn test_conflicting_effects() {
        let skill = SkillDef::new("fire", HashSet::new(), vec![
            Effect { name: "damage".to_string(), value: 10.0 },
            Effect { name: "damage".to_string(), value: 20.0 },
        ]);
        let existing = HashSet::new();
        assert_eq!(validate(&skill, &existing), Err(InvalidReason::ConflictingEffects));
    }

    #[test]
    fn test_self_referencing() {
        let mut prereqs = HashSet::new();
        prereqs.insert("fire".to_string());
        let skill = SkillDef::new("fire", prereqs, Vec::new());
        let existing = HashSet::new();
        assert_eq!(validate(&skill, &existing), Err(InvalidReason::SelfReferencingPrerequisite));
    }

    #[test]
    fn test_invalid_name_characters() {
        let skill = SkillDef::new("fire!@#", HashSet::new(), Vec::new());
        let existing = HashSet::new();
        assert_eq!(validate(&skill, &existing), Err(InvalidReason::InvalidNameCharacters));
    }

    #[test]
    fn test_duplicate_name() {
        let mut existing = HashSet::new();
        existing.insert("fire".to_string());
        let skill = SkillDef::new("fire", HashSet::new(), Vec::new());
        assert_eq!(validate(&skill, &existing), Err(InvalidReason::DuplicateName));
    }

    #[test]
    fn test_nvalid_skill_rejected_with_reason() {
        // Gate этапа 9: невалидный SkillDef отклонён с причиной.
        let invalid_skills = vec![
            (SkillDef::new("", HashSet::new(), Vec::new()), InvalidReason::EmptyName),
            (SkillDef::new("fire", HashSet::new(), vec![
                Effect { name: "dmg".to_string(), value: 1.0 },
                Effect { name: "dmg".to_string(), value: 2.0 },
            ]), InvalidReason::ConflictingEffects),
        ];

        for (skill, expected_reason) in invalid_skills {
            let existing = HashSet::new();
            let result = validate(&skill, &existing);
            assert_eq!(result, Err(expected_reason.clone()), "Expected {:?} for {:?}", expected_reason, skill.name);
        }
    }
}
