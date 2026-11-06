#!/usr/bin/env python3
"""Same as tools/oracle/resource_guard.py (same slots, same memory rule) but polls for a free slot every 0.2 s instead of every 2 s, because a
back-to-back runner takes a slot again within a second of releasing it and a 2 s poller never sees it free. Limits are unchanged."""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools" / "oracle"))
import resource_guard as g
g.WAIT_POLL_S = 0.2
sys.exit(g.main())
