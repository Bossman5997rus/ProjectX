# CameraModes (зона: src/camera/)

Владелец: CameraModes.
Владеет: CameraMode, CameraController: 1-е лицо/3-е/сверху/сбоку; смена режима НЕ пересоздаёт сцену (через CameraProjection контракта Render).
Не может: Render кроме CameraProjection, Core, редакторы.
Контракт обязан дать: CameraMode, CameraController.
Gate этапа 5: 4 смены режима подряд → та же сцена, EntityId не меняется.
