# Lua-visible API about models, animation, visuals and previews

Ledger ids: anim.api.character.001, anim.api.visuals.001, anim.api.scripts.001, anim.api.preview.001, anim.api.events.001, anim.api.reach.001
Tier: exact for the names (taken from the generated surface list of the build, `.local/lua-api/surface.txt`, and from the shipped Lua's calls); behaviour per
call is stated in the spec that owns it and cited per row
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/render/animation-api.md". Surface list rules: [surface](../lua-api/surface.md). All names below are class D (the interface
the engine must keep); the engine has to expose them with the behaviour of the cited rules.

## Behaviour

Lua reads and drives animation through the character object: variables the animator's conditions read, the state names, the debug text and the live tracks;
it dresses characters through their visual and item visuals; it reads model scripts and clothing items; and it embeds a live 3D character in a UI panel.
The animator object itself (`getAdvancedAnimator()`) and the animation player (`getAnimationPlayer()`) are returned but **expose no callable methods** on this
build (a call of `update` on the animator is "attempted index of non-table", experiment E54).

## Character: variables and states (owner spec: animation-state)

AP1. Variables: `setVariable(name, value)` (value text, boolean, number, or a function-bound value), `getVariableString(name)`, `getVariableBoolean(name)`,
     `getVariableFloat(name, default)`, `getVariableEnum`, `isVariable(name, text)` (equals ignoring case), `containsVariable(name)`, `clearVariable(name)`,
     `clearVariables()`, `getGameVariables()`, `setVariableEnum`. A condition of animation-state AS11 reads exactly these. Variable names are case-insensitive (the files use
     mixed case: `bMoving`, `isMoving`). Source: shipped Lua calls, class E.
AP2. States: `getActionStateName()`, `getCurrentActionContextStateName()`, `getPreviousActionContextStateName()`, `getAnimationStateName()`, `GetAnimSetName()`.
AP3. Debug text: `getAnimationDebug()` returns the character's instance name, then the animator's text (game state, per layer its state and for each live node/track its name
     and weight, then the variables) - a plain text for the developer panel; format not specified (it changes with the state).
AP4. Live tracks (client only): `dbgGetAnimTrack(layerIdx, trackIdx)`, `dbgGetAnimTrackName(layerIdx, trackIdx)`, `dbgGetAnimTrackTime(layerIdx, trackIdx)`,
     `dbgGetAnimTrackWeight(layerIdx, trackIdx)`: the idx-th track of the layer (animation-clips AC11 order, within the layer); empty name and 0 when there is none.
AP5. Root motion and angles: `getDeferredMovement(Vector2)` (the last update's movement, animation-clips AC16), `getDeferredAngleDelta()`, `getDeferredRotationWeight()`, `getDeferredMovementFromRagdoll()`,
     `isDeferredMovementEnabled()`, `setDeferredMovementEnabled(bool)`, `getAnimAngle()`, `getAnimAngleRadians()`, `getAnimAngleStepDelta()`, `getAnimAngleTwistDelta()`,
     `getAnimForwardDirection()`, `getTwist()`, `getShoulderTwist()`, `getTargetTwist()`, `getExcessTwist()`, `getMaxTwist()`, `setMaxTwist(angle)`, `isTwisting()`, `allowsTwist()`,
     `getNumTwistBones()`, `getCurrentAnimationTranslationTarget()`, `getNextAnimationTranslationLength()`, `getAnimationTimeDelta()`, `isAnimating()`, `setAnimating(bool)`,
     `isAnimatingBackwards()`, `setAnimated(bool)`, `hasAnimationPlayer()`, `isAnimationUpdatingThisFrame()`, `spinToZeroAllAnimNodes()`, `updateAnimation()`,
     `isPerformingAttackAnimation()`, `isPerformingGrappleAnimation()`, `isPerformingShoveAnimation()`, `isPerformingStompAnimation()`, `isPerformingHostileAnimation()`.
AP6. Playing a clip directly: `PlayAnim(name)`, `PlayAnimUnlooped(name)`, `PlayAnimWithSpeed(name, speed)`, `AttachAnim`, `AttachExistingAnim`, `RemoveAttachedAnim(s)` are the legacy
     2D attached-animation calls and act on sprite animations, not skeleton clips (they remain for old Lua); `StartTimedActionAnim(name)`, `StopTimedActionAnim()` set the
     action animation variable the `actions` state reads (`PerformingAction`). Source: shipped Lua, class E.
AP7. Forward/facing: `getForwardDirection()`, `setForwardDirection(Vector2)`, `setForwardDirectionFromAnimAngle`, `faceDirection(IsoGameCharacter | IsoObject)`,
     `setDir(IsoDirections)`, `getDir()`, `getDirectionAngle()`, `setDirectionAngle`, `setTargetAndCurrentDirection`, `setIdealDirection`, `getLookAngleRadians`.
AP8. Model state: `hasActiveModel()`, `getModel()`, `getModelInstance()`, `isAddedToModelManager()`, `resetModel()`, `resetModelNextFrame()`, `resetEquippedHandsModels()`,
     `getReadyModelData()`, `checkUpdateModelTextures()`, `postUpdateModelTextures()`, `getSpriteModel()`, `setSpriteModelName(name)`, `isHideWeaponModel()`, `setHideWeaponModel(bool)`.
AP9. Events: `addAnimEventListener(name, function)`/`animEvent` and `OnAnimEvent` call the Lua handlers for animation events by name (animation-state AS20); the
     Lua `Events.OnPlayerUpdate`-style events are not animation specific. The listener list is per character. Source: shipped Lua calls, class E.

## Visuals and clothing (owner specs: models-materials, models-assembly)

AP10. `getVisual()` -> `HumanVisual` (58 methods: `getSkinTexture`, `getSkinTextureIndex`, `setSkinTextureIndex`, `getHairModel`, `setHairModel`, `getBeardModel`, `setBeardModel`, `getHairColor`,
      `setHairColor`, `getBeardColor`, `getBodyHairIndex`, `getBlood(part)`, `setBlood(part, value)`, `getDirt`, `setDirt`, `getHole`, `getTotalBlood`, `randomBlood`, `randomDirt`, `removeBlood`, `removeDirt`,
      `addBodyVisualFromItemType`, `addBodyVisualFromClothingItemName`, `getBodyVisuals`, `hasBodyVisualFromItemType`, `removeBodyVisualFromItemType`, `dressInNamedOutfit(name, ItemVisuals)`,
      `dressInClothingItem`, `addClothingItem`, `getOutfit`, `pickRandomZombieRotStage`, `isFemale`, `isZombie`, `isSkeleton`, `setForceModel`, `setForceModelScript`, `getModelScript`,
      `copyFrom`, `clear`, `load`, `save`, `lerp`, ...), `AnimalVisual` (`getAnimalType`, `getAnimalSize`, `getSkinTexture`, `setSkinTextureName`, `isSkeleton`, `getModelScript`, `dressInNamedOutfit`, ...).
AP11. `getItemVisuals(ItemVisuals)` fills the worn-item visuals list; `ItemVisuals` is a list (`add`, `get`, `size`, `findHat`, `findMask`, `clear`, `remove`, `sort`, ...); `ItemVisual` (52
      methods: `getClothingItem`, `getClothingItemName`, `getTextureChoice`, `setTextureChoice`, `getBaseTexture`, `getTint`, `setTint`, `getHue`, `setHue`, `getDecal`, `setDecal`, `getBlood(part)`,
      `setBlood`, `getDirt`, `getHole`, `setHole`, `removeHole`, `getBasicPatch`, `getDenimPatch`, `getLeatherPatch`, `setBasicPatch` ..., `getAlternateModelName`, `getInventoryItem`, `getScriptItem`,
      `getClothingItemCombinedMask`, `copyBlood`, `copyDirt`, `copyHoles`, `copyPatches`, `pickUninitializedValues`, `synchWithOutfit`).
AP12. `ClothingItem` (30 methods: `getMaleModel`, `getFemaleModel`, `getAltMaleModel`, `getAltFemaleModel`, `getModel(bool female)`, `getAltModel`, `hasModel`, `getBaseTextures`,
      `getTextureChoices`, `getAllowRandomTint`, `getAllowRandomHue`, `getDecalGroup`, `getSpawnWith`, `getCombinedMask`, `isHat`, `isMask`, `isReady`, ...), `HairStyle` (`getName`, `getLevel`,
      `getAlternate`, `getTrimChoices`, `isValid`, `isAttachedHair`, `isNoChoose`, `isGrowReference`), `HairStyles` (`FindMaleStyle`, `FindFemaleStyle`, `getAllMaleStyles`, `getAllFemaleStyles`,
      `getAlternateForHat`, `getRandomMaleStyle`, `getRandomFemaleStyle`), `BeardStyle`/`BeardStyles` (`getName`, `getLevel`, `getTrimChoices`, `isValid`, `FindStyle`), `VoiceStyle(s)`.
AP13. Blood: `BloodBodyPartType` with values `Hand_L ... Back` (18) and `MAX`, methods `index()`, `name()`, `getCharacterMaskParts()`, `getDisplayName()`; `BloodClothingType`
      (`calcTotalBloodLevel`, `getCoveredParts`, `addBlood`, `addDirt`...). `IsoGameCharacter:addDirt(part, amount, bool)`, `addLotsOfDirt`, `addVisualDamage(name)`, `hasDirtyClothing`,
      `getWornItems()`, `getAttachedItems()`, `setWornItem(location, item)`, `getWornItem(location)`, `clearWornItems`, `getPrimaryHandItem`, `setPrimaryHandItem`, `getSecondaryHandItem`.
AP14. Scripts: `ModelScript` (47 methods: `getName`, `getFullType`, `getMeshName`, `getTextureName`, `getShaderName`, `isStatic`, `getFileName`, `getAttachmentCount`, `getAttachment(i)`,
      `getAttachmentById(id)`, `addAttachment`, `removeAttachment`, `scaleAttachmentOffset`, `getModelManagerKey`...), `ModelAttachment` (15: `getId`, `getBone`, `getOffset`, `getRotate`, `getScale`,
      `getZOffset`, `getCanAttach`, `isUpdateConstraint`, setters), `AnimationsMesh` and `RuntimeAnimationScript` (script getters only), `SpriteModel` (45: `getModelScriptName`,
      `getTextureName`, `getScale`, `getRotate`, `getTranslate`, `getAnimationName`, `getAnimationTime`, `getRuntimeString`, setters), `SpriteModelManager`, `getScriptManager():getModelScript(name)`,
      `getAllModelScripts()`, `getAnimationsMesh(name)`, `getAllAnimationsMeshes()`. See [models](../data/models.md) M10. There is **no Lua function that returns bone transforms,
      a mesh, a skin matrix or a clip's keys** on this build: the model files and clips are data only.
AP15. **Preview widget.** `UI3DModel` (a UI element, 181 methods inherited from the UI base) draws one character live: `setCharacter(IsoGameCharacter)`, `getCharacter()`,
      `setState(name)`, `getState()`, `setAnimSetName(name)`, `setDirection(IsoDirections)`, `getDirection()`, `setAnimate(bool)`, `setDoRandomExtAnimations(bool)`, `setOutfitName(name, bool, bool)`,
      `setXOffset`, `setYOffset`, `setZoom`, `clothingItemChanged(guid)`. It owns an animator of its own (animation set `player-avatar`, [animation-state](animation-state.md) AS1) and a
      3D scene separate from the world (a camera as in [models-scene](models-scene.md) MS3 without the tile depth). The character-creation screens and the inventory
      paper-doll use it. Source: surface list, class E.
AP16. `getPlayer()` and `getSpecificPlayer(i)` return the player objects; `IsoGameCharacter` extends the movers: the movement/state API belongs to the sim specs.

## What works where (tier: oracle for the first two)

AP17. On the stock dedicated server a script-made zombie answers `getActionStateName()` (`idle`), `getAnimationDebug()` (the text with `State: zombie` and **no** track), variables and
      visual getters (experiment E54, `tests/oracle/anim/zombie_probe0.lua`); `PZMath.lerpFunc_EaseOutInQuad` and the other `PZMath` helpers can be called (AS-E). Track queries,
      deferred movement, the model calls (AP8) and the preview widget need the client (animation player and model manager exist only there). Source: oracle E54 and the ease
      probe; the client rows are `tests/oracle/anim/trace_locomotion.lua`.
AP18. The shipped Lua uses these calls (examples of call sites, names only): the character creation (`UI3DModel`, `HairStyles`, `getVisual`), the clothing and wound screens
      (`ItemVisual`, `BloodBodyPartType`), the hotbar and attach editor (`AttachedLocations`), the admin editor (`ModelScript`, `ModelAttachment`), and animals (`AnimalVisual`).

## Randomness

None in the API itself (random draws belong to the owner specs).

## Harness

`tests/oracle/anim/zombie_probe0.lua` (E54, server), `ease_probe.lua` (server), `trace_locomotion.lua` (client). The name list is the surface list; a bridge test checks that every
name of AP1 to AP15 resolves on our Lua runtime (`spec/lua-bridge`).
