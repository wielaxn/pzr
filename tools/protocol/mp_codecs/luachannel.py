"""Codecs of the Lua command channel and mod data sync (spec/protocol/lua-command-channel.md): 145 square mod data, 146 container owner
mod data, 147 global mod data, 148 global mod data request, 208 custom mod data request, 113 receive command (already in packets_second.py).
The commands themselves (198, 144) have codecs in packets.py. Importing registers the codecs in packets.CODECS."""
from __future__ import annotations

from packets import Reader, Writer, codec, read_lua_table, write_lua_table
from packets_second import read_container_ref, write_container_ref


@codec(145)
class SquareModData:
    """Square x i32, y i32, z i8, then the square's mod data as a world-save form table (E4.1)."""
    @staticmethod
    def decode(r): return {"x": r.i32(), "y": r.i32(), "z": r.i8(), "table": read_lua_table(r)}
    @staticmethod
    def encode(w, d): w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"]); write_lua_table(w, d["table"])


@codec(146)
class ContainerModData:
    """Container reference (items spec) then the mod data of the container's owner object as an E4.1 table."""
    @staticmethod
    def decode(r): return {"container": read_container_ref(r), "table": read_lua_table(r)}
    @staticmethod
    def encode(w, d): write_container_ref(w, d["container"]); write_lua_table(w, d["table"])


@codec(147)
class GlobalModData:
    """Tag string, has-table flag, and when set an E4.1 table."""
    @staticmethod
    def decode(r):
        d = {"tag": r.utf(), "has_table": r.flag()}
        if d["has_table"]:
            d["table"] = read_lua_table(r)
        return d

    @staticmethod
    def encode(w, d):
        w.utf(d["tag"]); w.flag(d["has_table"])
        if d["has_table"]:
            write_lua_table(w, d["table"])


@codec(148, "c2s")
class GlobalModDataRequest:
    @staticmethod
    def decode(r): return {"tag": r.utf()}
    @staticmethod
    def encode(w, d): w.utf(d["tag"])


@codec(208, "c2s")
class GetModData:
    @staticmethod
    def decode(r): return {}
    @staticmethod
    def encode(w, d): pass
