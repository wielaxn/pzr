#!/usr/bin/env python3
"""Probe of harness net_server_app: the driver of net_stub_client with the server app in the place of the stub example.

    python3 tools/parity/net_server_app/run_app.py --out .local/engine/new/net_server_app

The server the driver starts is `pz-server` (the release binary of crates/apps/server): the driver looks for the
stub as `<target>/release/examples/net_stub_server`, so a folder with that name pointing at the app is made under the output folder and
the driver is told to look there. The app takes the flags the driver gives the stub (`--port`, `--report`, `--events`) and prints the
same `listening` line. Everything else, the stock client, the silencing, the lock and the judge, is the driver's.
"""
import importlib.util
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
DRIVER = HERE.parent / "net_stub_client" / "drive.py"
sys.path.insert(0, str(HERE.parent))
import net_engine  # noqa: E402


def load_driver():
    """The net_stub_client driver as a module (its folder holds a file of the same name as this one's neighbour)."""
    sys.path.insert(0, str(DRIVER.parent))
    spec = importlib.util.spec_from_file_location("net_stub_client_drive", DRIVER)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def out_folder(argv):
    for index, word in enumerate(argv):
        if word == "--out" and index + 1 < len(argv):
            return Path(argv[index + 1])
    raise SystemExit("--out FOLDER is required")


def stand_in_target(out: Path):
    """A target folder whose `release/examples/net_stub_server` is the server app, for the driver to find."""
    examples = out / "app_target" / "release" / "examples"
    examples.mkdir(parents=True, exist_ok=True)
    link = examples / "net_stub_server"
    link.unlink(missing_ok=True)
    link.symlink_to(net_engine.target_dir() / "release" / "pz-server")
    return out / "app_target"


def main():
    driver = load_driver()
    out = out_folder(sys.argv)
    out.mkdir(parents=True, exist_ok=True)
    target = stand_in_target(out)
    driver.target_dir = lambda: target
    return driver.main()


if __name__ == "__main__":
    sys.exit(main())
