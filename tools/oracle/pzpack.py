#!/usr/bin/env python3
"""Reference reader for texture pack files (`media/texturepacks/*.pack`), written from spec/data/texture-packs.md.
It is NOT the engine's decoder. It produces the reference lines of harness data_texturepacks: the container is read
with the standard library; the embedded page images are decoded with Pillow (an independent PNG decoder, public
format: https://www.w3.org/TR/png/). Python 3.11+.

    python3 tools/oracle/pzpack.py survey [DIR]                  counts per pack
    python3 tools/oracle/pzpack.py reference [--packs A,B] [--out FILE]   reference lines (JSON), one per sub-texture
"""
import argparse
import hashlib
import io
import json
import struct
import sys
import tomllib
from pathlib import Path

MAGIC = b"PZPK"
LEGACY_END = b"\xef\xbe\xad\xde"      # little-endian 0xDEADBEEF after each page image in a version 0 pack
ROOT = Path(__file__).resolve().parents[2]


class PackError(ValueError):
    pass


def read_pack(path):
    """Return (version, pages). A page: name, alpha (int), subs [(name, x, y, w, h, ox, oy, fw, fh)], png (bytes)."""
    data = Path(path).read_bytes()
    pos = 0

    def read_int():
        nonlocal pos
        if pos + 4 > len(data):
            raise PackError("end of file inside a number")
        value = struct.unpack_from("<i", data, pos)[0]
        pos += 4
        return value

    def read_text():
        nonlocal pos
        n = read_int()
        if n < 0 or pos + n > len(data):
            raise PackError("bad string length")
        value = data[pos:pos + n].decode("latin-1")
        pos += n
        return value

    version = 0
    if data[:4] == MAGIC:
        pos = 4
        version = read_int()
        if version != 1:
            raise PackError(f"unsupported pack version {version}")
    pages = []
    for _ in range(read_int()):
        name = read_text()
        n_subs = read_int()
        alpha = read_int()
        subs = []
        for _ in range(n_subs):
            sub_name = read_text()
            subs.append((sub_name, *(read_int() for _ in range(8))))
        if version >= 1:
            length = read_int()
            png = data[pos:pos + length]
            pos += length
        else:
            end = data.find(LEGACY_END, pos)
            if end < 0:
                raise PackError("page image without end marker")
            png, pos = data[pos:end], end + 4
        pages.append({"name": name, "alpha": alpha, "subs": subs, "png": png})
    if pos != len(data):
        raise PackError(f"{len(data) - pos} bytes after the last page")
    return version, pages


def png_size(png):
    if png[:8] != b"\x89PNG\r\n\x1a\n":
        raise PackError("page image is not a PNG")
    return struct.unpack(">II", png[16:24])


def reference_lines(path):
    """One dict per sub-texture: pack, page, page size, rectangle, offsets, frame size, SHA-256 of its RGBA bytes."""
    from PIL import Image   # independent decoder; only needed for the reference
    _, pages = read_pack(path)
    pack = path.name[:-len(".pack")]
    for page in pages:
        width, height = png_size(page["png"])
        image = Image.open(io.BytesIO(page["png"])).convert("RGBA")
        rgba = image.tobytes()
        for name, x, y, w, h, ox, oy, fw, fh in page["subs"]:
            rows = [rgba[((y + r) * width + x) * 4:((y + r) * width + x + w) * 4] for r in range(h)]
            yield {"kind": "subtexture", "pack": pack, "page": page["name"], "name": name,
                   "page_w": width, "page_h": height, "page_alpha": page["alpha"],
                   "x": x, "y": y, "w": w, "h": h, "ox": ox, "oy": oy, "fw": fw, "fh": fh,
                   "rgba_sha256": hashlib.sha256(b"".join(rows)).hexdigest()}


def install_packs():
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    return Path(cfg["install"]["oracle"]) / "media" / "texturepacks"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("command", choices=("survey", "reference"))
    ap.add_argument("dir", nargs="?", type=Path)
    ap.add_argument("--packs", default="", help="comma-separated pack names (default: every pack)")
    ap.add_argument("--out", type=Path)
    args = ap.parse_args()
    folder = args.dir or install_packs()
    paths = sorted(folder.glob("*.pack"))
    if args.packs:
        wanted = set(args.packs.split(","))
        paths = [p for p in paths if p.name[:-5] in wanted]
    if args.command == "survey":
        for p in paths:
            version, pages = read_pack(p)
            subs = sum(len(x["subs"]) for x in pages)
            print(f"{p.name}: version {version}, {len(pages)} pages, {subs} sub-textures")
        return 0
    out = open(args.out, "w") if args.out else sys.stdout
    for p in paths:
        for line in reference_lines(p):
            out.write(json.dumps(line, separators=(",", ":")) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
