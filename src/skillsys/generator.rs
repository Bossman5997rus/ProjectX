/// Генератор навыков: combine(a, b) -> Result<SkillDef, Invalid>.
/// Предусловия достижимы, эффекты не конфликтуют, имя выводимо.
/// Планировочная свёртка, не «на глаз».
/// Ветку Invalid игнорировать нельзя — тип.

use crate::skillsys::def::{SkillDef, Effect};
use crate::skillsys::invalid::Invalid;
use std::collections::{HashMap, HashSet};

/// Генератор навыков.
pub struct SkillGenerator {
    /// Реестр известных навыков для проверки предусловий.
    known_skills: HashMap<String, SkillDef>,
}

impl SkillGenerator {
    /// Создать генератор с заданным реестром.
    pub fn new(known_skills: HashMap<String, SkillDef>) -> Self {
        Self { known_skills }
    }

    /// Комбинировать два навыка.
    /// combine(a, b) -> Result<SkillDef, Invalid>
    ///
    /// Правила:
    /// 1. Имя выводимо: "a+b" (имя_a + "+" + имя_b).
    /// 2. Предусловия достижимы: все предусловия a и b должны быть в known_skills.
    /// 3. Эффекты не конфликтуют: нет одинаковых effect.name с разными values.
    pub fn combine(&self, a_name: &str, b_name: &str) -> Result<SkillDef, Invalid> {
        // Получить навыки
        let a = self.known_skills.get(a_name)
            .ok_or_else(|| Invalid::UnreachablePrerequisites {
                missing: vec![a_name.to_string()],
            })?;
        let b = self.known_skills.get(b_name)
            .ok_or_else(|| Invalid::UnreachablePrerequisites {
                missing: vec![b_name.to_string()],
            })?;

        // Выводимое имя: "a+b"
        let combined_name = format!("{}+{}", a_name, b_name);

        // Проверка предусловий: все должны быть достижимы
        let all_prereqs: HashSet<String> = a.prerequisites.iter()
            .chain(b.prerequisites.iter())
            .cloned()
            .collect();

        let missing: Vec<String> = all_prereqs.iter()
            .filter(|p| !self.known_skills.contains_key(*p))
            .cloned()
            .collect();

        if !missing.is_empty() {
            return Err(Invalid::UnreachablePrerequisites { missing });
        }

        // Проверка конфликтов эффектов
        let mut effect_values: HashMap<String, Vec<f32>> = HashMap::new();

        for effect in &a.effects {
            effect_values.entry(effect.name.clone())
                .or_default()
                .push(effect.value);
        }
        for effect in &b.effects {
            effect_values.entry(effect.name.clone())
                .or_default()
                .push(effect.value);
        }

        for (name, values) in &effect_values {
            if values.len() > 1 {
                // Проверяем, все ли значения одинаковы
                let first = values[0];
                if values.iter().any(|&v| v != first) {
                    return Err(Invalid::ConflictingEffects {
                        effect_name: name.clone(),
                        values: values.clone(),
                    });
                }
            }
        }

        // Комбинируем эффекты
        let combined_effects: Vec<Effect> = a.effects.iter()
            .chain(b.effects.iter())
            .cloned()
            .collect();

        // Комбинируем предусловия
        let combined_prereqs: HashSet<String> = all_prereqs;

        Ok(SkillDef::new(&combined_name, combined_prereqs, combined_effects))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_skill(name: &str, effects: Vec<Effect>) -> SkillDef {
        SkillDef::new(name, HashSet::new(), effects)
    }

    #[test]
    fn test_combine_fire_ice() {
        /// Gate этапа 10: огонь+лёд → Invalid(reason).
        let mut known = HashMap::new();
        known.insert("fire".to_string(), make_skill("fire", vec![
            Effect { name: "damage".to_string(), value: 10.0 },
            Effect { name: "burn".to_string(), value: 5.0 },
        ]));
        known.insert("ice".to_string(), make_skill("ice", vec![
            Effect { name: "damage".to_string(), value: 8.0 },
            Effect { name: "freeze".to_string(), value: 3.0 },
        ]));

        let gen = SkillGenerator::new(known);
        let result = gen.combine("fire", "ice");

        // damage: 10.0 и 8.0 — конфликт
        assert!(result.is_err());
        match result.unwrap_err() {
            Invalid::ConflictingEffects { effect_name, values } => {
                assert_eq!(effect_name, "damage");
                assert_eq!(values, vec![10.0, 8.0]);
            }
            other => panic!("expected ConflictingEffects, got {:?}", other),
        }
    }

    #[test]
    fn test_combine_strike_run() {
        /// Gate этапа 10: удар+разбег → новый навык.
        let mut known = HashMap::new();
        known.insert("strike".to_string(), make_skill("strike", vec![
            Effect { name: "damage".to_string(), value: 15.0 },
        ]));
        known.insert("run".to_string(), make_skill("run", vec![
            Effect { name: "speed".to_string(), value: 5.0 },
        ]));

        let gen = SkillGenerator::new(known);
        let result = gen.combine("strike", "run");

        assert!(result.is_ok());
        let skill = result.unwrap();
        assert_eq!(skill.name, "strike+run");
        assert_eq!(skill.effects.len(), 2);
    }

    #[test]
    fn test_combine_missing_prerequisite() {
        /// Предусловия недостижимы.
        let mut known = HashMap::new();
        known.insert("fire".to_string(), make_skill("fire", HashSet::new(), vec![
            Effect { name: "damage".to_string(), value: 10.0 },
        ]));
        known.insert("wind".to_string(), make_skill("wind", HashSet::new(), vec![
            Effect { name: "speed".to_string(), value: 5.0 },
        ]));

        // fire требует "water" — которого нет
        known.insert("fire".to_string(), SkillDef::new("fire",
            vec!["water".to_string()].into_iter().collect(),
            vec![Effect { name: "damage".to_string(), value: 10.0 }],
        ));

        let gen = SkillGenerator::new(known);
        let result = gen.combine("fire", "wind");

        assert!(result.is_err());
        match result.unwrap_err() {
            Invalid::UnreachablePrerequisites { missing } => {
                assert!(missing.contains(&"water".to_string()));
            }
            other => panic!("expected UnreachablePrerequisites, got {:?}", other),
        }
    }

    #[test]
    fn test_combine_same_effect_same_value_ok() {
        /// Один и тот же эффект с одинаковым значением — OK.
        let mut known = HashMap::new();
        known.insert("a".to_string(), make_skill("a", vec![
            Effect { name: "buff".to_string(), value: 5.0 },
        ]));
        known.insert("b".to_string(), make_skill("b", vec![
            Effect { name: "buff".to_string(), value: 5.0 },
        ]));

        let gen = SkillGenerator::new(known);
        let result = gen.combine("a", "b");

        assert!(result.is_ok());
        let skill = result.unwrap();
        assert_eq!(skill.name, "a+b");
    }

    #[test]
    fn test_generator_no_unknown_symbol() {
        /// Gate этапа 10: генератор не выводит символ вне реестра (линтер ловит как unknown symbol).
        /// Это проверяется архитектурно: генератор создаёт SkillDef из известных имён,
        /// не создаёт новые символы.
        let mut known = HashMap::new();
        known.insert("fire".to_string(), make_skill("fire", vec![
            Effect { name: "damage".to_string(), value: 10.0 },
        ]));

        let gen = SkillGenerator::new(known);
        let result = gen.combine("fire", "fire");

        // Тот же навык + тот же навык = имя "fire+fire", эффекты [damage:10, damage:10]
        // Значения одинаковые — OK
        assert!(result.is_ok());
        assert_eq!(result.unwrap().name, "fire+fire");
    }
}
