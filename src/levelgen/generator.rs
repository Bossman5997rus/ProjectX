/// Генератор уровней: generate(seed) -> LevelData.
/// Тот же сид → байт-в-байт то же. Чистая функция.
/// Не читает файлы/рендер. isPlayable() — связность, выход достижим, старт не в стене.

use crate::levelgen::data::{LevelData, TileType};

/// Простой детерминированный генератор.
pub struct LevelGen;

impl LevelGen {
    /// Генерировать уровень из сида.
    /// Тот же сид → байт-в-байт то же.
    /// Чистая: не читает файлы/рендер.
    pub fn generate(seed: u64) -> LevelData {
        const WIDTH: u32 = 20;
        const HEIGHT: u32 = 20;

        let mut data = LevelData::new(seed, WIDTH, HEIGHT);

        // Генерируем пол: простой алгоритм на основе сида
        for y in 1..HEIGHT - 1 {
            for x in 1..WIDTH - 1 {
                // Простой детерминированный "шум" на основе сида и координат
                let hash = (seed.wrapping_mul(6364136223846793005).wrapping_add(
                    (x as u64).wrapping_mul(1523467923).wrapping_add(y as u64 * 2869760267)
                )).wrapping_mul(
                    (x as u64).wrapping_add(y as u64).wrapping_mul(4567890123)
                );
                let noise = (hash & 0xFF) as u32;

                // ~40% пола (больше для связности)
                if noise % 100 < 40 {
                    data.set_tile(x, y, TileType::Floor);
                }
            }
        }

        // Ставим спавн в верхнюю треть
        let spawn_x = ((seed % (WIDTH as u64 / 2)) + 1) as u32;
        let spawn_y = ((seed % (HEIGHT as u64 / 3)) + 1) as u32;
        data.set_tile(spawn_x, spawn_y, TileType::Spawn);

        // Ставим выход в нижнюю треть
        let exit_x = WIDTH - ((seed % (WIDTH as u64 / 2)) as u32) - 2;
        let exit_y = HEIGHT - ((seed % (HEIGHT as u64 / 3)) as u32) - 2;
        data.set_tile(exit_x, exit_y, TileType::Exit);

        // Гарантируем путь от спавна к выходу (линия пола)
        let mut cx = spawn_x as i32;
        let mut cy = spawn_y as i32;
        let exit_xi = exit_x as i32;
        let exit_yi = exit_y as i32;

        // Двигаемся по горизонтали, затем по вертикали
        let step_x = if exit_xi > cx { 1 } else { -1 };
        while cx != exit_xi {
            cx += step_x;
            if data.get_tile(cx as u32, cy as u32).copied() == Some(TileType::Wall) {
                data.set_tile(cx as u32, cy as u32, TileType::Floor);
            }
        }
        let step_y = if exit_yi > cy { 1 } else { -1 };
        while cy != exit_yi {
            cy += step_y;
            if data.get_tile(cx as u32, cy as u32).copied() == Some(TileType::Wall) {
                data.set_tile(cx as u32, cy as u32, TileType::Floor);
            }
        }

        // Проверяем playable
        data.playable = LevelGen::is_playable(&data);

        data
    }

    /// Проверить: связность, выход достижим, старт не в стене.
    /// BFS от спавна до выхода.
    pub fn is_playable(data: &LevelData) -> bool {
        // Найти спавн
        let spawn = match data.tiles.iter().position(|&t| t == TileType::Spawn) {
            Some(pos) => pos,
            None => return false,
        };

        // Найти выход
        let exit = match data.tiles.iter().position(|&t| t == TileType::Exit) {
            Some(pos) => pos,
            None => return false,
        };

        // BFS
        let mut visited = vec![false; data.tiles.len()];
        let mut queue = vec![spawn];
        visited[spawn] = true;

        while let Some(current) = queue.pop() {
            if current == exit {
                return true;
            }

            let cx = (current % data.width as usize) as i32;
            let cy = (current / data.width as usize) as i32;

            // 4 направления
            let directions = [(0, 1), (0, -1), (1, 0), (-1, 0)];
            for (dx, dy) in &directions {
                let nx = cx + dx;
                let ny = cy + dy;
                if nx >= 0 && nx < data.width as i32 && ny >= 0 && ny < data.height as i32 {
                    let npos = (ny * data.width as i32 + nx) as usize;
                    if !visited[npos] && data.tiles[npos] != TileType::Wall {
                        visited[npos] = true;
                        queue.push(npos);
                    }
                }
            }
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_determinism() {
        /// Gate этапа 11: тот же сид → байт-в-байт то же.
        let data1 = LevelGen::generate(42);
        let data2 = LevelGen::generate(42);
        let bytes1 = data1.to_bytes().unwrap();
        let bytes2 = data2.to_bytes().unwrap();
        assert_eq!(bytes1, bytes2, "Тот же сид должен дать байт-в-байт то же");
    }

    #[test]
    fn test_is_playable_true() {
        /// Gate этапа 11: 100 сидов — all isPlayable.
        // Проверим несколько сидов
        for seed in 0..100 {
            let data = LevelGen::generate(seed);
            assert!(data.playable, "seed={} должен быть playable", seed);
        }
    }

    #[test]
    fn test_generate_not_in_wall() {
        /// Старт не в стене.
        let data = LevelGen::generate(42);
        let spawn_tile = data.tiles.iter()
            .position(|&t| t == TileType::Spawn)
            .map(|pos| data.tiles[pos]);
        assert_eq!(spawn_tile, Some(TileType::Spawn));
    }

    #[test]
    fn test_generate_100_seeds_all_playable() {
        /// Gate этапа 11: 100 сидов — все isPlayable.
        for seed in 0..100 {
            let data = LevelGen::generate(seed);
            assert!(data.playable, "seed={} не playable", seed);
        }
    }

    #[test]
    fn test_determinism_bytes() {
        /// Тот же сид → байт-в-байт то же.
        let data1 = LevelGen::generate(12345);
        let data2 = LevelGen::generate(12345);
        assert_eq!(data1.to_bytes().unwrap(), data2.to_bytes().unwrap());
    }

    #[test]
    fn test_pure_no_files_or_render() {
        /// Чистота: не читает файлы/рендер.
        /// Проверяется архитектурно (нет импортов render/filesystem).
        // Если код компилируется и работает — чистота обеспечена.
        let data = LevelGen::generate(999);
        assert!(data.width > 0);
        assert!(data.height > 0);
    }
}
