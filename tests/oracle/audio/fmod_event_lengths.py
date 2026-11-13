#!/usr/bin/env python3
"""Own FMOD probe (no-sound non-real-time output): how long does each start of a one-shot UI event play, measured by the event's timeline position at the update
where it reaches the stopped state; N sequential starts per event."""
import ctypes as C, sys, json, tempfile, time, statistics
from pathlib import Path
ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / 'tools' / 'audio'))
import fmod_probe as P
REPO = P.REPO
install = REPO / '.local' / 'oracle-install'
scratch = Path(tempfile.mkdtemp(prefix='el_', dir=str(REPO / '.local' / 'scratch')))
P.silence_environment(scratch)
core, studio = P.load_libraries(install / 'natives', scratch)
P.declare_signatures(core, studio)
V = C.c_void_p
studio.FMOD_Studio_System_GetEvent.argtypes = [V, C.c_char_p, C.POINTER(V)]
studio.FMOD_Studio_EventDescription_CreateInstance.argtypes = [V, C.POINTER(V)]
studio.FMOD_Studio_EventInstance_Start.argtypes = [V]
studio.FMOD_Studio_EventInstance_Release.argtypes = [V]
studio.FMOD_Studio_EventInstance_GetPlaybackState.argtypes = [V, C.POINTER(C.c_int)]
studio.FMOD_Studio_EventInstance_GetTimelinePosition.argtypes = [V, C.POINTER(C.c_int)]
studio.FMOD_Studio_System_SetNumListeners.argtypes = [V, C.c_int]
header, probe = P.find_header_version(core); core.FMOD_System_Release(probe)
ss, cs = V(), V()
P.check(studio.FMOD_Studio_System_Create(C.byref(ss), C.c_uint(header)), 'create')
P.check(studio.FMOD_Studio_System_GetCoreSystem(ss, C.byref(cs)), 'core')
P.check(core.FMOD_System_SetOutput(cs, 4), 'output')
P.check(studio.FMOD_Studio_System_Initialize(ss, 1024, 0, 0, None), 'init')
for name in ('ZomboidSound.strings.bank', 'ZomboidMusic.bank', 'ZomboidSound.bank', 'ZomboidSoundMP.bank'):
    b = V(); P.check(studio.FMOD_Studio_System_LoadBankFile(ss, str(install / 'media/sound/banks' / name).encode(), 0, C.byref(b)), name)
studio.FMOD_Studio_System_SetNumListeners(ss, 1)
STATES = ['PLAYING', 'SUSTAINING', 'STOPPED', 'STARTING', 'STOPPING']
out = {}
n = int(sys.argv[1]) if len(sys.argv) > 1 else 60
for path in sys.argv[2:]:
    desc = V(); P.check(studio.FMOD_Studio_System_GetEvent(ss, path.encode(), C.byref(desc)), path)
    lengths = []
    for _ in range(n):
        inst = V(); P.check(studio.FMOD_Studio_EventDescription_CreateInstance(desc, C.byref(inst)), 'instance')
        studio.FMOD_Studio_EventInstance_Start(inst)
        last_pos, updates, state = 0, 0, 3
        while updates < 3000:
            studio.FMOD_Studio_System_Update(ss); updates += 1
            st = C.c_int(); studio.FMOD_Studio_EventInstance_GetPlaybackState(inst, C.byref(st)); state = st.value
            pos = C.c_int(); studio.FMOD_Studio_EventInstance_GetTimelinePosition(inst, C.byref(pos))
            if state == 2: break
            last_pos = pos.value
            time.sleep(0.0003)
        lengths.append({'last_position_ms': last_pos, 'updates': updates, 'state': STATES[state]})
        studio.FMOD_Studio_EventInstance_Release(inst)
    pos = sorted(x['last_position_ms'] for x in lengths)
    ups = sorted(x['updates'] for x in lengths)
    out[path] = {'n': n, 'position_ms_min': pos[0], 'median': pos[len(pos)//2], 'max': pos[-1], 'distinct_positions': len(set(pos)),
                 'updates_min': ups[0], 'updates_median': ups[len(ups)//2], 'updates_max': ups[-1], 'unfinished': sum(1 for x in lengths if x['state'] != 'STOPPED'),
                 'positions_sorted': pos}
print(json.dumps(out))
