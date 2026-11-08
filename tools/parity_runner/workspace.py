"""The engine's Cargo workspace and the folders a run uses (docs/parity/runner.md, "Where things are").

The workspace is crates/. A run changes three things for the harness commands: the Cargo workspace the `cargo` commands use
(`--manifest-path`), `{engine_out}` (the folder the probes write), and the folder of the runner state.

`engine_out` is also the helper for the compare scripts of the harnesses: they read the folder the runner chose from the
environment variable PZR_ENGINE_OUT (set for every probe and compare command).
"""
import os
from pathlib import Path

ENV_ENGINE_OUT = "PZR_ENGINE_OUT"
CARGO_WORD = "cargo"
MANIFEST_FLAG = "--manifest-path"

WORKSPACE = "crates"                     # the Cargo workspace folder, relative to the repository root
ENGINE_OUT = ".local/engine/new"         # where the probes write, relative to the repository root ({engine_out})
STATE_SUBDIR = "new"                     # under .local/parity-runner/: the runner state and logs
BUILD_FILES = ("crates/Cargo.toml", "crates/Cargo.lock", "crates/.cargo/config.toml", ".cargo/config.toml",
               "rust-toolchain.toml")     # files that change what a Rust probe builds, relative to the repository root


def engine_out(root, environ=None):
    """The folder the engine side writes under: PZR_ENGINE_OUT when the runner set it, else root/.local/engine/new."""
    value = (os.environ if environ is None else environ).get(ENV_ENGINE_OUT)
    return Path(value) if value else Path(root) / ENGINE_OUT


def engine_out_dir(root):
    return Path(root) / ENGINE_OUT


def environment(root, base=None):
    """The process environment of a probe or compare command."""
    env = dict(os.environ if base is None else base)
    env[ENV_ENGINE_OUT] = str(engine_out_dir(root))
    return env


def cargo_position(argv):
    """The index of `cargo` in a command line that runs it directly or through `env VAR=value ... cargo`, else None."""
    index = 0
    if argv and argv[0] == "env":
        index = 1
        while index < len(argv) and "=" in argv[index] and not argv[index].startswith("-"):
            index += 1
    return index if index < len(argv) and argv[index] == CARGO_WORD else None


def with_manifest_path(argv):
    """The command line to run: a cargo command gets `--manifest-path crates/Cargo.toml` after its subcommand, unless it
    names one itself."""
    position = cargo_position(argv)
    if position is None or MANIFEST_FLAG in argv or position + 1 >= len(argv):
        return list(argv)
    return [*argv[:position + 2], MANIFEST_FLAG, f"{WORKSPACE}/Cargo.toml", *argv[position + 2:]]
