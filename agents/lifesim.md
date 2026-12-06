# LifeSim (зона: src/lifesim/)

Владелец: LifeSim.
Владеет: Npc, Needs, LifeRules, spawnNpc() — только через World::queryTile (реестр, не выдумка).
Не может: WorldSim напрямую (только контракт), SkillSys, LevelGen, редакторы.
Контракт обязан дать: Npc, Needs, LifeRules, spawnNpc.
Gate этапа 7: NPC ест/спит, голод растёт; спавн на пустой сцене не падает.
