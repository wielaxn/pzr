"""Helpers for a saved world folder: item registry from the readable dictionary file, item kinds from the local table."""
import re
from pathlib import Path

from items import ItemCtx

ROOT = Path(__file__).resolve().parents[2]
KIND_TABLE = ROOT / ".local" / "golden" / "save" / "item_classes.tsv"


def load_item_ids(world):
    text = (Path(world) / "WorldDictionaryReadable.lua").read_text(errors="replace")
    ids = {}
    for m in re.finditer(r"registryID = (\d+),\s*fulltype = \"([^\"]*)\"", text):
        ids[int(m.group(1))] = m.group(2)
    return ids


def load_kinds():
    kinds = {}
    for line in KIND_TABLE.read_text().splitlines():
        a, _, b = line.partition("\t")
        kinds[a] = b
    return kinds


def make_ctx(world):
    return ItemCtx(load_item_ids(world), load_kinds())


def chunk_files(world):
    for p in sorted((Path(world) / "map").glob("*/*.bin")):
        yield p
