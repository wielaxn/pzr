"""Codecs of the "world" area of the multiplayer research: time, weather, climate, options, sounds, fishing, radio, world map sharing
and the small debug packets (spec/protocol/sync-world.md).

Packets: 101 set multiplier, 103/104 pause, 107 sandbox options, 111 meta grid, 114 reload options, 118 world map player position,
119 world map (symbol sharing), 177 to 186 sound packets, 189/190 rain, 191 climate manager, 217 fish splash, 218 fishing data,
289 to 291 debug, 292 wave signal, 293 listens channel, 294 radio server data, 295 radio device state, 296 radio silence, 297 radio routing,
299 debug story. Importing registers the codecs in packets.CODECS. Each codec decodes into a plain dict and encodes it back to the same bytes.
"""
from __future__ import annotations

from packets import Reader, Writer, codec, Unsupported, _tail, _put_tail

CLIMATE_FLOATS = 13       # climate float values in the packet (desaturation ... humidity)
CLIMATE_COLORS = 2        # climate colour values (global light, new fog), 8 f32 each
CLIMATE_BOOLS = 1         # climate boolean values (is snow)


def _moving_ref(r: Reader) -> dict:
    d = {"kind": r.u8(), "id": r.i16()}
    if d["kind"] in (1, 6, 7):
        d["x"], d["y"], d["z"] = r.i32(), r.i32(), r.i8()
    return d


def _put_moving_ref(w: Writer, d: dict):
    w.u8(d["kind"]); w.i16(d["id"])
    if d["kind"] in (1, 6, 7):
        w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"])


# ------------------------------------------------------------------------------------------------ time and options

@codec(101, "s2c")
class SetMultiplier:
    @staticmethod
    def decode(r): return {"multiplier": r.f32()}
    @staticmethod
    def encode(w, d): w.f32(d["multiplier"])


@codec(103, "s2c")
@codec(104, "s2c")
class PauseNotice:
    @staticmethod
    def decode(r): return {}
    @staticmethod
    def encode(w, d): pass


@codec(107)
class SandboxOptions:
    """The sandbox option save: the bytes 'SAND', world version i32 (251), sandbox version i32 (6), count i32, count (name, value) string pairs, preset name string."""
    @staticmethod
    def decode(r):
        d = {"magic": r.raw(4), "world_version": r.i32(), "sandbox_version": r.i32()}
        d["options"] = [[r.utf(), r.utf()] for _ in range(r.i32())]
        d["preset"] = r.utf()
        return d

    @staticmethod
    def encode(w, d):
        w.raw(d["magic"]); w.i32(d["world_version"]); w.i32(d["sandbox_version"]); w.i32(len(d["options"]))
        for k, v in d["options"]:
            w.utf(k); w.utf(v)
        w.utf(d["preset"])


@codec(111, "s2c")
class MetaGrid:
    @staticmethod
    def decode(r): return {"cell_x": r.i16(), "cell_y": r.i16(), "room": r.i16(), "lights_active": r.flag()}
    @staticmethod
    def encode(w, d): w.i16(d["cell_x"]); w.i16(d["cell_y"]); w.i16(d["room"]); w.flag(d["lights_active"])


@codec(114, "s2c")
class ReloadOptions:
    @staticmethod
    def decode(r): return {"options": [[r.utf(), r.utf()] for _ in range(r.i32())]}
    @staticmethod
    def encode(w, d):
        w.i32(len(d["options"]))
        for k, v in d["options"]:
            w.utf(k); w.utf(v)


# ------------------------------------------------------------------------------------------------ world map

@codec(118, "c2s")
class WorldMapPositionRequest:
    """The ids of the remote players whose full data the client wants."""
    @staticmethod
    def decode(r): return {"ids": [r.i16() for _ in range(r.i16())]}
    @staticmethod
    def encode(w, d):
        w.i16(len(d["ids"]))
        for i in d["ids"]:
            w.i16(i)


@codec(118, "s2c")
class WorldMapPositions:
    """Full flag, count i16, then per player: id i16, change counter i16, and either (full) user name, forename, surname, access level strings,
    role power i32, x f32, y f32, invisible, disguised, sees-invisible flags, or (not full) x f32, y f32."""
    @staticmethod
    def decode(r):
        d = {"full": r.flag(), "players": []}
        for _ in range(r.i16()):
            p = {"id": r.i16(), "change": r.i16()}
            if d["full"]:
                p.update(username=r.utf(), forename=r.utf(), surname=r.utf(), access=r.utf(), power=r.i32(), x=r.f32(), y=r.f32(),
                         invisible=r.flag(), disguised=r.flag(), sees_invisible=r.flag())
            else:
                p.update(x=r.f32(), y=r.f32())
            d["players"].append(p)
        return d

    @staticmethod
    def encode(w, d):
        w.flag(d["full"]); w.i16(len(d["players"]))
        for p in d["players"]:
            w.i16(p["id"]); w.i16(p["change"])
            if d["full"]:
                for k in ("username", "forename", "surname", "access"):
                    w.utf(p[k])
                w.i32(p["power"]); w.f32(p["x"]); w.f32(p["y"])
                w.flag(p["invisible"]); w.flag(p["disguised"]); w.flag(p["sees_invisible"])
            else:
                w.f32(p["x"]); w.f32(p["y"])


def _fonts(r): return [r.utf() for _ in range(r.u8())]
def _put_fonts(w, f):
    w.u8(len(f))
    for s in f:
        w.utf(s)


def _net_info(r):
    d = {"id": r.i32(), "author": r.utf(), "flags": r.u8()}
    if d["flags"] & 8:
        d["players"] = [r.utf() for _ in range(r.u8())]
    return d


def _put_net_info(w, d):
    w.i32(d["id"]); w.utf(d["author"]); w.u8(d["flags"])
    if d["flags"] & 8:
        w.u8(len(d["players"]))
        for s in d["players"]:
            w.utf(s)


def _symbol(r, kind):
    d = {"x": r.f32(), "y": r.f32(), "anchor_x": r.f32(), "anchor_y": r.f32(), "scale": r.f32(), "rotation": r.f32(),
         "rgba": [r.u8(), r.u8(), r.u8(), r.u8()], "collide": r.flag(), "flags": r.u8()}
    if d["flags"] & 4:
        d["min_zoom"] = r.f32()
    if d["flags"] & 8:
        d["max_zoom"] = r.f32()
    if kind == 0:
        d["text"], d["translated"], d["font"] = r.utf(), r.flag(), r.u8()
    else:
        d["symbol"] = r.utf()
    return d


def _put_symbol(w, d, kind):
    for k in ("x", "y", "anchor_x", "anchor_y", "scale", "rotation"):
        w.f32(d[k])
    for c in d["rgba"]:
        w.u8(c)
    w.flag(d["collide"]); w.u8(d["flags"])
    if d["flags"] & 4:
        w.f32(d["min_zoom"])
    if d["flags"] & 8:
        w.f32(d["max_zoom"])
    if kind == 0:
        w.utf(d["text"]); w.flag(d["translated"]); w.u8(d["font"])
    else:
        w.utf(d["symbol"])


class _WorldMap:
    """Sub-kind u8: 1/2 markers (no data), 3 add symbol, 4 remove symbol, 5 modify symbol, 6 set private, 7 modify sharing.
    Kind 5 has no symbol type byte: the symbol is a text symbol when the font list is not empty, a texture symbol otherwise.
    Server to client, kind 5 carries the network info after the id; client to server it does not."""
    to_client = True

    @classmethod
    def decode(cls, r):
        d = {"sub": r.u8()}
        s = d["sub"]
        if s in (1, 2):
            return d
        if s == 3:
            d["fonts"] = _fonts(r); d["info"] = _net_info(r); d["type"] = r.u8(); d["symbol"] = _symbol(r, d["type"])
        elif s in (4, 6):
            d["id"] = r.i32()
        elif s == 5:
            d["fonts"] = _fonts(r); d["id"] = r.i32()
            if cls.to_client:
                d["info"] = _net_info(r)
            d["symbol"] = _symbol(r, 0 if d["fonts"] else 1)
        elif s == 7:
            d["id"] = r.i32(); d["info"] = _net_info(r)
        else:
            raise Unsupported("world map sub-kind")
        return d

    @classmethod
    def encode(cls, w, d):
        s = d["sub"]
        w.u8(s)
        if s in (1, 2):
            return
        if s == 3:
            _put_fonts(w, d["fonts"]); _put_net_info(w, d["info"]); w.u8(d["type"]); _put_symbol(w, d["symbol"], d["type"])
        elif s in (4, 6):
            w.i32(d["id"])
        elif s == 5:
            _put_fonts(w, d["fonts"]); w.i32(d["id"])
            if cls.to_client:
                _put_net_info(w, d["info"])
            _put_symbol(w, d["symbol"], 0 if d["fonts"] else 1)
        elif s == 7:
            w.i32(d["id"]); _put_net_info(w, d["info"])


@codec(119, "s2c")
class WorldMapToClient(_WorldMap):
    to_client = True


@codec(119, "c2s")
class WorldMapToServer(_WorldMap):
    to_client = False


# ------------------------------------------------------------------------------------------------ sounds

@codec(177)
class PlaySound:
    """Moving object reference, sound name, flags u8 (1 loop, 2 vocal, 4 bullet-hit surface, 8 melee-hit surface), and one enum byte when 4 or 8 is set."""
    @staticmethod
    def decode(r):
        d = {"object": _moving_ref(r), "name": r.utf(), "flags": r.u8()}
        if d["flags"] & 12:
            d["surface"] = r.u8()
        return d

    @staticmethod
    def encode(w, d):
        _put_moving_ref(w, d["object"]); w.utf(d["name"]); w.u8(d["flags"])
        if d["flags"] & 12:
            w.u8(d["surface"])


@codec(178)
class RangedWeaponSound:
    @staticmethod
    def decode(r):
        return {"name": r.utf(), "x": r.f32(), "y": r.f32(), "z": r.i8(), "player": r.i16(), "inside": r.f32(), "room_size": r.f32()}
    @staticmethod
    def encode(w, d):
        w.utf(d["name"]); w.f32(d["x"]); w.f32(d["y"]); w.i8(d["z"]); w.i16(d["player"]); w.f32(d["inside"]); w.f32(d["room_size"])


@codec(179)
class LoopedRangedWeaponSound:
    @staticmethod
    def decode(r):
        d = {"stop": r.flag(), "player": r.i16()}
        if d["stop"]:
            d["cancel_previous"] = r.flag()
        else:
            d.update(name=r.utf(), x=r.f32(), y=r.f32(), z=r.i8(), inside=r.f32(), room_size=r.f32())
        return d

    @staticmethod
    def encode(w, d):
        w.flag(d["stop"]); w.i16(d["player"])
        if d["stop"]:
            w.flag(d["cancel_previous"])
        else:
            w.utf(d["name"]); w.f32(d["x"]); w.f32(d["y"]); w.i8(d["z"]); w.f32(d["inside"]); w.f32(d["room_size"])


@codec(180)
class WorldSound:
    """A noise that attracts zombies: x, y, z, radius, volume (5 x i32), stress humans, zombie ignore distance f32, stress modifier f32,
    source is zombie, repeating, stress animals, stress zombies (flags), source character (id i16, kind u8: 0 unknown, 1 player, 2 zombie, 3 animal)."""
    @staticmethod
    def decode(r):
        return {"x": r.i32(), "y": r.i32(), "z": r.i32(), "radius": r.i32(), "volume": r.i32(), "stress_humans": r.flag(),
                "zombie_ignore_distance": r.f32(), "stress_mod": r.f32(), "source_is_zombie": r.flag(), "repeating": r.flag(),
                "stress_animals": r.flag(), "stress_zombies": r.flag(), "source_id": r.i16(), "source_kind": r.u8()}

    @staticmethod
    def encode(w, d):
        for k in ("x", "y", "z", "radius", "volume"):
            w.i32(d[k])
        w.flag(d["stress_humans"]); w.f32(d["zombie_ignore_distance"]); w.f32(d["stress_mod"])
        for k in ("source_is_zombie", "repeating", "stress_animals", "stress_zombies"):
            w.flag(d[k])
        w.i16(d["source_id"]); w.u8(d["source_kind"])


@codec(181, "s2c")
class AddAmbient:
    @staticmethod
    def decode(r): return {"name": r.utf(), "x": r.i32(), "y": r.i32(), "radius": r.i32(), "volume": r.f32()}
    @staticmethod
    def encode(w, d): w.utf(d["name"]); w.i32(d["x"]); w.i32(d["y"]); w.i32(d["radius"]); w.f32(d["volume"])


@codec(182, "s2c")
class ZombieSound:
    @staticmethod
    def decode(r): return {"zombie": r.i16(), "sound": r.u8()}
    @staticmethod
    def encode(w, d): w.i16(d["zombie"]); w.u8(d["sound"])


@codec(183)
class PlayWorldSound:
    @staticmethod
    def decode(r): return {"x": r.i32(), "y": r.i32(), "z": r.i8(), "name": r.utf(), "index": r.i32()}
    @staticmethod
    def encode(w, d): w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"]); w.utf(d["name"]); w.i32(d["index"])


@codec(184)
class StopSound:
    @staticmethod
    def decode(r): return {"trigger": r.flag(), "object": _moving_ref(r), "name": r.utf()}
    @staticmethod
    def encode(w, d): w.flag(d["trigger"]); _put_moving_ref(w, d["object"]); w.utf(d["name"])


@codec(185, "s2c")
class PlaySoundEveryPlayer:
    @staticmethod
    def decode(r): return {"name": r.utf(), "x": r.i32(), "y": r.i32(), "z": r.i32()}
    @staticmethod
    def encode(w, d): w.utf(d["name"]); w.i32(d["x"]); w.i32(d["y"]); w.i32(d["z"])


@codec(186, "c2s")
class StatisticsToggle:
    @staticmethod
    def decode(r): return {}
    @staticmethod
    def encode(w, d): pass


@codec(186, "s2c")
class StatisticsTables:
    """Three statistic tables in the table save form, kept as tail."""
    @staticmethod
    def decode(r):
        d = {}
        return d

    @staticmethod
    def encode(w, d): pass


# ------------------------------------------------------------------------------------------------ weather

@codec(189, "s2c")
class StartRain:
    @staticmethod
    def decode(r): return {"rand_min": r.i32(), "rand_max": r.i32(), "intensity": r.f32()}
    @staticmethod
    def encode(w, d): w.i32(d["rand_min"]); w.i32(d["rand_max"]); w.f32(d["intensity"])


@codec(190, "s2c")
class StopRain:
    @staticmethod
    def decode(r): return {}
    @staticmethod
    def encode(w, d): pass


def _weather_period(r):
    d = {"running": r.flag()}
    if d["running"]:
        d.update(thunder=r.flag(), tropical=r.flag(), blizzard=r.flag(), strength=r.f32(), duration=r.f64(), total=r.f32(), stage=r.f32())
    return d


def _put_weather_period(w, d):
    w.flag(d["running"])
    if d["running"]:
        w.flag(d["thunder"]); w.flag(d["tropical"]); w.flag(d["blizzard"]); w.f32(d["strength"]); w.f64(d["duration"]); w.f32(d["total"]); w.f32(d["stage"])


def _admin_vars(r):
    return {"floats": [[r.flag(), r.f32()] for _ in range(CLIMATE_FLOATS)],
            "colors": [[r.flag(), [r.f32() for _ in range(8)]] for _ in range(CLIMATE_COLORS)],
            "bools": [[r.flag(), r.flag()] for _ in range(CLIMATE_BOOLS)]}


def _put_admin_vars(w, d):
    for a, v in d["floats"]:
        w.flag(a); w.f32(v)
    for a, c in d["colors"]:
        w.flag(a)
        for v in c:
            w.f32(v)
    for a, v in d["bools"]:
        w.flag(a); w.flag(v)


@codec(191)
class ClimateManagerPacket:
    """Kind u8: 0 full state, 1 weather period, 2 thunder event, 3 nothing, 4 admin variables (server to client), 5 admin variable request
    (client to server, one byte), 6 admin variables set (client to server), 7 weather command (client to server)."""
    @staticmethod
    def decode(r):
        d = {"kind": r.u8()}
        k = d["kind"]
        if k == 0:
            d["floats"] = [r.f32() for _ in range(CLIMATE_FLOATS)]
            d["colors"] = [[r.f32() for _ in range(8)] for _ in range(CLIMATE_COLORS)]
            d["bools"] = [r.flag() for _ in range(CLIMATE_BOOLS)]
            d["air_mass"], d["air_mass_daily"], d["air_mass_temperature"] = r.f32(), r.f32(), r.f32()
            d["snow_fraction"], d["snow_strength"], d["wind_power"] = r.f32(), r.f32(), r.f32()
            d["day_do_fog"], d["day_fog_strength"], d["can_do_winter_sprites"] = r.flag(), r.f32(), r.flag()
            d["period"] = _weather_period(r)
        elif k == 1:
            d["period"] = _weather_period(r)
        elif k == 2:
            d.update(x=r.i32(), y=r.i32(), strike=r.flag(), lightning=r.flag(), rumble=r.flag())
        elif k == 3:
            pass
        elif k in (4, 6):
            d["vars"] = _admin_vars(r)
        elif k == 5:
            d["flag"] = r.u8()
        elif k == 7:
            d.update(stop=r.flag(), trigger=r.flag(), generate=r.flag(), duration=r.f32(), storm=r.flag(), tropical=r.flag(), blizzard=r.flag(),
                     strength=r.f32(), front=r.i32())
        else:
            raise Unsupported("climate kind")
        return d

    @staticmethod
    def encode(w, d):
        k = d["kind"]
        w.u8(k)
        if k == 0:
            for v in d["floats"]:
                w.f32(v)
            for c in d["colors"]:
                for v in c:
                    w.f32(v)
            for v in d["bools"]:
                w.flag(v)
            for key in ("air_mass", "air_mass_daily", "air_mass_temperature", "snow_fraction", "snow_strength", "wind_power"):
                w.f32(d[key])
            w.flag(d["day_do_fog"]); w.f32(d["day_fog_strength"]); w.flag(d["can_do_winter_sprites"])
            _put_weather_period(w, d["period"])
        elif k == 1:
            _put_weather_period(w, d["period"])
        elif k == 2:
            w.i32(d["x"]); w.i32(d["y"]); w.flag(d["strike"]); w.flag(d["lightning"]); w.flag(d["rumble"])
        elif k in (4, 6):
            _put_admin_vars(w, d["vars"])
        elif k == 5:
            w.u8(d["flag"])
        elif k == 7:
            w.flag(d["stop"]); w.flag(d["trigger"]); w.flag(d["generate"]); w.f32(d["duration"]); w.flag(d["storm"]); w.flag(d["tropical"])
            w.flag(d["blizzard"]); w.f32(d["strength"]); w.i32(d["front"])


# ------------------------------------------------------------------------------------------------ fishing

@codec(217)
class FishSplash:
    @staticmethod
    def decode(r): return {"x": r.i32(), "y": r.i32(), "dx": r.f32(), "dy": r.f32()}
    @staticmethod
    def encode(w, d): w.i32(d["x"]); w.i32(d["y"]); w.f32(d["dx"]); w.f32(d["dy"])


@codec(218, "c2s")
class FishingDataRequest:
    @staticmethod
    def decode(r): return {}
    @staticmethod
    def encode(w, d): pass


@codec(218, "s2c")
class FishingData:
    @staticmethod
    def decode(r):
        d = {"seed": r.i32(), "trash_seed": r.i32()}
        d["disabled_points"] = [r.i64() for _ in range(r.i32())]
        d["chum_points"] = [[r.i64(), r.i32()] for _ in range(r.i32())]
        return d

    @staticmethod
    def encode(w, d):
        w.i32(d["seed"]); w.i32(d["trash_seed"]); w.i32(len(d["disabled_points"]))
        for v in d["disabled_points"]:
            w.i64(v)
        w.i32(len(d["chum_points"]))
        for k, v in d["chum_points"]:
            w.i64(k); w.i32(v)


# ------------------------------------------------------------------------------------------------ debug

@codec(289)
class PopmanDebugCommand:
    @staticmethod
    def decode(r): return {"command": r.u8(), "cell_x": r.i16(), "cell_y": r.i16()}
    @staticmethod
    def encode(w, d): w.u8(d["command"]); w.i16(d["cell_x"]); w.i16(d["cell_y"])


@codec(290, "c2s")
class ServerDebugInfoRequest:
    """Kind u8 (1 request the loaded cells; 2 request the repopulation events), and for 1 the client's repopulation epoch i16."""
    @staticmethod
    def decode(r):
        d = {"kind": r.u8()}
        if d["kind"] == 1:
            d["epoch"] = r.i16()
        return d

    @staticmethod
    def encode(w, d):
        w.u8(d["kind"])
        if d["kind"] == 1:
            w.i16(d["epoch"])


@codec(290, "s2c")
class ServerDebugInfo:
    @staticmethod
    def decode(r):
        d = {"kind": r.u8()}
        if d["kind"] == 1:
            d["cells"] = [[r.i16(), r.i16(), r.i16(), r.i16(), r.f32()] for _ in range(r.i16())]
            d["areas"] = [[r.i16(), r.i16(), r.i16(), r.i16()] for _ in range(r.i16())]
        elif d["kind"] == 2:
            d["epoch"] = r.i16()
            d["events"] = [[r.i16(), r.i16(), r.f32()] for _ in range(r.i16())]
        return d

    @staticmethod
    def encode(w, d):
        w.u8(d["kind"])
        if d["kind"] == 1:
            w.i16(len(d["cells"]))
            for c in d["cells"]:
                w.i16(c[0]); w.i16(c[1]); w.i16(c[2]); w.i16(c[3]); w.f32(c[4])
            w.i16(len(d["areas"]))
            for a in d["areas"]:
                for v in a:
                    w.i16(v)
        elif d["kind"] == 2:
            w.i16(d["epoch"]); w.i16(len(d["events"]))
            for e in d["events"]:
                w.i16(e[0]); w.i16(e[1]); w.f32(e[2])


@codec(291, "c2s")
class ServerLos:
    @staticmethod
    def decode(r): return {"kind": r.u8(), "x": r.i32(), "y": r.i32(), "z": r.i32()}
    @staticmethod
    def encode(w, d): w.u8(d["kind"]); w.i32(d["x"]); w.i32(d["y"]); w.i32(d["z"])


@codec(299, "c2s")
class DebugStory:
    @staticmethod
    def decode(r): return {"x": r.f32(), "y": r.f32(), "z": r.f32(), "type": r.i32(), "name": r.utf()}
    @staticmethod
    def encode(w, d): w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"]); w.i32(d["type"]); w.utf(d["name"])


# ------------------------------------------------------------------------------------------------ radio

def _opt_str(r):
    return r.utf() if r.flag() else None


def _put_opt_str(w, v):
    w.flag(1 if v is not None else 0)
    if v is not None:
        w.utf(v)


@codec(292)
class WaveSignal:
    @staticmethod
    def decode(r):
        d = {"x": r.i32(), "y": r.i32(), "channel": r.i32()}
        d["message"], d["guid"], d["codes"] = _opt_str(r), _opt_str(r), _opt_str(r)
        d["r"], d["g"], d["b"] = r.f32(), r.f32(), r.f32()
        d["signal_strength"], d["is_tv"] = r.i32(), r.flag()
        return d

    @staticmethod
    def encode(w, d):
        w.i32(d["x"]); w.i32(d["y"]); w.i32(d["channel"])
        _put_opt_str(w, d["message"]); _put_opt_str(w, d["guid"]); _put_opt_str(w, d["codes"])
        w.f32(d["r"]); w.f32(d["g"]); w.f32(d["b"]); w.i32(d["signal_strength"]); w.flag(d["is_tv"])


@codec(293, "c2s")
class PlayerListensChannel:
    @staticmethod
    def decode(r): return {"channel": r.i32(), "listen": r.flag(), "is_tv": r.flag()}
    @staticmethod
    def encode(w, d): w.i32(d["channel"]); w.flag(d["listen"]); w.flag(d["is_tv"])


@codec(294, "c2s")
class RadioServerDataRequest:
    @staticmethod
    def decode(r): return {}
    @staticmethod
    def encode(w, d): pass


@codec(294, "s2c")
class RadioServerData:
    """Categories (name, then channels as frequency i32 and name), then the post-radio-silence flag."""
    @staticmethod
    def decode(r):
        d = {"categories": []}
        for _ in range(r.i32()):
            name = r.utf()
            d["categories"].append([name, [[r.i32(), r.utf()] for _ in range(r.i32())]])
        d["silence"] = r.flag()
        return d

    @staticmethod
    def encode(w, d):
        w.i32(len(d["categories"]))
        for name, chans in d["categories"]:
            w.utf(name); w.i32(len(chans))
            for f, n in chans:
                w.i32(f); w.utf(n)
        w.flag(d["silence"])


@codec(295)
class RadioDeviceDataState:
    """Device kind u8 (0 inventory radio, 1 world device, 2 vehicle part), the device address, a state kind i16 and its value.
    The inventory address is the player slot u8 from a client and the online id i16 from the server, then a hand u8 (1 primary, 2 secondary,
    0 other with the item id i32 following); the world address is x, y, z, object index (4 x i32); the vehicle address is vehicle id i16, part index i16."""
    to_client = None

    @classmethod
    def decode(cls, r, to_client=True):
        d = {"device": r.u8()}
        if d["device"] == 0:
            d["player"] = r.i16() if to_client else r.u8()
            d["hand"] = r.u8()
            if d["hand"] == 0:
                d["item"] = r.i32()
        elif d["device"] == 1:
            d["x"], d["y"], d["z"], d["index"] = r.i32(), r.i32(), r.i32(), r.i32()
        elif d["device"] == 2:
            d["vehicle"], d["part"] = r.i16(), r.i16()
        else:
            raise Unsupported("device kind")
        d["state"] = r.i16()
        s = d["state"]
        if s == 0:
            d["on"] = r.flag()
        elif s == 1:
            d["channel"] = r.i32()
        elif s == 2:
            d["has_battery"], d["power"] = r.flag(), r.f32()
        elif s in (3, 4):
            d["value"] = r.f32()
        elif s == 5:
            d["presets"] = [[r.utf(), r.i32()] for _ in range(r.i32())]
        elif s == 6:
            d["headphones"] = r.i32()
        elif s in (7, 8):
            d["media_index"] = r.i16()
            d["has_item"] = r.flag()
            if d["has_item"]:
                d["media_item"] = r.utf()
        elif s == 10:
            d["media_index"], d["line"] = r.i16(), r.i32()
        elif s == 9:
            pass
        else:
            raise Unsupported("device state")
        return d

    @classmethod
    def encode(cls, w, d, to_client=True):
        w.u8(d["device"])
        if d["device"] == 0:
            (w.i16 if to_client else w.u8)(d["player"])
            w.u8(d["hand"])
            if d["hand"] == 0:
                w.i32(d["item"])
        elif d["device"] == 1:
            w.i32(d["x"]); w.i32(d["y"]); w.i32(d["z"]); w.i32(d["index"])
        else:
            w.i16(d["vehicle"]); w.i16(d["part"])
        w.i16(d["state"])
        s = d["state"]
        if s == 0:
            w.flag(d["on"])
        elif s == 1:
            w.i32(d["channel"])
        elif s == 2:
            w.flag(d["has_battery"]); w.f32(d["power"])
        elif s in (3, 4):
            w.f32(d["value"])
        elif s == 5:
            w.i32(len(d["presets"]))
            for n, f in d["presets"]:
                w.utf(n); w.i32(f)
        elif s == 6:
            w.i32(d["headphones"])
        elif s in (7, 8):
            w.i16(d["media_index"]); w.flag(d["has_item"])
            if d["has_item"]:
                w.utf(d["media_item"])
        elif s == 10:
            w.i16(d["media_index"]); w.i32(d["line"])


@codec(295, "s2c")
class RadioDeviceStateToClient:
    @staticmethod
    def decode(r): return RadioDeviceDataState.decode(r, True)
    @staticmethod
    def encode(w, d): RadioDeviceDataState.encode(w, d, True)


@codec(295, "c2s")
class RadioDeviceStateToServer:
    @staticmethod
    def decode(r): return RadioDeviceDataState.decode(r, False)
    @staticmethod
    def encode(w, d): RadioDeviceDataState.encode(w, d, False)


@codec(296, "s2c")
class RadioPostSilence:
    @staticmethod
    def decode(r): return {"silence": r.flag()}
    @staticmethod
    def encode(w, d): w.flag(d["silence"])


@codec(297, "c2s")
class SyncRadioDataFromClient:
    """Can-hear-all flag, byte count i32 (4 x the number of radios), then per radio: frequency, distance, x, y (4 x i32)."""
    @staticmethod
    def decode(r):
        d = {"hear_all": r.flag(), "size": r.i32()}
        d["radios"] = [[r.i32(), r.i32(), r.i32(), r.i32()] for _ in range(d["size"] // 4)]
        return d

    @staticmethod
    def encode(w, d):
        w.flag(d["hear_all"]); w.i32(d["size"])
        for rad in d["radios"]:
            for v in rad:
                w.i32(v)


@codec(297, "s2c")
class SyncRadioDataRelay:
    @staticmethod
    def decode(r):
        d = {"player": r.i16(), "hear_all": r.flag(), "size": r.i32()}
        d["radios"] = [[r.i32(), r.i32(), r.i32(), r.i32()] for _ in range(d["size"] // 4)]
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.flag(d["hear_all"]); w.i32(d["size"])
        for rad in d["radios"]:
            for v in rad:
                w.i32(v)
