#!/usr/bin/env python3
"""Own FMOD probe (no-sound non-real-time output): start event:/Music/Main with the menu's global parameters and log timeline markers, state and position per update."""
import ctypes as C, sys, json, time, tempfile
from pathlib import Path
ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / 'tools' / 'audio'))
import fmod_probe as P
REPO = P.REPO
install = REPO / '.local' / 'oracle-install'
scratch = Path(tempfile.mkdtemp(prefix='mm_', dir=str(REPO / '.local' / 'scratch')))
P.silence_environment(scratch)
core, studio = P.load_libraries(install / 'natives', scratch)
P.declare_signatures(core, studio)
V = C.c_void_p
studio.FMOD_Studio_System_GetEvent.argtypes = [V, C.c_char_p, C.POINTER(V)]
studio.FMOD_Studio_EventDescription_CreateInstance.argtypes = [V, C.POINTER(V)]
studio.FMOD_Studio_EventInstance_Start.argtypes = [V]
studio.FMOD_Studio_EventInstance_Stop.argtypes = [V, C.c_int]
studio.FMOD_Studio_EventInstance_GetPlaybackState.argtypes = [V, C.POINTER(C.c_int)]
studio.FMOD_Studio_EventInstance_GetTimelinePosition.argtypes = [V, C.POINTER(C.c_int)]
studio.FMOD_Studio_System_SetParameterByName.argtypes = [V, C.c_char_p, C.c_float, C.c_int]
studio.FMOD_Studio_System_FlushCommands.argtypes = [V]
header, probe = P.find_header_version(core)
core.FMOD_System_Release(probe)
ss, cs = V(), V()
P.check(studio.FMOD_Studio_System_Create(C.byref(ss), C.c_uint(header)), 'create')
P.check(studio.FMOD_Studio_System_GetCoreSystem(ss, C.byref(cs)), 'core')
mode = int(sys.argv[2]) if len(sys.argv) > 2 else 4          # 2 real time, 4 non-real-time
P.check(core.FMOD_System_SetOutput(cs, mode), 'output')
P.check(studio.FMOD_Studio_System_Initialize(ss, 1024, 0, 0, None), 'init')
for name in ('ZomboidSound.strings.bank', 'ZomboidMusic.bank', 'ZomboidSound.bank', 'ZomboidSoundMP.bank'):
    b = V(); P.check(studio.FMOD_Studio_System_LoadBankFile(ss, str(install / 'media/sound/banks' / name).encode(), 0, C.byref(b)), name)
studio.FMOD_Studio_System_SetNumListeners.argtypes = [V, C.c_int]
studio.FMOD_Studio_System_SetNumListeners(ss, 1)
state0 = int(sys.argv[3]) if len(sys.argv) > 3 else 0
for p in ('MusicActionStyle', 'MusicIntensity', 'MusicThreat', 'MusicToggleMute', 'MusicWakeState', 'MusicZombiesTargeting', 'MusicZombiesVisible'):
    studio.FMOD_Studio_System_SetParameterByName(ss, p.encode(), 0.0, 0)
studio.FMOD_Studio_System_SetParameterByName(ss, b'MusicState', float(state0), 0)
desc = V(); P.check(studio.FMOD_Studio_System_GetEvent(ss, b'event:/Music/Main', C.byref(desc)), 'event')
inst = V(); P.check(studio.FMOD_Studio_EventDescription_CreateInstance(desc, C.byref(inst)), 'instance')
events = []
class Marker(C.Structure):
    _fields_ = [('name', C.c_char_p), ('position', C.c_int)]
CB = C.CFUNCTYPE(C.c_int, C.c_uint, V, V)
state = {'pos': 0, 'upd': 0}
def cb(kind, ev, params):
    if kind == 0x800:
        m = C.cast(params, C.POINTER(Marker)).contents
        events.append({'kind': 'marker', 'name': m.name.decode(), 'marker_pos_ms': m.position, 'update': state['upd']})
    elif kind == 0x1000:
        pass
    else:
        events.append({'kind': hex(kind), 'update': state['upd'], 'pos': state['pos']})
    return 0
cbf = CB(cb)
studio.FMOD_Studio_EventInstance_SetCallback.argtypes = [V, CB, C.c_uint]
P.check(studio.FMOD_Studio_EventInstance_SetCallback(inst, cbf, 0x800 | 0x4 | 0x8 | 0x20), 'callback')
P.check(studio.FMOD_Studio_EventInstance_Start(inst), 'start')
limit_ms = int(float(sys.argv[1]) * 1000)
t0 = time.time()
states = []
last = None
while True:
    studio.FMOD_Studio_System_Update(ss)
    state['upd'] += 1
    st = C.c_int(); studio.FMOD_Studio_EventInstance_GetPlaybackState(inst, C.byref(st))
    pos = C.c_int(); studio.FMOD_Studio_EventInstance_GetTimelinePosition(inst, C.byref(pos))
    state['pos'] = pos.value
    if st.value != last:
        states.append({'update': state['upd'], 'state': st.value, 'pos': pos.value}); last = st.value
    if pos.value >= limit_ms or time.time() - t0 > 600: break
    time.sleep(0.0005 if mode == 4 else 0.016)
out = {'state_changes': states, 'events': events, 'updates': state['upd'], 'final_pos': state['pos'], 'wall_s': round(time.time() - t0, 1), 'mode': mode, 'music_state': state0}
print(json.dumps(out))
