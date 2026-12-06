# WorldSim (зона: src/worldsim/)

Владелец: WorldSim.
Владеет: WorldState, World::queryTile (единственный читаемый символ для LifeSim/LevelGen), WorldRules (время/погода/«мир меняет состояние без игрока»); чистая функция tick(state, actions)->state (не трогает файлы/рендер/время хоста — контракт, тест этапа 6 ловит касание).
Не может: LifeSim/LevelGen/SkillSys/редакторы кроме контрактов; тик не касается файлов/рендера/времени.
Контракт обязан дать: WorldState, World::queryTile, WorldRules, tick.
Gate этапа 6: tick чистая; мир без игрока за N тиков меняет состояние.
