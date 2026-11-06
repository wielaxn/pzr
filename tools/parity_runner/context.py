"""Everything a command needs, bundled so tests can replace the outside world (cargo, pgrep, oracle runner)."""
from .crates import CrateGraph
from .golden import oracle_command, running_game_processes
from .state import StateStore


class Context:
    def __init__(self, repo, config, load_graph=None, find_game=running_game_processes, oracle_argv=oracle_command):
        self.repo = repo
        self.config = config
        self.store = StateStore(repo.state_dir)
        self.find_game = find_game
        self.oracle_argv = oracle_argv
        self._load_graph = load_graph or (lambda root: CrateGraph.load(root, repo.tree.workspace))
        self._graph = None

    @property
    def tree(self):
        return self.repo.tree

    def graph(self):
        """The workspace crate graph, loaded on first use (cargo metadata is only needed for Rust harnesses)."""
        if self._graph is None:
            self._graph = self._load_graph(self.repo.root)
        return self._graph

    def state(self):
        return self.store.load()
