/// Состояние геймпада: кнопки, стики, триггеры.

use super::key::{AnalogInput, GamepadButton};

/// Состояние кнопки геймпада.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GamepadButtons {
    #[default]
    Released,
    Pressed,
}

/// Состояние геймпада.
#[derive(Debug, Clone)]
pub struct GamepadState {
    /// Состояние кнопок (16 кнопок).
    buttons: [GamepadButtons; 16],
    /// Левый стик (D-pad + аналог).
    pub left_stick: AnalogInput,
    /// Правый стик.
    pub right_stick: AnalogInput,
    /// Левый триггер (0.0 .. 1.0).
    pub left_trigger: f32,
    /// Правый триггер (0.0 .. 1.0).
    pub right_trigger: f32,
    /// ID геймпада (для мультигеймпада).
    pub id: u32,
}

impl GamepadState {
    /// Создать пустое состояние.
    pub fn new(id: u32) -> Self {
        Self {
            buttons: [GamepadButtons::Released; 16],
            left_stick: AnalogInput { x: 0.0, y: 0.0 },
            right_stick: AnalogInput { x: 0.0, y: 0.0 },
            left_trigger: 0.0,
            right_trigger: 0.0,
            id,
        }
    }

    /// Нажать кнопку.
    pub fn press_button(&mut self, button: GamepadButton) {
        let idx = button_to_index(button);
        self.buttons[idx] = GamepadButtons::Pressed;
    }

    /// Отпустить кнопку.
    pub fn release_button(&mut self, button: GamepadButton) {
        let idx = button_to_index(button);
        self.buttons[idx] = GamepadButtons::Released;
    }

    /// Проверить, нажата ли кнопка.
    pub fn is_button_pressed(&self, button: GamepadButton) -> bool {
        self.buttons[button_to_index(button)] == GamepadButtons::Pressed
    }

    /// Установить стик.
    pub fn set_stick(&mut self, stick: Stick, value: AnalogInput) {
        match stick {
            Stick::Left => self.left_stick = value,
            Stick::Right => self.right_stick = value,
        }
    }

    /// Установить триггер.
    pub fn set_trigger(&mut self, trigger: Trigger, value: f32) {
        let value = value.max(0.0).min(1.0);
        match trigger {
            Trigger::Left => self.left_trigger = value,
            Trigger::Right => self.right_trigger = value,
        }
    }

    /// Получить левый стик.
    pub fn left_stick_value(&self) -> AnalogInput {
        self.left_stick
    }

    /// Получить правый стик.
    pub fn right_stick_value(&self) -> AnalogInput {
        self.right_stick
    }

    /// Получить ID.
    pub fn id(&self) -> u32 {
        self.id
    }

    /// Получить и сбросить аналоговые значения (для single-read).
    pub fn read_analog(&mut self) -> (AnalogInput, f32, f32) {
        let ls = self.left_stick;
        let lt = self.left_trigger;
        let rt = self.right_trigger;
        self.left_stick = AnalogInput { x: 0.0, y: 0.0 };
        self.right_stick = AnalogInput { x: 0.0, y: 0.0 };
        self.left_trigger = 0.0;
        self.right_trigger = 0.0;
        (ls, lt, rt)
    }
}

/// Стики геймпада.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stick {
    Left,
    Right,
}

/// Триггеры геймпада.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    Left,
    Right,
}

/// Преобразовать GamepadButton в индекс массива.
fn button_to_index(button: GamepadButton) -> usize {
    match button {
        GamepadButton::A => 0,
        GamepadButton::B => 1,
        GamepadButton::X => 2,
        GamepadButton::Y => 3,
        GamepadButton::Back => 4,
        GamepadButton::Guide => 5,
        GamepadButton::Start => 6,
        GamepadButton::LStick => 7,
        GamepadButton::RStick => 8,
        GamepadButton::LTrigger => 9,
        GamepadButton::RTrigger => 10,
        GamepadButton::DPadUp => 11,
        GamepadButton::DPadDown => 12,
        GamepadButton::DPadLeft => 13,
        GamepadButton::DPadRight => 14,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_empty() {
        let state = GamepadState::new(0);
        assert_eq!(state.id(), 0);
        assert!(!state.is_button_pressed(GamepadButton::A));
        assert_eq!(state.left_stick_value().x, 0.0);
        assert_eq!(state.left_trigger, 0.0);
    }

    #[test]
    fn test_press_release() {
        let mut state = GamepadState::new(0);
        state.press_button(GamepadButton::A);
        assert!(state.is_button_pressed(GamepadButton::A));
        state.release_button(GamepadButton::A);
        assert!(!state.is_button_pressed(GamepadButton::A));
    }

    #[test]
    fn test_stick() {
        let mut state = GamepadState::new(0);
        state.set_stick(Stick::Left, AnalogInput { x: 1.0, y: -0.5 });
        assert_eq!(state.left_stick_value().x, 1.0);
        assert_eq!(state.left_stick_value().y, -0.5);
    }

    #[test]
    fn test_trigger_clamp() {
        let mut state = GamepadState::new(0);
        state.set_trigger(Trigger::Left, 1.5); // должно стать 1.0
        assert_eq!(state.left_trigger, 1.0);
        state.set_trigger(Trigger::Left, -0.5); // должно стать 0.0
        assert_eq!(state.left_trigger, 0.0);
    }

    #[test]
    fn test_read_analog_resets() {
        let mut state = GamepadState::new(0);
        state.set_stick(Stick::Left, AnalogInput { x: 0.5, y: 0.3 });
        state.left_trigger = 0.7;
        let (ls, lt, rt) = state.read_analog();
        assert_eq!(ls.x, 0.5);
        assert_eq!(lt, 0.7);
        // После чтения — сброс
        assert_eq!(state.left_stick.x, 0.0);
        assert_eq!(state.left_trigger, 0.0);
    }

    #[test]
    fn test_multiple_buttons() {
        let mut state = GamepadState::new(0);
        state.press_button(GamepadButton::A);
        state.press_button(GamepadButton::B);
        state.press_button(GamepadButton::DPadUp);
        assert!(state.is_button_pressed(GamepadButton::A));
        assert!(state.is_button_pressed(GamepadButton::B));
        assert!(state.is_button_pressed(GamepadButton::DPadUp));
        assert!(!state.is_button_pressed(GamepadButton::X));
    }
}
