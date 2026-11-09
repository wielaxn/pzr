# Plan: reducing multiplayer desync (far future)

Status: idea only. Not scheduled, not started, and not a commitment. This is very late work, to be considered
only after the engine reaches parity and multiplayer works with vanilla clients. If the project never gets
there, this never happens.

## Background

The original's multiplayer is known to desync often: the state different players see (and the server holds)
drifts apart, for many kinds of state. The owner wants this addressed eventually. This plan records the intent
so that early design does not make it harder.

## Why it is not part of the parity work

- Parity means matching the original's behaviour, and desync is part of that behaviour today. The parity
  harnesses must not be tuned to hide or fix it.
- Vanilla clients must keep working ([native subsystems](../design/native-subsystems.md#networking-compatibility)).
  A fix cannot change the wire format or the replication contract that vanilla clients rely on.
- Fixing it before parity exists would make parity results ambiguous: a difference might be a fix or a bug.

## What we do not know yet

Do not assume causes. The causes are not measured. They could lie in how authority is split between clients
and the server, in the transport, in the order or timing of updates, in the original's frame-rate dependent
logic, or elsewhere. The first job of this plan, when it starts, is to find out.

## Leads from measurements (2026-11-03; hypotheses, not causes)

The rate measurement (`docs/design/time-and-determinism.md`, "Measured rates") found that the original runs two loops:
the dedicated server's world at 10 per second, and each client at its own frame rate (60 by default, one update per
rendered frame, up to about 2,000 uncapped), with a frame-time multiplier. Possible contributions to desync, each to be
tested, none shown yet: clients stepping the player and zombies at different rates from each other and from the server;
the server leaving zombie movement to clients (to measure); lost server updates not being caught up; a smoothed
multiplier that loses game time on a single stall. Test by running several stock clients at different frame caps against
one server and measuring how far their views drift. Our fixed per-mode tick rates make our own side deterministic, but
vanilla clients joining our server keep their own frame-rate behaviour.

## Prerequisites

1. The engine matches the pinned build to the parity bar in [workflow](../parity/workflow.md).
2. Multiplayer works with vanilla clients, with protocol harnesses passing.
3. A way to detect desync reliably. Candidates: periodic state hashes compared between server and each client
   in a test rig, and recorded sessions replayed with divergence checks.
4. A corpus of real desync cases from the original, recorded as oracle sessions, so fixes are measured against
   real behaviour and not against guesses.

## Approach (draft)

1. **Measure.** Build the detection tooling. Run the original under load and record where and how often state
   diverges, by kind of state.
2. **Classify.** Group the divergences by cause, using spec writers for any rule that needs source reading.
3. **Fix inside the contract.** Prefer server-side changes that vanilla clients accept without modification:
   better reconciliation, corrective updates the protocol already allows, tighter ordering on the server, and
   removing server-side nondeterminism that we introduced or can remove.
4. **Optional extension.** If some desyncs cannot be fixed without protocol changes, add an opt-in extension
   that is used only when both sides are this project's builds, negotiated at connection time. Vanilla clients
   keep the unchanged path.
5. **Record as deliberate non-parity.** Each fix gets a ledger row marked as an intentional difference, with
   its evidence, so it is not mistaken for a parity bug.

## Tracking

- Add a ledger area `net-desync` when this starts.
- Any early design choice that would make state hashing, resync or replay harder is recorded as a risk in
  [architecture](../design/architecture.md). Nothing is built for this now.

## Measured leads from the multiplayer replication research (2026-11-07, spec writer)

Recorded in [replication](../../spec/protocol/replication.md); observations only, no causes claimed and no design:

- Relevance is a square of 64 tiles (view range 13) around the receiver's last reported position, not its character's server position (R1). An event
  near a player who is outside every other player's square is delivered to nobody else; nothing restates it later except the per-chunk object state
  request a client makes when a chunk arrives (R8.2, R8.3).
- Only the reliable player update (13) is ever sent, so one lost datagram stalls the player's ordering channel (R9.3); the unreliable twin (14) is unused.
- Remote characters are followed by the viewer's own movement code at 0.9 to 1.1 times the walking speed toward a predicted target, snapped beyond 7 tiles
  (source only, R7); nothing is interpolated between reports. Two viewers on different frame rates therefore follow at different effective lags.
- Zombie and animal state is restated by an unreliable stream with a reliable twin every 5 s (zombies) or 2 s (animals), so a missed unreliable report
  is repaired within that time (R8.1).
- The stats and damage packets are sent on fixed timers whether or not a value changed (167 is 2,350 bytes every 2 s: 73 percent of an idle client's
  downstream), which gives a baseline cost per client independent of play (R6.1, R9.1).
- State-hash style detection: the server never compares client state with its own; the only correction a client receives about its own position is a
  teleport packet from the server (admin or script).

Open (needs the stock client): the real lag of a viewer behind a walking player, how often the 7-tile snap fires on a lossy link, and vehicle interpolation (QUESTIONS mp.repl.002, mp.repl.003).
