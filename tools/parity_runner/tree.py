"""The two source trees (docs/design/ecs.md section 12.2): `old` is crates/, the shipping tree, and `new` is crates1/, the
second Cargo workspace of the ECS port. A run on a tree changes four things and nothing else: the Cargo workspace the `cargo`
commands use (`--manifest-path`), `{engine_out}` (where the probes write), the folder of the runner state, and the crate graph.

`engine_out` is also the helper for the compare scripts of the harnesses: they read the folder the runner chose from the
environment variable PZR_ENGINE_OUT (set for every probe and compare command), so one script serves both trees.
"""
import os
from dataclasses import dataclass
from pathlib import Path

ENV_TREE = "PZR_TREE"
ENV_ENGINE_OUT = "PZR_ENGINE_OUT"
CHOICES = ("old", "new", "both")
CARGO_WORD = "cargo"
MANIFEST_FLAG = "--manifest-path"


@dataclass(frozen=True)
class Tree:
    name: str
    workspace: str        # the Cargo workspace folder, relative to the repository root
    engine_out: str       # where this tree's probes write, relative to the repository root ({engine_out})
    state_subdir: str     # under .local/parity-runner/ ("" for the old tree, whose state stays where it always was)
    build_files: tuple    # files that change what a Rust probe builds, relative to the repository root


OLD = Tree("old", ".", ".local/engine", "",
           ("Cargo.toml", "Cargo.lock", ".cargo/config.toml", "rust-toolchain.toml"))
NEW = Tree("new", "crates1", ".local/engine/new", "new",
           ("crates1/Cargo.toml", "crates1/Cargo.lock", "crates1/.cargo/config.toml", ".cargo/config.toml",
            "rust-toolchain.toml"))
TREES = {tree.name: tree for tree in (OLD, NEW)}


def default_choice(environ=None):
    """`old`, `new` or `both`: the value of PZR_TREE, or `old`. Raises ValueError for any other value."""
    value = (os.environ if environ is None else environ).get(ENV_TREE) or "old"
    if value not in CHOICES:
        raise ValueError(f"{ENV_TREE}={value!r}: use one of {', '.join(CHOICES)}")
    return value


def trees_for(choice):
    """The trees a `--tree` choice stands for, in run order (the old tree first)."""
    if choice == "both":
        return [OLD, NEW]
    return [TREES[choice]]


def engine_out(root, environ=None):
    """The folder the engine side writes under: PZR_ENGINE_OUT when the runner set it, else root/.local/engine."""
    value = (os.environ if environ is None else environ).get(ENV_ENGINE_OUT)
    return Path(value) if value else Path(root) / OLD.engine_out


def engine_out_dir(root, tree):
    return Path(root) / tree.engine_out


def environment(root, tree, base=None):
    """The process environment of a probe or compare command on `tree`."""
    env = dict(os.environ if base is None else base)
    env[ENV_TREE] = tree.name
    env[ENV_ENGINE_OUT] = str(engine_out_dir(root, tree))
    return env


def cargo_position(argv):
    """The index of `cargo` in a command line that runs it directly or through `env VAR=value ... cargo`, else None."""
    index = 0
    if argv and argv[0] == "env":
        index = 1
        while index < len(argv) and "=" in argv[index] and not argv[index].startswith("-"):
            index += 1
    return index if index < len(argv) and argv[index] == CARGO_WORD else None


def with_manifest_path(argv, tree):
    """The command line for `tree`: a cargo command gets `--manifest-path <workspace>/Cargo.toml` after its subcommand.

    The old tree's commands are returned unchanged (cargo finds the root manifest from the repository root, as it always did)."""
    position = cargo_position(argv)
    if tree is OLD or position is None or MANIFEST_FLAG in argv or position + 1 >= len(argv):
        return list(argv)
    manifest = f"{tree.workspace}/Cargo.toml"
    return [*argv[:position + 2], MANIFEST_FLAG, manifest, *argv[position + 2:]]
