# SkillSys (зона: src/skillsys/)

Владелец: SkillSys.
Владеет: SkillDef (имя, предусловия, эффекты — данные, не код), SkillRegistry без лимита, валидатор, SkillGenerator::combine(a,b)->Result<SkillDef,Invalid> (ветку Invalid игнорировать нельзя — тип; имя выводимо, предусловия достижимы, эффекты не конфликтуют — планировочной свёрткой).
Не может: Progression/LifeSim/LevelGen/редакторы кроме контрактов; генерировать символ вне реестра (линтер ловит).
Контракт обязан дать: SkillDef, SkillRegistry, SkillGenerator::combine.
Gate этапа 9: 10k навыков, поиск O(1); невалидный SkillDef отклонён с причиной.
