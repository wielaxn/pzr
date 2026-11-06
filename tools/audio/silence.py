#!/usr/bin/env python3
"""The silence guard for every launcher that starts our client (docs/design/audio.md, section 6, task A12).

Virtualising the display does not virtualise sound: a client started by a tool plays on the owner's speakers unless its
audio mode is silent. The client reads its mode from the environment variable PZR_AUDIO, which wins over every setting,
so a launcher that always exports PZR_AUDIO=nosound (real FMOD with no output device) or `off` can never reach a device.

    from silence import silent_client_env, require_silent_audio
    env = silent_client_env(os.environ)          # a copy with PZR_AUDIO=nosound unless it already says off or nosound
    require_silent_audio(env, "client_window")   # raises SilenceError right before the client starts if it does not

The stock game client has its own silencing (zero volumes, no route to the sound server, the pactl stream watch:
tools/protocol/capture.py); that stays. `cargo xtask check-silence` fails the build when a launcher file starts a client
without one of these.

Python 3.11+, standard library only.
"""
import sys

AUDIO_VARIABLE = "PZR_AUDIO"
# The modes that make no sound (the client also knows live, fallback and auto, which a launcher must never use).
SILENT_MODES = ("off", "nosound")
DEFAULT_SILENT_MODE = "nosound"


class SilenceError(RuntimeError):
    """A client start whose environment could reach a sound device."""


def audio_mode_of(env):
    """The PZR_AUDIO value of an environment, normalised, or None when it is missing."""
    value = env.get(AUDIO_VARIABLE)
    return None if value is None else value.strip().lower()


def require_silent_audio(env, launcher="a launcher"):
    """Raises SilenceError unless the environment sets PZR_AUDIO to a silent mode."""
    mode = audio_mode_of(env)
    if mode is None:
        raise SilenceError(f"{launcher}: refusing to start the client: {AUDIO_VARIABLE} is not set "
                           f"(export {AUDIO_VARIABLE}={DEFAULT_SILENT_MODE}; the owner's speakers must stay silent)")
    if mode not in SILENT_MODES:
        raise SilenceError(f"{launcher}: refusing to start the client: {AUDIO_VARIABLE}={mode!r} may make sound "
                           f"(allowed: {', '.join(SILENT_MODES)})")


def silent_client_env(env, mode=DEFAULT_SILENT_MODE):
    """A copy of the environment for a client start: a silent PZR_AUDIO that is already there stays, anything else is
    replaced by `mode`."""
    if mode not in SILENT_MODES:
        raise SilenceError(f"{mode!r} is not a silent audio mode")
    copy = dict(env)
    if audio_mode_of(copy) not in SILENT_MODES:
        copy[AUDIO_VARIABLE] = mode
    return copy


def main(argv):
    """`silence.py check`: exits 0 when this process's environment is a safe one to start the client from."""
    import os
    try:
        require_silent_audio(os.environ, "environment")
    except SilenceError as error:
        print(error, file=sys.stderr)
        return 1
    print(f"ok: {AUDIO_VARIABLE}={audio_mode_of(os.environ)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
