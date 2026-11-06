"""Repository paths and the pinned game build, with every location overridable for tests."""
import json
import tomllib
from dataclasses import dataclass
from pathlib import Path

from .tree import OLD


@dataclass(frozen=True)
class PinnedBuild:
    """The game build the project is pinned to (research-lock.json)."""
    build_id: str
    jar_sha256: str
    game_version: str

    def as_parts(self):
        return {"build_id": self.build_id, "jar_sha256": self.jar_sha256, "game_version": self.game_version}


class Repo:
    """Paths of the repository for one source tree (docs/parity/runner.md, "Two trees"). The new tree keeps its own state
    and logs in .local/parity-runner/new/, so a run on one tree never disturbs the other's pass records."""

    def __init__(self, root, state_dir=None, golden_root=None, tree=OLD):
        self.root = Path(root)
        self.tree = tree
        self.parity_dir = self.root / "tools" / "parity"
        default_state = self.root / ".local" / "parity-runner" / tree.state_subdir
        self.state_dir = Path(state_dir) if state_dir else default_state
        self._golden_root = Path(golden_root) if golden_root else None

    @property
    def log_dir(self):
        return self.state_dir / "logs"

    @property
    def golden_root(self):
        """Where oracle runs are stored: [scratch] golden of .local/config.toml, else .local/golden."""
        if self._golden_root is not None:
            return self._golden_root
        config = self.root / ".local" / "config.toml"
        if config.exists():
            configured = tomllib.loads(config.read_text()).get("scratch", {}).get("golden")
            if configured:
                return Path(configured)
        return self.root / ".local" / "golden"

    def pinned_build(self):
        """The pin from research-lock.json; raises ValueError when the file lacks it."""
        path = self.root / "research-lock.json"
        try:
            lock = json.loads(path.read_text())
            return PinnedBuild(str(lock["steam_build_id"]), lock["jar"]["sha256"],
                               str(lock.get("game_version_constant", "")))
        except (OSError, KeyError, TypeError, json.JSONDecodeError) as error:
            raise ValueError(f"{path}: cannot read the pinned build ({error})") from error

    def relative(self, path):
        return Path(path).resolve().relative_to(self.root.resolve()).as_posix()
