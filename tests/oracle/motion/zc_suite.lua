-- The catalogue runs ZC-RUN-2, ZC-RUN-3 and ZC-RUN-1b in one client session (one start, one wait for the client lock): each script is run in turn inside this one; their tags do not overlap.
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label zc_suite --script tests/oracle/motion/zc_suite.lua --seconds 6500
Pz.suite = true
for _, name in ipairs({ "zc_run2a.lua", "zc_run2.lua", "zc_run3.lua", "zc_run1b.lua" }) do
    Pz.log({ ev = "suite_part", name = name })
    Pz.dofile(name)
    Pz.log({ ev = "suite_part_done", name = name })
end
Pz.done()
