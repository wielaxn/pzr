"""Shared helpers of the render-oracle checkers (roadmap step 8.2): golden screen runs and texture-pack sprites.

A golden run is a folder `.local/golden/screens/<run-id>/` written by tools/oracle/screens.py: `<scene>__<phase>.png`
(or `<scene>.png` for a scene without phases) and a sidecar `.json` with the projection numbers. Python 3.11+, Pillow
and numpy. Reads the user's own install through `.local/config.toml`; nothing here is committed game material.
"""
import io
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzpack  # noqa: E402

GOLDEN = ROOT / ".local" / "golden" / "screens"
TILE_PACKS = ("Tiles2x", "Tiles2x.floor", "Overlays2x", "JumboTrees2x", "JumboTreesBigs2x", "B42ChunkCaching2x",
              "B42ChunkCaching2x.floor")


class Run:
    """One golden run: the sidecars by shot name and the screenshots as RGB arrays."""

    def __init__(self, run_id):
        self.dir = GOLDEN / run_id
        self.sidecars = {}
        for p in sorted(self.dir.glob("*.json")):
            if p.name != "meta.json":
                self.sidecars[p.stem] = json.loads(p.read_text())
        self._images = {}

    def names(self, prefix=""):
        return [n for n in self.sidecars if n.startswith(prefix)]

    def image(self, name):
        if name not in self._images:
            self._images[name] = np.asarray(Image.open(self.dir / f"{name}.png").convert("RGB")).astype(np.int16)
        return self._images[name]

    def camera(self, name):
        return self.sidecars[name]["projection"]["camera"]

    def point(self, name, label):
        for p in self.sidecars[name]["projection"]["points"]:
            if p[0] == label:
                return p
        raise KeyError(label)

    def vis(self, name):
        return self.sidecars[name].get("visibility")


class Sprites:
    """Sub-textures of the tile packs by name, decoded on demand: rectangle, offsets, frame size and RGBA pixels."""

    def __init__(self):
        folder = pzpack.install_packs()
        self.index = {}
        self.pages = {}
        for pack in TILE_PACKS:
            _, pages = pzpack.read_pack(folder / f"{pack}.pack")
            for pi, page in enumerate(pages):
                for sub in page["subs"]:
                    self.index.setdefault(sub[0], (pack, pi, sub[1:]))
            self.pages[pack] = pages

    def get(self, name):
        """(rgba array of the trimmed image, offset x, offset y, frame width, frame height) or None."""
        hit = self.index.get(name)
        if hit is None:
            return None
        pack, pi, (x, y, w, h, ox, oy, fw, fh) = hit
        key = (pack, pi)
        if key not in self.pages:
            pass
        page = self.pages[pack][pi]
        if "img" not in page:
            page["img"] = np.asarray(Image.open(io.BytesIO(page["png"])).convert("RGBA"))
        return page["img"][y:y + h, x:x + w], ox, oy, fw, fh


def changed_mask(a, b, threshold=8):
    """Pixels where two screenshots differ by more than `threshold` in any channel."""
    return np.abs(a - b).max(axis=2) > threshold
