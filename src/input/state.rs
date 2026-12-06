/// Состояние ввода: нажатые клавиши, позиция мыши.
/// Работает на заглушке окна (абстракция Platform — контракт, не касание).

use crate::input::key::KeyCode;
use crate::input::action_map::ActionMap;

/// Заглушка окна — контракт с Platform, не касание.
pub struct MockWindow;

impl MockWindow {
    pub fn new() -> Self {
        Self
    }

    /// Получить размер окна.
    pub fn size(&self) -> (u32, u32) {
        (800, 600)
    }
}

/// Состояние ввода.
pub struct InputState {
    /// Нажатые клавиши
    pressed_keys: Vec<KeyCode>,
    /// Позиция мыши
    mouse_x: f32,
    mouse_y: f32,
    /// Карта действий
    action_map: ActionMap,
}

impl InputState {
    /// Создать пустое состояние.
    pub fn new(action_map: ActionMap) -> Self {
        Self {
            pressed_keys: Vec::new(),
            mouse_x: 0.0,
            mouse_y: 0.0,
            action_map,
        }
    }

    /// Нажать клавишу.
    pub fn press_key(&mut self, key: KeyCode) {
        if !self.pressed_keys.contains(&key) {
            self.pressed_keys.push(key);
        }
    }

    /// Отпустить клавишу.
    pub fn release_key(&mut self, key: KeyCode) {
        self.pressed_keys.retain(|&k| k != key);
    }

    /// Проверить, нажата ли клавиша.
    pub fn is_key_pressed(&self, key: KeyCode) -> bool {
        self.pressed_keys.contains(&key)
    }

    /// Проверить, нажата ли клавиша для действия.
    pub fn is_action_pressed(&self, action: &str) -> bool {
        self.action_map.is_pressed(action, KeyCode::Unknown)
            || self
                .action_map
                .keys_for(action)
                .map(|keys| self.pressed_keys.iter().any(|k| keys.contains(k)))
                .unwrap_or(false)
    }

    /// Установить позицию мыши.
    pub fn set_mouse_pos(&mut self, x: f32, y: f32) {
        self.mouse_x = x;
        self.mouse_y = y;
    }

    /// Получить позицию мыши.
    pub fn mouse_pos(&self) -> (f32, f32) {
        (self.mouse_x, self.mouse_y)
    }

    /// Получить карту действий.
    pub fn action_map(&self) -> &ActionMap {
        &self.action_map
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_empty() {
        let map = ActionMap::new();
        let state = InputState::new(map);
        assert!(!state.is_key_pressed(KeyCode::W));
    }

    #[test]
    fn test_press_release() {
        let map = ActionMap::new();
        let mut state = InputState::new(map);
        state.press_key(KeyCode::W);
        assert!(state.is_key_pressed(KeyCode::W));
        state.release_key(KeyCode::W);
        assert!(!state.is_key_pressed(KeyCode::W));
    }

    #[test]
    fn test_action_map_integration() {
        let mut map = ActionMap::new();
        map.add_action("move", vec![KeyCode::W, KeyCode::ArrowUp]);
        let mut state = InputState::new(map);
        state.press_key(KeyCode::W);
        assert!(state.is_action_pressed("move"));
    }

    #[test]
    fn test_mouse_position() {
        let map = ActionMap::new();
        let mut state = InputState::new(map);
        state.set_mouse_pos(100.0, 200.0);
        assert_eq!(state.mouse_pos(), (100.0, 200.0));
    }

    #[test]
    fn test_nopanic_on_mock_window() {
        let _window = MockWindow::new();
        let map = ActionMap::new();
        let mut state = InputState::new(map);
        state.press_key(KeyCode::Space);
        assert!(state.is_key_pressed(KeyCode::Space));
    }
}
