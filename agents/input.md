# Input (зона: src/input/)

Владелец: Input.
Владеет: InputState, ActionMap, карта клавиш/геймпад/мышь, абстракция окна через Platform.
Не может: Core/Render/CameraModes.
Контракт обязан дать: InputState, ActionMap.
Gate этапа 3: нажатие→состояние на заглушке окна; 0 символов вне реестра.
