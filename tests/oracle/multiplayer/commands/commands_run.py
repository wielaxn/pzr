#!/usr/bin/env python3
"""Run the server command battery on the stock dedicated server and record or check the answers (multiplayer research, written for this project).

    python3 tests/oracle/multiplayer/commands/commands_run.py --record [--port 27640] [--only GROUP[,GROUP]]
    python3 tests/oracle/multiplayer/commands/commands_run.py --check  [--port 27644] [--ids c01,c02 | --groups help,info] [--golden FILE]

Reads cases.tsv (channel, wait, line). Starts a scratch stock server (tools/oracle/mp_run.py: no Steam, RCON on port+2 with the password
"rconpw", the account "admin" with the password "pzr-own"), logs in three bots (admin, ann, bob), then runs every case through its channel:
C the server console, A / U a chat line typed by the admin account / by "ann" (packet 113, answer taken from the server-chat packet 273),
R the RCON TCP protocol, L a server Lua block for set-up. After the cases it runs the permission matrix: for each access level
(user, priority, observer, gm, moderator, admin) it sets "ann" to that level and types the probe commands in chat; the answer says
whether the command was allowed.

--record writes the full answers to .local/golden/multiplayer/commands/golden.jsonl (never committed). --check runs only the chosen
cases (default: the read-only, repeatable groups help, unknown, info plus the rcon group) on a fresh server and compares the
normalised answers with the golden file; exit status 1 when one differs. Never touches ~/Zomboid.
"""
import argparse
import json
import re
import socket
import struct
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
from mp_run import MpRun, ADMIN_PASSWORD  # noqa: E402
import packets as P  # noqa: E402

GOLDEN = ROOT / ".local" / "golden" / "multiplayer" / "commands" / "golden.jsonl"
RCON_PASSWORD = "rconpw"
CHECK_GROUPS = ["help", "unknown", "info", "rcon"]

MATRIX_ROLES = ["user", "priority", "observer", "gm", "moderator", "admin"]
MATRIX_PROBES = [
    "/players", "/showoptions", "/godmod -false", "/invisible -false", "/noclip -false", "/teleportto 10650,9410,0", "/teleport bob",
    "/teleportplayer bob ann", "/additem ann Base.Pen", "/addxp ann Cooking=1", "/removeitem Base.Pen 1", "/alarm", "/chopper stop",
    "/gunshot", "/startrain 5", "/stoprain", "/thunder ann", "/lightning ann", "/createhorde 1", "/kick nobody", "/banuser nobody",
    "/unbanuser nobody", "/servermsg m", "/save", "/changeoption PVP true", "/reloadoptions", "/setaccesslevel nobody user",
    "/adduser mx pw", "/addsteamid 76561198000000009", "/addvehicle Base.CarNormal", "/stats help", "/log All Debug", "/setTimeSpeed 1",
    "/voiceban nobody -true", "/addtosafehouse Hut nobody", "/removezombies", "/remove animals", "/worldgen status", "/debugplayer nobody",
    "/checkModsNeedUpdate", "/removemapsymbolsforuser nobody", "/stopweather", "/startstorm 1", "/addkey 5", "/list animals",
    "/clear", "/help", "/roll 6",
]


def load_cases(path=HERE / "cases.tsv"):
    group, n, out = "x", 0, []
    for line in path.read_text().splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        ch, wait, text = (line.split("\t", 2) + ["", ""])[:3]
        if ch == "Z":
            group, n = text.lstrip("@"), 0
            continue
        n += 1
        out.append({"id": f"{group}{n:02d}", "group": group, "channel": ch, "wait": float(wait), "line": text})
    return out


class Rcon:
    """Source RCON over TCP (little endian: size, id, type, body, two zero bytes)."""
    def __init__(self, port, password=RCON_PASSWORD):
        self.s = socket.create_connection(("127.0.0.1", port), timeout=10)
        self.password = password

    def send(self, rid, typ, body):
        data = struct.pack("<ii", rid, typ) + body.encode() + b"\0\0"
        self.s.sendall(struct.pack("<i", len(data)) + data)

    def recv_packet(self):
        head = self._exact(4)
        size = struct.unpack("<i", head)[0]
        data = self._exact(size)
        rid, typ = struct.unpack("<ii", data[:8])
        return rid, typ, data[8:-2].decode(errors="replace")

    def _exact(self, n):
        buf = b""
        while len(buf) < n:
            chunk = self.s.recv(n - len(buf))
            if not chunk:
                raise EOFError("closed")
            buf += chunk
        return buf

    def auth(self):
        self.send(7, 3, self.password)
        return [self.recv_packet() for _ in range(2)]

    def exec(self, line, rid=11, wait=1.5):
        self.send(rid, 2, line)
        self.s.settimeout(wait)
        out = []
        try:
            while True:
                out.append(self.recv_packet())
        except (socket.timeout, EOFError):
            pass
        self.s.settimeout(10)
        return out


def chat_answer(run, bot, user, line, wait):
    t0 = time.time()
    run.send(bot, 113, {"text": line})
    time.sleep(wait)
    msgs = []
    for ts, t, body in run.taps[user]:
        if ts >= t0 and t == 273:
            d, st = P.decode_body("s2c", 273, body)
            msgs.append(d.get("text", "") if isinstance(d, dict) else "")
    return msgs


class Battery:
    def __init__(self, run, rcon_port):
        self.run, self.rcon_port, self.rows = run, rcon_port, []
        self.rcon = None

    def record(self, case, answer, extra=None):
        row = {"id": case["id"], "group": case["group"], "channel": case["channel"], "line": case["line"], "answer": answer}
        if extra:
            row.update(extra)
        self.rows.append(row)
        print(json.dumps(row)[:260], flush=True)

    def run_case(self, case, bots):
        ch, line, wait = case["channel"], case["line"], case["wait"]
        if ch == "C":
            self.record(case, self.run.console(line, wait=wait))
        elif ch == "L":
            self.record(case, self.run.lua(line))
        elif ch in ("A", "U"):
            user = "admin" if ch == "A" else "ann"
            self.record(case, chat_answer(self.run, bots[user], user, line, wait))
        elif ch == "R":
            if self.rcon is None:
                self.rcon = Rcon(self.rcon_port)
                self.record({"id": "rcon_auth", "group": "rcon", "channel": "R", "line": "<auth>"}, [list(x) for x in self.rcon.auth()])
            ans = self.rcon.exec(line)
            self.record(case, [[a, b, c] for a, b, c in ans])

    def matrix(self, bots):
        for role in MATRIX_ROLES:
            self.run.console(f"setaccesslevel ann {role}", wait=1.0)
            time.sleep(2.6)
            for probe in MATRIX_PROBES:
                case = {"id": f"matrix.{role}.{probe[1:].split()[0]}", "group": "matrix", "channel": "U", "line": probe, "wait": 0.7}
                wait = 3.2 if probe.startswith("/save") else 0.7
                self.record(case, chat_answer(self.run, bots["ann"], "ann", probe, wait), {"role": role})


LOG_PREFIX = re.compile(r"^(LOG|WARN|ERROR|DEBUG|TRACE)\s*:\s*\w+\s+f:\d+ st:[\d,]+> ")
VOLATILE_OPTIONS = ("ResetID", "ServerPlayerID", "DefaultPort", "UDPPort", "RCONPort", "Seed")


def clean(ans):
    """The answer without the server log prefix, the echo of the typed line and the values that differ between runs."""
    out = []
    for a in ans:
        if isinstance(a, str):
            if "command entered via" in a:
                continue
            a = LOG_PREFIX.sub("", a)
            if re.match(r"^\* \d+ ", a):          # one line per animal of the server: the animals differ between runs
                continue
            a = re.sub(r"@[0-9a-f]{3,8}", "@H", a)
            a = re.sub(r"\d+\.\d+ ms", "<ms>", a)
            a = re.sub(r"new seed: \d+", "new seed: N", a)
            for k in VOLATILE_OPTIONS:
                a = re.sub(rf"\* {k}=\S*", f"* {k}=V", a)
                a = re.sub(rf"\\n\* {k}=[^\\]*", f"\\n* {k}=V", a)
            if a.startswith(("WeatherPeriod", "Saving", "SaveAll")):
                continue
        out.append(a)
    return out


def normalise(ans):
    """Remove volatile parts so that two runs compare equal."""
    text = json.dumps(clean(ans))
    text = re.sub(r"\b\d{2}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}[.,\d]*", "<time>", text)
    text = re.sub(r"\d{13}", "<ms>", text)
    for k in VOLATILE_OPTIONS:
        text = re.sub(rf"\\n\* {k}=[^\\]*", f"\\n* {k}=V", text)
    return text


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--record", action="store_true")
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--port", type=int, default=27640)
    ap.add_argument("--only", default="")
    ap.add_argument("--groups", default="")
    ap.add_argument("--ids", default="")
    ap.add_argument("--golden", default=str(GOLDEN))
    ap.add_argument("--no-matrix", action="store_true")
    a = ap.parse_args()
    cases = load_cases()
    if a.check:
        groups = a.groups.split(",") if a.groups else CHECK_GROUPS
        ids = set(a.ids.split(",")) if a.ids else None
        cases = [c for c in cases if (ids and c["id"] in ids) or (not ids and c["group"] in groups)]
    elif a.only:
        want = set(a.only.split(","))
        cases = [c for c in cases if c["group"] in want]
    rport = a.port + 2
    ini = [f"RCONPort={rport}", f"RCONPassword={RCON_PASSWORD}"]
    with MpRun(port=a.port, ini=ini) as run:
        bat = Battery(run, rport)
        bots = {"admin": run.admin_bot(), "ann": run.bot("ann"), "bob": run.bot("bob")}
        time.sleep(3)
        for case in cases:
            if a.check and case["group"] == "rcon" and case["line"] not in ("players", "help kick", "nosuchcommand", ""):
                continue
            bat.run_case(case, bots)
        if a.record and not a.no_matrix and (not a.only or 'matrix' in a.only.split(',')):
            bat.matrix(bots)
        rows = bat.rows
    if a.record:
        Path(a.golden).parent.mkdir(parents=True, exist_ok=True)
        if a.only and Path(a.golden).exists():       # a partial run replaces only the rows with the same ids
            old = {json.loads(ln)["id"]: ln for ln in Path(a.golden).read_text().splitlines()}
            for r in rows:
                old[r["id"]] = json.dumps(r)
            Path(a.golden).write_text("".join(v + "\n" for v in old.values()))
        else:
            Path(a.golden).write_text("".join(json.dumps(r) + "\n" for r in rows))
        print(f"recorded {len(rows)} rows to {a.golden}")
        return 0
    gold = {}
    for ln in Path(a.golden).read_text().splitlines():
        r = json.loads(ln)
        gold[r["id"]] = r
    bad = 0
    for r in rows:
        g = gold.get(r["id"])
        if g is None or normalise(g["answer"]) != normalise(r["answer"]):
            bad += 1
            print("DIFF", r["id"], r["line"], "\n  golden:", g and g["answer"], "\n  now:   ", r["answer"])
    print(f"checked {len(rows)} cases, {bad} differ")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
