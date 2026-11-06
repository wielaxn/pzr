#!/usr/bin/env python3
"""Headless FMOD probe: version, Studio banks, events, parameters, buses, VCAs.

Our own tool. It loads the user's installed FMOD libraries (never shipped) through ctypes
declarations written from FMOD's public API documentation, selects the NOSOUND output so no
audio device is opened and nothing can play, and writes counts and listings to a scratch
output directory (default .local/golden/audio/, gitignored).

Silence rules (docs/design/audio.md, docs/parity/oracle.md "Audio must be silenced"):
the process gets a private XDG_RUNTIME_DIR, an unreachable PULSE_SERVER and the NOSOUND
output. It never lists, opens or touches other applications' streams.
"""
import argparse
import ctypes as C
import json
import os
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]

OUTPUT_NOSOUND = 2  # FMOD_OUTPUTTYPE_NOSOUND (public docs, FMOD_OUTPUTTYPE)
INIT_NORMAL = 0
STUDIO_INIT_NORMAL = 0
LOAD_BANK_NORMAL = 0

PARAM_TYPES = [
    "game_controlled", "distance", "event_cone_angle", "event_orientation", "direction",
    "elevation", "listener_orientation", "speed", "speed_absolute", "distance_normalized",
]
PARAM_FLAGS = {1: "readonly", 2: "automatic", 4: "global", 8: "discrete", 16: "labeled"}


class Guid(C.Structure):
    _fields_ = [("d1", C.c_uint), ("d2", C.c_ushort), ("d3", C.c_ushort), ("d4", C.c_ubyte * 8)]

    def text(self):
        tail = bytes(self.d4)
        return "{%08x-%04x-%04x-%s-%s}" % (self.d1, self.d2, self.d3, tail[:2].hex(), tail[2:].hex())


class ParamId(C.Structure):
    _fields_ = [("data1", C.c_uint), ("data2", C.c_uint)]


class ParamDesc(C.Structure):
    _fields_ = [
        ("name", C.c_char_p), ("id", ParamId), ("minimum", C.c_float), ("maximum", C.c_float),
        ("default", C.c_float), ("type", C.c_int), ("flags", C.c_uint), ("guid", Guid),
    ]


def silence_environment(scratch: Path):
    runtime = scratch / "xdg-runtime"
    runtime.mkdir(parents=True, exist_ok=True)
    os.environ["XDG_RUNTIME_DIR"] = str(runtime)
    os.environ["PULSE_SERVER"] = "unix:" + str(runtime / "no-such-socket")
    os.environ["PULSE_SINK"] = "null"
    os.environ["HOME"] = str(scratch / "home")
    (scratch / "home").mkdir(exist_ok=True)


def load_libraries(natives: Path, scratch: Path):
    """Load libfmod then libfmodstudio; the studio library asks for the soname libfmod.so.14."""
    core = C.CDLL(str(natives / "libfmod.so"), mode=C.RTLD_GLOBAL)
    studio = C.CDLL(str(natives / "libfmodstudio.so"), mode=C.RTLD_GLOBAL)
    return core, studio


def check(result, what):
    if result != 0:
        raise RuntimeError("%s failed with FMOD result %d" % (what, result))


def find_header_version(core):
    """Try header versions until System_Create accepts one; returns (header, system pointer)."""
    for minor in range(0, 8):
        for patch in range(0, 40):
            header = 0x00020000 | (minor << 8) | patch
            system = C.c_void_p()
            if core.FMOD_System_Create(C.byref(system), C.c_uint(header)) == 0:
                return header, system
    raise RuntimeError("no header version accepted")


def decode_version(value):
    return "%x.%02x.%02x" % (value >> 16, (value >> 8) & 0xFF, value & 0xFF)


def cstr(buffer):
    return buffer.value.decode("utf-8", "replace")


def list_handles(getter, count_fn, owner, label):
    count = C.c_int()
    check(count_fn(owner, C.byref(count)), label + " count")
    items = (C.c_void_p * max(count.value, 1))()
    got = C.c_int()
    check(getter(owner, items, count.value, C.byref(got)), label + " list")
    return list(items)[: got.value]


def path_of(fn, handle):
    buf = C.create_string_buffer(512)
    got = C.c_int()
    if fn(handle, buf, 512, C.byref(got)) != 0:
        return None
    return cstr(buf)


def describe_parameter(desc: ParamDesc):
    flags = [name for bit, name in PARAM_FLAGS.items() if desc.flags & bit]
    kind = PARAM_TYPES[desc.type] if 0 <= desc.type < len(PARAM_TYPES) else str(desc.type)
    return {
        "name": desc.name.decode("utf-8", "replace"), "type": kind, "flags": flags,
        "min": desc.minimum, "max": desc.maximum, "default": desc.default,
    }


def probe_event(studio, event):
    out = {"path": path_of(studio.FMOD_Studio_EventDescription_GetPath, event)}
    flag = C.c_int()
    for key, fn in (
        ("is3d", studio.FMOD_Studio_EventDescription_Is3D),
        ("oneshot", studio.FMOD_Studio_EventDescription_IsOneshot),
        ("snapshot", studio.FMOD_Studio_EventDescription_IsSnapshot),
        ("stream", studio.FMOD_Studio_EventDescription_IsStream),
        ("sustain", studio.FMOD_Studio_EventDescription_HasSustainPoint),
    ):
        out[key] = bool(flag.value) if fn(event, C.byref(flag)) == 0 else None
    length = C.c_int()
    out["length_ms"] = length.value if studio.FMOD_Studio_EventDescription_GetLength(event, C.byref(length)) == 0 else None
    low, high = C.c_float(), C.c_float()
    if studio.FMOD_Studio_EventDescription_GetMinMaxDistance(event, C.byref(low), C.byref(high)) == 0:
        out["min_distance"], out["max_distance"] = low.value, high.value
    count = C.c_int()
    check(studio.FMOD_Studio_EventDescription_GetParameterDescriptionCount(event, C.byref(count)), "param count")
    params = []
    for index in range(count.value):
        desc = ParamDesc()
        check(studio.FMOD_Studio_EventDescription_GetParameterDescriptionByIndex(event, index, C.byref(desc)), "param")
        params.append(describe_parameter(desc))
    out["parameters"] = params
    return out


def probe_bank(studio, bank, with_events):
    name = path_of(studio.FMOD_Studio_Bank_GetPath, bank)
    info = {"path": name}
    count = C.c_int()
    for key, fn in (("events", studio.FMOD_Studio_Bank_GetEventCount), ("buses", studio.FMOD_Studio_Bank_GetBusCount),
        ("vcas", studio.FMOD_Studio_Bank_GetVCACount), ("strings", studio.FMOD_Studio_Bank_GetStringCount)):
        info[key] = count.value if fn(bank, C.byref(count)) == 0 else None
    if with_events:
        events = list_handles(studio.FMOD_Studio_Bank_GetEventList, studio.FMOD_Studio_Bank_GetEventCount, bank, "events")
        info["event_list"] = [probe_event(studio, e) for e in events]
        buses = list_handles(studio.FMOD_Studio_Bank_GetBusList, studio.FMOD_Studio_Bank_GetBusCount, bank, "buses")
        info["bus_paths"] = [path_of(studio.FMOD_Studio_Bus_GetPath, b) for b in buses]
        vcas = list_handles(studio.FMOD_Studio_Bank_GetVCAList, studio.FMOD_Studio_Bank_GetVCACount, bank, "vcas")
        info["vca_paths"] = [path_of(studio.FMOD_Studio_VCA_GetPath, v) for v in vcas]
    return info


def declare_signatures(core, studio):
    """Pointer-sized arguments everywhere; the ints we pass are given explicit ctypes types."""
    for lib in (core, studio):
        lib.restype = C.c_int
    core.FMOD_System_Create.argtypes = [C.POINTER(C.c_void_p), C.c_uint]
    core.FMOD_System_SetOutput.argtypes = [C.c_void_p, C.c_int]
    core.FMOD_System_GetVersion.argtypes = [C.c_void_p, C.POINTER(C.c_uint), C.POINTER(C.c_uint)]
    core.FMOD_System_Release.argtypes = [C.c_void_p]
    studio.FMOD_Studio_System_Create.argtypes = [C.POINTER(C.c_void_p), C.c_uint]
    studio.FMOD_Studio_System_GetCoreSystem.argtypes = [C.c_void_p, C.POINTER(C.c_void_p)]
    studio.FMOD_Studio_System_Initialize.argtypes = [C.c_void_p, C.c_int, C.c_uint, C.c_uint, C.c_void_p]
    studio.FMOD_Studio_System_LoadBankFile.argtypes = [C.c_void_p, C.c_char_p, C.c_uint, C.POINTER(C.c_void_p)]
    studio.FMOD_Studio_System_Update.argtypes = [C.c_void_p]
    studio.FMOD_Studio_System_Release.argtypes = [C.c_void_p]
    studio.FMOD_Studio_System_GetBankCount.argtypes = [C.c_void_p, C.POINTER(C.c_int)]
    studio.FMOD_Studio_System_GetBankList.argtypes = [C.c_void_p, C.POINTER(C.c_void_p), C.c_int, C.POINTER(C.c_int)]
    studio.FMOD_Studio_System_GetParameterDescriptionCount.argtypes = [C.c_void_p, C.POINTER(C.c_int)]
    studio.FMOD_Studio_System_GetParameterDescriptionList.argtypes = [C.c_void_p, C.POINTER(ParamDesc), C.c_int, C.POINTER(C.c_int)]
    studio.FMOD_Studio_Bank_GetPath.argtypes = [C.c_void_p, C.c_char_p, C.c_int, C.POINTER(C.c_int)]
    studio.FMOD_Studio_Bus_GetPath.argtypes = [C.c_void_p, C.c_char_p, C.c_int, C.POINTER(C.c_int)]
    studio.FMOD_Studio_VCA_GetPath.argtypes = [C.c_void_p, C.c_char_p, C.c_int, C.POINTER(C.c_int)]
    studio.FMOD_Studio_EventDescription_GetPath.argtypes = [C.c_void_p, C.c_char_p, C.c_int, C.POINTER(C.c_int)]
    studio.FMOD_Studio_EventDescription_GetParameterDescriptionByIndex.argtypes = [C.c_void_p, C.c_int, C.POINTER(ParamDesc)]
    studio.FMOD_Studio_EventDescription_GetMinMaxDistance.argtypes = [C.c_void_p, C.POINTER(C.c_float), C.POINTER(C.c_float)]
    studio.FMOD_Studio_EventDescription_GetLength.argtypes = [C.c_void_p, C.POINTER(C.c_int)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--install", default=str(REPO / ".local" / "oracle-install"))
    parser.add_argument("--out", default=str(REPO / ".local" / "golden" / "audio"))
    parser.add_argument("--with-events", action="store_true", help="list every event with its parameters")
    args = parser.parse_args()
    install = Path(args.install)
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)
    scratch = Path(tempfile.mkdtemp(prefix="fmod_probe_", dir=str(REPO / ".local" / "scratch")))
    silence_environment(scratch)

    core, studio = load_libraries(install / "natives", scratch)
    declare_signatures(core, studio)

    header, probe_system = find_header_version(core)
    version, build = C.c_uint(), C.c_uint()
    check(core.FMOD_System_GetVersion(probe_system, C.byref(version), C.byref(build)), "GetVersion")
    core.FMOD_System_Release(probe_system)
    report = {"header_accepted": hex(header), "core_version": decode_version(version.value), "core_version_raw": hex(version.value), "core_build": build.value}

    studio_sys = C.c_void_p()
    check(studio.FMOD_Studio_System_Create(C.byref(studio_sys), C.c_uint(header)), "Studio create")
    core_sys = C.c_void_p()
    check(studio.FMOD_Studio_System_GetCoreSystem(studio_sys, C.byref(core_sys)), "GetCoreSystem")
    check(core.FMOD_System_SetOutput(core_sys, OUTPUT_NOSOUND), "SetOutput NOSOUND")
    check(studio.FMOD_Studio_System_Initialize(studio_sys, 128, STUDIO_INIT_NORMAL, INIT_NORMAL, None), "Studio initialise")

    banks_dir = install / "media" / "sound" / "banks"
    order = ["ZomboidSound.strings.bank", "ZomboidSound.bank", "ZomboidSoundMP.bank", "ZomboidMusic.bank", "radio.bank"]
    load_status = {}
    for name in order:
        bank = C.c_void_p()
        result = studio.FMOD_Studio_System_LoadBankFile(studio_sys, str(banks_dir / name).encode(), LOAD_BANK_NORMAL, C.byref(bank))
        load_status[name] = result
    studio.FMOD_Studio_System_Update(studio_sys)
    report["bank_load_results"] = load_status

    banks = list_handles(studio.FMOD_Studio_System_GetBankList, studio.FMOD_Studio_System_GetBankCount, studio_sys, "banks")
    report["banks"] = [probe_bank(studio, b, args.with_events) for b in banks]
    count = C.c_int()
    check(studio.FMOD_Studio_System_GetParameterDescriptionCount(studio_sys, C.byref(count)), "global param count")
    descs = (ParamDesc * max(count.value, 1))()
    got = C.c_int()
    check(studio.FMOD_Studio_System_GetParameterDescriptionList(studio_sys, descs, count.value, C.byref(got)), "global params")
    report["global_parameters"] = [describe_parameter(d) for d in descs[: got.value]]

    studio.FMOD_Studio_System_Release(studio_sys)
    target = out_dir / ("fmod_probe_events.json" if args.with_events else "fmod_probe.json")
    target.write_text(json.dumps(report, indent=1))
    summary = {k: v for k, v in report.items() if k not in ("banks", "global_parameters")}
    summary["banks"] = [{k: v for k, v in b.items() if not k.endswith("_list") and not k.endswith("_paths")} for b in report["banks"]]
    summary["global_parameters"] = len(report["global_parameters"])
    print(json.dumps(summary, indent=1))
    print("wrote", target)


if __name__ == "__main__":
    sys.exit(main())
