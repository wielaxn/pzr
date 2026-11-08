"""Named resources that harnesses share (a UDP port, the stock server): harnesses that name one run one at a time.

A scenario lists them as `resources = ["net-session"]` in its [runner] table. The runner holds one lock per name while the
harness runs, whatever the number of jobs. Several names are taken in sorted order, so two harnesses never wait for each other.
"""
import threading
from contextlib import ExitStack, contextmanager


class ResourceLocks:
    def __init__(self):
        self._guard = threading.Lock()
        self._locks = {}

    def _lock(self, name):
        with self._guard:
            return self._locks.setdefault(name, threading.Lock())

    @contextmanager
    def held(self, names):
        """Holds the locks of `names` (sorted) for the length of the block; no names, no waiting."""
        with ExitStack() as stack:
            for name in sorted(set(names)):
                stack.enter_context(self._lock(name))
            yield
