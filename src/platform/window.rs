/// Абстракция окна.
/// Цели: ubuntu/macos/windows.

/// Размер окна.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowSize {
    pub width: u32,
    pub height: u32,
}

/// Состояние окна.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowState {
    Normal,
    Minimized,
    Maximized,
    Fullscreen,
}

/// Окно: абстракция над нативным окном.
pub struct Window {
    /// Размер.
    pub size: WindowSize,
    /// Состояние.
    pub state: WindowState,
    /// Заголовок.
    pub title: String,
    /// Закрыто ли.
    pub closed: bool,
}

impl Window {
    /// Создать окно.
    pub fn new(title: &str, width: u32, height: u32) -> Self {
        Self {
            size: WindowSize { width, height },
            state: WindowState::Normal,
            title: title.to_string(),
            closed: false,
        }
    }

    /// Закрыть окно.
    pub fn close(&mut self) {
        self.closed = true;
    }

    /// Закрыто ли.
    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// Получить размер.
    pub fn size(&self) -> WindowSize {
        self.size
    }

    /// Установить состояние.
    pub fn set_state(&mut self, state: WindowState) {
        self.state = state;
    }

    /// Получить состояние.
    pub fn state(&self) -> WindowState {
        self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_window() {
        let window = Window::new("Test", 800, 600);
        assert_eq!(window.size(), WindowSize { width: 800, height: 600 });
        assert_eq!(window.state(), WindowState::Normal);
        assert!(!window.is_closed());
    }

    #[test]
    fn test_close() {
        let mut window = Window::new("Test", 800, 600);
        window.close();
        assert!(window.is_closed());
    }

    #[test]
    fn test_set_state() {
        let mut window = Window::new("Test", 800, 600);
        window.set_state(WindowState::Maximized);
        assert_eq!(window.state(), WindowState::Maximized);
        window.set_state(WindowState::Fullscreen);
        assert_eq!(window.state(), WindowState::Fullscreen);
    }
}
