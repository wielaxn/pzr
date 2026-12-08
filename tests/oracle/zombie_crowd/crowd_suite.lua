-- ZOMBIE-CROWD, the survivable session (about 40 minutes): the blocks of crowd_runs.lua one after the other, then the end.
-- Run: python3 tests/oracle/zombie_crowd/crowd_run.py suite NAME   (crowd_run.py writes this wrapper with the session's settings)
Pz.zc = { blocks = { "sep", "att", "keys", "trip", "hurt" } }
Pz.dofile("crowd_runs.lua")
Pz.done()
