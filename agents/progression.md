# Progression (зона: src/progression/)

Владелец: Progression.
Владеет: LevelCurve, cost(n) — тип n БЕЗ верхней границы (u64/big-int; «без потолка» = тип, не «пока хватает»; переполнение типа = негласный потолок = ошибка этапа 8, не «потом»).
Не может: SkillSys кроме контракта, LifeSim, редакторы.
Контракт обязан дать: LevelCurve, XpTable::cost(level).
Gate этапа 8: cost(10**6) считается, не переполняет.
