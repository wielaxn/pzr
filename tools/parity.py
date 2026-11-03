#!/usr/bin/env python3
"""Parity runner: runs the harnesses in tools/parity/, caches passes, selects harnesses by changed files.

    python3 tools/parity.py list [--changed-files FILE]
    python3 tools/parity.py status
    python3 tools/parity.py run [names...] [--all] [--failed] [--fresh] [--oracle] [--jobs N]

See docs/parity/runner.md. Python 3.11+, standard library only.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from parity_runner.cli import main  # noqa: E402

if __name__ == "__main__":
    sys.exit(main())
