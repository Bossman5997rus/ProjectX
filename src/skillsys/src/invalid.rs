/// Причина невалидной комбинации.
/// Ветку Invalid игнорировать нельзя — тип.

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Invalid {
    /// Эффекты конфликтуют (одно и то же название с разными значениями).
    ConflictingEffects {
        effect_name: String,
        values: Vec<f32>,
    },
    /// Предусловия недостижимы (ссылка на несуществующий навык).
    UnreachablePrerequisites {
        missing: Vec<String>,
    },
    /// Имя не выводимо (пустое или дублирующее).
    Unnamable {
        reason: String,
    },
}

impl fmt::Display for Invalid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Invalid::ConflictingEffects { effect_name, values } => {
                write!(f, "conflicting effects for '{}': {:?}", effect_name, values)
            }
            Invalid::UnreachablePrerequisites { missing } => {
                write!(f, "unreachable prerequisites: {:?}", missing)
            }
            Invalid::Unnamable { reason } => {
                write!(f, "unnamable: {}", reason)
            }
        }
    }
}
