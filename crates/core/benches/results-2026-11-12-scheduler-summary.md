
### Idle ticks: stages per tick x systems per stage (empty, independent systems)

| case | p50 |
|---|---:|
| serial: 1 stages x 0 systems | 10 ns (10 ns to 10 ns) |
| serial: 1 stages x 1 systems | 12 ns (12 ns to 13 ns) |
| serial: 1 stages x 4 systems | 18 ns (18 ns to 18 ns) |
| serial: 1 stages x 16 systems | 39 ns (38 ns to 40 ns) |
| serial: 13 stages x 0 systems | 21 ns (21 ns to 21 ns) |
| serial: 13 stages x 1 systems | 74 ns (74 ns to 75 ns) |
| serial: 13 stages x 4 systems | 147 ns (147 ns to 148 ns) |
| serial: 13 stages x 16 systems | 494 ns (494 ns to 495 ns) |
| serial: 24 stages x 0 systems | 31 ns (31 ns to 31 ns) |
| serial: 24 stages x 1 systems | 129 ns (129 ns to 129 ns) |
| serial: 24 stages x 4 systems | 264 ns (261 ns to 264 ns) |
| serial: 24 stages x 16 systems | 947 ns (928 ns to 964 ns) |
| serial: 50 stages x 0 systems | 58 ns (58 ns to 59 ns) |
| serial: 50 stages x 1 systems | 255 ns (253 ns to 259 ns) |
| serial: 50 stages x 4 systems | 618 ns (608 ns to 633 ns) |
| serial: 50 stages x 16 systems | 1.98 us (1.97 us to 1.99 us) |
| serial: 100 stages x 0 systems | 108 ns (105 ns to 109 ns) |
| serial: 100 stages x 1 systems | 541 ns (540 ns to 546 ns) |
| serial: 100 stages x 4 systems | 1.23 us (1.22 us to 1.23 us) |
| serial: 100 stages x 16 systems | 4.17 us (4.13 us to 4.18 us) |
| pool 8 threads: 1 stages x 0 systems | 10 ns (10 ns to 10 ns) |
| pool 8 threads: 1 stages x 1 systems | 13 ns (13 ns to 13 ns) |
| pool 8 threads: 1 stages x 4 systems | 3.06 us (2.58 us to 5.91 us) ~ |
| pool 8 threads: 1 stages x 16 systems | 8.48 us (7.76 us to 9.12 us) |
| pool 8 threads: 13 stages x 0 systems | 21 ns (20 ns to 21 ns) |
| pool 8 threads: 13 stages x 1 systems | 94 ns (93 ns to 96 ns) |
| pool 8 threads: 13 stages x 4 systems | 38.85 us (37.60 us to 55.41 us) ~ |
| pool 8 threads: 13 stages x 16 systems | 113.52 us (110.78 us to 124.05 us) |
| pool 8 threads: 24 stages x 0 systems | 31 ns (31 ns to 32 ns) |
| pool 8 threads: 24 stages x 1 systems | 164 ns (163 ns to 166 ns) |
| pool 8 threads: 24 stages x 4 systems | 75.90 us (68.46 us to 113.91 us) ~ |
| pool 8 threads: 24 stages x 16 systems | 214.90 us (201.71 us to 233.76 us) |
| pool 8 threads: 50 stages x 0 systems | 60 ns (58 ns to 64 ns) |
| pool 8 threads: 50 stages x 1 systems | 370 ns (365 ns to 373 ns) |
| pool 8 threads: 50 stages x 4 systems | 147.97 us (146.81 us to 159.83 us) |
| pool 8 threads: 50 stages x 16 systems | 597.24 us (427.50 us to 641.68 us) ~ |
| pool 8 threads: 100 stages x 0 systems | 107 ns (105 ns to 108 ns) |
| pool 8 threads: 100 stages x 1 systems | 791 ns (768 ns to 801 ns) |
| pool 8 threads: 100 stages x 4 systems | 295.09 us (287.30 us to 311.11 us) |
| pool 8 threads: 100 stages x 16 systems | 841.42 us (802.50 us to 848.97 us) |
| auto 8 threads: 1 stages x 0 systems | 10 ns (10 ns to 10 ns) |
| auto 8 threads: 1 stages x 1 systems | 14 ns (13 ns to 14 ns) |
| auto 8 threads: 1 stages x 4 systems | 19 ns (19 ns to 19 ns) |
| auto 8 threads: 1 stages x 16 systems | 40 ns (40 ns to 40 ns) |
| auto 8 threads: 13 stages x 0 systems | 21 ns (21 ns to 21 ns) |
| auto 8 threads: 13 stages x 1 systems | 85 ns (84 ns to 85 ns) |
| auto 8 threads: 13 stages x 4 systems | 159 ns (155 ns to 160 ns) |
| auto 8 threads: 13 stages x 16 systems | 499 ns (488 ns to 502 ns) |
| auto 8 threads: 24 stages x 0 systems | 31 ns (31 ns to 31 ns) |
| auto 8 threads: 24 stages x 1 systems | 147 ns (146 ns to 149 ns) |
| auto 8 threads: 24 stages x 4 systems | 287 ns (275 ns to 291 ns) |
| auto 8 threads: 24 stages x 16 systems | 993 ns (969 ns to 994 ns) |
| auto 8 threads: 50 stages x 0 systems | 59 ns (57 ns to 59 ns) |
| auto 8 threads: 50 stages x 1 systems | 276 ns (269 ns to 279 ns) |
| auto 8 threads: 50 stages x 4 systems | 655 ns (650 ns to 665 ns) |
| auto 8 threads: 50 stages x 16 systems | 2.03 us (2.03 us to 2.07 us) |
| auto 8 threads: 100 stages x 0 systems | 106 ns (105 ns to 106 ns) |
| auto 8 threads: 100 stages x 1 systems | 573 ns (569 ns to 580 ns) |
| auto 8 threads: 100 stages x 4 systems | 1.32 us (1.31 us to 1.34 us) |
| auto 8 threads: 100 stages x 16 systems | 4.09 us (4.08 us to 4.12 us) |

### Real-shaped and stress schedules, empty systems

| case | p50 |
|---|---:|
| 13 stages x 4 systems, serial | 137 ns (137 ns to 144 ns) |
| 13 stages x 4 systems, pool 2 threads | 35.40 us (32.79 us to 36.61 us) |
| 13 stages x 4 systems, pool 8 threads | 43.78 us (38.36 us to 50.37 us) ~ |
| 13 stages x 4 systems, auto 8 threads | 154 ns (148 ns to 154 ns) |
| 13 stages x 4 systems, waves on one thread | 119 ns (117 ns to 119 ns) |
| real: 13 stages, 25 plugins, 500 systems, serial | 1.11 us (1.10 us to 1.13 us) |
| real: 13 stages, 25 plugins, 500 systems, pool 2 threads | 277.42 us (270.61 us to 281.80 us) |
| real: 13 stages, 25 plugins, 500 systems, pool 8 threads | 309.77 us (296.70 us to 313.74 us) |
| real: 13 stages, 25 plugins, 500 systems, auto 8 threads | 1.14 us (1.14 us to 1.14 us) |
| real: 13 stages, 25 plugins, 500 systems, waves on one thread | 1.25 us (1.24 us to 1.27 us) |
| stress: 50 stages, 100 plugins, 2,000 systems, serial | 4.52 us (4.50 us to 4.55 us) |
| stress: 50 stages, 100 plugins, 2,000 systems, pool 2 threads | 889.51 us (846.25 us to 946.70 us) |
| stress: 50 stages, 100 plugins, 2,000 systems, pool 8 threads | 1.24 ms (1.07 ms to 2.07 ms) ~ |
| stress: 50 stages, 100 plugins, 2,000 systems, auto 8 threads | 4.53 us (4.53 us to 4.90 us) |
| stress: 50 stages, 100 plugins, 2,000 systems, waves on one thread | 5.81 us (5.74 us to 6.01 us) |

### Real-shaped schedule (500 systems) with work per system

| case | p50 |
|---|---:|
| 1 us per system, serial | 495.37 us (495.10 us to 498.66 us) |
| 1 us per system, pool 2 threads | 450.20 us (443.19 us to 474.46 us) |
| 1 us per system, pool 8 threads | 441.68 us (439.15 us to 465.07 us) |
| 1 us per system, auto 8 threads | 509.71 us (489.81 us to 510.60 us) |
| 20 us per system, serial | 9.96 ms (9.95 ms to 10.16 ms) |
| 20 us per system, pool 2 threads | 5.72 ms (5.41 ms to 5.76 ms) |
| 20 us per system, pool 8 threads | 4.13 ms (3.94 ms to 4.45 ms) |
| 20 us per system, auto 8 threads | 4.17 ms (4.07 ms to 4.59 ms) |

### Break-even: one stage of 4 independent systems, total serial work swept

| case | p50 |
|---|---:|
| 2 us of serial work in one stage, serial | 1.98 us (1.98 us to 2.00 us) |
| 5 us of serial work in one stage, serial | 5.03 us (5.02 us to 5.03 us) |
| 10 us of serial work in one stage, serial | 10.01 us (9.99 us to 10.03 us) |
| 20 us of serial work in one stage, serial | 19.83 us (19.80 us to 19.98 us) |
| 40 us of serial work in one stage, serial | 40.35 us (39.55 us to 40.46 us) |
| 80 us of serial work in one stage, serial | 79.23 us (79.15 us to 80.53 us) |
| 160 us of serial work in one stage, serial | 160.50 us (158.26 us to 161.94 us) |
| 320 us of serial work in one stage, serial | 317.64 us (316.73 us to 323.35 us) |
| 2 us of serial work in one stage, pool 2 threads | 2.80 us (2.67 us to 3.46 us) ~ |
| 5 us of serial work in one stage, pool 2 threads | 5.29 us (4.09 us to 10.05 us) ~ |
| 10 us of serial work in one stage, pool 2 threads | 7.96 us (7.96 us to 8.05 us) |
| 20 us of serial work in one stage, pool 2 threads | 13.52 us (13.20 us to 16.29 us) ~ |
| 40 us of serial work in one stage, pool 2 threads | 23.82 us (22.97 us to 27.64 us) |
| 80 us of serial work in one stage, pool 2 threads | 44.14 us (43.69 us to 45.28 us) |
| 160 us of serial work in one stage, pool 2 threads | 85.90 us (83.96 us to 88.35 us) |
| 320 us of serial work in one stage, pool 2 threads | 166.53 us (164.42 us to 170.02 us) |
| 2 us of serial work in one stage, pool 8 threads | 3.75 us (3.19 us to 4.24 us) ~ |
| 5 us of serial work in one stage, pool 8 threads | 5.45 us (4.67 us to 6.09 us) ~ |
| 10 us of serial work in one stage, pool 8 threads | 8.23 us (6.66 us to 8.30 us) |
| 20 us of serial work in one stage, pool 8 threads | 13.55 us (9.99 us to 15.25 us) ~ |
| 40 us of serial work in one stage, pool 8 threads | 18.70 us (18.39 us to 25.19 us) ~ |
| 80 us of serial work in one stage, pool 8 threads | 27.81 us (27.71 us to 38.72 us) ~ |
| 160 us of serial work in one stage, pool 8 threads | 52.94 us (48.94 us to 54.25 us) |
| 320 us of serial work in one stage, pool 8 threads | 96.06 us (94.93 us to 102.32 us) |
| 2 us of serial work in one stage, auto 8 threads | 2.00 us (1.98 us to 2.04 us) |
| 5 us of serial work in one stage, auto 8 threads | 5.02 us (4.94 us to 5.14 us) |
| 10 us of serial work in one stage, auto 8 threads | 9.96 us (9.89 us to 10.29 us) |
| 20 us of serial work in one stage, auto 8 threads | 19.98 us (19.76 us to 20.33 us) |
| 40 us of serial work in one stage, auto 8 threads | 23.25 us (20.31 us to 38.76 us) ~ |
| 80 us of serial work in one stage, auto 8 threads | 32.43 us (28.64 us to 37.37 us) ~ |
| 160 us of serial work in one stage, auto 8 threads | 50.11 us (49.33 us to 53.86 us) |
| 320 us of serial work in one stage, auto 8 threads | 98.48 us (95.48 us to 104.05 us) |

### Pool hot and cold (13 stages x 4 independent systems; cold = 16 ms sleep before each sample)

| case | p50 |
|---|---:|
| empty per system, serial, hot | 147 ns (146 ns to 148 ns) |
| empty per system, serial, cold | 1.26 us (1.23 us to 4.15 us) ~ |
| empty per system, pool 2 threads, hot | 36.21 us (30.75 us to 37.59 us) |
| empty per system, pool 2 threads, cold | 53.09 us (49.95 us to 56.23 us) |
| empty per system, pool 8 threads, hot | 41.69 us (40.79 us to 44.56 us) |
| empty per system, pool 8 threads, cold | 162.99 us (110.02 us to 257.87 us) ~ |
| 20 us per system, serial, hot | 1.04 ms (1.03 ms to 1.04 ms) |
| 20 us per system, serial, cold | 1.07 ms (1.05 ms to 1.26 ms) |
| 20 us per system, pool 2 threads, hot | 589.44 us (584.80 us to 594.31 us) |
| 20 us per system, pool 2 threads, cold | 665.88 us (627.17 us to 724.59 us) |
| 20 us per system, pool 8 threads, hot | 368.62 us (352.34 us to 466.98 us) ~ |
| 20 us per system, pool 8 threads, cold | 737.23 us (649.56 us to 752.36 us) |
| 100 us per system, serial, hot | 5.20 ms (5.11 ms to 5.21 ms) |
| 100 us per system, serial, cold | 5.27 ms (5.19 ms to 6.09 ms) |
| 100 us per system, pool 2 threads, hot | 2.70 ms (2.67 ms to 2.73 ms) |
| 100 us per system, pool 2 threads, cold | 2.76 ms (2.69 ms to 2.79 ms) |
| 100 us per system, pool 8 threads, hot | 1.49 ms (1.49 ms to 1.53 ms) |
| 100 us per system, pool 8 threads, cold | 1.91 ms (1.88 ms to 2.23 ms) |

### Planning: startup, stitch, one plugin's recompile, federated against the single planner

| case | p50 |
|---|---:|
| real: App::finish (build plugins, compile, stitch, fuse) | 664.00 us (661.13 us to 672.43 us) |
| real: compile every local graph | 54.22 us (54.13 us to 55.95 us) |
| real: stitch every stage (federated master) | 216.86 us (216.01 us to 224.77 us) |
| real: single planner, compile and plan every stage as one graph | 290.84 us (289.61 us to 301.37 us) |
| real: one plugin's recompile (its graphs in every stage) and restitch of every stage | 234.19 us (231.96 us to 241.12 us) |
| stress: App::finish (build plugins, compile, stitch, fuse) | 3.53 ms (3.41 ms to 3.53 ms) |
| stress: compile every local graph | 283.33 us (274.24 us to 291.03 us) |
| stress: stitch every stage (federated master) | 1.31 ms (1.28 ms to 1.32 ms) |
| stress: single planner, compile and plan every stage as one graph | 1.21 ms (1.18 ms to 1.22 ms) |
| stress: one plugin's recompile (its graphs in every stage) and restitch of every stage | 1.37 ms (1.37 ms to 1.38 ms) |
| 13 stages x 4 systems, no inactive plugin | 145 ns (136 ns to 145 ns) |
| same and 20 inactive plugins of 4 systems (run condition false) in stage 0 | 253 ns (252 ns to 262 ns) |

### Commands at stage boundaries (500 entities; serial fast path)

| case | p50 |
|---|---:|
| 13 stages, 0 overwrites recorded in each, applied at each boundary | 237 ns (233 ns to 238 ns) |
| 13 stages, 10 overwrites recorded in each, applied at each boundary | 6.87 us (6.67 us to 6.89 us) |
| 13 stages, 1000 overwrites recorded in each, applied at each boundary | 659.54 us (649.49 us to 667.43 us) |
| 0 spawns in stage 0, 0 despawns in stage 1 | 39 ns (37 ns to 40 ns) |
| 10 spawns in stage 0, 10 despawns in stage 1 | 876 ns (874 ns to 881 ns) |
| 1000 spawns in stage 0, 1000 despawns in stage 1 | 85.76 us (85.12 us to 86.12 us) |

### Chains of systems with handoffs: fused, split, serial, against one merged system

| case | p50 |
|---|---:|
| 1 systems x empty per system: merged into one system, serial | 11 ns (11 ns to 12 ns) |
| 1 systems x empty per system: chain, serial fast path | 12 ns (12 ns to 13 ns) |
| 1 systems x empty per system: merged into one system, pool 1 thread | 13 ns (13 ns to 13 ns) |
| 1 systems x empty per system: chain, pool 1 thread, fused into one task | 13 ns (13 ns to 13 ns) |
| 1 systems x empty per system: chain, pool 1 thread, every system its own task | 13 ns (13 ns to 13 ns) |
| 1 systems x empty per system: chain, pool 8 threads, fused | 13 ns (13 ns to 13 ns) |
| 4 systems x empty per system: merged into one system, serial | 13 ns (12 ns to 13 ns) |
| 4 systems x empty per system: chain, serial fast path | 18 ns (18 ns to 18 ns) |
| 4 systems x empty per system: merged into one system, pool 1 thread | 13 ns (13 ns to 13 ns) |
| 4 systems x empty per system: chain, pool 1 thread, fused into one task | 19 ns (19 ns to 20 ns) |
| 4 systems x empty per system: chain, pool 1 thread, every system its own task | 22 ns (21 ns to 22 ns) |
| 4 systems x empty per system: chain, pool 8 threads, fused | 20 ns (19 ns to 20 ns) |
| 16 systems x empty per system: merged into one system, serial | 14 ns (14 ns to 14 ns) |
| 16 systems x empty per system: chain, serial fast path | 39 ns (39 ns to 39 ns) |
| 16 systems x empty per system: merged into one system, pool 1 thread | 16 ns (16 ns to 16 ns) |
| 16 systems x empty per system: chain, pool 1 thread, fused into one task | 43 ns (42 ns to 43 ns) |
| 16 systems x empty per system: chain, pool 1 thread, every system its own task | 66 ns (65 ns to 67 ns) |
| 16 systems x empty per system: chain, pool 8 threads, fused | 43 ns (43 ns to 43 ns) |
| 64 systems x empty per system: merged into one system, serial | 23 ns (23 ns to 23 ns) |
| 64 systems x empty per system: chain, serial fast path | 176 ns (171 ns to 177 ns) |
| 64 systems x empty per system: merged into one system, pool 1 thread | 24 ns (24 ns to 24 ns) |
| 64 systems x empty per system: chain, pool 1 thread, fused into one task | 162 ns (159 ns to 166 ns) |
| 64 systems x empty per system: chain, pool 1 thread, every system its own task | 243 ns (239 ns to 246 ns) |
| 64 systems x empty per system: chain, pool 8 threads, fused | 160 ns (160 ns to 162 ns) |
| 1 systems x 1 us per system: merged into one system, serial | 1.01 us (991 ns to 1.03 us) |
| 1 systems x 1 us per system: chain, serial fast path | 1.00 us (991 ns to 1.03 us) |
| 1 systems x 1 us per system: merged into one system, pool 1 thread | 1.01 us (993 ns to 1.04 us) |
| 1 systems x 1 us per system: chain, pool 1 thread, fused into one task | 1.00 us (987 ns to 1.03 us) |
| 1 systems x 1 us per system: chain, pool 1 thread, every system its own task | 1.02 us (970 ns to 1.02 us) |
| 1 systems x 1 us per system: chain, pool 8 threads, fused | 1.00 us (973 ns to 1.02 us) |
| 4 systems x 1 us per system: merged into one system, serial | 3.94 us (3.94 us to 4.09 us) |
| 4 systems x 1 us per system: chain, serial fast path | 3.96 us (3.89 us to 4.08 us) |
| 4 systems x 1 us per system: merged into one system, pool 1 thread | 3.96 us (3.86 us to 4.10 us) |
| 4 systems x 1 us per system: chain, pool 1 thread, fused into one task | 4.06 us (3.88 us to 4.13 us) |
| 4 systems x 1 us per system: chain, pool 1 thread, every system its own task | 4.09 us (3.88 us to 4.10 us) |
| 4 systems x 1 us per system: chain, pool 8 threads, fused | 3.97 us (3.94 us to 4.03 us) |
| 16 systems x 1 us per system: merged into one system, serial | 15.78 us (15.75 us to 15.96 us) |
| 16 systems x 1 us per system: chain, serial fast path | 15.93 us (15.63 us to 16.15 us) |
| 16 systems x 1 us per system: merged into one system, pool 1 thread | 15.87 us (15.32 us to 16.63 us) |
| 16 systems x 1 us per system: chain, pool 1 thread, fused into one task | 16.03 us (15.41 us to 16.12 us) |
| 16 systems x 1 us per system: chain, pool 1 thread, every system its own task | 15.99 us (15.38 us to 16.32 us) |
| 16 systems x 1 us per system: chain, pool 8 threads, fused | 16.05 us (15.37 us to 16.20 us) |
| 64 systems x 1 us per system: merged into one system, serial | 62.85 us (61.06 us to 63.82 us) |
| 64 systems x 1 us per system: chain, serial fast path | 63.20 us (63.07 us to 65.23 us) |
| 64 systems x 1 us per system: merged into one system, pool 1 thread | 63.54 us (62.69 us to 64.72 us) |
| 64 systems x 1 us per system: chain, pool 1 thread, fused into one task | 64.32 us (62.98 us to 64.43 us) |
| 64 systems x 1 us per system: chain, pool 1 thread, every system its own task | 64.43 us (64.13 us to 64.85 us) |
| 64 systems x 1 us per system: chain, pool 8 threads, fused | 64.30 us (64.03 us to 64.79 us) |
| dead chain of 11 systems (first produces nothing, the rest skip), serial | 35 ns (33 ns to 36 ns) |
