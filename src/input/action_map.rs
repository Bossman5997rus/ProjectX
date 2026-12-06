use super::key::KeyCode;

/// Карта действий: имя → клавиши/мышь/геймпад.
#[derive(Debug, Clone)]
pub struct ActionMap {
    /// Действия: имя → список клавиш
    pub actions: Vec<(String, Vec<KeyCode>)>,
}

impl ActionMap {
    /// Создать пустую карту.
    pub fn new() -> Self {
        Self {
            actions: Vec::new(),
        }
    }

    /// Добавить действие.
    pub fn add_action(&mut self, name: &str, keys: Vec<KeyCode>) {
        self.actions.push((name.to_string(), keys));
    }

    /// Проверить, нажата ли клавиша для действия.
    pub fn is_pressed(&self, action: &str, key: KeyCode) -> bool {
        self.actions
            .iter()
            .find(|(n, _)| n == action)
            .map(|(_, keys)| keys.contains(&key))
            .unwrap_or(false)
    }

    /// Получить клавиши действия.
    pub fn keys_for(&self, action: &str) -> Option<&Vec<KeyCode>> {
        self.actions
            .iter()
            .find(|(n, _)| n == action)
            .map(|(_, keys)| keys)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_empty() {
        let map = ActionMap::new();
        assert!(map.keys_for("move").is_none());
    }

    #[test]
    fn test_add_action() {
        let mut map = ActionMap::new();
        map.add_action("move", vec![KeyCode::W, KeyCode::ArrowUp]);
        assert!(map.is_pressed("move", KeyCode::W));
        assert!(map.is_pressed("move", KeyCode::ArrowUp));
        assert!(!map.is_pressed("move", KeyCode::S));
    }

    #[test]
    fn test_multiple_actions() {
        let mut map = ActionMap::new();
        map.add_action("move", vec![KeyCode::W]);
        map.add_action("jump", vec![KeyCode::Space]);
        assert!(map.is_pressed("move", KeyCode::W));
        assert!(map.is_pressed("jump", KeyCode::Space));
        assert!(!map.is_pressed("jump", KeyCode::W));
    }
}
