/// Состояние ввода: нажатые клавиши, позиция мыши, геймпад.
/// Работает на заглушке окна (абстракция Platform — контракт, не касание).

use crate::input::key::KeyCode;
use crate::input::action_map::ActionMap;
use crate::input::mouse::MouseState;
use crate::input::gamepad::GamepadState;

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
    /// Состояние мыши
    mouse: MouseState,
    /// Состояние геймпадов (до 4 геймпадов).
    gamepads: Vec<GamepadState>,
    /// Карта действий
    action_map: ActionMap,
}

impl InputState {
    /// Создать пустое состояние.
    pub fn new(action_map: ActionMap) -> Self {
        Self {
            pressed_keys: Vec::new(),
            mouse: MouseState::new(),
            gamepads: Vec::new(),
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
        self.action_map
            .keys_for(action)
            .map(|keys| self.pressed_keys.iter().any(|k| keys.contains(k)))
            .unwrap_or(false)
    }

    /// Установить позицию мыши.
    pub fn set_mouse_pos(&mut self, x: f32, y: f32) {
        self.mouse.set_position(x, y);
    }

    /// Получить позицию мыши.
    pub fn mouse_pos(&self) -> (f32, f32) {
        self.mouse.position()
    }

    /// Нажать кнопку мыши.
    pub fn press_mouse(&mut self, button: crate::input::MouseButton) {
        self.mouse.press_button(button);
    }

    /// Отпустить кнопку мыши.
    pub fn release_mouse(&mut self, button: crate::input::MouseButton) {
        self.mouse.release_button(button);
    }

    /// Проверить, нажата ли кнопка мыши.
    pub fn is_mouse_pressed(&self, button: crate::input::MouseButton) -> bool {
        self.mouse.is_button_pressed(button)
    }

    /// Проверить, был ли клик мыши.
    pub fn was_mouse_clicked(&mut self, button: crate::input::MouseButton) -> bool {
        self.mouse.was_clicked(button)
    }

    /// Установить скролл мыши.
    pub fn set_mouse_scroll(&mut self, x: f32, y: f32) {
        use crate::input::ScrollDelta;
        self.mouse.set_scroll(ScrollDelta { x, y });
    }

    /// Получить и сбросить скролл мыши.
    pub fn mouse_scroll(&mut self) -> (f32, f32) {
        let delta = self.mouse.scroll();
        (delta.x, delta.y)
    }

    /// Добавить геймпад.
    pub fn add_gamepad(&mut self, id: u32) {
        self.gamepads.push(GamepadState::new(id));
    }

    /// Получить геймпад по ID.
    pub fn gamepad(&self, id: u32) -> Option<&GamepadState> {
        self.gamepads.iter().find(|g| g.id() == id)
    }

    /// Получить мутабельный геймпад по ID.
    pub fn gamepad_mut(&mut self, id: u32) -> Option<&mut GamepadState> {
        self.gamepads.iter_mut().find(|g| g.id() == id)
    }

    /// Получить карту действий.
    pub fn action_map(&self) -> &ActionMap {
        &self.action_map
    }

    /// Сбросить одночитываемые значения (между кадрами).
    pub fn tick(&mut self) {
        self.mouse.tick();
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

    #[test]
    fn test_mouse_click() {
        let map = ActionMap::new();
        let mut state = InputState::new(map);
        state.press_mouse(crate::input::MouseButton::Left);
        assert!(state.is_mouse_pressed(crate::input::MouseButton::Left));
        state.release_mouse(crate::input::MouseButton::Left);
        assert!(state.was_mouse_clicked(crate::input::MouseButton::Left));
    }

    #[test]
    fn test_mouse_scroll() {
        let map = ActionMap::new();
        let mut state = InputState::new(map);
        state.set_mouse_scroll(0.0, 1.0);
        let (x, y) = state.mouse_scroll();
        assert_eq!(y, 1.0);
        // После чтения — сброс
        let (x2, y2) = state.mouse_scroll();
        assert_eq!(y2, 0.0);
    }

    #[test]
    fn test_gamepad() {
        let map = ActionMap::new();
        let mut state = InputState::new(map);
        state.add_gamepad(0);
        let gp = state.gamepad_mut(0).unwrap();
        gp.press_button(crate::input::GamepadButton::A);
        assert!(gp.is_button_pressed(crate::input::GamepadButton::A));
    }
}
