/// Абстракция файловой системы.
/// Цели: ubuntu/macos/windows.

use std::path::PathBuf;

/// Результат чтения файла.
pub type FileReadResult = Result<Vec<u8>, std::io::Error>;

/// Абстракция файловой системы.
pub struct FileSystem;

impl FileSystem {
    /// Создать файловую систему.
    pub fn new() -> Self {
        Self
    }

    /// Прочитать файл.
    pub fn read(&self, path: &str) -> FileReadResult {
        std::fs::read(path)
    }

    /// Записать файл.
    pub fn write(&self, path: &str, data: &[u8]) -> Result<(), std::io::Error> {
        std::fs::write(path, data)
    }

    /// Проверить существование.
    pub fn exists(&self, path: &str) -> bool {
        std::path::Path::new(path).exists()
    }

    /// Получить список файлов в директории.
    pub fn list(&self, path: &str) -> Result<Vec<String>, std::io::Error> {
        let entries: Vec<String> = std::fs::read_dir(path)?
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .collect();
        Ok(entries)
    }

    /// Создать директорию.
    pub fn create_dir(&self, path: &str) -> Result<(), std::io::Error> {
        std::fs::create_dir_all(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exists() {
        let fs = FileSystem::new();
        // Текущая директория существует
        assert!(fs.exists("."));
    }

    #[test]
    fn test_read_write_temp() {
        let fs = FileSystem::new();
        let path = std::env::temp_dir().join("engine_test_12345.txt");
        let path_str = path.to_str().unwrap();
        let data = b"hello world";

        // Записать
        fs.write(path_str, data).unwrap();
        assert!(fs.exists(path_str));

        // Прочитать
        let read_data = fs.read(path_str).unwrap();
        assert_eq!(read_data, data);

        // Удалить (очистка)
        let _ = std::fs::remove_file(&path);
    }
}
