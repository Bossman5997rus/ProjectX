# Core (зона: src/core/)

Владелец: Core.
Владеет: точка входа, цикл, сцена, EntityId, сериализация, аллокатор, логгер, Clock; линтер-реестр врата «unknown symbol» (код линтера — здесь).
Не может: рендер, ввод, редакторы, симуляция — только через их контракты.
Контракт обязан дать: Scene, EntityId, Serializer, IAllocator, Clock.
Gate этапа 1: линтера GREEN; 5 символов declared, не implemented.
