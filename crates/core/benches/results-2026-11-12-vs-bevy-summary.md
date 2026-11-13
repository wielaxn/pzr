
### Tick overhead with empty systems, one thread: pz-entities serial fast path against bevy single-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 13 stages x 4 systems [serial] | 137 ns (136 ns to 137 ns) | 723 ns (714 ns to 725 ns) | 5.28 |
| real: 13 stages, 25 plugins, 500 systems [serial] | 1.13 us (1.13 us to 1.14 us) | 5.59 us (5.54 us to 5.68 us) | 4.95 |
| stress: 50 stages, 100 plugins, 2,000 systems [serial] | 4.42 us (4.40 us to 4.55 us) | 25.30 us (25.27 us to 28.07 us) | 5.72 |

### 500 function systems with Res, ResMut and Query parameters in 13 stages, one thread: pz-entities serial fast path against bevy single-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 500 function systems [serial] | 25.43 us (24.73 us to 25.88 us) | 10.71 us (10.67 us to 10.90 us) | 0.42 |

### One kind of parameter, 520 identical systems (13 stages of 40), one thread

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| no parameter | 735 ns (727 ns to 762 ns) | 4.73 us (4.67 us to 4.93 us) | 6.44 |
| Res<T> | 4.41 us (4.40 us to 4.45 us) | 5.69 us (5.69 us to 5.85 us) | 1.29 |
| ResMut<T> | 4.45 us (4.39 us to 4.57 us) | 5.99 us (5.94 us to 6.19 us) | 1.35 |
| Query<&C> and a count | 18.01 us (17.58 us to 18.32 us) | 6.84 us (6.82 us to 6.91 us) | 0.38 |
| Query<&mut C> and a count | 18.03 us (17.89 us to 18.21 us) | 7.00 us (6.82 us to 7.06 us) | 0.39 |

### Bare hecs for reference (no scheduler)

| case | p50 |
|---|---:|
| fresh query borrow each time (`world.query::<&C>()`) | 17.73 us (17.15 us to 18.15 us) |
| prepared query (`PreparedQuery`, matches cached) | 5.02 us (5.00 us to 5.05 us) |

### Independent systems with work, 13 stages, one thread: pz-entities serial fast path against bevy single-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 4 systems x empty per stage [serial] | 148 ns (146 ns to 148 ns) | 690 ns (688 ns to 711 ns) | 4.66 |
| 4 systems x 1 us per stage [serial] | 51.77 us (51.72 us to 52.35 us) | 52.62 us (51.65 us to 52.78 us) | 1.02 |
| 4 systems x 20 us per stage [serial] | 1.04 ms (1.03 ms to 1.04 ms) | 1.03 ms (1.03 ms to 1.04 ms) | 0.99 |
| 4 systems x 100 us per stage [serial] | 5.22 ms (5.05 ms to 5.23 ms) | 5.20 ms (5.14 ms to 5.23 ms) | 1.00 |
| 16 systems x empty per stage [serial] | 503 ns (497 ns to 512 ns) | 2.41 us (2.41 us to 2.43 us) | 4.79 |
| 16 systems x 1 us per stage [serial] | 205.59 us (200.52 us to 211.53 us) | 206.89 us (204.28 us to 210.15 us) | 1.01 |
| 16 systems x 20 us per stage [serial] | 4.12 ms (4.06 ms to 4.28 ms) | 4.14 ms (4.08 ms to 4.23 ms) | 1.00 |
| 16 systems x 100 us per stage [serial] | 20.33 ms (20.21 ms to 21.49 ms) | 20.67 ms (20.33 ms to 21.02 ms) | 1.02 |

### Real-shaped schedule (500 systems, conflicts, sets, handoffs) with work per system, one thread: pz-entities serial fast path against bevy single-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 1 us per system [serial] | 501.19 us (500.18 us to 503.78 us) | 502.03 us (501.88 us to 506.63 us) | 1.00 |
| 20 us per system [serial] | 10.03 ms (9.89 ms to 10.13 ms) | 10.05 ms (10.00 ms to 10.11 ms) | 1.00 |

### Chains of systems that run one after the other, one thread: pz-entities serial fast path against bevy single-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 1 chains of 11 systems, empty per system [serial] | 28 ns (27 ns to 28 ns) | 107 ns (107 ns to 111 ns) | 3.82 |
| 1 chains of 64 systems, empty per system [serial] | 147 ns (146 ns to 152 ns) | 581 ns (577 ns to 593 ns) | 3.95 |
| 8 chains of 4 systems, 20 us per system [serial] | 640.42 us (621.57 us to 646.44 us) | 641.13 us (621.99 us to 652.30 us) | 1.00 |

### Commands applied at the end of a stage, one thread: pz-entities serial fast path against bevy single-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 13 stages, 0 overwrites recorded in each [serial] | 235 ns (235 ns to 239 ns) | 348 ns (338 ns to 350 ns) | 1.48 |
| 13 stages, 10 overwrites recorded in each [serial] | 6.99 us (6.74 us to 7.09 us) | 2.56 us (2.55 us to 2.62 us) | 0.37 |
| 13 stages, 1000 overwrites recorded in each [serial] | 667.95 us (645.46 us to 683.99 us) | 211.71 us (210.44 us to 227.48 us) | 0.32 |
| 0 spawns in stage 0, 0 despawns in stage 1 [serial] | 37 ns (36 ns to 42 ns) | 47 ns (47 ns to 49 ns) | 1.27 |
| 10 spawns in stage 0, 10 despawns in stage 1 [serial] | 904 ns (903 ns to 912 ns) | 485 ns (477 ns to 512 ns) | 0.54 |
| 1000 spawns in stage 0, 1000 despawns in stage 1 [serial] | 87.45 us (86.38 us to 89.31 us) | 40.65 us (39.98 us to 43.17 us) | 0.46 |

### Building the schedule: startup, and adding one plugin to a built schedule

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| real: startup (build every plugin or system, plan every stage) | 639.37 us (625.07 us to 667.22 us) | 1.65 ms (1.61 ms to 1.71 ms) | 2.58 |
| real: add one plugin (about 20 systems) after the first build: pz recompiles its graphs and restitches; bevy rebuilds every schedule | 232.71 us (228.99 us to 339.36 us) ~ | 751.51 us (746.63 us to 1.11 ms) ~ | 3.23 |
| real: add one plugin after the first build: pz builds everything again (App::finish; the app has no other way) | 639.37 us (625.07 us to 667.22 us) | 751.51 us (746.63 us to 1.11 ms) ~ | 1.18 |
| stress: startup (build every plugin or system, plan every stage) | 3.47 ms (3.41 ms to 3.74 ms) | 6.95 ms (6.60 ms to 7.45 ms) | 2.00 |

### 80 systems that never run (a false run condition; pz: 20 plugins of 4 systems), one thread

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 13 stages x 4 systems, without them | 137 ns (136 ns to 141 ns) | 734 ns (721 ns to 751 ns) | 5.36 |
| 13 stages x 4 systems, with them | 258 ns (255 ns to 267 ns) | 1.35 us (1.33 us to 1.38 us) | 5.23 |
| cost of the 80 inactive systems (p50 with minus p50 without) | 119 ns (116 ns to 131 ns) | 620 ns (610 ns to 629 ns) | 5.21 |

### Tick overhead with empty systems, 1 worker threads: pz-entities pool and auto against bevy multi-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 13 stages x 4 systems [pz pool 1 thread] | 36.33 us (26.43 us to 39.31 us) ~ | 62.02 us (59.89 us to 64.71 us) | 1.71 |
| 13 stages x 4 systems [pz auto 1 thread] | 149 ns (145 ns to 152 ns) | 62.02 us (59.89 us to 64.71 us) | 416.24 |
| real: 13 stages, 25 plugins, 500 systems [pz pool 1 thread] | 232.88 us (219.71 us to 269.02 us) ~ | 261.20 us (250.93 us to 265.09 us) | 1.12 |
| real: 13 stages, 25 plugins, 500 systems [pz auto 1 thread] | 1.14 us (1.13 us to 1.17 us) | 261.20 us (250.93 us to 265.09 us) | 229.12 |
| stress: 50 stages, 100 plugins, 2,000 systems [pz pool 1 thread] | 682.03 us (670.55 us to 900.73 us) ~ | 963.79 us (957.07 us to 1.01 ms) | 1.41 |
| stress: 50 stages, 100 plugins, 2,000 systems [pz auto 1 thread] | 4.48 us (4.47 us to 4.66 us) | 963.79 us (957.07 us to 1.01 ms) | 215.13 |

### 500 function systems with Res, ResMut and Query parameters in 13 stages, 1 worker threads: pz-entities pool and auto against bevy multi-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 500 function systems [pz pool 1 thread] | 54.71 us (51.77 us to 55.88 us) | 333.47 us (331.70 us to 335.18 us) | 6.10 |
| 500 function systems [pz auto 1 thread] | 25.33 us (24.42 us to 25.50 us) | 333.47 us (331.70 us to 335.18 us) | 13.17 |

### Independent systems with work, 13 stages, 1 worker threads: pz-entities pool and auto against bevy multi-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 4 systems x empty per stage [pz pool 1 thread] | 35.04 us (24.27 us to 36.53 us) ~ | 59.13 us (50.99 us to 60.11 us) | 1.69 |
| 4 systems x empty per stage [pz auto 1 thread] | 162 ns (158 ns to 167 ns) | 59.13 us (50.99 us to 60.11 us) | 365.00 |
| 4 systems x 1 us per stage [pz pool 1 thread] | 70.58 us (69.45 us to 75.97 us) | 138.01 us (134.97 us to 140.62 us) | 1.96 |
| 4 systems x 1 us per stage [pz auto 1 thread] | 52.93 us (51.09 us to 53.18 us) | 138.01 us (134.97 us to 140.62 us) | 2.61 |
| 4 systems x 20 us per stage [pz pool 1 thread] | 849.16 us (802.73 us to 856.68 us) | 1.20 ms (1.18 ms to 1.21 ms) | 1.41 |
| 4 systems x 20 us per stage [pz auto 1 thread] | 837.31 us (821.54 us to 873.63 us) | 1.20 ms (1.18 ms to 1.21 ms) | 1.43 |
| 4 systems x 100 us per stage [pz pool 1 thread] | 4.01 ms (3.98 ms to 4.14 ms) | 5.51 ms (5.45 ms to 5.64 ms) | 1.37 |
| 4 systems x 100 us per stage [pz auto 1 thread] | 4.04 ms (3.91 ms to 4.06 ms) | 5.51 ms (5.45 ms to 5.64 ms) | 1.36 |
| 16 systems x empty per stage [pz pool 1 thread] | 65.23 us (50.93 us to 67.04 us) ~ | 106.79 us (104.92 us to 110.94 us) | 1.64 |
| 16 systems x empty per stage [pz auto 1 thread] | 527 ns (507 ns to 533 ns) | 106.79 us (104.92 us to 110.94 us) | 202.64 |
| 16 systems x 1 us per stage [pz pool 1 thread] | 243.83 us (231.82 us to 266.12 us) | 441.57 us (433.87 us to 443.37 us) | 1.81 |
| 16 systems x 1 us per stage [pz auto 1 thread] | 207.53 us (204.41 us to 214.20 us) | 441.57 us (433.87 us to 443.37 us) | 2.13 |
| 16 systems x 20 us per stage [pz pool 1 thread] | 4.08 ms (3.99 ms to 4.12 ms) | 4.98 ms (4.48 ms to 5.11 ms) | 1.22 |
| 16 systems x 20 us per stage [pz auto 1 thread] | 4.10 ms (3.97 ms to 4.10 ms) | 4.98 ms (4.48 ms to 5.11 ms) | 1.21 |
| 16 systems x 100 us per stage [pz pool 1 thread] | 20.26 ms (19.78 ms to 20.53 ms) | 22.07 ms (21.16 ms to 22.22 ms) | 1.09 |
| 16 systems x 100 us per stage [pz auto 1 thread] | 19.80 ms (19.39 ms to 20.46 ms) | 22.07 ms (21.16 ms to 22.22 ms) | 1.11 |

### Real-shaped schedule (500 systems, conflicts, sets, handoffs) with work per system, 1 worker threads: pz-entities pool and auto against bevy multi-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 1 us per system [pz pool 1 thread] | 664.73 us (643.37 us to 668.22 us) | 1.13 ms (1.10 ms to 1.13 ms) | 1.70 |
| 1 us per system [pz auto 1 thread] | 597.66 us (592.19 us to 607.02 us) | 1.13 ms (1.10 ms to 1.13 ms) | 1.89 |
| 20 us per system [pz pool 1 thread] | 8.73 ms (8.40 ms to 8.78 ms) | 11.56 ms (11.05 ms to 12.31 ms) | 1.32 |
| 20 us per system [pz auto 1 thread] | 8.65 ms (8.42 ms to 8.90 ms) | 11.56 ms (11.05 ms to 12.31 ms) | 1.34 |

### Chains of systems that run one after the other, 1 worker threads: pz-entities pool and auto against bevy multi-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 1 chains of 11 systems, empty per system [pz pool 1 thread] | 32 ns (31 ns to 32 ns) | 9.14 us (8.97 us to 9.19 us) | 285.62 |
| 1 chains of 11 systems, empty per system [pz auto 1 thread] | 30 ns (29 ns to 30 ns) | 9.14 us (8.97 us to 9.19 us) | 304.67 |
| 1 chains of 64 systems, empty per system [pz pool 1 thread] | 164 ns (160 ns to 167 ns) | 37.25 us (36.03 us to 37.71 us) | 227.13 |
| 1 chains of 64 systems, empty per system [pz auto 1 thread] | 152 ns (150 ns to 153 ns) | 37.25 us (36.03 us to 37.71 us) | 245.07 |
| 8 chains of 4 systems, 20 us per system [pz pool 1 thread] | 578.89 us (565.28 us to 597.49 us) | 765.96 us (679.17 us to 777.31 us) | 1.32 |
| 8 chains of 4 systems, 20 us per system [pz auto 1 thread] | 578.07 us (561.72 us to 599.45 us) | 765.96 us (679.17 us to 777.31 us) | 1.33 |

### Commands applied at the end of a stage, 1 worker threads: pz-entities pool and auto against bevy multi-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 13 stages, 0 overwrites recorded in each [pz pool 1 thread] | 251 ns (250 ns to 256 ns) | 59.72 us (51.28 us to 60.32 us) | 237.93 |
| 13 stages, 0 overwrites recorded in each [pz auto 1 thread] | 254 ns (250 ns to 257 ns) | 59.72 us (51.28 us to 60.32 us) | 235.12 |
| 13 stages, 10 overwrites recorded in each [pz pool 1 thread] | 6.92 us (6.90 us to 7.18 us) | 63.84 us (54.41 us to 65.49 us) | 9.23 |
| 13 stages, 10 overwrites recorded in each [pz auto 1 thread] | 6.94 us (6.88 us to 11.15 us) ~ | 63.84 us (54.41 us to 65.49 us) | 9.20 |
| 13 stages, 1000 overwrites recorded in each [pz pool 1 thread] | 679.47 us (664.07 us to 694.17 us) | 294.71 us (281.36 us to 304.58 us) | 0.43 |
| 13 stages, 1000 overwrites recorded in each [pz auto 1 thread] | 670.35 us (655.94 us to 674.12 us) | 294.71 us (281.36 us to 304.58 us) | 0.44 |
| 0 spawns in stage 0, 0 despawns in stage 1 [pz pool 1 thread] | 39 ns (38 ns to 41 ns) | 9.27 us (8.89 us to 10.48 us) | 237.69 |
| 0 spawns in stage 0, 0 despawns in stage 1 [pz auto 1 thread] | 39 ns (38 ns to 40 ns) | 9.27 us (8.89 us to 10.48 us) | 237.69 |
| 10 spawns in stage 0, 10 despawns in stage 1 [pz pool 1 thread] | 889 ns (888 ns to 922 ns) | 10.96 us (10.58 us to 11.43 us) | 12.33 |
| 10 spawns in stage 0, 10 despawns in stage 1 [pz auto 1 thread] | 891 ns (886 ns to 906 ns) | 10.96 us (10.58 us to 11.43 us) | 12.30 |
| 1000 spawns in stage 0, 1000 despawns in stage 1 [pz pool 1 thread] | 88.28 us (87.14 us to 94.02 us) | 59.45 us (55.36 us to 61.90 us) | 0.67 |
| 1000 spawns in stage 0, 1000 despawns in stage 1 [pz auto 1 thread] | 87.39 us (87.38 us to 95.08 us) | 59.45 us (55.36 us to 61.90 us) | 0.68 |

### Tick overhead with empty systems, 2 worker threads: pz-entities pool and auto against bevy multi-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 13 stages x 4 systems [pz pool 2 threads] | 34.74 us (29.62 us to 36.15 us) | 73.24 us (72.88 us to 79.36 us) | 2.11 |
| 13 stages x 4 systems [pz auto 2 threads] | 154 ns (154 ns to 280 ns) ~ | 73.24 us (72.88 us to 79.36 us) | 475.58 |
| real: 13 stages, 25 plugins, 500 systems [pz pool 2 threads] | 268.17 us (267.40 us to 291.93 us) | 223.12 us (218.39 us to 229.00 us) | 0.83 |
| real: 13 stages, 25 plugins, 500 systems [pz auto 2 threads] | 1.15 us (1.14 us to 2.01 us) ~ | 223.12 us (218.39 us to 229.00 us) | 194.02 |
| stress: 50 stages, 100 plugins, 2,000 systems [pz pool 2 threads] | 1.01 ms (874.82 us to 1.02 ms) | 837.51 us (835.04 us to 857.29 us) | 0.83 |
| stress: 50 stages, 100 plugins, 2,000 systems [pz auto 2 threads] | 4.58 us (4.56 us to 4.76 us) | 837.51 us (835.04 us to 857.29 us) | 182.86 |

### 500 function systems with Res, ResMut and Query parameters in 13 stages, 2 worker threads: pz-entities pool and auto against bevy multi-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 500 function systems [pz pool 2 threads] | 56.30 us (55.37 us to 61.92 us) | 345.26 us (299.10 us to 372.56 us) ~ | 6.13 |
| 500 function systems [pz auto 2 threads] | 24.89 us (24.55 us to 25.83 us) | 345.26 us (299.10 us to 372.56 us) ~ | 13.87 |

### Independent systems with work, 13 stages, 2 worker threads: pz-entities pool and auto against bevy multi-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 4 systems x empty per stage [pz pool 2 threads] | 33.15 us (28.91 us to 39.86 us) ~ | 77.82 us (76.83 us to 78.60 us) | 2.35 |
| 4 systems x empty per stage [pz auto 2 threads] | 158 ns (156 ns to 163 ns) | 77.82 us (76.83 us to 78.60 us) | 492.53 |
| 4 systems x 1 us per stage [pz pool 2 threads] | 51.19 us (47.68 us to 57.91 us) | 111.89 us (106.01 us to 117.74 us) | 2.19 |
| 4 systems x 1 us per stage [pz auto 2 threads] | 51.75 us (51.35 us to 53.63 us) | 111.89 us (106.01 us to 117.74 us) | 2.16 |
| 4 systems x 20 us per stage [pz pool 2 threads] | 622.44 us (579.16 us to 654.52 us) | 638.98 us (630.79 us to 645.92 us) | 1.03 |
| 4 systems x 20 us per stage [pz auto 2 threads] | 588.75 us (585.11 us to 610.80 us) | 638.98 us (630.79 us to 645.92 us) | 1.09 |
| 4 systems x 100 us per stage [pz pool 2 threads] | 2.76 ms (2.76 ms to 2.85 ms) | 2.84 ms (2.82 ms to 2.88 ms) | 1.03 |
| 4 systems x 100 us per stage [pz auto 2 threads] | 2.73 ms (2.69 ms to 2.76 ms) | 2.84 ms (2.82 ms to 2.88 ms) | 1.04 |
| 16 systems x empty per stage [pz pool 2 threads] | 85.45 us (80.54 us to 89.06 us) | 112.38 us (109.79 us to 113.72 us) | 1.32 |
| 16 systems x empty per stage [pz auto 2 threads] | 506 ns (506 ns to 1.08 us) ~ | 112.38 us (109.79 us to 113.72 us) | 222.09 |
| 16 systems x 1 us per stage [pz pool 2 threads] | 159.98 us (156.50 us to 180.27 us) | 237.66 us (230.14 us to 239.66 us) | 1.49 |
| 16 systems x 1 us per stage [pz auto 2 threads] | 206.80 us (206.09 us to 210.41 us) | 237.66 us (230.14 us to 239.66 us) | 1.15 |
| 16 systems x 20 us per stage [pz pool 2 threads] | 2.27 ms (2.20 ms to 2.28 ms) | 2.66 ms (2.54 ms to 2.67 ms) | 1.17 |
| 16 systems x 20 us per stage [pz auto 2 threads] | 2.26 ms (2.20 ms to 2.31 ms) | 2.66 ms (2.54 ms to 2.67 ms) | 1.18 |
| 16 systems x 100 us per stage [pz pool 2 threads] | 10.62 ms (10.62 ms to 10.80 ms) | 11.11 ms (11.03 ms to 11.13 ms) | 1.05 |
| 16 systems x 100 us per stage [pz auto 2 threads] | 10.67 ms (10.56 ms to 10.68 ms) | 11.11 ms (11.03 ms to 11.13 ms) | 1.04 |

### Real-shaped schedule (500 systems, conflicts, sets, handoffs) with work per system, 2 worker threads: pz-entities pool and auto against bevy multi-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 1 us per system [pz pool 2 threads] | 486.95 us (441.16 us to 506.81 us) | 525.44 us (515.47 us to 768.92 us) ~ | 1.08 |
| 1 us per system [pz auto 2 threads] | 523.16 us (511.68 us to 525.63 us) | 525.44 us (515.47 us to 768.92 us) ~ | 1.00 |
| 20 us per system [pz pool 2 threads] | 5.47 ms (5.46 ms to 5.80 ms) | 5.65 ms (5.63 ms to 5.88 ms) | 1.03 |
| 20 us per system [pz auto 2 threads] | 5.79 ms (5.60 ms to 5.87 ms) | 5.65 ms (5.63 ms to 5.88 ms) | 0.98 |

### Chains of systems that run one after the other, 2 worker threads: pz-entities pool and auto against bevy multi-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 1 chains of 11 systems, empty per system [pz pool 2 threads] | 32 ns (31 ns to 32 ns) | 11.23 us (10.62 us to 12.38 us) | 350.94 |
| 1 chains of 11 systems, empty per system [pz auto 2 threads] | 30 ns (29 ns to 31 ns) | 11.23 us (10.62 us to 12.38 us) | 374.33 |
| 1 chains of 64 systems, empty per system [pz pool 2 threads] | 166 ns (160 ns to 168 ns) | 44.87 us (43.46 us to 54.81 us) ~ | 270.30 |
| 1 chains of 64 systems, empty per system [pz auto 2 threads] | 148 ns (144 ns to 163 ns) | 44.87 us (43.46 us to 54.81 us) ~ | 303.18 |
| 8 chains of 4 systems, 20 us per system [pz pool 2 threads] | 334.22 us (326.99 us to 336.20 us) | 373.73 us (368.94 us to 386.78 us) | 1.12 |
| 8 chains of 4 systems, 20 us per system [pz auto 2 threads] | 334.63 us (331.29 us to 335.45 us) | 373.73 us (368.94 us to 386.78 us) | 1.12 |

### Commands applied at the end of a stage, 2 worker threads: pz-entities pool and auto against bevy multi-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 13 stages, 0 overwrites recorded in each [pz pool 2 threads] | 251 ns (250 ns to 261 ns) | 70.93 us (70.72 us to 75.24 us) | 282.59 |
| 13 stages, 0 overwrites recorded in each [pz auto 2 threads] | 256 ns (250 ns to 265 ns) | 70.93 us (70.72 us to 75.24 us) | 277.07 |
| 13 stages, 10 overwrites recorded in each [pz pool 2 threads] | 7.02 us (6.98 us to 7.04 us) | 80.34 us (77.55 us to 87.25 us) | 11.44 |
| 13 stages, 10 overwrites recorded in each [pz auto 2 threads] | 6.84 us (6.81 us to 7.16 us) | 80.34 us (77.55 us to 87.25 us) | 11.75 |
| 13 stages, 1000 overwrites recorded in each [pz pool 2 threads] | 665.67 us (648.09 us to 671.70 us) | 307.83 us (298.56 us to 319.55 us) | 0.46 |
| 13 stages, 1000 overwrites recorded in each [pz auto 2 threads] | 662.72 us (649.54 us to 680.13 us) | 307.83 us (298.56 us to 319.55 us) | 0.46 |
| 0 spawns in stage 0, 0 despawns in stage 1 [pz pool 2 threads] | 39 ns (38 ns to 40 ns) | 11.34 us (10.58 us to 13.04 us) ~ | 290.77 |
| 0 spawns in stage 0, 0 despawns in stage 1 [pz auto 2 threads] | 39 ns (39 ns to 40 ns) | 11.34 us (10.58 us to 13.04 us) ~ | 290.77 |
| 10 spawns in stage 0, 10 despawns in stage 1 [pz pool 2 threads] | 914 ns (893 ns to 947 ns) | 12.65 us (12.33 us to 12.68 us) | 13.84 |
| 10 spawns in stage 0, 10 despawns in stage 1 [pz auto 2 threads] | 895 ns (886 ns to 936 ns) | 12.65 us (12.33 us to 12.68 us) | 14.13 |
| 1000 spawns in stage 0, 1000 despawns in stage 1 [pz pool 2 threads] | 92.06 us (88.92 us to 92.89 us) | 62.58 us (60.91 us to 63.60 us) | 0.68 |
| 1000 spawns in stage 0, 1000 despawns in stage 1 [pz auto 2 threads] | 89.60 us (86.08 us to 90.55 us) | 62.58 us (60.91 us to 63.60 us) | 0.70 |

### Tick overhead with empty systems, 8 worker threads: pz-entities pool and auto against bevy multi-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 13 stages x 4 systems [pz pool 8 threads] | 53.51 us (48.58 us to 55.22 us) | 76.64 us (72.67 us to 79.49 us) | 1.43 |
| 13 stages x 4 systems [pz auto 8 threads] | 149 ns (149 ns to 151 ns) | 76.64 us (72.67 us to 79.49 us) | 514.36 |
| real: 13 stages, 25 plugins, 500 systems [pz pool 8 threads] | 379.65 us (313.11 us to 719.09 us) ~ | 259.58 us (254.84 us to 280.03 us) | 0.68 |
| real: 13 stages, 25 plugins, 500 systems [pz auto 8 threads] | 1.18 us (1.15 us to 1.19 us) | 259.58 us (254.84 us to 280.03 us) | 219.98 |
| stress: 50 stages, 100 plugins, 2,000 systems [pz pool 8 threads] | 1.31 ms (1.18 ms to 1.97 ms) ~ | 1.02 ms (992.71 us to 1.05 ms) | 0.78 |
| stress: 50 stages, 100 plugins, 2,000 systems [pz auto 8 threads] | 4.49 us (4.44 us to 4.74 us) | 1.02 ms (992.71 us to 1.05 ms) | 227.17 |

### 500 function systems with Res, ResMut and Query parameters in 13 stages, 8 worker threads: pz-entities pool and auto against bevy multi-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 500 function systems [pz pool 8 threads] | 76.61 us (61.26 us to 127.64 us) ~ | 465.38 us (442.10 us to 469.66 us) | 6.07 |
| 500 function systems [pz auto 8 threads] | 25.09 us (24.90 us to 25.98 us) | 465.38 us (442.10 us to 469.66 us) | 18.55 |

### Independent systems with work, 13 stages, 8 worker threads: pz-entities pool and auto against bevy multi-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 4 systems x empty per stage [pz pool 8 threads] | 42.63 us (37.93 us to 68.32 us) ~ | 70.30 us (64.83 us to 73.88 us) | 1.65 |
| 4 systems x empty per stage [pz auto 8 threads] | 157 ns (156 ns to 161 ns) | 70.30 us (64.83 us to 73.88 us) | 447.77 |
| 4 systems x 1 us per stage [pz pool 8 threads] | 64.12 us (54.78 us to 71.34 us) ~ | 138.40 us (126.10 us to 139.81 us) | 2.16 |
| 4 systems x 1 us per stage [pz auto 8 threads] | 51.66 us (50.63 us to 51.79 us) | 138.40 us (126.10 us to 139.81 us) | 2.68 |
| 4 systems x 20 us per stage [pz pool 8 threads] | 398.64 us (360.87 us to 539.86 us) ~ | 542.06 us (434.89 us to 549.86 us) ~ | 1.36 |
| 4 systems x 20 us per stage [pz auto 8 threads] | 376.83 us (364.31 us to 470.93 us) ~ | 542.06 us (434.89 us to 549.86 us) ~ | 1.44 |
| 4 systems x 100 us per stage [pz pool 8 threads] | 1.62 ms (1.46 ms to 1.65 ms) | 1.60 ms (1.59 ms to 1.67 ms) | 0.99 |
| 4 systems x 100 us per stage [pz auto 8 threads] | 1.66 ms (1.60 ms to 1.67 ms) | 1.60 ms (1.59 ms to 1.67 ms) | 0.96 |
| 16 systems x empty per stage [pz pool 8 threads] | 114.61 us (110.04 us to 258.34 us) ~ | 120.26 us (119.45 us to 121.29 us) | 1.05 |
| 16 systems x empty per stage [pz auto 8 threads] | 507 ns (495 ns to 520 ns) | 120.26 us (119.45 us to 121.29 us) | 237.20 |
| 16 systems x 1 us per stage [pz pool 8 threads] | 79.16 us (74.84 us to 81.32 us) | 208.46 us (206.26 us to 298.91 us) ~ | 2.63 |
| 16 systems x 1 us per stage [pz auto 8 threads] | 205.72 us (204.93 us to 209.61 us) | 208.46 us (206.26 us to 298.91 us) ~ | 1.01 |
| 16 systems x 20 us per stage [pz pool 8 threads] | 800.37 us (701.52 us to 834.44 us) | 1.01 ms (977.71 us to 1.01 ms) | 1.26 |
| 16 systems x 20 us per stage [pz auto 8 threads] | 722.25 us (705.54 us to 823.05 us) | 1.01 ms (977.71 us to 1.01 ms) | 1.40 |
| 16 systems x 100 us per stage [pz pool 8 threads] | 2.95 ms (2.85 ms to 3.02 ms) | 3.27 ms (3.27 ms to 3.35 ms) | 1.11 |
| 16 systems x 100 us per stage [pz auto 8 threads] | 3.03 ms (2.92 ms to 3.03 ms) | 3.27 ms (3.27 ms to 3.35 ms) | 1.08 |

### Real-shaped schedule (500 systems, conflicts, sets, handoffs) with work per system, 8 worker threads: pz-entities pool and auto against bevy multi-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 1 us per system [pz pool 8 threads] | 733.80 us (463.22 us to 752.48 us) ~ | 548.22 us (547.84 us to 633.65 us) | 0.75 |
| 1 us per system [pz auto 8 threads] | 524.65 us (503.07 us to 571.85 us) | 548.22 us (547.84 us to 633.65 us) | 1.04 |
| 20 us per system [pz pool 8 threads] | 3.89 ms (3.83 ms to 4.90 ms) ~ | 2.76 ms (2.69 ms to 2.92 ms) | 0.71 |
| 20 us per system [pz auto 8 threads] | 4.25 ms (4.09 ms to 4.56 ms) | 2.76 ms (2.69 ms to 2.92 ms) | 0.65 |

### Chains of systems that run one after the other, 8 worker threads: pz-entities pool and auto against bevy multi-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 1 chains of 11 systems, empty per system [pz pool 8 threads] | 32 ns (31 ns to 33 ns) | 15.17 us (14.52 us to 21.19 us) ~ | 474.06 |
| 1 chains of 11 systems, empty per system [pz auto 8 threads] | 29 ns (29 ns to 30 ns) | 15.17 us (14.52 us to 21.19 us) ~ | 523.10 |
| 1 chains of 64 systems, empty per system [pz pool 8 threads] | 163 ns (161 ns to 164 ns) | 66.14 us (64.92 us to 71.69 us) | 405.77 |
| 1 chains of 64 systems, empty per system [pz auto 8 threads] | 149 ns (148 ns to 158 ns) | 66.14 us (64.92 us to 71.69 us) | 443.89 |
| 8 chains of 4 systems, 20 us per system [pz pool 8 threads] | 102.40 us (100.89 us to 103.39 us) | 126.25 us (112.65 us to 133.86 us) | 1.23 |
| 8 chains of 4 systems, 20 us per system [pz auto 8 threads] | 104.47 us (93.60 us to 105.82 us) | 126.25 us (112.65 us to 133.86 us) | 1.21 |

### Commands applied at the end of a stage, 8 worker threads: pz-entities pool and auto against bevy multi-threaded executor

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 13 stages, 0 overwrites recorded in each [pz pool 8 threads] | 252 ns (250 ns to 257 ns) | 75.79 us (75.00 us to 75.95 us) | 300.75 |
| 13 stages, 0 overwrites recorded in each [pz auto 8 threads] | 256 ns (253 ns to 260 ns) | 75.79 us (75.00 us to 75.95 us) | 296.05 |
| 13 stages, 10 overwrites recorded in each [pz pool 8 threads] | 6.94 us (6.82 us to 7.17 us) | 79.98 us (78.63 us to 81.78 us) | 11.52 |
| 13 stages, 10 overwrites recorded in each [pz auto 8 threads] | 6.92 us (6.82 us to 7.15 us) | 79.98 us (78.63 us to 81.78 us) | 11.56 |
| 13 stages, 1000 overwrites recorded in each [pz pool 8 threads] | 667.13 us (661.33 us to 693.40 us) | 314.36 us (313.82 us to 461.44 us) ~ | 0.47 |
| 13 stages, 1000 overwrites recorded in each [pz auto 8 threads] | 663.95 us (648.60 us to 692.14 us) | 314.36 us (313.82 us to 461.44 us) ~ | 0.47 |
| 0 spawns in stage 0, 0 despawns in stage 1 [pz pool 8 threads] | 38 ns (38 ns to 39 ns) | 12.64 us (11.51 us to 31.32 us) ~ | 332.63 |
| 0 spawns in stage 0, 0 despawns in stage 1 [pz auto 8 threads] | 39 ns (38 ns to 40 ns) | 12.64 us (11.51 us to 31.32 us) ~ | 324.10 |
| 10 spawns in stage 0, 10 despawns in stage 1 [pz pool 8 threads] | 897 ns (894 ns to 902 ns) | 13.23 us (12.46 us to 14.82 us) | 14.75 |
| 10 spawns in stage 0, 10 despawns in stage 1 [pz auto 8 threads] | 903 ns (892 ns to 920 ns) | 13.23 us (12.46 us to 14.82 us) | 14.65 |
| 1000 spawns in stage 0, 1000 despawns in stage 1 [pz pool 8 threads] | 86.86 us (86.34 us to 87.61 us) | 67.50 us (61.42 us to 90.03 us) ~ | 0.78 |
| 1000 spawns in stage 0, 1000 despawns in stage 1 [pz auto 8 threads] | 87.33 us (85.75 us to 90.12 us) | 67.50 us (61.42 us to 90.03 us) ~ | 0.77 |
