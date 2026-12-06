/// Состояние мира: тайлы, время, погода.
/// Чистая функция tick(state, actions) -> state.
/// Не трогает файлы/рендер/время хоста — контракт, тест этапа 6 ловит касание.

use crate::worldsim::rules::WorldRules;

/// Тип тайла.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileType {
    Empty,
    Wall,
    Floor,
    Water,
}

/// Тайл: тип + изменён ли за тик.
#[derive(Debug, Clone, PartialEq)]
pub struct Tile {
    pub tile_type: TileType,
    pub changed: bool,
}

impl Tile {
    pub fn new(tile_type: TileType) -> Self {
        Self {
            tile_type,
            changed: false,
        }
    }
}

/// Состояние мира.
#[derive(Debug, Clone)]
pub struct WorldState {
    /// Тайлы: (x, y) -> Tile.
    pub tiles: Vec<(i32, i32, Tile)>,
    /// Размер мира.
    pub width: i32,
    pub height: i32,
    /// Текущий тик.
    pub tick: u64,
    /// Погода: 0 = ясно, 1 = дождь, 2 = снег.
    pub weather: u8,
    /// Правила мира.
    pub rules: WorldRules,
}

impl WorldState {
    /// Создать мир заданного размера.
    pub fn new(width: i32, height: i32, rules: WorldRules) -> Self {
        let tiles = (0..width * height)
            .map(|i| {
                let x = i % width;
                let y = i / width;
                // Границы — стены, остальное — пол
                let tile_type = if x == 0 || x == width - 1 || y == 0 || y == height - 1 {
                    TileType::Wall
                } else {
                    TileType::Floor
                };
                (x, y, Tile::new(tile_type))
            })
            .collect();
        Self {
            tiles,
            width,
            height,
            tick: 0,
            weather: 0,
            rules,
        }
    }

    /// Получить тайл по координатам.
    pub fn get_tile(&self, x: i32, y: i32) -> Option<&Tile> {
        self.tiles.iter().find(|(tx, ty, _)| *tx == x && *ty == y).map(|(_, _, tile)| tile)
    }

    /// Установить тайл.
    pub fn set_tile(&mut self, x: i32, y: i32, tile_type: TileType) {
        if let Some((_, _, tile)) = self.tiles.iter_mut().find(|(tx, ty, _)| *tx == x && *ty == y) {
            tile.tile_type = tile_type;
        }
    }
}
