/// Код клавиши.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyCode {
    Unknown,
    Space,
    A, B, C, D, E, F, G, H, I, J, K, L, M,
    N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    Digit0, Digit1, Digit2, Digit3, Digit4,
    Digit5, Digit6, Digit7, Digit8, Digit9,
    ArrowUp, ArrowDown, ArrowLeft, ArrowRight,
    Escape, Enter, Tab, Backspace,
    LShift, RShift, LControl, RControl,
    LAlt, RAlt,
}

/// Кнопка мыши.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    X1,
    X2,
}

/// Джойстик/стickey геймпада.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GamepadButton {
    A, B, X, Y,
    Back, Guide, Start,
    LStick, RStick,
    LTrigger, RTrigger,
    DPadUp, DPadDown, DPadLeft, DPadRight,
}

/// Значение аналогового стика/триггера (0.0–1.0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnalogInput {
    /// Значение по оси X (-1.0 .. 1.0).
    pub x: f32,
    /// Значение по оси Y (-1.0 .. 1.0).
    pub y: f32,
}

/// Скролл мыши.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrollDelta {
    /// Горизонтальный скролл.
    pub x: f32,
    /// Вертикальный скролл.
    pub y: f32,
}
