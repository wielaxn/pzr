"""Packet codecs of the multiplayer research (one module per area). Importing this package imports every module in
the directory; a module that fails to import is reported on stderr and skipped, so one half-written area cannot break the others.
A module registers codecs with `from packets import codec, CODECS` exactly like packets_second.py."""
import importlib
import pkgutil
import sys

for _m in pkgutil.iter_modules(__path__):
    try:
        importlib.import_module(f"{__name__}.{_m.name}")
    except Exception as e:  # noqa: BLE001
        print(f"mp_codecs: {_m.name} not loaded: {e!r}", file=sys.stderr)
