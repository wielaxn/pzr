"""Which variant of the idle blend a stock capture was played with, and the client arguments that make ours play the same one.

The stock draws the order of two tied outline points of the idle node's blend field once per game start (spec render/animation-state.md AS39): variant X holds
the idle clips' weights at 0.989, 0.011, 0 (the breathing clip has a share), variant Y at 0, 0, 1 (none). Ours draws it as well; a harness that compares with one
stock capture pins ours to that capture's variant with the number `extra-idle-blend-variant` (1 for X, 2 for Y). The classifier is the one of
tests/oracle/anim/check_idle_blend_variant.py: the three tracks of the idle node in an update (the base layer's first node is `Idle`, whose tracks come first in the
layer's list as `Bob_Idle`, `Bob_Idle_HeavyBreathing`, `Bob_Idle`) with a total weight over 0.2, which is enough for the shares to tell the variants apart. The checker
takes only updates in which `Idle` is the only node; a run that stands for a short time before it moves has idle rows only while another node is already rising, and its
variant is read from them too.

Python 3.11+, standard library only."""
import json
from pathlib import Path

TOLERANCE = 0.0005                                   # the checker's: a pure-idle update equals its variant's shares to this
SHARES = {"X": (0.989, 0.011, 0.0), "Y": (0.0, 0.0, 1.0)}      # the idle clip, the breathing clip, the second idle clip, at IdleSpeed 0.01
PIN = {"X": 1, "Y": 2}                                # the values of the number `extra-idle-blend-variant`
MIN_TOTAL_WEIGHT = 0.2                               # below this the node's weight is so small that the logged shares are not exact enough
SESSION_VARIANTS = {}                                # (folder, run id) -> variant, read once
IDLE_NODE = "Idle"
IDLE_CLIPS = ["Bob_Idle", "Bob_Idle_HeavyBreathing", "Bob_Idle"]      # the idle node's three tracks, in the order of the layer's track list


def variant_of_shares(shares):
    """'X' or 'Y' when the three shares equal one variant's to the tolerance, else None."""
    for name, expected in SHARES.items():
        if max(abs(a - b) for a, b in zip(shares, expected)) <= TOLERANCE:
            return name
    return None


def idle_variants(path):
    """{variant: updates in which the idle node's shares show it} of one stock run."""
    counts = {}
    for text in Path(path).read_text().splitlines():
        try:
            record = json.loads(text)
        except json.JSONDecodeError:
            continue
        layers = ((record.get("anim") or {}).get("layers")) if record.get("kind") == "update" else None
        if not layers or layers[0]["nodes"][:1] != [IDLE_NODE] or [t[0] for t in layers[0]["tracks"][:3]] != IDLE_CLIPS:
            continue
        weights = [layers[0]["tracks"][i][1] for i in range(3)]
        total = sum(weights)
        if total < MIN_TOTAL_WEIGHT:
            continue
        variant = variant_of_shares(tuple(w / total for w in weights))
        if variant:
            counts[variant] = counts.get(variant, 0) + 1
    return counts


def variant_of_run(path):
    """The variant a stock run was played with: the one its idle updates show; None when it has none (it never idles) or shows both."""
    counts = idle_variants(path)
    return next(iter(counts)) if len(counts) == 1 else None


def run_id(path):
    """The id of the game start a stock run belongs to (the `run` of its first line); every run of one game start has the same."""
    with open(path) as lines:
        try:
            return json.loads(lines.readline()).get("run")
        except json.JSONDecodeError:
            return None


def variant_of_session(path):
    """The variant of the game start a stock run belongs to: its own idle updates, else those of the other runs of the same folder with the same run id (a run
    that never idles, such as one that aims from the first update, was still played with its game start's variant). None when no run of the session idles."""
    own = variant_of_run(path)
    if own:
        return own
    session = (str(Path(path).parent), run_id(path))
    if session not in SESSION_VARIANTS:
        siblings = sorted(Path(path).parent.glob("*.jsonl"))
        SESSION_VARIANTS[session] = next((v for v in (variant_of_run(s) for s in siblings if run_id(s) == session[1]) if v), None)
    return SESSION_VARIANTS[session]


def pin_arguments(variant):
    """The arguments of `pz-client` that play the variant (`X`, `Y`); nothing for None, which leaves ours drawing."""
    return ["--set", f"number.extra-idle-blend-variant={PIN[variant]}"] if variant else []
