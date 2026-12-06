# Editors (зона: src/editors/{levels,models,characters,animations})

Владелец: Editors (координатор + 4 подзоны).
Владеет: LevelEditor (контракты LevelGen/WorldSim, рендер только IRenderBackend, валидатор тот же что у LevelGen — не своя копия), ModelEditor (свой формат поверх Mesh, экспорт→валидатор→рантайм блоб), CharacterEditor (контракты Progression/SkillSys: навыки из реестра без лимита, прокачка без потолка теми же типами), AnimationEditor (2D/2.5D/3D — ОДИН контракт Animation поверх IRenderBackend, не три системы; не создаёт символ вне реестра).
Не может: src/ вне своей подзоны вообще; соседние подзоны; рендер кроме IRenderBackend.
Контракт обязан дать: LevelEditor, ModelEditor, CharacterEditor, AnimationEditor, EditorHost.
Gate этапа 15: каждый открывает демо-сцену, меняет СВОЁ, сохраняет; CI-гейт владельца папки.
