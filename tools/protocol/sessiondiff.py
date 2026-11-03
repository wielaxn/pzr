#!/usr/bin/env python3
"""Compare two captures packet by packet and report where they diverge. Standard library only.

  python3 tools/protocol/sessiondiff.py REFERENCE CANDIDATE [options]

REFERENCE and CANDIDATE are capture directories (datagrams.jsonl). Typical pairs: a stock-server run and a run of our
server for the same scripted client (tools/protocol/replay.py); two runs of the stock server (to learn which fields vary
by themselves); a real client capture and its replay.

Sessions (one per client address) are paired in order of appearance. Within a session each direction is compared on its
own, because the interleaving of the two directions depends on timing. A direction is the sequence of its messages by
(direction, type); the two sequences are aligned (longest common subsequence), then:
  missing   in the reference but not in the candidate
  extra     in the candidate but not in the reference
  fields    aligned packets of the same type whose decoded fields (or, without a codec, raw bytes) differ,
            plus reliability and channel differences
Fields listed in tools/protocol/volatile_fields.toml (timestamps, server-assigned ids, random seeds, each with a reason)
are reported separately and do not count as divergence. Connection pings and pongs are ignored (their number depends on
the duration). --by-type compares each (direction, type) as its own list instead (use it for steady-state traffic whose
interleaving varies); --count-tolerance then allows the packet counts to differ by that fraction.

Exit status: 0 identical apart from volatile fields, 1 divergent, 2 usage or input error.
"""
from __future__ import annotations

import argparse
import difflib
import json
import re
import sys
import tomllib
from collections import Counter, defaultdict
from dataclasses import dataclass, field
from pathlib import Path
from typing import Optional

sys.path.insert(0, str(Path(__file__).resolve().parent))
import session as S  # noqa: E402

DOWNLOAD_PACKET = ("s2c", 43)                # request-data packets; their part data is compared as whole streams
DOWNLOAD_PART_DATA = 3
DOWNLOAD_PART_FIELDS = ("data", "total", "size")
RESYNC_WINDOW = 16                           # bytes that must agree again before two streams count as realigned
RESYNC_SKIP_MAX = 96                         # longest insertion or deletion looked for when realigning
CONTEXT_BACK = 40                            # bytes before a difference searched for the name of the value it is in
MIN_NAME_CHARS = 4
DEFAULT_CONFIG = Path(__file__).with_name("volatile_fields.toml")
WHOLE_BODY = "*"
BODY_PATH = "<body>"
MAX_EXAMPLE_CHARS = 90
EXIT_SAME, EXIT_DIVERGENT, EXIT_ERROR = 0, 1, 2


# ---------------------------------------------------------------- volatile field configuration

@dataclass
class Volatile:
    packet: str                 # 'dir:id' with '*' allowed in either part; id is a game type number or a message name
    patterns: list              # field path globs, or ['*'] for the whole message
    reason: str

    def covers(self, direction: str, ident: str) -> bool:
        d, _, i = self.packet.partition(":")
        return d in ("*", direction) and i in ("*", ident)


@dataclass
class Config:
    volatile: list = field(default_factory=list)
    ignored_messages: dict = field(default_factory=dict)      # message label -> reason
    periodic: list = field(default_factory=list)              # [(Volatile-like packet spec, reason)]
    excluded: list = field(default_factory=list)              # packet specs left out of the comparison by option

    def periodic_reason(self, direction: str, ident: str) -> Optional[str]:
        for v in self.periodic:
            if v.covers(direction, ident):
                return v.reason
        return None

    def volatile_reason(self, direction: str, ident: str, path: str) -> Optional[str]:
        for v in self.volatile:
            if v.covers(direction, ident) and any(path_matches(p, path) for p in v.patterns):
                return v.reason
        return None


def path_matches(pattern: str, path: str) -> bool:
    if pattern == WHOLE_BODY:
        return True
    rx = ".*".join(re.escape(part) for part in pattern.split("*"))
    return re.fullmatch(rx, path) is not None


def load_config(path: Optional[Path]) -> Config:
    if path is None or not Path(path).exists():
        return Config()
    data = tomllib.loads(Path(path).read_text())
    cfg = Config()
    for entry in data.get("volatile", []):
        if not entry.get("reason"):
            raise ValueError(f"volatile entry for {entry.get('packet')} has no reason")
        cfg.volatile.append(Volatile(entry["packet"], list(entry["fields"]), entry["reason"]))
    for entry in data.get("periodic", []):
        if not entry.get("reason"):
            raise ValueError(f"periodic entry for {entry.get('packets')} has no reason")
        cfg.periodic += [Volatile(spec, [], entry["reason"]) for spec in entry["packets"]]
    for entry in data.get("ignore_message", []):
        for name in entry["names"]:
            cfg.ignored_messages[name] = entry["reason"]
    return cfg


# ---------------------------------------------------------------- flattening and comparing

def flatten(value, path: str = "") -> dict:
    """Decoded packet fields as {path: leaf}; lists add [index], dicts add .name."""
    if isinstance(value, dict):
        out = {}
        for k, v in value.items():
            out.update(flatten(v, f"{path}.{k}" if path else str(k)))
        return out
    if isinstance(value, (list, tuple)):
        out = {}
        for i, v in enumerate(value):
            out.update(flatten(v, f"{path}[{i}]"))
        return out
    return {path: value}


def ident_of(ev: S.PacketEvent) -> str:
    return str(ev.type_id) if ev.kind == S.KIND_GAME else ev.label


def packet_fields(ev: S.PacketEvent) -> dict:
    if ev.decoded is not None:
        return flatten(ev.decoded)
    return {BODY_PATH: ev.body.hex()}


def group_path(path: str) -> str:
    """List positions collapse to [] so that one field of a repeated structure is one line in the report."""
    return re.sub(r"\[\d+\]", "[]", path)


def name_of(ident: str, label: str) -> str:
    return label if ident == label else f"[{ident}] {label}"


def brief(v) -> str:
    text = repr(v)
    return text if len(text) <= MAX_EXAMPLE_CHARS else text[:MAX_EXAMPLE_CHARS - 3] + "..."


@dataclass
class FieldDiff:
    path: str
    ref: object
    cand: object


def diff_packets(a: S.PacketEvent, b: S.PacketEvent) -> list:
    """Every differing leaf between two aligned packets of the same type, plus reliability and channel."""
    diffs = []
    if (a.reliability, a.channel) != (b.reliability, b.channel):
        diffs.append(FieldDiff("<reliability/channel>", (a.reliability, a.channel), (b.reliability, b.channel)))
    fa, fb = packet_fields(a), packet_fields(b)
    for path in sorted(set(fa) | set(fb), key=lambda p: (p not in fa, p)):
        va, vb = fa.get(path, "<absent>"), fb.get(path, "<absent>")
        if va != vb:
            diffs.append(FieldDiff(path, va, vb))
    return diffs


# ---------------------------------------------------------------- the comparison

@dataclass
class Divergence:
    """One thing that does not match; `where` locates it for a human."""
    kind: str                   # 'missing', 'extra', 'count', 'fields'
    direction: str
    ident: str
    label: str
    where: str
    detail: str = ""


@dataclass
class SideReport:
    direction: str
    ref_count: int = 0
    cand_count: int = 0
    divergences: list = field(default_factory=list)
    field_diffs: dict = field(default_factory=lambda: defaultdict(list))        # (ident, label, path) -> [(ref, cand, t)]
    volatile_diffs: dict = field(default_factory=lambda: defaultdict(list))     # (ident, label, path, reason) -> [...]
    matched: int = 0
    periodic_counts: dict = field(default_factory=dict)      # (ident, label) -> (reference n, candidate n, reason)


def comparable(events: list, direction: str, cfg: Config) -> list:
    return [e for e in events if e.dir == direction and e.label not in cfg.ignored_messages
            and not any(x.covers(direction, ident_of(e)) for x in cfg.excluded)]


def is_download_part(ev: S.PacketEvent) -> bool:
    return (ev.dir, ev.type_id) == DOWNLOAD_PACKET and bool(ev.decoded) and ev.decoded.get("type") == DOWNLOAD_PART_DATA


def compare_pair(a: S.PacketEvent, b: S.PacketEvent, report: SideReport, cfg: Config, use_volatile: bool):
    report.matched += 1
    for d in diff_packets(a, b):
        if is_download_part(a) and d.path in DOWNLOAD_PART_FIELDS:
            continue    # compared as a stream (compare_streams), because one changed byte count shifts every later part
        reason = cfg.volatile_reason(a.dir, ident_of(a), d.path) if use_volatile else None
        key = (ident_of(a), a.label, group_path(d.path))
        if reason:
            report.volatile_diffs[key + (reason,)].append((d.ref, d.cand, a.t, d.path))
        else:
            report.field_diffs[key].append((d.ref, d.cand, a.t, d.path))
    return None


def compare_sequence(ref: list, cand: list, direction: str, cfg: Config, use_volatile: bool) -> SideReport:
    rep = SideReport(direction, len(ref), len(cand))
    ka, kb = [e.key for e in ref], [e.key for e in cand]
    ops = difflib.SequenceMatcher(None, ka, kb, autojunk=False).get_opcodes()
    for tag, i1, i2, j1, j2 in ops:
        if tag == "equal":
            for a, b in zip(ref[i1:i2], cand[j1:j2]):
                compare_pair(a, b, rep, cfg, use_volatile)
            continue
        for i in range(i1, i2):
            e = ref[i]
            rep.divergences.append(Divergence("missing", direction, ident_of(e), e.label,
                                              f"reference #{i} at {e.t:.3f} s", f"{len(e.body)} bytes"))
        for j in range(j1, j2):
            e = cand[j]
            rep.divergences.append(Divergence("extra", direction, ident_of(e), e.label,
                                              f"candidate #{j} at {e.t:.3f} s", f"{len(e.body)} bytes"))
    return rep


def download_streams(events: list) -> dict:
    """Download id -> the bytes of the whole download, joined from the part-data packets by offset."""
    parts: dict = defaultdict(dict)
    for e in events:
        if is_download_part(e) and "what" in e.decoded:
            parts[e.decoded["what"]][e.decoded["offset"]] = bytes.fromhex(e.decoded["data"])
    return {what: b"".join(p[k] for k in sorted(p)) for what, p in parts.items()}


def byte_regions(a: bytes, b: bytes) -> list:
    """Regions where two byte strings differ, as (offset in a, offset in b, bytes of a, bytes of b).

    After a difference the strings count as realigned at the nearest point where RESYNC_WINDOW bytes agree again
    within RESYNC_SKIP_MAX bytes of insertion or deletion; if none is found the rest is one region."""
    regions, i, j = [], 0, 0
    while i < len(a) and j < len(b):
        if a[i] == b[j]:
            i, j = i + 1, j + 1
            continue
        di, dj = resync(a, b, i, j)
        regions.append((i, j, a[i:i + di], b[j:j + dj]))
        i, j = i + di, j + dj
    if i < len(a) or j < len(b):
        regions.append((i, j, a[i:], b[j:]))
    return regions


def resync(a: bytes, b: bytes, i: int, j: int) -> tuple:
    """Smallest (skip in a, skip in b) after which the next RESYNC_WINDOW bytes agree; the rest of both if none."""
    for total in range(1, 2 * RESYNC_SKIP_MAX):
        for da in range(max(0, total - RESYNC_SKIP_MAX), min(total, RESYNC_SKIP_MAX) + 1):
            db = total - da
            wa, wb = a[i + da:i + da + RESYNC_WINDOW], b[j + db:j + db + RESYNC_WINDOW]
            if len(wa) == RESYNC_WINDOW and wa == wb:
                return da, db
    return len(a) - i, len(b) - j


def context_name(blob: bytes, offset: int) -> str:
    """Name of the value a difference sits in: the last printable run of MIN_NAME_CHARS or more just before it."""
    window = blob[max(0, offset - CONTEXT_BACK):offset]
    runs = re.findall(rb"[\x20-\x7e]{%d,}" % MIN_NAME_CHARS, window)
    return runs[-1].decode("ascii")[-32:] if runs else f"offset{offset}"


def compare_streams(ref: list, cand: list, side: SideReport, cfg: Config, use_volatile: bool):
    sa, sb = download_streams(ref), download_streams(cand)
    for what in sorted(set(sa) | set(sb)):
        a, b = sa.get(what, b""), sb.get(what, b"")
        if a == b:
            continue
        first = next(e for e in (ref + cand) if is_download_part(e) and e.decoded.get("what") == what)
        if not a or not b:
            paths = [(f"download{what}.present", f"{len(a)} bytes" if a else "<absent>",
                      f"{len(b)} bytes" if b else "<absent>")]
        else:
            paths = [(f"download{what}.length", len(a), len(b))] if len(a) != len(b) else []
            paths += [(f"download{what}@{context_name(a, i)}", ra.hex() or "<none>", rb.hex() or "<none>")
                      for i, j, ra, rb in byte_regions(a, b)]
        for path, va, vb in paths:
            reason = cfg.volatile_reason("s2c", str(DOWNLOAD_PACKET[1]), path) if use_volatile else None
            key = (str(DOWNLOAD_PACKET[1]), first.label, path)
            if reason:
                side.volatile_diffs[key + (reason,)].append((va, vb, first.t, path))
            else:
                side.field_diffs[key].append((va, vb, first.t, path))


def split_periodic(events: list, cfg: Config) -> tuple:
    """Separate messages whose count depends on how long the session ran (clock syncs, weather) from the rest."""
    steady, periodic = [], []
    for e in events:
        (periodic if cfg.periodic_reason(e.dir, ident_of(e)) else steady).append(e)
    return steady, periodic


def compare_periodic(ref: list, cand: list, side: SideReport, cfg: Config, use_volatile: bool):
    """Periodic messages: counts are only reported; the first min(n, m) of each type are compared field by field."""
    groups_a, groups_b = defaultdict(list), defaultdict(list)
    for e in ref:
        groups_a[ident_of(e)].append(e)
    for e in cand:
        groups_b[ident_of(e)].append(e)
    for ident in sorted(set(groups_a) | set(groups_b)):
        la, lb = groups_a.get(ident, []), groups_b.get(ident, [])
        sample = (la or lb)[0]
        side.periodic_counts[(ident, sample.label)] = (len(la), len(lb), cfg.periodic_reason(sample.dir, ident))
        for a, b in zip(la, lb):
            compare_pair(a, b, side, cfg, use_volatile)


def compare_by_type(ref: list, cand: list, direction: str, cfg: Config, use_volatile: bool, tolerance: float) -> SideReport:
    rep = SideReport(direction, len(ref), len(cand))
    groups_a, groups_b = defaultdict(list), defaultdict(list)
    for e in ref:
        groups_a[e.key].append(e)
    for e in cand:
        groups_b[e.key].append(e)
    order = sorted(set(groups_a) | set(groups_b), key=lambda k: min(
        [e.t for e in groups_a.get(k, [])] + [e.t for e in groups_b.get(k, [])]))
    for key in order:
        la, lb = groups_a.get(key, []), groups_b.get(key, [])
        sample = (la or lb)[0]
        if abs(len(la) - len(lb)) > tolerance * max(len(la), len(lb)):
            kind = "missing" if len(la) > len(lb) else "extra"
            rep.divergences.append(Divergence(
                kind if not (la and lb) else "count", direction, ident_of(sample), sample.label,
                f"first at {sample.t:.3f} s", f"reference {len(la)}, candidate {len(lb)}"))
        for a, b in zip(la, lb):
            compare_pair(a, b, rep, cfg, use_volatile)
    return rep


@dataclass
class SessionReport:
    index: int
    ref_client: str
    cand_client: str
    sides: list


def compare_captures(ref_events: list, cand_events: list, cfg: Config, use_volatile: bool = True,
                     by_type: bool = False, tolerance: float = 0.0) -> tuple:
    """Returns (session reports, notes about unpaired sessions)."""
    ref_sessions, cand_sessions = S.split_sessions(ref_events), S.split_sessions(cand_events)
    ra, cb = list(ref_sessions), list(cand_sessions)
    notes = []
    if len(ra) != len(cb):
        notes.append(f"session count differs: reference {len(ra)}, candidate {len(cb)} (the first {min(len(ra), len(cb))} "
                     "are compared)")
    reports = []
    for i, (ca, cc) in enumerate(zip(ra, cb), 1):
        sides = []
        for direction in ("c2s", "s2c"):
            ea = comparable(ref_sessions[ca], direction, cfg)
            eb = comparable(cand_sessions[cc], direction, cfg)
            (ea, pa), (eb, pb) = split_periodic(ea, cfg), split_periodic(eb, cfg)
            if by_type:
                side = compare_by_type(ea, eb, direction, cfg, use_volatile, tolerance)
            else:
                side = compare_sequence(ea, eb, direction, cfg, use_volatile)
            compare_periodic(pa, pb, side, cfg, use_volatile)
            if direction == "s2c":
                compare_streams(ref_sessions[ca], cand_sessions[cc], side, cfg, use_volatile)
            side.ref_count, side.cand_count = len(ea) + len(pa), len(eb) + len(pb)
            sides.append(side)
        reports.append(SessionReport(i, ca, cc, sides))
    return reports, notes


def is_divergent(reports: list, notes: list) -> bool:
    if notes:
        return True
    return any(side.divergences or side.field_diffs for r in reports for side in r.sides)


# ---------------------------------------------------------------- output

def print_report(reports: list, notes: list, ref_name: str, cand_name: str, args, out=None):
    out = out or sys.stdout
    p = lambda *a: print(*a, file=out)  # noqa: E731
    p(f"sessiondiff: reference {ref_name}, candidate {cand_name}")
    if args.excluded:
        p("  excluded by option: " + ", ".join(args.excluded))
    for n in notes:
        p(f"  note: {n}")
    volatile_total = 0
    for r in reports:
        p(f"session {r.index}: reference {r.ref_client}, candidate {r.cand_client}")
        for side in r.sides:
            volatile_total += sum(len(v) for v in side.volatile_diffs.values())
            print_side(side, args, p)
    verdict = "DIVERGENT" if is_divergent(reports, notes) else "IDENTICAL"
    p(f"verdict: {verdict}" + (f" ({volatile_total} differences in volatile fields ignored)" if volatile_total else ""))


def print_side(side: SideReport, args, p):
    status = "same sequence" if not side.divergences else f"{len(side.divergences)} sequence differences"
    p(f"  {side.direction}: reference {side.ref_count} messages, candidate {side.cand_count}; "
      f"{side.matched} aligned; {status}")
    if side.divergences:
        first = side.divergences[0]
        p(f"    first divergence: {first.kind} {name_of(first.ident, first.label)}, {first.where} ({first.detail})")
        for kind in ("missing", "extra", "count"):
            counts = Counter((d.ident, d.label) for d in side.divergences if d.kind == kind)
            if counts:
                names = ", ".join(f"{name_of(i, lab)} x{n}" for (i, lab), n in counts.most_common(args.top))
                more = "" if len(counts) <= args.top else f", ... {len(counts) - args.top} more types"
                p(f"    {kind}: {sum(counts.values())} ({names}{more})")
    for (ident, label), (na, nb, reason) in side.periodic_counts.items():
        if na != nb and not args.quiet:
            p(f"    periodic, count not compared: {name_of(ident, label)} reference {na}, candidate {nb}; {reason}")
    if side.field_diffs:
        p(f"    field differences in {len(side.field_diffs)} (type, field) pairs:")
        for (ident, label, path), items in list(side.field_diffs.items())[:args.top * 2]:
            ref, cand, t, raw = items[0]
            p(f"      {name_of(ident, label)} {raw}: {len(items)} differences, first at {t:.3f} s: "
              f"reference {brief(ref)} candidate {brief(cand)}")
    if side.volatile_diffs and not args.quiet:
        p("    ignored (volatile):")
        for (ident, label, path, reason), items in side.volatile_diffs.items():
            p(f"      {name_of(ident, label)} {path}: {len(items)} differences; {reason}")


def to_json(reports: list, notes: list) -> dict:
    return {"divergent": is_divergent(reports, notes), "notes": notes, "sessions": [
        {"index": r.index, "reference": r.ref_client, "candidate": r.cand_client, "sides": [
            {"direction": s.direction, "reference_count": s.ref_count, "candidate_count": s.cand_count,
             "aligned": s.matched,
             "divergences": [vars(d) for d in s.divergences],
             "field_diffs": [{"ident": k[0], "label": k[1], "path": k[2], "packets": len(v),
                              "first": [repr(v[0][0]), repr(v[0][1]), v[0][2], v[0][3]]} for k, v in s.field_diffs.items()],
             "volatile": [{"ident": k[0], "label": k[1], "path": k[2], "reason": k[3], "packets": len(v)}
                          for k, v in s.volatile_diffs.items()]} for s in r.sides]} for r in reports]}


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("reference", help="capture directory used as the expected behaviour")
    ap.add_argument("candidate", help="capture directory to check against it")
    ap.add_argument("--config", default=str(DEFAULT_CONFIG), help="volatile fields file (default: next to this tool)")
    ap.add_argument("--no-volatile", action="store_true", help="count volatile field differences as divergence too")
    ap.add_argument("--by-type", action="store_true", help="compare each (direction, type) list on its own")
    ap.add_argument("--count-tolerance", type=float, default=0.0,
                    help="with --by-type: fraction by which the packet counts of a type may differ (0.1 = 10%%)")
    ap.add_argument("--exclude", action="append", metavar="DIR:ID",
                    help="leave a message type out of the comparison, e.g. c2s:disconnect\\ notification or s2c:40 "
                         "(comma separated, repeatable; ids are packet type numbers or message names)")
    ap.add_argument("--top", type=int, default=8, help="how many types or fields to list per section")
    ap.add_argument("--quiet", action="store_true", help="do not list ignored volatile differences")
    ap.add_argument("--json", help="also write the result as JSON to this file")
    args = ap.parse_args(argv)
    try:
        cfg = load_config(Path(args.config))
        cfg.excluded = [Volatile(spec.strip(), [], "excluded by option") for v in args.exclude or []
                        for spec in v.split(",") if spec.strip()]
        _, ref = S.decode_capture(S.read_capture(args.reference))
        _, cand = S.decode_capture(S.read_capture(args.candidate))
    except (OSError, ValueError, KeyError, tomllib.TOMLDecodeError) as e:
        print(f"sessiondiff: {e}", file=sys.stderr)
        return EXIT_ERROR
    reports, notes = compare_captures(ref, cand, cfg, use_volatile=not args.no_volatile, by_type=args.by_type,
                                      tolerance=args.count_tolerance)
    args.excluded = [v.packet for v in cfg.excluded]
    print_report(reports, notes, args.reference, args.candidate, args)
    if args.json:
        Path(args.json).write_text(json.dumps(to_json(reports, notes), indent=1) + "\n")
    return EXIT_DIVERGENT if is_divergent(reports, notes) else EXIT_SAME


if __name__ == "__main__":
    sys.exit(main())
