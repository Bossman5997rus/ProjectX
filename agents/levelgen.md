# LevelGen (зона: src/levelgen/)

Владелец: LevelGen.
Владеет: LevelSeed, generate(seed)->LevelData (тот же сид → байт-в-байт то же; чистая, не читает файлы/рендер), isPlayable() (связность, выход достижим, старт не в стене).
Не может: Render/WorldSim напрямую, LifeSim, редакторы.
Контракт обязан дать: LevelSeed, LevelGen::generate, isPlayable.
Gate этапа 11: 100 сидов — все isPlayable; тот же сид → байт-в-байт то же; чистота — тест.
