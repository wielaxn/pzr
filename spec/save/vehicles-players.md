# Databases: vehicles.db and players.db, and the vehicle and character records inside them

Ledger ids: save.db.vehicles.001, save.db.players.001, save.character.head.001          Tier: exact
Pinned build: 42.22 (build 26221929), save version 251. Encodings: [primitives](primitives.md); items: [item-records](item-records.md).
Provenance: `spec/PROVENANCE.md`, entry "spec/save/vehicles-players.md". Reference codecs: `tools/save/vehicle.py`,
`tools/save/character.py`; checker `tests/oracle/save/check_save.py`.

## Behaviour

A dedicated server keeps vehicles and connected-player characters in two SQLite files in the world folder. Each row holds
a few indexable columns and one blob in the same record format that the chunk files use for objects. The server does not put
vehicles in the chunk files (chunk-files C17).

## Rules

### vehicles.db

D1. One table, plus two indexes (the exact statements of the stock files, verified in 69 worlds):

        CREATE TABLE vehicles (id INTEGER PRIMARY KEY NOT NULL, wx INTEGER, wy INTEGER, x FLOAT, y FLOAT,
                               inMeta BOOLEAN NULL DEFAULT FALSE, worldversion INTEGER, data BLOB)
        CREATE INDEX ivwx ON vehicles (wx)      CREATE INDEX ivwy ON vehicles (wy)

    `wx`, `wy` are the chunk coordinates (position divided by 8, rounded down; 44 of 44 rows agree with `x`, `y`), `x`, `y` the
    position in squares, `inMeta` 1 while the vehicle sits in an unloaded chunk's meta record (0 in all 44 rows),
    `worldversion` 251, `data` the vehicle record (D2). `id` is the vehicle's database id (a small integer, 1 up), not the
    vehicle id inside the record. The file is 16,384 to 65,536 bytes (SQLite pages of 4,096) and has a `-journal` sibling while the
    server runs. Source: 44 vehicles in three golden worlds (35 in the world of probe `s1`), sizes 172 to 6,208 bytes.
D2. **Vehicle record** (the blob): u8 serialise (1), u8 class id **33**, 5 x f32 (two display offsets, x, y, z), i32 direction, u8
    has-mod-data (+ Lua table E7); then the vehicle fields:

    | Field | Type |
    |---|---|
    | physics z | f32 |
    | rotation quaternion | 4 x f32 (x, y, z, w) |
    | script name | string (for example `Base.CarNormal`) |
    | skin index | i32 |
    | engine running | u8 |
    | front end durability, rear end durability, current front, current rear, engine loudness, engine quality, key id | 7 x i32 |
    | key spawned, headlights on, created, horn on, back-move sound on, lightbar light mode, lightbar siren mode | 7 x u8 |
    | part count p | i16 |
    | p part records | D3 |
    | key on door, hotwired, hotwire broken, keys in ignition | 4 x u8 |
    | rust, hue, saturation, value | 4 x f32 |
    | engine power | i32 |
    | vehicle id | i16 (the id vehicle packets use) |
    | mechanical id | i32 |
    | alarmed | u8 |
    | alarm start time | f64 |
    | chosen alarm sound | string |
    | siren start time | f64 |
    | has current key | u8; if 1 a sized item (item-records I2) |
    | blood intensity count | u8, then that many (string part name, i8 amount) |
    | towing | u8; if 1: i32 towed vehicle id, string own attachment, string other attachment, f32 row-constraint z offset |
    | towed-by id | i32 |
    | regulator speed | f32 |
    | previously entered, previously moved, attempted key drop | 3 x u8 |
    | animals block | i32 length L, then L bytes (u8 has animals; if 1: i32 count + animal records without the serialise byte and class id, `animals.md` A1 and A2; layout from the reader, no vehicle with an animal was made) |

    Source: 44 of 44 rows decode to the last byte and re-encode identically; script names seen include CarNormal (5), CarNormalBurnt (4),
    SmallCar02Burnt (4), SmallCar (3), LuxuryCarBurnt (2), VanRadioBurnt (2); 27 vehicles have 0 parts, the others 34 to 41; 2 carry a key item; none
    tows. Class 33 is the only id a vehicle row may hold.
D3. **Vehicle part record**: string part id (for example `TruckBed`, `Engine`, `GasTank`); u8 created; f32 last updated; u8 has item (+ sized item); u8 has
    container (+ container record I1); u8 has mod data (+ Lua table); the device record of item-records I11 preceded by its own u8 "has device"; u8 has light
    (+ u8 active, f32 x, f32 y, f32 intensity, f32 distance, i32 focusing); u8 has door (+ 3 x u8: open, locked, lock broken); u8 has window (+ i8 condition, u8 open);
    i32 condition; f32 wheel friction; i32 mechanic skill needed to install; f32 suspension compression; f32 suspension damping; u8 has entity (+ entity block
    E8). Note the order: the door comes before the window. Source: 613 part items, 96 part containers in the golden vehicles; lights, doors, windows and devices
    appear in the 44 rows (all re-encode).

### players.db

D4. Two tables (verified in 69 worlds):

        CREATE TABLE localPlayers (id INTEGER PRIMARY KEY NOT NULL, name STRING, wx INTEGER, wy INTEGER, x FLOAT, y FLOAT, z FLOAT,
                                   worldversion INTEGER, data BLOB, isDead BOOLEAN)
        CREATE TABLE networkPlayers (id INTEGER PRIMARY KEY NOT NULL, world TEXT, username TEXT, playerIndex INTEGER, name STRING,
                                     steamid STRING, x FLOAT, y FLOAT, z FLOAT, worldversion INTEGER, data BLOB, isDead BOOLEAN,
                                     splitUsername STRING)
        CREATE INDEX inpusername ON networkPlayers (username)

    A dedicated server uses `networkPlayers` (one row per account and player index; `world` is the server name, `name` the character's
    "forename surname", `steamid` empty without Steam, `splitUsername` the account name); `localPlayers` is for single-player and stays empty
    on a server (0 rows). One golden row: world `pzr_oracle`, username `simbot`, index 0, name `Sim Bot`, position (10776.5, 9764.5, 0), version
    251, isDead 0, data 3,780 bytes. When rows are written (on leaving and on periodic saves) and that a dead player keeps the row with isDead 1 are source only.
D5. **Player blob head** (verified on 3 of 3 rows): u8 serialise (1), u8 class id **1**, 5 x f32 (two display offsets, x, y, z), i32 direction, u8 has-mod-data (+ Lua
    table); then the character part:

    | Field | Type |
    |---|---|
    | has description | u8; if 1 the **survivor description** D6 |
    | visual | **human visual** D7 |
    | inventory | container record (item-records I1; the type string is `none` in the golden row, 7 groups) |
    | asleep | u8 |
    | forced wake-up time | f32 |

    After the sleep fields comes the **player tail** (D8 to D16), specified byte for byte below and decoded on all 10 golden player rows
    (`tools/save/playertail.py`). The earlier version of this file listed the tail as an unspecified blob; the order of the parts there was right.
D6. **Survivor description**: i32 id, string forename, string surname, string torso (clothing model name), i32 gender (1 female, 0 male), string profession (a registry
    name such as `base:unemployed`), i32 has-extra and, if non-zero, i32 count + that many strings; i32 boost count and per boost (string perk name, i32 level);
    string voice prefix, f32 voice pitch, i32 voice type. Source: 3 rows (the bot "Sim Bot", Male, `base:unemployed`, perk boosts Fitness 3 and Strength 3 in the
    golden row; voice prefix `VoiceMale`).
D7. **Human visual**: u8 flags1 (bit 4 hair colour, 2 beard colour, 8 skin colour, 16 beard model, 32 hair model, 64 skin texture name), then in order hair colour
    (3 x u8), beard colour, skin colour (each only if its bit is set), i8 body hair, i8 skin texture, i8 zombie rot stage, string skin texture name (bit 64),
    string beard model (bit 16), string hair model (bit 32), blood array, dirt array, holes array (each u8 count + i8 values; the count is the number of body
    parts, 18 in the golden rows), u8 body-visual count + that many item visuals (item-records I10), string non-attached hair, u8 flags2 (bit 4 natural hair
    colour, bit 2 natural beard colour) + the colours. Source: 3 rows (hair model `GrungeyBehindEars`, beard model `Full`).

### Player tail (D8 to D16)

After the inventory (D5), a player blob continues, in this order (all numbers big-endian; "b" is one byte; "str" is a string, E3):

D8. **Sleep and statistics.** b asleep, f32 forced wake-up time; then **24 f32 statistics** in this order: anger, boredom, discomfort, endurance, fatigue,
    fitness, food sickness, hunger, idleness, intoxication, morale, nicotine withdrawal, pain, panic, poison, sanity, sickness, stress, temperature,
    thirst, unhappiness, wetness, zombie fever, zombie infection (probe s7 set them to 0.01 times the position; temperature, hunger, thirst and the
    other live ones moved a little before the save). A fresh character has endurance 1, morale 1, sanity 1 and temperature 37, the rest 0.
D9. **Body damage.** 17 body parts in the order hand left, hand right, forearm left, forearm right, upper arm left, upper arm right, torso upper,
    torso lower, head, neck, groin, upper leg left, upper leg right, lower leg left, lower leg right, foot left, foot right. Each part:

    | Field | Type | Notes |
    |---|---|---|
    | cut, bitten, scratched, bandaged, bleeding, deep wounded, fake infected, infected | 8 x b | |
    | health | f32 | 100 when unhurt, 96.8 to 99.97 in the probe row |
    | bandage life | f32 | only if bandaged |
    | infected wound | b | |
    | wound infection level | f32 | only if infected wound |
    | cut time, bite time, scratch time, bleeding time, alcohol level, additional pain, deep wound time | 7 x f32 | |
    | glass, bandage xp pending | 2 x b | |
    | stitched | b | |
    | stitch time | f32 | |
    | stitch xp pending, splint xp pending | 2 x b | |
    | fracture time | f32 | |
    | splint | b | |
    | splint factor | f32 | only if splint |
    | bullet | b | |
    | burn time | f32 | |
    | needs burn wash | b | |
    | last burn wash time | f32 | |
    | splint item | str | `Base.Splint`; empty when none |
    | bandage type | str | `Base.Bandage`; empty when none |
    | cut time again, wetness, stiffness, comfrey factor, garlic factor, plantain factor | 6 x f32 | the cut time is written twice |

    After the 17 parts: f32 chance of a cold, b has a cold, f32 cold strength, i32 time to the next sneeze or cough (-1 for none), b reduce
    fake infection, then 6 f32 (health from food timer, pain reduction, cold reduction, infection time, infection mortality duration, cold damage stage);
    then b has thermoregulator and, if 1: 9 f32 (set point, metabolic rate, real metabolic rate, metabolic target, body heat delta, core heat delta, thermal damage,
    damage counter, thermal duration), i32 node count (17 in all rows) and per node an i32 body part index (0 to 16 in the order above) and 9 f32
    (core temperature, skin temperature, heat delta, primary delta, secondary delta, insulation, wind resistance, body wetness, clothing wetness).
    Source: 10 rows, all decode and re-encode identically; probe s7 set a bandage (part 0), a bite with bleeding (1), a scratch with glass (2), a deep wound
    with an infected wound (3), a splint (11) and a stitched bullet wound (14), each came back with the matching flags and optional fields.
D10. **Experience.** i32 trait count and that many str (`base:brave`, `base:keenhearing`); f32 total experience, i32 level, i32 last level; i32 count and that
    many (str perk, f32 experience) (a fresh bot has `Fitness` and `Strength` at 37,500 and 37,501); i32 count and that many (str perk, i32 level) (`Fitness` 5,
    `Strength` 5); i32 count and that many (str perk, f32 multiplier, i8 minimum level, i8 maximum level) (probe: Cooking 1.5, levels 0 to 5).
D11. **Hands.** i32 primary hand item index, i32 secondary (-1 for none): positions in the inventory's item list order. The player-only part (D14)
    repeats them as i16 indices into the saved item order.
D12. **Effects and counters.** b on fire; 8 f32 (depression effect, depression first take time, beta blocker effect and delta, pain-killer effect and delta,
    sleeping tablet effect and delta); i32 count and that many (str book full type, i32 pages read); f32 reduce-infection power; i32 count and that many
    str (known recipes: `Make Mildew Cure`, `Herbalist` in the probe); i32 last hour slept; f32 time since last smoke, f32 beard growth timer, f32 hair
    growth timer (-1 for none).
D13. **Cheat flags.** 15 bytes in this order: unlimited carry, build, health, mechanics, movables, farming, fishing, brush tool, fast move, timed actions
    instant, unlimited endurance, unlimited ammo, know all recipes, sneaking, death drags down; then i32 count of read literature and that many (str, i32 day);
    i32 count of read print media and that many str; i64 time of the last animal petting; i32 cheat count and that many u8 cheat ids. A dedicated server
    saves a bot's cheat flags and extra flags as 0 (probe s7 set them in the script; the server kept 0 because the access rights come from the
    account); the read-literature list, the cheat list, fitness maps and craft history were empty in every row (probe values did not reach the saved
    row, so their layouts here are from the reader: source only).
D14. **Player-only part.** f64 hours survived, i32 zombie kills, u8 worn count (at most 127) and that many (str body location, i16 index into the saved item order),
    i16 primary hand index, i16 secondary hand index, i32 survivor kills, nutrition (5 f32: calories, proteins, lipids, carbohydrates, weight), b all chat
    muted, str tag prefix, 3 f32 tag colour, str display name, b show tag, b faction pvp, b auto drink, u8 extra flags (bit 1 god mode, 2 ghost, 4 invisible,
    8 no clip, 16 show admin tag, 32 hears all), then the vehicle block (b in vehicle; if 1: f32 x, f32 y, u8 seat, b engine running), i32 count of mechanics items and
    that many (i64 item id, i64 time).
D15. **Fitness.** five lists, each an i32 count then entries: (str exercise, f32 stiffness increase), (str, i32 stiffness timer), (str, f32 regularity), str body
    parts to stiffen, (str, i64 execution timer). All five were empty in every row.
D16. **Closing fields.** i16 count and that many i16 registry ids of already-read books; i16 count and that many str known media line guids; u8 voice type;
    i32 craft history count and per entry i32 key length in characters, that many u16 UTF-16 code units (not an E3 string), i32 craft count, f64 last craft time.
    Craft history was empty in every row. Nothing follows: the blob ends here.
    Source for D11 to D16: the reader (class E read, order and types) and 10 golden rows in which every field decodes to the end of the blob; the values of
    nutrition, effects, recipes, books, media lines, tag, hands and worn items were set by probe s7 and came back (16 checks in `check_save.py`). The
    lists marked empty above have layouts that no oracle byte has exercised.

## Ranges and edge cases

- Player data of all other connected characters is written when they disconnect; players that never reconnect keep their row.
- Vehicles carrying animals contain animal records (`animals.md`; source only for the vehicle placement).
- The blob of a row is replaced whole on each save (the row id stays).

## Lua-visible API

`getPlayerByOnlineID`, `getPlayerByUserName`, `IsoPlayer:getDescriptor():getForename()`, `getSurname()`, `getVisual():getHairModel()`, `BaseVehicle:getScriptName`,
`getPartById`, `getKeyId`, `getRust`, `isEngineRunning`: names only; the format is what these read.

## Harness

`tests/oracle/save/check_save.py`: 44 of 44 vehicle rows and 3 of 3 player-head rows round-trip (the player tail is decoded since 2026-11-05, D8 to D16).
Open: the player tail's lists that stayed empty (read literature, fitness, craft history, mechanics items, cheats; D13 to D16), animal records of a trailer vehicle (hutch animals are in `animals.md`); a vehicle that is towed or carries a trailer
animal. Corpses are in `corpses.md`.
