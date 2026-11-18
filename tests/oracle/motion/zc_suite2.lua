-- ZC-RUN-3b and ZC-RUN-1b in one client session (the first suite lost its player to the sight batches; these two restore the body themselves).
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label zc_suite2 --script tests/oracle/motion/zc_suite2.lua --seconds 3000
Pz.suite = true
for _, name in ipairs({ "zc_run3b.lua", "zc_run1b.lua" }) do
    Pz.log({ ev = "suite_part", name = name })
    Pz.dofile(name)
    Pz.log({ ev = "suite_part_done", name = name })
end
Pz.done()
