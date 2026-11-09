#!/usr/bin/env python3
"""Multiplayer research harness on the stock dedicated server (spec writer research, written for this project).

Builds on tests/oracle/ownership/net_run.py (scratch server with the command mod PzrOwn.lua, logging proxy, bots) and adds what the
multiplayer research needs:

* a slot lock, so at most two scratch servers of this research run at once (`.local/mp-slot-N.lock`, flock; waits);
* `console(text)`: a line typed on the server console (stdin), returns the server log lines written in the next
  `wait` seconds (the server prints the command output on its console);
* `admin_bot(...)`: a bot that logs in as the account `admin` (password given by `-adminpassword`);
* `bot(user, password=...)` with any password and `expect_refusal(user, password)` for login refusals;
* `ini`, `sandbox` and `options` overrides, `--debug` (admin tools need debug off, anti-cheat tests need it on);
* `rcon(...)` when the ini turns RCON on (RCONPort, RCONPassword).

    from mp_run import MpRun
    with MpRun(port=27610, ini=["PVP=true"]) as run:
        a = run.bot("ann"); b = run.bot("bob")
        print(run.console("players"))

Never touches ~/Zomboid; stops the server by its exact process group. Python 3.11+, standard library only.
"""
import argparse
import fcntl
import os
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "ownership"))
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
import net_run  # noqa: E402
import own_run  # noqa: E402
from bot import Bot, BotError  # noqa: E402

SLOTS = 2
ADMIN_PASSWORD = "pzr-own"


class SlotLock:
    def __init__(self, wait_s=3600):
        self.fd = None
        deadline = time.time() + wait_s
        while self.fd is None:
            for n in range(SLOTS):
                fd = os.open(ROOT / ".local" / f"mp-slot-{n}.lock", os.O_RDWR | os.O_CREAT, 0o644)
                try:
                    fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    os.ftruncate(fd, 0)
                    os.pwrite(fd, f"pid {os.getpid()} {Path(sys.argv[0]).name}\n".encode(), 0)
                    self.fd = fd
                    return
                except BlockingIOError:
                    os.close(fd)
            if time.time() > deadline:
                raise SystemExit("no multiplayer research server slot free")
            time.sleep(3)

    def release(self):
        if self.fd is not None:
            os.close(self.fd)
            self.fd = None


class MpRun(net_run.NetRun):
    def __init__(self, port, ini=(), sandbox=None, debug=False, keep_scratch=False, slot_wait=3600):
        self.slot = SlotLock(slot_wait)
        args = argparse.Namespace(port=port, ini=list(ini), debug=debug, keep_scratch=keep_scratch, label="mp")
        if sandbox:
            own_run.SANDBOX = sandbox       # the Lua text inside SandboxVars = { ... } (one line of key = value pairs)
        super().__init__(args)
        self.console_pos = 0

    def __enter__(self):
        self.start_server()
        self.event("server_up", run_id=self.run_id, port=self.args.port)
        return self

    def __exit__(self, *exc):
        self.close()
        self.slot.release()

    # --- console -------------------------------------------------------------------------------------------
    def console(self, text, wait=2.0):
        """Type a line on the server console; returns the log lines that appeared in the next `wait` seconds."""
        log = self.cache / "server.log"
        before = log.stat().st_size if log.exists() else 0
        self.proc.stdin.write((text + "\n").encode())
        self.proc.stdin.flush()
        time.sleep(wait)
        data = log.read_bytes()[before:].decode(errors="replace") if log.exists() else ""
        return [ln for ln in data.splitlines() if ln.strip()]

    # --- bots --------------------------------------------------------------------------------------------------
    def bot(self, user, password=None, **kw):
        """A logged-in bot (character created) with the proxy tap installed; the password defaults to 'pw'+user."""
        pw = "pw" + user if password is None else password
        b = Bot("127.0.0.1", self.args.port + net_run.PROXY_OFFSET, user, pw, forename=user, surname="Mp", keep_packets=0, **kw)
        tap = self.taps[user] = []
        orig = b._handle

        def tapped(t, body, _orig=orig, _tap=tap):
            _tap.append((time.time(), t, bytes(body)))
            return _orig(t, body)
        b._handle = tapped
        b.connect(240)
        if kw.get("request_chunks", True):
            ok = b.wait_for_world(240)
        else:                       # no chunks are asked for, so "the world is loaded" never becomes true: wait a moment instead
            time.sleep(2.0)
            ok = True
        self.event("bot_in_world", user=user, ok=ok, pos=(round(b.x, 2), round(b.y, 2)), online_id=b.online_id)
        self.bots.append(b)
        return b

    def admin_bot(self, **kw):
        return self.bot("admin", password=ADMIN_PASSWORD, **kw)

    def expect_refusal(self, user, password, **kw):
        """Try to log in; returns the refusal text (or None when the login was accepted, the bot is then closed)."""
        b = Bot("127.0.0.1", self.args.port + net_run.PROXY_OFFSET, user, password, forename=user, surname="Mp", keep_packets=0, **kw)
        try:
            b.connect(60)
        except BotError as e:
            return str(e)
        finally:
            try:
                b.close()
            except Exception:  # noqa: BLE001
                pass
        return None

    def count_since(self, user, t0, ids=None):
        out = {}
        for ts, t, _ in self.since(user, t0, ids):
            out[t] = out.get(t, 0) + 1
        return dict(sorted(out.items()))


if __name__ == "__main__":
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 27610
    with MpRun(port) as run:
        print("console players:", run.console("players"))
        a = run.bot("ann")
        print("console players:", run.console("players"))
        print("lua:", run.lua("emit('hello')"))
