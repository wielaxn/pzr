"""Runner state: .local/parity-runner/new/state.json, written atomically.

{"version": 1, "harnesses": {name: {"last": {...}, "pass": {...} or absent}}}
"last" is the most recent run; "pass" is the recorded pass (key, parts, time) that stands until the key changes.
"""
import fcntl
import json
import os
import tempfile
from pathlib import Path

STATE_VERSION = 1


class StateStore:
    def __init__(self, directory):
        self.path = Path(directory) / "state.json"
        self.lock_path = Path(directory) / "state.lock"

    def load(self):
        """The stored state; an empty one when the file is missing, unreadable or of another version."""
        try:
            data = json.loads(self.path.read_text())
        except (OSError, json.JSONDecodeError):
            return self._empty()
        if not isinstance(data, dict) or data.get("version") != STATE_VERSION:
            return self._empty()
        return data

    @staticmethod
    def _empty():
        return {"version": STATE_VERSION, "harnesses": {}}

    def record(self, name, last, passed):
        """Stores the latest result of a harness; `passed` is the new pass record, or None to drop the old one."""
        self.path.parent.mkdir(parents=True, exist_ok=True)
        with open(self.lock_path, "w") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            state = self.load()
            entry = {"last": last}
            if passed is not None:
                entry["pass"] = passed
            state["harnesses"][name] = entry
            self._write_atomically(state)

    def _write_atomically(self, state):
        handle, temp_name = tempfile.mkstemp(dir=self.path.parent, prefix=".state-", suffix=".tmp")
        try:
            with os.fdopen(handle, "w") as out:
                json.dump(state, out, indent=1, sort_keys=True)
                out.write("\n")
                out.flush()
                os.fsync(out.fileno())
            os.replace(temp_name, self.path)
        except BaseException:
            Path(temp_name).unlink(missing_ok=True)
            raise
