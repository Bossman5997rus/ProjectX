/// Состояние мыши: позиция, кнопки, скролл.

use super::key::MouseButton;
use super::key::ScrollDelta;

/// Состояние кнопки мыши.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MouseButtons {
    /// Кнопка не нажата.
    #[default]
    Released,
    /// Кнопка нажата.
    Pressed,
    /// Кнопка отпущена (для single-click события).
    ReleasedOnce,
}

/// Состояние мыши.
#[derive(Debug, Clone)]
pub struct MouseState {
    /// Позиция курсора (пиксели, левый верхний угол = 0,0).
    pub position: (f32, f32),
    /// Состояние кнопок.
    buttons: [MouseButtons; 5], // Left, Right, Middle, X1, X2
    /// Дельта скролла за последний тик.
    scroll_delta: ScrollDelta,
    /// Флаг: был ли клик (нажатие + отпускание за тик).
    clicked: [bool; 5],
}

impl MouseState {
    /// Создать пустое состояние.
    pub fn new() -> Self {
        Self {
            position: (0.0, 0.0),
            buttons: [MouseButtons::Released; 5],
            scroll_delta: ScrollDelta { x: 0.0, y: 0.0 },
            clicked: [false; 5],
        }
    }

    /// Установить позицию.
    pub fn set_position(&mut self, x: f32, y: f32) {
        self.position = (x, y);
    }

    /// Получить позицию.
    pub fn position(&self) -> (f32, f32) {
        self.position
    }

    /// Нажать кнопку.
    pub fn press_button(&mut self, button: MouseButton) {
        let idx = button_to_index(button);
        self.buttons[idx] = MouseButtons::Pressed;
    }

    /// Отпустить кнопку.
    pub fn release_button(&mut self, button: MouseButton) {
        let idx = button_to_index(button);
        if self.buttons[idx] == MouseButtons::Pressed {
            self.buttons[idx] = MouseButtons::ReleasedOnce;
            self.clicked[idx] = true;
        } else {
            self.buttons[idx] = MouseButtons::Released;
        }
    }

    /// Проверить, нажата ли кнопка.
    pub fn is_button_pressed(&self, button: MouseButton) -> bool {
        self.buttons[button_to_index(button)] == MouseButtons::Pressed
    }

    /// Проверить, был ли клик (нажат + отпущен за тик).
    pub fn was_clicked(&mut self, button: MouseButton) -> bool {
        let idx = button_to_index(button);
        let result = self.clicked[idx];
        self.clicked[idx] = false; // сброс после чтения
        self.buttons[idx] = MouseButtons::Released;
        result
    }

    /// Установить дельту скролла.
    pub fn set_scroll(&mut self, delta: ScrollDelta) {
        self.scroll_delta = delta;
    }

    /// Получить и сбросить дельту скролла.
    pub fn scroll(&mut self) -> ScrollDelta {
        let delta = self.scroll_delta;
        self.scroll_delta = ScrollDelta { x: 0.0, y: 0.0 };
        delta
    }

    /// Сбросить состояние (между кадрами).
    pub fn tick(&mut self) {
        for i in 0..5 {
            if self.buttons[i] == MouseButtons::ReleasedOnce {
                self.buttons[i] = MouseButtons::Released;
            }
        }
    }
}

/// Преобразовать MouseButton в индекс массива.
fn button_to_index(button: MouseButton) -> usize {
    match button {
        MouseButton::Left => 0,
        MouseButton::Right => 1,
        MouseButton::Middle => 2,
        MouseButton::X1 => 3,
        MouseButton::X2 => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_empty() {
        let state = MouseState::new();
        assert_eq!(state.position(), (0.0, 0.0));
        assert!(!state.is_button_pressed(MouseButton::Left));
    }

    #[test]
    fn test_press_release() {
        let mut state = MouseState::new();
        state.press_button(MouseButton::Left);
        assert!(state.is_button_pressed(MouseButton::Left));
        state.release_button(MouseButton::Left);
        assert!(!state.is_button_pressed(MouseButton::Left));
    }

    #[test]
    fn test_click_event() {
        let mut state = MouseState::new();
        state.press_button(MouseButton::Left);
        state.release_button(MouseButton::Left);
        assert!(state.was_clicked(MouseButton::Left));
        // После was_clicked — сброс
        assert!(!state.was_clicked(MouseButton::Left));
    }

    #[test]
    fn test_scroll() {
        let mut state = MouseState::new();
        state.set_scroll(ScrollDelta { x: 0.0, y: 1.0 });
        let delta = state.scroll();
        assert_eq!(delta.y, 1.0);
        // После чтения — сброс
        let delta2 = state.scroll();
        assert_eq!(delta2.y, 0.0);
    }

    #[test]
    fn test_set_position() {
        let mut state = MouseState::new();
        state.set_position(100.0, 200.0);
        assert_eq!(state.position(), (100.0, 200.0));
    }

    #[test]
    fn test_tick_resets_once() {
        let mut state = MouseState::new();
        state.press_button(MouseButton::Right);
        state.release_button(MouseButton::Right);
        assert!(state.buttons[1] == MouseButtons::ReleasedOnce);
        state.tick();
        assert!(state.buttons[1] == MouseButtons::Released);
    }
}
