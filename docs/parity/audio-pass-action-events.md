# Action animation events for the audio pass

Written 2026-11-16 by the ANIM-HELD implementer (tasks A and D). No sound is wired here (docs/dev/conventions.md, "Audio is a dedicated pass"); this is the list the
audio pass starts from. Every row is data of the install's animation set `media/AnimSets/player/actions` (79 nodes with events, rebuilt by
`python3 tests/oracle/anim/action_nodes_table.py --events`, table in `.local/reports/action-nodes.tsv`): the event's name, the node that fires it, when in the clip
(a fraction of the clip, or `Start` / `End`) and the node's text parameter, which for `PlaySound`, `PlayerVoiceSound` and the like names the sound. Our engine announces
every event the playing nodes fire on the `FiredEvents` handoff of `pz-animation` (`SetVariable` and `FlagWhileAlive` are applied by the animation plugin and not
announced); the audio pass reads that handoff. The eat, drink, equip, wear, loot, transfer, read and drop nodes fire none except `PageFlip` (the book) and the pill
node's `PlaySound`. The sounds the shipped Lua plays itself (eat start, scrape, rummage, wear) are in spec/sim/timed-actions.md TA9, TA16, TA19 to TA22, not here.
An action's Lua `animEvent` receives the events `detachConnect`, `attachConnect` and `PageFlip` (timed-actions TA13): see the open item in the roadmap log of 2026-11-16.


## playReloadSound (46)

| Node | When | Parameter |
|---|---|---|
| LoadDblBarrel | 0.4 | load |
| LoadDblBarrel | Start | insertAmmoStart |
| LoadDblBarrelSawnoff | 0.4 | load |
| LoadDblBarrelSawnoff | Start | insertAmmoStart |
| LoadHandgun | 0.3 | load |
| LoadHandgun | Start | insertAmmoStart |
| LoadLeverAction | 0.3 | load |
| LoadLeverAction | Start | insertAmmoStart |
| LoadRevolver | 0.3 | load |
| LoadRevolver | Start | insertAmmoStart |
| LoadRifle | 0.3 | load |
| LoadRifle | Start | insertAmmoStart |
| LoadRifleNoMag | 0.01 | load |
| LoadRifleNoMag | Start | insertAmmoStart |
| LoadShotgun | 0.3 | load |
| LoadShotgun | Start | insertAmmoStart |
| RackDblBarrel | 0.15 | rack |
| RackDblBarrel | Start | insertAmmoStart |
| RackDblBarrelSawnoff | 0.15 | rack |
| RackDblBarrelSawnoff | Start | insertAmmoStart |
| RackHandgun | 0.18 | rack |
| RackLeverAction | 0.15 | rack |
| RackLeverActionAim | 0.15 | rack |
| RackRevolver | 0.18 | rack |
| RackRifle | Start | rack |
| RackRifleAim | Start | rack |
| RackRifleAimNoMag | Start | rack |
| RackRifleNoMag | Start | rack |
| RackShotgun | 0.15 | rack |
| RackShotgunAim | 0.15 | rack |
| UnloadDblBarrel | 0.1 | unload |
| UnloadDblBarrel | Start | ejectAmmoStart |
| UnloadDblBarrelSawnoff | 0.1 | unload |
| UnloadDblBarrelSawnoff | Start | ejectAmmoStart |
| UnloadHandgun | Start | ejectAmmoStart |
| UnloadHandgun | Start | unload |
| UnloadLeverAction | 0.1 | unload |
| UnloadLeverAction | Start | ejectAmmoStart |
| UnloadRevolver | 0.1 | unload |
| UnloadRevolver | Start | ejectAmmoStart |
| UnloadRifle | 0.1 | unload |
| UnloadRifle | Start | ejectAmmoStart |
| UnloadRifleNoMag | 0.01 | unload |
| UnloadRifleNoMag | Start | ejectAmmoStart |
| UnloadShotgun | 0.1 | unload |
| UnloadShotgun | Start | ejectAmmoStart |

## PlaySound (13)

| Node | When | Parameter |
|---|---|---|
| AnimalLure | 0.55 | LureAnimal |
| AnimalLureHigh | 0.55 | LureAnimal |
| AnimalLureLow | 0.55 | LureAnimal |
| Build | 0.16 | Hammering |
| BuildKneeling | 0.16 | Hammering |
| BuildLow | 0.16 | Hammering |
| HammerOre | 0.16 | CraftMineralDepositHit |
| MakingHammer_Surface | 0.65 | Hammering |
| Smoke | 0.15 | Smoke |
| SmokePipe | 0.15 | Smoke |
| TakePills | 0.07 | FirstAidTakePills |
| TakePills_Sneaking | 0.07 | FirstAidTakePills |
| TakePills_SneakingLow | 0.07 | FirstAidTakePills |

## rackBullet (12)

| Node | When | Parameter |
|---|---|---|
| RackDblBarrel | 0.3 |  |
| RackDblBarrelSawnoff | 0.3 |  |
| RackHandgun | Start |  |
| RackLeverAction | Start |  |
| RackLeverActionAim | Start |  |
| RackRevolver | Start |  |
| RackRifle | Start |  |
| RackRifleAim | Start |  |
| RackRifleAimNoMag | Start |  |
| RackRifleNoMag | Start |  |
| RackShotgun | Start |  |
| RackShotgunAim | Start |  |

## rackingFinished (12)

| Node | When | Parameter |
|---|---|---|
| RackDblBarrel | End |  |
| RackDblBarrelSawnoff | End |  |
| RackHandgun | End |  |
| RackLeverAction | End |  |
| RackLeverActionAim | End |  |
| RackRevolver | End |  |
| RackRifle | End |  |
| RackRifleAim | End |  |
| RackRifleAimNoMag | End |  |
| RackRifleNoMag | End |  |
| RackShotgun | End |  |
| RackShotgunAim | End |  |

## loadFinished (11)

| Node | When | Parameter |
|---|---|---|
| InsertBullets | End |  |
| InsertBullets_Sneaking | End |  |
| InsertBullets_SneakingLow | End |  |
| LoadDblBarrel | End |  |
| LoadDblBarrelSawnoff | End |  |
| LoadHandgun | End |  |
| LoadLeverAction | End |  |
| LoadRevolver | End |  |
| LoadRifle | End |  |
| LoadRifleNoMag | End |  |
| LoadShotgun | End |  |

## unloadFinished (11)

| Node | When | Parameter |
|---|---|---|
| RemoveBullets | End |  |
| RemoveBullets_Sneaking | End |  |
| RemoveBullets_SneakingLow | End |  |
| UnloadDblBarrel | End |  |
| UnloadDblBarrelSawnoff | End |  |
| UnloadHandgun | End |  |
| UnloadLeverAction | End |  |
| UnloadRevolver | End |  |
| UnloadRifle | End |  |
| UnloadRifleNoMag | End |  |
| UnloadShotgun | End |  |

## changeWeaponSprite (6)

| Node | When | Parameter |
|---|---|---|
| LoadDblBarrel | 0.14 | ShotgunDoubleBarrel_OPEN |
| LoadDblBarrelSawnoff | 0.14 | ShotgunDoubleBarrelSawn_OPEN |
| RackDblBarrel | 0.42 | original |
| RackDblBarrelSawnoff | 0.42 | original |
| UnloadDblBarrel | 0.14 | ShotgunDoubleBarrel_OPEN |
| UnloadDblBarrelSawnoff | 0.14 | ShotgunDoubleBarrelSawn_OPEN |

## Chop (5)

| Node | When | Parameter |
|---|---|---|
| RemoveBush | 0.5 |  |
| RemoveBushAxe | 0.35 |  |
| RemoveBushKnife | 0.3 |  |
| RemoveBushLongBlade | 0.33 |  |
| RemoveGrass | 0.5 |  |

## attachConnect (5)

| Node | When | Parameter |
|---|---|---|
| AttachItem_Back | 0.5 |  |
| AttachItem_BeltLeft | 0.5 |  |
| AttachItem_BeltRight | 0.5 |  |
| AttachItem_HolsterLeft | 0.5 |  |
| AttachItem_HolsterRight | 0.5 |  |

## detachConnect (5)

| Node | When | Parameter |
|---|---|---|
| DetachItem_Back | 0.5 |  |
| DetachItem_BeltLeft | 0.5 |  |
| DetachItem_BeltRight | 0.5 |  |
| DetachItem_HolsterLeft | 0.5 |  |
| DetachItem_HolsterRight | 0.5 |  |

## PlayActionSound (4)

| Node | When | Parameter |
|---|---|---|
| ApplyAlcohol | 0.35 |  |
| ApplyAlcohol_Sat | 0.35 |  |
| HammerSmashSurface | 0.65 |  |
| ScrubClothWithSoap | Start |  |

## InsertBullet (3)

| Node | When | Parameter |
|---|---|---|
| InsertBullets | 0.5 |  |
| InsertBullets_Sneaking | 0.5 |  |
| InsertBullets_SneakingLow | 0.5 |  |

## InsertBulletSound (3)

| Node | When | Parameter |
|---|---|---|
| InsertBullets | 0.1 | MagazineInsertAmmo |
| InsertBullets_Sneaking | 0.1 | MagazineInsertAmmo |
| InsertBullets_SneakingLow | 0.1 | MagazineInsertAmmo |

## PlayNotchedPlankSound (3)

| Node | When | Parameter |
|---|---|---|
| LightFire_NotchedPlank | Start | MakeFireNotchedPlank |
| LightFire_NotchedPlank_Sat | Start | MakeFireNotchedPlank |
| LightFire_NotchedPlank_Stood | Start | MakeFireNotchedPlank |

## PlayerVoiceSound (3)

| Node | When | Parameter |
|---|---|---|
| AnimalLureLow | 0.5 | LureTsk |
| Smoke | 0 | Smoke |
| SmokePipe | 0 | Smoke |

## RemoveBullet (3)

| Node | When | Parameter |
|---|---|---|
| RemoveBullets | 0.5 |  |
| RemoveBullets_Sneaking | 0.5 |  |
| RemoveBullets_SneakingLow | 0.5 |  |

## RemoveBulletSound (3)

| Node | When | Parameter |
|---|---|---|
| RemoveBullets | 0.1 | MagazineEjectAmmo |
| RemoveBullets_Sneaking | 0.1 | MagazineEjectAmmo |
| RemoveBullets_SneakingLow | 0.1 | MagazineEjectAmmo |

## PlayHitSound (2)

| Node | When | Parameter |
|---|---|---|
| Destroy | 0.27 |  |
| DestroyFloor | 0.25 |  |

## PlayWashSound (2)

| Node | When | Parameter |
|---|---|---|
| ScrubClothWithSoap | Start |  |
| WashFace | Start |  |

## SetVariable (2)

| Node | When | Parameter |
|---|---|---|
| LootLow | Start | requiresSlowIdleBlend=true |
| SatChairIn | End | SatChairStarted=true |

## StartActionAnim (2)

| Node | When | Parameter |
|---|---|---|
| SharpenStick | Start |  |
| SharpenStick_Sat | Start |  |

## ChopTree (1)

| Node | When | Parameter |
|---|---|---|
| chop_tree | 0.35 |  |

## PageFlip (1)

| Node | When | Parameter |
|---|---|---|
| book | 0.6 |  |

## PlayShaveSound (1)

| Node | When | Parameter |
|---|---|---|
| Shave | 0.03 | ShaveRazor |

## PlaySwingSound (1)

| Node | When | Parameter |
|---|---|---|
| DestroyFloor | 0.15 |  |
