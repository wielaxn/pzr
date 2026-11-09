# Vehicle models: parts, wheels, doors, paint, damage, lights

Ledger ids: anim.vehicles.compose.001, anim.vehicles.wheels.001, anim.vehicles.parts.001, anim.vehicles.shader.001, anim.vehicles.paint.001,
anim.vehicles.damage.001, anim.vehicles.lights.001, anim.vehicles.occupants.001
Tier: exact for the shader arithmetic and the script facts (install data); source only for the composition and the per-frame rules (no Lua call returns
a render transform); the lamps' light on the ground is measured separately ([lighting](lighting.md), `tests/oracle/render/check_lighting_lamps.py`)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/render/models-vehicles.md". Vehicle game rules (parts, condition, damage amounts, skins by spawn):
[vehicles](../sim/vehicles.md); physics (wheel and body motion): [physics](../sim/physics.md); depth, lighting and shadows in the frame:
[models-scene](models-scene.md).

## Behaviour

A vehicle is drawn as several rigid models (static meshes) that share one transform: the hull, one model per installed part that has one (doors, hood,
trunk lid, windshields, lights, seats, engine bay pieces), and four wheels. The hull and its parts use a special paint shader that takes a mask texture
saying where the doors, windows, lights and so on are, so that damage, rust, paint colour, light-on glow and uninstalled parts are all done in the
texture, not by switching meshes. Wheels turn with the steering and the road. Doors and windows are animated clips of the part's model.

## Script facts (install data, vehicle scripts)

MV1. 241 vehicle scripts and 69 templates (`media/scripts/generated/vehicles`, 143 entries (files and folders); [script-kinds](../data/script-kinds.md)). Rendering keys in the
     vehicle and model scripts and their stock counts: hull `model` blocks with `mesh` (141) and `shader` (138; `vehicle_multiuv` 77, `vehicle` 38,
     `vehicle_norandom_multiuv` 22, `vehiclewheel` 1), `texture`, `scale` (382), `offset` (2,214), `rotate` (1,375); and the eight textures of the paint
     shader as keys: `textureRust`, `textureMask`, `textureLights`, `textureDamage1Overlay`, `textureDamage1Shell`, `textureDamage2Overlay`,
     `textureDamage2Shell` (130 vehicles each), plus the `skin` list (texture per skin, [vehicles](../sim/vehicles.md)); the body box `extents` (339), the
     shadow box `shadowExtents` and `shadowOffset` (224), part `anim` blocks (82), `sound` (108). Source: data.
MV2. The models of the vehicle fall in the vehicle script as: one chassis `model` (mesh, texture, scale, offset, rotate), then for each part with a `model`
     entry a model with its own mesh, `offset`, `rotate`, `scale`, `ignoreVehicleScale` and, for attached pieces, the `attachment` names on the parent and on
     itself (`attachmentParent`, `attachmentSelf`: the piece is placed so that its attachment lands on the parent's, models-formats MF12). A part
     only draws its model while it is installed (an uninstalled part draws nothing, or is greyed in the hull texture, MV8). Source: class E, data.

## Composition (source only)

MV3. All coordinates of a model are in the vehicle's frame: x is mirrored (the script's `offset.x` is negated), y up, z forward. The chassis transform is
     `translate(-offset.x, offset.y, offset.z) * rotate * scale` of the script's chassis model, times a rotation that follows the physics body (yaw, and the
     roll/pitch the physics gives), times the vehicle's `modelScale`. The centre of mass (about 0.7 below the physics origin, minus the height of the
     level times 3 times 0.8165 when the car is above ground) is the origin the model is drawn around. Source: class E; physics in [physics](../sim/physics.md).
MV4. A part model without a parent is placed by its own script offset/rotate/scale on the chassis transform (a negative rotate for y and z in this
     case: models other than wheels use `rotate.y` and `rotate.z` with the opposite sign); a part model with a parent and attachment names is placed by the
     attachment rule on the parent model's transform. Source: class E.
MV5. **Wheels.** For wheel `i` the transform is: translate to the wheel's script position (x negated), at height `offset.y + restLength - suspensionLength`
     (the live suspension compression; when the suspension length is 0, at `offset.y`); rotate by minus the wheel's steering angle about y; rotate by the wheel's
     roll angle about x (accumulated from the speed); then the wheel model's own offset/rotate/scale; then the chassis transform. A flattened body under a
     corpse raises the wheel by 0.05 (0.025 after the halving). Source: class E; the angles come from the physics step ([physics](../sim/physics.md)).
MV6. **Doors, hood, trunk lid and windows animate.** A part model with animation clips (`anim` blocks of the part, clips in the part model's file,
     e.g. `Opened`, `Closed`, `ClosedToOpen`, `Open`, `Close`) plays them through its own animation player, stepped by `0.016666668 * 0.8 * multiplier`
     seconds per frame. A door is held at `Opened` or `Closed` according to its open flag when no clip is playing; opening starts `ClosedToOpen`
     (door) or `Open`/`Close` (hood, trunk); a window clip's time is set directly to `duration * openDelta` of the window every frame (so the glass
     follows the window's open amount). Finished clips are dropped. Source: class E; clip files are in `media/models_X/vehicles` (FBX, a few `.glb`).
MV7. The vehicle's lights (headlights, brake and reverse lights, light bars) are *not* separate meshes: the mask texture marks the lamp areas and the
     shader replaces those texels by the lights texture when the lamp is on (MV10). Lamps also cast light on the ground and the surrounding models: up to 5
     light sources (`EffectLight`: position in the vehicle's frame, colour, radius) are computed per vehicle per frame for the vehicles any local player
     could see, and cleared for vehicles nobody can see (lighting spec). Source: class E, [lighting](lighting.md) for the light on the ground.

## The paint shader (tier exact: from the shader files `vehicle*.frag`, `vehiclewheel.frag`)

MV8. Inputs of `vehicle.frag` (and its variants): the base texture; the **mask** texture, in which colour codes name 27 body zones: head (front), tail,
     doors right/left front/back, windows (right/left front/back, rear, front), guards (fenders) four, roof, headlights R/L, tail lights R/L, stop lights R/L,
     light bar R/L, hood, boot. A zone is selected by colour equality within a distance of 0.01 (channel values 0, 0.25, 0.5, 0.75, 1). Four 4x4 matrices of
     per-zone flags per effect, uploaded by the game from the part states, switch each effect on for the zones whose flag is 1: **lights** (lamp texels
     replaced by the lights texture), **damage 1** and **damage 2** (the damage overlay and shell textures shown), **uninstall** (the zone is painted a flat
     grey). Source: data.
MV9. Arithmetic of `vehicle.frag` (data), in order: take the base colour `col`; **paint**: in HSV, hue := paint hue, saturation := clamp(sat + paintS -
     0.5), value := clamp(value + paintV - 0.5) and `col := mix(col, painted, 1 - base.a)` (only texels whose base alpha is below 1 take the paint,
     so the base texture's alpha channel is the paint mask); **reflection** from the sky box textures (current and previous, with a mix parameter) by
     sphere mapping on the normal: `col := mix(col, ref, e * (0.1 + windows*0.5))` over window zones `e = 1` and
     `mix(col, ref/4, (1 - e)*(0.05 + body*0.3))` elsewhere (reflection can be turned off: the `noreflect` variants skip it); **rust**: `mix(col, rust.rgb,
     rust.a * rustAmount)`; **damage 1**: the shell texel is painted like the base (same HSV rule) and blended with its alpha where the damage 1 flag of the
     zone is on, then the overlay texel with its alpha; **damage 2** the same with the second pair; **uninstalled zones**: `mix(col, 0.2, flag)`; **light**
     the directional lighting of MM14 (five lights, ambient) times the tint; then the **lights texture** over the lamps with the lamp flag, after the
     lighting (so lit lamps are not dimmed); output alpha = the paint colour's alpha (the vehicle's alpha: it fades like a character, MS16). The
     `multiuv` variants read the mask/lights/damage textures with a second UV set; the `norandom` variants skip the random-colour step. Source: data.
MV10. **Paint colour.** The paint hue, saturation and value are the vehicle's colour (`colorHue`, `colorSaturation`, `colorValue`; random at spawn within
      the script's ranges, [vehicles](../sim/vehicles.md); `getColorHue()`...); the shader takes them as one vector `(hue, s, v, alpha)`. Texels with base alpha 0 are
      painted, texels with alpha 1 keep the texture's own colour (windows, tyres, chrome, lights). Source: data (shader), class E.
MV11. **Damage and wear.** The damage zones switched on are those of the parts whose condition is low: damage 1 for medium damage, damage 2 for heavy damage,
      the lamp zone flags for lit lamps, the uninstall flags for missing parts, the rust amount from the vehicle's rust ("lightness") value. The thresholds
      that map part condition to the flags are not measured (question R-vehdamage; the part conditions and their game effects are in
      [vehicles](../sim/vehicles.md) D1 to D4). Source: class E.
MV12. **Occupants.** A character seated in a vehicle is drawn by the character pass with the camera moved to the vehicle's centre of mass, rotated by the
      vehicle's attitude (yaw, pitch, roll, then a half turn), shifted to the seat position and scaled by 1.5 (the character's own scale factor) instead of
      the usual character transform, so it rides with the car; its animation set is `player-vehicle` ([animation-state](animation-state.md) AS2) and its
      body angle is 0. The character's shadow is not drawn while seated (MS13). Source: class E.
MV13. **Vehicle shadow.** The ground shadow is the picture `media/vehicleShadow.png` stretched over the box given by `shadowExtents` at `shadowOffset` (vehicle
      script), rotated with the vehicle, drawn before the vehicle with the alpha and light of a character shadow (MS13). Source: class E, data.

## Not covered

Burnt and smashed variants (separate scripts: `Vehicles_*_Burnt`, `ModernCarSMASH_*` models, chosen at spawn), skid marks and tyre smoke and engine
smoke particles (sprites of the particle system, not models), the sound events (audio specs), trailers and towing hooks (attachments only), and the
vehicle physics shapes (`physics`).

## Randomness

Spawn colour and skin ([vehicles](../sim/vehicles.md)). None at draw time.

## Lua-visible API

`BaseVehicle:getScript()`, `getPartById`, `getPartCount`, `getPartByIndex`, `getColorHue`, `getColorSaturation`, `getColorValue`, `getSkinIndex`, `getSkinCount`, `getSkin`,
`getCurrentSteering`, `getRust`, `getHeadlightsOn`, `getStoplightsOn`, `getLightCount`, `getLightByIndex`, `getShadowTexture`, `getAnimationPlayer`, `getPartById`; `VehiclePart:getDoor()`,
`getWindow()`, `getAnimById`, `setModelVisible`, `setAllModelsVisible`, `getLight`, `setLightActive`, `getLightDistance`, `getLightIntensity`; `VehicleScript` getters (`getModel`, `getModelById`,
`getModelByIndex`, `getModelCount`, `getModelOffset`, `getModelScale`, `getSkin`, `getSkinCount`, `getTextures`, `getForcedHue`, `getSteeringClamp`), `VehiclePartModel`. Names as in the surface list; see [animation-api](animation-api.md).

## Harness

Render scenes with a vehicle in a scripted state through the client harness (a `tools/oracle/client_motion.py` script that adds a vehicle and takes screenshots: queue item in `docs/plans/agent-queue.md`, none was run for this spec); data counts from
`tests/oracle/anim/check_assets.py`. The paint arithmetic MV9 is verified against the shader file; the zone colour list is read from it.
