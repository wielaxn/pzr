# Extensions (ideas beyond the original)

Not scheduled. Each idea is its own crate (or crate group) behind a cargo feature, off in the parity baseline, so it
cannot change vanilla behaviour. Owner idea list, started 2026-11-03.

| Idea | What | Crate (proposed) | Notes |
|---|---|---|---|
| Server spectator client | A client window running inside or beside a dedicated server as a read-only spectator, experimental | `pz-ext-spectator` | Reuses the client renderer on the server's world state; must never write simulation state |
| Enhanced rendering | Visual upgrades over the parity baseline | `pz-render-enhanced` | See [enhanced-rendering](enhanced-rendering.md) |
| Desync reduction | Less multiplayer desync | `pz-ext-desync` | See [desync](desync.md) |
| Bug-fix switches | One switch per fixed original bug | features in the owning crates | See [parity policy](../design/parity-policy.md) |

Rules: an extension depends on baseline crates, never the other way; it adds no code to the baseline crates beyond
documented hook points; it ships with its own tests and is off by default.
