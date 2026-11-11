#!/usr/bin/env python3
"""The calls the shim's self-test makes (tests/test_audio_trace.py): runs under LD_PRELOAD of the shim, in a silent environment.

Uses the C++ method names the client's bridge imports (found in the global scope, where the shim's stubs sit before the real libraries), asks for
the autodetected output on purpose (the shim must replace it with no-sound), loads two banks, starts an event, sets a parameter and a VCA volume.
Argument 1: the install folder. Exits 0 when every call answered success."""
import ctypes as C
import sys
from pathlib import Path

HEADER_VERSION = 0x00020300
OUTPUT_AUTODETECT = 0
BANKS = ("ZomboidSound.strings.bank", "ZomboidSound.bank")
EVENT = b"event:/Object/Door/Unlock"
VCA = b"vca:/Settings_Music"
V = C.c_void_p


def main():
    install = Path(sys.argv[1])
    C.CDLL(str(install / "natives" / "libfmod.so"), mode=C.RTLD_GLOBAL)
    C.CDLL(str(install / "natives" / "libfmodstudio.so"), mode=C.RTLD_GLOBAL)
    scope = C.CDLL(None)

    def function(name, *argtypes):
        fn = getattr(scope, name)
        fn.argtypes, fn.restype = list(argtypes), C.c_int
        return fn

    create = function("_ZN4FMOD6Studio6System6createEPPS1_j", C.POINTER(V), C.c_uint)
    core_of = function("_ZNK4FMOD6Studio6System13getCoreSystemEPPNS_6SystemE", V, C.POINTER(V))
    set_output = function("FMOD_System_SetOutput", V, C.c_int)
    initialize = function("_ZN4FMOD6Studio6System10initializeEijjPv", V, C.c_int, C.c_uint, C.c_uint, V)
    load_bank = function("_ZN4FMOD6Studio6System12loadBankFileEPKcjPPNS0_4BankE", V, C.c_char_p, C.c_uint, C.POINTER(V))
    get_event = function("_ZNK4FMOD6Studio6System8getEventEPKcPPNS0_16EventDescriptionE", V, C.c_char_p, C.POINTER(V))
    make_instance = function("_ZNK4FMOD6Studio16EventDescription14createInstanceEPPNS0_13EventInstanceE", V, C.POINTER(V))
    start = function("_ZN4FMOD6Studio13EventInstance5startEv", V)
    set_parameter = function("_ZN4FMOD6Studio13EventInstance18setParameterByNameEPKcfb", V, C.c_char_p, C.c_float, C.c_bool)
    release = function("_ZN4FMOD6Studio13EventInstance7releaseEv", V)
    update = function("_ZN4FMOD6Studio6System6updateEv", V)
    get_vca = function("_ZNK4FMOD6Studio6System6getVCAEPKcPPNS0_3VCAE", V, C.c_char_p, C.POINTER(V))
    set_vca = function("_ZN4FMOD6Studio3VCA9setVolumeEf", V, C.c_float)

    results = []
    studio, core, description, instance, vca = V(), V(), V(), V(), V()
    results.append(create(C.byref(studio), HEADER_VERSION))
    results.append(core_of(studio, C.byref(core)))
    results.append(set_output(core, OUTPUT_AUTODETECT))
    results.append(initialize(studio, 64, 0, 0, None))
    for bank in BANKS:
        handle = V()
        results.append(load_bank(studio, str(install / "media" / "sound" / "banks" / bank).encode(), 0, C.byref(handle)))
    results.append(get_event(studio, EVENT, C.byref(description)))
    results.append(make_instance(description, C.byref(instance)))
    results.append(set_parameter(instance, b"Occlusion", 0.5, False))
    results.append(start(instance))
    results.append(update(studio))
    results.append(release(instance))
    results.append(get_vca(studio, VCA, C.byref(vca)))
    results.append(set_vca(vca, 0.25))
    results.append(update(studio))
    print(results)
    return 0 if all(r in (0, 74) for r in results) else 1


if __name__ == "__main__":
    sys.exit(main())
