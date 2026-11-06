#!/usr/bin/env python3
"""Smoke test of the FMOD call subset a game client needs, in a no-output mode.

Our own tool. Exercises, through ctypes declarations written from FMOD's public API reference:
Studio start-up, bank load, event lookup by path, instance start with 3D attributes and a
parameter, a snapshot, bus and VCA volume, global parameters, a raw streamed file on a core
channel group, and an update loop. Output type is NOSOUND (2) or NOSOUND_NRT (4); nothing is
ever sent to a sound device. Results go to stdout as JSON.
"""
import argparse
import ctypes as C
import json
import sys
import tempfile
import time
from pathlib import Path

import fmod_probe as P

NOSOUND, NOSOUND_NRT = 2, 4
MODE_2D, MODE_LOOP_NORMAL, MODE_CREATESTREAM = 0x8, 0x2, 0x80
STATES = ["playing", "sustaining", "stopped", "starting", "stopping"]


class Vec(C.Structure):
    _fields_ = [("x", C.c_float), ("y", C.c_float), ("z", C.c_float)]


class Attr3D(C.Structure):
    _fields_ = [("position", Vec), ("velocity", Vec), ("forward", Vec), ("up", Vec)]


def pose(x, y, z):
    return Attr3D(Vec(x, y, z), Vec(0, 0, 0), Vec(0, 0, 1), Vec(0, 1, 0))


def declare(studio, core):
    V = C.c_void_p
    studio.FMOD_Studio_System_GetEvent.argtypes = [V, C.c_char_p, C.POINTER(V)]
    studio.FMOD_Studio_System_GetBus.argtypes = [V, C.c_char_p, C.POINTER(V)]
    studio.FMOD_Studio_System_GetVCA.argtypes = [V, C.c_char_p, C.POINTER(V)]
    studio.FMOD_Studio_System_SetNumListeners.argtypes = [V, C.c_int]
    studio.FMOD_Studio_System_SetListenerAttributes.argtypes = [V, C.c_int, C.POINTER(Attr3D), C.POINTER(Vec)]
    studio.FMOD_Studio_System_SetParameterByName.argtypes = [V, C.c_char_p, C.c_float, C.c_int]
    studio.FMOD_Studio_System_GetParameterByName.argtypes = [V, C.c_char_p, C.POINTER(C.c_float), C.POINTER(C.c_float)]
    studio.FMOD_Studio_EventDescription_CreateInstance.argtypes = [V, C.POINTER(V)]
    studio.FMOD_Studio_EventInstance_Start.argtypes = [V]
    studio.FMOD_Studio_EventInstance_Stop.argtypes = [V, C.c_int]
    studio.FMOD_Studio_EventInstance_Release.argtypes = [V]
    studio.FMOD_Studio_EventInstance_Set3DAttributes.argtypes = [V, C.POINTER(Attr3D)]
    studio.FMOD_Studio_EventInstance_SetParameterByName.argtypes = [V, C.c_char_p, C.c_float, C.c_int]
    studio.FMOD_Studio_EventInstance_GetPlaybackState.argtypes = [V, C.POINTER(C.c_int)]
    studio.FMOD_Studio_EventInstance_SetVolume.argtypes = [V, C.c_float]
    studio.FMOD_Studio_EventInstance_SetTimelinePosition.argtypes = [V, C.c_int]
    studio.FMOD_Studio_Bus_SetVolume.argtypes = [V, C.c_float]
    studio.FMOD_Studio_Bus_GetVolume.argtypes = [V, C.POINTER(C.c_float), C.POINTER(C.c_float)]
    studio.FMOD_Studio_VCA_SetVolume.argtypes = [V, C.c_float]
    studio.FMOD_Studio_VCA_GetVolume.argtypes = [V, C.POINTER(C.c_float), C.POINTER(C.c_float)]
    core.FMOD_System_CreateStream.argtypes = [V, C.c_char_p, C.c_uint, V, C.POINTER(V)]
    core.FMOD_System_PlaySound.argtypes = [V, V, V, C.c_int, C.POINTER(V)]
    core.FMOD_System_CreateChannelGroup.argtypes = [V, C.c_char_p, C.POINTER(V)]
    core.FMOD_System_GetOutput.argtypes = [V, C.POINTER(C.c_int)]
    core.FMOD_ChannelGroup_SetVolume.argtypes = [V, C.c_float]
    core.FMOD_ChannelGroup_GetVolume.argtypes = [V, C.POINTER(C.c_float)]
    core.FMOD_ChannelGroup_Stop.argtypes = [V]
    core.FMOD_Channel_IsPlaying.argtypes = [V, C.POINTER(C.c_int)]
    core.FMOD_Channel_SetVolume.argtypes = [V, C.c_float]
    core.FMOD_Sound_GetLength.argtypes = [V, C.POINTER(C.c_uint), C.c_uint]
    core.FMOD_Sound_Release.argtypes = [V]


def state_of(studio, instance):
    state = C.c_int()
    studio.FMOD_Studio_EventInstance_GetPlaybackState(instance, C.byref(state))
    return STATES[state.value] if 0 <= state.value < len(STATES) else state.value


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--install", default=str(P.REPO / ".local" / "oracle-install"))
    parser.add_argument("--output", choices=["nosound", "nosound_nrt"], default="nosound")
    parser.add_argument("--stream-file", default="media/music/theme2.ogg")
    args = parser.parse_args()
    install = Path(args.install)
    scratch = Path(tempfile.mkdtemp(prefix="fmod_smoke_", dir=str(P.REPO / ".local" / "scratch")))
    P.silence_environment(scratch)
    core, studio = P.load_libraries(install / "natives", scratch)
    P.declare_signatures(core, studio)
    declare(studio, core)
    result = {}

    t0 = time.perf_counter()
    header, probe = P.find_header_version(core)
    core.FMOD_System_Release(probe)
    studio_sys, core_sys = C.c_void_p(), C.c_void_p()
    P.check(studio.FMOD_Studio_System_Create(C.byref(studio_sys), C.c_uint(header)), "create")
    P.check(studio.FMOD_Studio_System_GetCoreSystem(studio_sys, C.byref(core_sys)), "core")
    P.check(core.FMOD_System_SetOutput(core_sys, NOSOUND if args.output == "nosound" else NOSOUND_NRT), "output")
    P.check(studio.FMOD_Studio_System_Initialize(studio_sys, 256, 0, 0, None), "init")
    out = C.c_int()
    core.FMOD_System_GetOutput(core_sys, C.byref(out))
    result["output_type_active"] = out.value
    result["init_ms"] = round((time.perf_counter() - t0) * 1000, 1)

    t1 = time.perf_counter()
    for name in ("ZomboidSound.strings.bank", "ZomboidSound.bank", "ZomboidSoundMP.bank", "ZomboidMusic.bank", "radio.bank"):
        bank = C.c_void_p()
        P.check(studio.FMOD_Studio_System_LoadBankFile(studio_sys, str(install / "media/sound/banks" / name).encode(), 0, C.byref(bank)), name)
    studio.FMOD_Studio_System_FlushCommands.argtypes = [C.c_void_p]
    studio.FMOD_Studio_System_FlushCommands(studio_sys)
    result["bank_load_ms"] = round((time.perf_counter() - t1) * 1000, 1)

    P.check(studio.FMOD_Studio_System_SetNumListeners(studio_sys, 1), "listeners")
    studio.FMOD_Studio_System_SetListenerAttributes(studio_sys, 0, C.byref(pose(0, 0, 0)), None)

    def lookup(path):
        desc = C.c_void_p()
        code = studio.FMOD_Studio_System_GetEvent(studio_sys, path.encode(), C.byref(desc))
        return code, desc

    steps = {}
    for label, path in (("ui_3d_oneshot", "event:/Object/Door/Unlock"), ("zombie_voice", "event:/Zombie/Voice/Idle"), ("weapon", "event:/Weapon/Firearm/DesertEagle/InsertAmmoStop")):
        code, desc = lookup(path)
        if code != 0:
            steps[label] = {"lookup_result": code}
            continue
        inst = C.c_void_p()
        P.check(studio.FMOD_Studio_EventDescription_CreateInstance(desc, C.byref(inst)), "instance")
        steps[label] = {
            "lookup_result": 0,
            "set3d": studio.FMOD_Studio_EventInstance_Set3DAttributes(inst, C.byref(pose(5, 0, 2))),
            "param_occlusion": studio.FMOD_Studio_EventInstance_SetParameterByName(inst, b"Occlusion", 0.5, 0),
            "start": studio.FMOD_Studio_EventInstance_Start(inst),
        }
        studio.FMOD_Studio_System_Update(studio_sys)
        steps[label]["state_after_update"] = state_of(studio, inst)
        studio.FMOD_Studio_EventInstance_Release(inst)
    result["events"] = steps

    snap_code, snap = lookup("snapshot:/InGame")
    if snap_code == 0:
        inst = C.c_void_p()
        studio.FMOD_Studio_EventDescription_CreateInstance(snap, C.byref(inst))
        result["snapshot_start"] = studio.FMOD_Studio_EventInstance_Start(inst)
        studio.FMOD_Studio_System_Update(studio_sys)
        result["snapshot_state"] = state_of(studio, inst)
        studio.FMOD_Studio_EventInstance_Stop(inst, 0)

    mix = {}
    vca, bus = C.c_void_p(), C.c_void_p()
    mix["vca_lookup"] = studio.FMOD_Studio_System_GetVCA(studio_sys, b"vca:/Settings_Music", C.byref(vca))
    mix["vca_set"] = studio.FMOD_Studio_VCA_SetVolume(vca, 0.25)
    studio.FMOD_Studio_System_Update(studio_sys)
    value, final = C.c_float(), C.c_float()
    mix["vca_get"] = studio.FMOD_Studio_VCA_GetVolume(vca, C.byref(value), C.byref(final))
    mix["vca_value"] = round(value.value, 3)
    mix["bus_lookup"] = studio.FMOD_Studio_System_GetBus(studio_sys, b"bus:/InGame", C.byref(bus))
    mix["bus_set"] = studio.FMOD_Studio_Bus_SetVolume(bus, 0.5)
    result["mix"] = mix

    glob = {}
    glob["set_RainIntensity"] = studio.FMOD_Studio_System_SetParameterByName(studio_sys, b"RainIntensity", 0.75, 0)
    studio.FMOD_Studio_System_Update(studio_sys)
    glob["get_RainIntensity"] = studio.FMOD_Studio_System_GetParameterByName(studio_sys, b"RainIntensity", C.byref(value), C.byref(final))
    glob["value"] = round(value.value, 3)
    result["global_parameter"] = glob

    raw = {}
    path = install / args.stream_file
    group, sound, channel = C.c_void_p(), C.c_void_p(), C.c_void_p()
    raw["group"] = core.FMOD_System_CreateChannelGroup(core_sys, b"smoke_music", C.byref(group))
    raw["stream_open"] = core.FMOD_System_CreateStream(core_sys, str(path).encode(), MODE_2D | MODE_LOOP_NORMAL | MODE_CREATESTREAM, None, C.byref(sound))
    if raw["stream_open"] == 0:
        length = C.c_uint()
        raw["length_ms"] = length.value if core.FMOD_Sound_GetLength(sound, C.byref(length), 1) == 0 else None
        raw["play"] = core.FMOD_System_PlaySound(core_sys, sound, group, 0, C.byref(channel))
        raw["group_volume"] = core.FMOD_ChannelGroup_SetVolume(group, 0.5)
        for _ in range(5):
            studio.FMOD_Studio_System_Update(studio_sys)
            time.sleep(0.02)
        playing = C.c_int()
        core.FMOD_Channel_IsPlaying(channel, C.byref(playing))
        raw["channel_playing"] = bool(playing.value)
        core.FMOD_ChannelGroup_Stop(group)
        core.FMOD_Sound_Release(sound)
    result["raw_stream"] = raw

    t2 = time.perf_counter()
    for _ in range(60):
        studio.FMOD_Studio_System_Update(studio_sys)
    result["update_avg_ms"] = round((time.perf_counter() - t2) * 1000 / 60, 3)
    studio.FMOD_Studio_System_Release(studio_sys)
    print(json.dumps(result, indent=1))


if __name__ == "__main__":
    sys.exit(main())
