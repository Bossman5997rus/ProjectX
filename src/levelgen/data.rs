/// LevelData: данные уровня, сериализуемые.
/// Контент — данные, не код. Рантайм сырые файлы не парсит — только проверенный блоб.

use serde::{Deserialize, Serialize};

/// Тип тайла уровня.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TileType {
    Empty,
    Wall,
    Floor,
    Water,
    Spawn,
    Exit,
}

/// Данные уровня.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelData {
    /// Сид генерации.
    pub seed: u64,
    /// Ширина.
    pub width: u32,
    /// Высота.
    pub height: u32,
    /// Тайлы: плоский массив [width * height].
    pub tiles: Vec<TileType>,
    /// Есть ли выход достижим из спавна.
    pub playable: bool,
}

impl LevelData {
    /// Создать пустой уровень.
    pub fn new(seed: u64, width: u32, height: u32) -> Self {
        Self {
            seed,
            width,
            height,
            tiles: vec![TileType::Wall; (width * height) as usize],
            playable: false,
        }
    }

    /// Получить тайл по координатам.
    pub fn get_tile(&self, x: u32, y: u32) -> Option<&TileType> {
        if x < self.width && y < self.height {
            Some(&self.tiles[(y * self.width + x) as usize])
        } else {
            None
        }
    }

    /// Установить тайл.
    pub fn set_tile(&mut self, x: u32, y: u32, tile: TileType) {
        if x < self.width && y < self.height {
            self.tiles[(y * self.width + x) as usize] = tile;
        }
    }

    /// Сериализовать в байты.
    pub fn to_bytes(&self) -> Result<Vec<u8>, serde_json::Error> {
        serde_json::to_vec(self)
    }

    /// Десериализовать из байтов.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        serde_json::from_slice(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let data = LevelData::new(42, 10, 10);
        assert_eq!(data.seed, 42);
        assert_eq!(data.width, 10);
        assert_eq!(data.height, 10);
        assert_eq!(data.tiles.len(), 100);
        // Все тайлы — стены (по умолчанию)
        assert_eq!(data.tiles.iter().filter(|&&t| t == TileType::Wall).count(), 100);
    }

    #[test]
    fn test_get_set_tile() {
        let mut data = LevelData::new(42, 10, 10);
        assert_eq!(data.get_tile(5, 5), Some(&TileType::Wall));
        data.set_tile(5, 5, TileType::Floor);
        assert_eq!(data.get_tile(5, 5), Some(&TileType::Floor));
    }

    #[test]
    fn test_out_of_bounds() {
        let data = LevelData::new(42, 10, 10);
        assert_eq!(data.get_tile(10, 5), None);
        assert_eq!(data.get_tile(5, 10), None);
    }

    #[test]
    fn test_serialize_deserialize() {
        let mut data = LevelData::new(42, 10, 10);
        data.set_tile(5, 5, TileType::Floor);
        data.playable = true;
        let bytes = data.to_bytes().unwrap();
        let loaded = LevelData::from_bytes(&bytes).unwrap();
        assert_eq!(loaded.seed, 42);
        assert_eq!(loaded.width, 10);
        assert_eq!(loaded.height, 10);
        assert_eq!(loaded.get_tile(5, 5), Some(&TileType::Floor));
        assert!(loaded.playable);
    }
}
