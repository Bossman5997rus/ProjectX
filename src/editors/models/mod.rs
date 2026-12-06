/// ModelEditor: свой формат поверх Mesh, экспорт→валидатор→рантайм блоб.

use crate::render::mesh::Mesh;
use serde::{Deserialize, Serialize};

/// Модель: меш + имя.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelData {
    /// Имя модели.
    pub name: String,
    /// Меш.
    pub mesh: Mesh,
}

impl ModelData {
    /// Создать модель.
    pub fn new(name: &str, mesh: Mesh) -> Self {
        Self {
            name: name.to_string(),
            mesh,
        }
    }

    /// Экспорт в байты.
    pub fn to_bytes(&self) -> Result<Vec<u8>, serde_json::Error> {
        serde_json::to_vec(self)
    }

    /// Импорт из байтов.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        serde_json::from_slice(bytes)
    }
}

/// Редактор моделей.
pub struct ModelEditor {
    /// Текущая модель.
    current_model: Option<ModelData>,
}

impl ModelEditor {
    /// Создать редактор.
    pub fn new() -> Self {
        Self {
            current_model: None,
        }
    }

    /// Открыть модель.
    pub fn open(&mut self, model: ModelData) {
        self.current_model = Some(model);
    }

    /// Получить текущую модель.
    pub fn model(&self) -> Option<&ModelData> {
        self.current_model.as_ref()
    }

    /// Экспорт→валидатор→рантайм блоб.
    pub fn export(&self) -> Result<Vec<u8>, serde_json::Error> {
        match self.current_model.as_ref() {
            Some(model) => model.to_bytes().map(|bytes| bytes.unwrap_or_default()),
            None => Ok(Vec::new()),
        }
    }

    /// Валидатор: проверяет меш.
    pub fn validate(&self) -> bool {
        self.current_model.as_ref()
            .map(|model| model.mesh.vertices.len() > 0 || model.mesh.indices.len() > 0)
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_model() {
        let mut editor = ModelEditor::new();
        let mesh = Mesh::quad();
        editor.open(ModelData::new("test", mesh));
        assert!(editor.model().is_some());
    }

    #[test]
    fn test_export_validate() {
        let mut editor = ModelEditor::new();
        let mesh = Mesh::quad();
        editor.open(ModelData::new("test", mesh));
        let bytes = editor.export().unwrap();
        assert!(!bytes.is_empty());
        assert!(editor.validate());
    }

    #[test]
    fn test_roundtrip() {
        let mut editor = ModelEditor::new();
        let mesh = Mesh::quad();
        editor.open(ModelData::new("test", mesh));
        let bytes = editor.export().unwrap();

        let mut editor2 = ModelEditor::new();
        let model = ModelData::from_bytes(&bytes).unwrap();
        editor2.open(model);
        assert_eq!(editor2.model().unwrap().name, "test");
    }
}
