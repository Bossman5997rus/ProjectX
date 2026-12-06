use crate::core::EntityId;

/// Сцена: набор сущностей с операциями CRUD + сериализация.
pub struct Scene {
    entities: Vec<EntityId>,
}

impl Scene {
    /// Создать пустую сцену.
    pub fn new() -> Self {
        Self {
            entities: Vec::new(),
        }
    }

    /// Добавить сущность.
    pub fn add(&mut self, id: EntityId) {
        self.entities.push(id);
    }

    /// Удалить сущность по id.
    pub fn remove(&mut self, id: EntityId) -> bool {
        if let Some(pos) = self.entities.iter().position(|&e| e == id) {
            self.entities.remove(pos);
            true
        } else {
            false
        }
    }

    /// Количество сущностей.
    pub fn count(&self) -> usize {
        self.entities.len()
    }

    /// Сохранить в JSON.
    pub fn save(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(&self.entities)
    }

    /// Загрузить из JSON.
    pub fn load(data: &str) -> Result<Self, serde_json::Error> {
        let entities: Vec<EntityId> = serde_json::from_str(data)?;
        Ok(Self { entities })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_empty() {
        let scene = Scene::new();
        assert_eq!(scene.count(), 0);
    }

    #[test]
    fn test_add() {
        let mut scene = Scene::new();
        scene.add(1);
        scene.add(2);
        scene.add(3);
        assert_eq!(scene.count(), 3);
    }

    #[test]
    fn test_remove() {
        let mut scene = Scene::new();
        scene.add(1);
        scene.add(2);
        assert!(scene.remove(1));
        assert!(!scene.remove(999));
        assert_eq!(scene.count(), 1);
    }

    #[test]
    fn test_save_load() {
        let mut scene = Scene::new();
        scene.add(10);
        scene.add(20);
        scene.add(30);
        let data = scene.save().unwrap();
        let loaded = Scene::load(&data).unwrap();
        assert_eq!(loaded.count(), 3);
        // EntityId должны совпасть
        let mut original_ids = scene.entities.clone();
        let mut loaded_ids = loaded.entities.clone();
        original_ids.sort();
        loaded_ids.sort();
        assert_eq!(original_ids, loaded_ids);
    }
}
