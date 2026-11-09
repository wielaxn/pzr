#!/usr/bin/env python3
"""Accounts, refusals, kicks, bans, disconnects, split-screen join, second factor and admin packets on the stock server
(multiplayer research, written for this project; specs: spec/protocol/accounts-and-access.md and admin-tools.md).

    python3 tools/oracle/mp_access_run.py [--port 27644] [--only SCENARIO,...] [--check]

Starts a scratch stock dedicated server through tools/oracle/mp_run.py (nosteam, debug off, SafetyDisconnectDelay=3) and runs scenarios
one after the other. Every result is one JSON line appended to .local/golden/multiplayer/access/<run id>.jsonl as soon as it is known
(`kind`, `scenario`, `case`, values). --check runs only the cheap refusal scenarios (names starting with "refusal") and compares
them with .local/golden/multiplayer/access/golden_refusals.json (written by a normal run). Never touches ~/Zomboid.
"""
import argparse
import base64
import hashlib
import hmac
import json
import shutil
import socket
import sqlite3
import struct
import sys
import time
import traceback
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "ownership"))
from mp_run import MpRun, ADMIN_PASSWORD  # noqa: E402
import net_run  # noqa: E402
import login_probe as LP  # noqa: E402
import packets as P  # noqa: E402
from bot import Bot, BotError  # noqa: E402

OUT = ROOT / ".local" / "golden" / "multiplayer" / "access"
OUT.mkdir(parents=True, exist_ok=True)
ADMIN_USER = "admin"


class Recorder:
    def __init__(self, run_id):
        self.path = OUT / f"{run_id}.jsonl"
        self.f = open(self.path, "w")

    def put(self, scenario, case, **kw):
        row = {"scenario": scenario, "case": case, **kw}
        self.f.write(json.dumps(row, default=str) + "\n")
        self.f.flush()
        print(json.dumps(row, default=str)[:300], flush=True)


def totp(key_b32, t=None, step=30, digits=6):
    key = base64.b32decode(key_b32.replace(" ", "").upper() + "=" * (-len(key_b32) % 8))
    counter = struct.pack(">Q", int((t or time.time()) // step))
    h = hmac.new(key, counter, hashlib.sha1).digest()
    o = h[-1] & 0xF
    return str((struct.unpack(">I", h[o:o + 4])[0] & 0x7FFFFFFF) % (10 ** digits)).zfill(digits)


def raw_client(port, src="127.0.0.1"):
    c = LP.Client("127.0.0.1", port, lambda m: None)
    if src != "127.0.0.1":
        c.s.close()
        c.s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        c.s.bind((src, 0))
    c.connect()
    return c


def summary(c, since=0):
    """Compact list of the game packets a raw client received: (id, decoded or length)."""
    out = []
    for t, tid, n, st, d in c.received[since:]:
        if tid < 0:
            if tid == -0x15:
                out.append(("disconnect-notification", None))
            continue
        out.append((tid, d if tid in (102, 9, 10, 12, 115, 235) and d is not None else n))
    return out


def raw_login(port, user, plain, version="42.22.0", auth_type=1, src="127.0.0.1", wait=4.0, pwhash=None):
    c = raw_client(port, src)
    h = pwhash if pwhash is not None else LP.password_hash(plain)
    c.game(1, P.encode_body("c2s", 1, {"username": user, "password_hash": h, "client_version": version, "auth_type": auth_type}))
    c.pump(wait, until=lambda: any(r[1] in (102, 12) for r in c.received))
    return c


def dump_db(run, rec, tag):
    """Copy the user database and the player database and record their layout and rows."""
    for name, path in (("users", run.cache / "db" / "pzr_own.db"), ("players", run.cache / "Saves" / "Multiplayer" / "pzr_own" / "players.db")):
        if not path.exists():
            rec.put("db", f"{tag}.{name}", error="missing", path=str(path))
            continue
        tmp = run.cache / f"copy_{tag}_{name}.db"
        shutil.copy(path, tmp)
        con = sqlite3.connect(tmp)
        schema = [r[0] for r in con.execute("select sql from sqlite_master where sql is not null")]
        tables = [r[0] for r in con.execute("select name from sqlite_master where type='table'")]
        rows = {}
        for t in tables:
            cols = [r[1] for r in con.execute(f"pragma table_info({t})")]
            data = []
            for r in con.execute(f"select * from {t} limit 40"):
                data.append({c: (f"<blob {len(v)}>" if isinstance(v, bytes) else v) for c, v in zip(cols, r)})
            rows[t] = {"count": con.execute(f"select count(*) from {t}").fetchone()[0], "rows": data}
        rec.put("db", f"{tag}.{name}", schema=schema, tables=rows)
        con.close()


def pl_lua(user):
    return net_run.LUA_PLAYER + f"local p = pl('{user}') if not p then emit('missing') return end "


def drain(run, user):
    return len(run.taps[user])


def new_since(run, user, idx, ids=None):
    out = []
    for ts, t, body in run.taps[user][idx:]:
        if ids is None or t in ids:
            out.append((ts, t, body))
    return out


def decode(tid, body, d="s2c"):
    dec, st = P.decode_body(d, tid, body)
    return dec, st


# ----------------------------------------------------------------------------------------------------------- scenarios

def refusals(run, rec, port, tag="refusal"):
    """Login refusals with exact strings. Needs the bot 'newa' online (password pwnewa)."""
    cases = [
        ("wrong_password", dict(user="newa", plain="wrong")),
        ("case_variant_name", dict(user="NEWA", plain="pwnewa")),
        ("same_account_twice", dict(user="newa", plain="pwnewa")),
        ("empty_password_new", dict(user="emptyp", plain="")),
        ("version_mismatch", dict(user="vm1", plain="x", version="41.78.16")),
        ("version_no_dot_zero", dict(user="vm2", plain="x", version="42.22")),
        ("non_ascii", dict(user="Bär", plain="x")),
        ("name_one_char", dict(user="q", plain="x")),
        ("name_semicolon", dict(user="bad;name", plain="x")),
        ("name_dot", dict(user="a.b", plain="x")),
        ("name_at", dict(user="a@b", plain="x")),
        ("name_starts_admin", dict(user="adminx", plain="x")),
        ("name_33_chars", dict(user="n" * 33, plain="x")),
        ("name_32_chars_new", dict(user="m" * 32, plain="x")),
        ("name_with_space", dict(user="with space", plain="x")),
        ("auth_type_2_password_account", dict(user="newa", plain="pwnewa", auth_type=2)),
        ("auth_type_3_password_account", dict(user="newa", plain="pwnewa", auth_type=3)),
    ]
    got = {}
    for name, kw in cases:
        try:
            c = raw_login(port, wait=4.0, **kw)
            s = summary(c)
            den = [d for tid, d in s if tid == 102]
            ids = [x[0] if isinstance(x, tuple) else x for x in s]
            got[name] = den[0]["reason"] if den and isinstance(den[0], dict) else ("accepted:" + ",".join(str(i) for i in ids[:6]))
            c.s.close()
        except Exception as e:  # noqa: BLE001
            got[name] = f"error {e!r}"
        rec.put(tag, name, result=got[name], user=kw["user"])
    return got


def run_all(a):
    ini = ["SafetyDisconnectDelay=3", "SafetySystem=true"]
    port = a.port
    proxy = port + 100
    only = set(a.only.split(",")) if a.only else None
    want = (lambda n: only is None or n in only)
    with MpRun(port=port, ini=ini) as run:
        rec = Recorder(run.run_id)
        rec.put("meta", "start", run_id=run.run_id, port=port)

        def scenario(name):
            def deco(fn):
                if not want(name):
                    return fn
                t0 = time.time()
                try:
                    fn()
                except Exception as e:  # noqa: BLE001
                    rec.put("error", name, error=repr(e), tb=traceback.format_exc()[-600:])
                rec.put("meta", "done", name=name, seconds=round(time.time() - t0, 1))
                return fn
            return deco

        S = {}

        @scenario("setup")
        def _():
            S["admin"] = run.admin_bot()
            S["newa"] = run.bot("newa")
            S["ann"] = run.bot("ann")
            time.sleep(2)
            S["idle_start"] = time.time()
            if want("idle"):
                S["idle"] = run.bot("idle", update_idle_s=100000.0, update_moving_s=100000.0)
            rec.put("setup", "online", players=run.console("players", wait=1.0))
            dump_db(run, rec, "after_first_logins")

        @scenario("refusals")
        def _():
            if a.check:
                return
            S["refusals"] = refusals(run, rec, proxy)

        @scenario("refusals_after_adduser")
        def _():
            # whitelist semantics: Open true creates accounts on first login; Open false refuses unknown names.
            rec.put("whitelist", "adduser_console", out=run.console("adduser wl1 wlpw", wait=1.0))
            rec.put("whitelist", "adduser_console_nopass", out=run.console("adduser wl2", wait=1.0))
            run.console("changeoption Open false", wait=1.0)
            r = {}

            def closed_cases():
                for name, kw in (("closed_unknown_name", dict(user="stranger", plain="x")),
                                 ("closed_listed_correct_pw", dict(user="wl1", plain="wlpw")),
                                 ("closed_listed_wrong_pw", dict(user="wl1", plain="zzz")),
                                 ("closed_listed_nopass_account_empty", dict(user="wl2", plain="")),
                                 ("closed_listed_nopass_account_pw", dict(user="wl2", plain="abc")),
                                 ("closed_existing_user", dict(user="ann", plain="pwann"))):
                    c = raw_login(proxy, wait=5.0, **kw)
                    s = summary(c)
                    den = [d for tid, d in s if tid == 102]
                    r[name] = den[0]["reason"] if den and isinstance(den[0], dict) else "accepted:" + ",".join(str(x[0]) for x in s[:5])
                    rec.put("whitelist", name, result=r[name])
                    try:
                        c.s.close()
                    except Exception:  # noqa: BLE001
                        pass
            try:
                closed_cases()
                dump_db(run, rec, "after_adduser")
            finally:
                run.console("changeoption Open true", wait=1.0)
            c = raw_login(proxy, "stranger2", "x", wait=5.0)
            rec.put("whitelist", "reopened_new_name", result=[x[0] for x in summary(c)[:4]])
            c.s.close()

        @scenario("full")
        def _():
            n = run.console("players", wait=1.0)
            rec.put("full", "players", out=n)
            run.console("adduser obs1 obspw", wait=1.0)
            run.console("setaccesslevel obs1 observer", wait=1.0)
            run.console("adduser pri1 pripw", wait=1.0)
            run.console("setaccesslevel pri1 priority", wait=1.0)
            online = len(S)
            rec.put("full", "set_max", out=run.console("changeoption MaxPlayers 1", wait=1.0))
            res = {}
            for name, kw in (("user_when_full", dict(user="fulluser", plain="x")), ("priority_when_full", dict(user="pri1", plain="pripw")),
                             ("observer_when_full", dict(user="obs1", plain="obspw"))):
                c = raw_login(proxy, wait=5.0, **kw)
                s = summary(c)
                den = [d for tid, d in s if tid == 102]
                res[name] = den[0]["reason"] if den and isinstance(den[0], dict) else "accepted:" + ",".join(str(x[0]) for x in s[:4])
                rec.put("full", name, result=res[name])
                c.s.close()
                time.sleep(1)
            rec.put("full", "set_max_back", out=run.console("changeoption MaxPlayers 32", wait=1.0))

        @scenario("kick_ban")
        def _():
            v = run.bot("victim")
            i0 = drain(run, "victim")
            rec.put("kick", "console_kick_noreason", out=run.console("kick victim", wait=1.5))
            time.sleep(1.5)
            k = [(t, decode(t, b)[0]) for ts, t, b in new_since(run, "victim", i0, {115, 102})]
            rec.put("kick", "victim_packets", packets=k, closed=v.closed_reason, kicked=v.kicked)
            v.close()
            time.sleep(1)
            v = run.bot("victim")
            i0 = drain(run, "victim")
            rec.put("kick", "console_kick_reason", out=run.console("kick victim -r because", wait=1.5))
            time.sleep(1.0)
            rec.put("kick", "victim_packets_reason", packets=[(t, decode(t, b)[0]) for ts, t, b in new_since(run, "victim", i0, {115})])
            v.close()
            time.sleep(1)
            # ban by user name
            v = run.bot("victim")
            i0 = drain(run, "victim")
            rec.put("ban", "console_banuser_reason", out=run.console("banuser victim -r griefing", wait=1.5))
            time.sleep(1.0)
            rec.put("ban", "victim_packets", packets=[(t, decode(t, b)[0]) for ts, t, b in new_since(run, "victim", i0, {115})])
            v.close()
            c = raw_login(proxy, "victim", "pwvictim", wait=5.0)
            rec.put("ban", "relogin_banned", result=summary(c)[:3])
            c.s.close()
            rec.put("ban", "userlog_after", dump=None)
            dump_db(run, rec, "after_ban")
            rec.put("ban", "unbanuser", out=run.console("unbanuser victim", wait=1.0))
            c = raw_login(proxy, "victim", "pwvictim", wait=5.0)
            rec.put("ban", "relogin_unbanned", result=[x[0] for x in summary(c)[:5]])
            c.s.close()
            rec.put("ban", "banned_state_unknown_name", out=run.console("banuser neverseen", wait=1.0))
            c = raw_login(proxy, "neverseen", "x", wait=5.0)
            rec.put("ban", "relogin_preemptive_ban", result=summary(c)[:3])
            c.s.close()

        @scenario("ip_ban")
        def _():
            # the server sees 127.0.0.2 when the client socket is bound to it and talks to the server port directly
            b = Bot("127.0.0.1", port, "ipb", "pwipb", forename="ipb", surname="Mp", keep_packets=0)
            old = b.link.s
            s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            s.bind(("127.0.0.2", 0))
            s.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, 8 << 20)
            b.link.s = s
            old.close()
            b.connect(240)
            b.wait_for_world(120)
            rec.put("ipban", "online_from_127.0.0.2", ok=True)
            rec.put("ipban", "banuser_ip", out=run.console("banuser ipb -ip -r wallhack", wait=1.5))
            time.sleep(1.0)
            rec.put("ipban", "bot_state", kicked=b.kicked, closed=b.closed_reason)
            try:
                b.close()
            except Exception:  # noqa: BLE001
                pass
            dump_db(run, rec, "after_ipban")
            c = raw_login(port, "ipb2", "x", src="127.0.0.2", wait=5.0)
            rec.put("ipban", "other_name_same_ip", result=summary(c)[:3])
            c.s.close()
            c = raw_login(port, "ipb", "pwipb", src="127.0.0.1", wait=5.0)
            rec.put("ipban", "same_name_other_ip", result=summary(c)[:3])
            c.s.close()
            rec.put("ipban", "banip_console_127.0.0.2", out=run.console("banip 127.0.0.2", wait=1.0))
            rec.put("ipban", "unbanip", out=run.console("unbanip 127.0.0.2", wait=1.0))
            c = raw_login(port, "ipb3", "x", src="127.0.0.2", wait=5.0)
            rec.put("ipban", "after_unban", result=[x[0] for x in summary(c)[:4]])
            c.s.close()

        @scenario("reconnect")
        def _():
            r = run.bot("rec")
            time.sleep(2)
            out = run.lua(pl_lua("rec") + "p:getInventory():AddItem('Base.Axe') emit(string.format('x=%.2f y=%.2f items=%d', p:getX(), p:getY(), p:getInventory():getItems():size()))")
            rec.put("reconnect", "before", lua=out)
            r.walk_to(r.x + 6, r.y)
            time.sleep(6)
            out = run.lua(pl_lua("rec") + "emit(string.format('x=%.2f y=%.2f items=%d', p:getX(), p:getY(), p:getInventory():getItems():size()))")
            rec.put("reconnect", "after_walk", lua=out)
            idx = drain(run, "newa")
            t0 = time.time()
            r.close()
            for _ in range(20):
                time.sleep(0.5)
                got = [t for ts, t, b in new_since(run, "newa", idx, {105})]
                if got:
                    break
            rec.put("reconnect", "player_timeout_to_others", seconds=round(time.time() - t0, 1), n=len(got),
                    body=[decode(105, b)[0] for ts, t, b in new_since(run, "newa", idx, {105})])
            rec.put("reconnect", "players_console", out=run.console("players", wait=1.0))
            r2 = run.bot("rec")
            time.sleep(2)
            out = run.lua(pl_lua("rec") + "emit(string.format('x=%.2f y=%.2f items=%d', p:getX(), p:getY(), p:getInventory():getItems():size()))")
            rec.put("reconnect", "after_relogin", lua=out, bot_spawn=r2.spawn, bot_pos=(r2.x, r2.y), profile=getattr(r2, "profile_reply", None))
            r2.close()

        @scenario("safe_quit")
        def _():
            d = run.bot("dly")
            time.sleep(2)
            out = run.lua(pl_lua("dly") + "p:getSafety():setCooldown(10.0) emit('cooldown ' .. tostring(p:getSafety():getCooldown()))")
            rec.put("safequit", "cooldown_set", lua=out)
            idx = drain(run, "newa")
            t0 = time.time()
            d.close()
            c = None
            seen = None
            for k in range(40):
                time.sleep(0.5)
                got = new_since(run, "newa", idx, {105})
                if got and seen is None:
                    seen = time.time() - t0
                if k == 4:
                    c = raw_login(proxy, "dly", "pwdly", wait=3.0)
                    rec.put("safequit", "relogin_during_delay", result=summary(c)[:3])
                    c.s.close()
                if seen is not None:
                    break
            rec.put("safequit", "player_timeout_after_seconds", seconds=seen, delay_option=3)
            rec.put("safequit", "players_console_end", out=run.console("players", wait=1.0))

        @scenario("coop")
        def _():
            b = S["newa"]
            for case, body in (("stage1_index1", {"stage": 1, "index": 1, "name": "newa2", "x": 10640.5, "y": 9400.5}),
                               ("stage1_index1_again", {"stage": 1, "index": 1, "name": "newa3", "x": 10640.5, "y": 9400.5}),
                               ("stage1_index0_exists", {"stage": 1, "index": 0, "name": "newa4", "x": 1.0, "y": 1.0}),
                               ("stage1_empty_name", {"stage": 1, "index": 2, "name": "", "x": 1.0, "y": 1.0}),
                               ("stage1_name_in_use", {"stage": 1, "index": 2, "name": "ann", "x": 1.0, "y": 1.0}),
                               ("stage1_index4", {"stage": 1, "index": 4, "name": "z", "x": 1.0, "y": 1.0}),
                               ("stage2_no_login", {"stage": 2, "index": 3, "index2": 3, "range": 13, "flags": 0})):
                i0 = drain(run, "newa")
                run.send(b, 8, body)
                time.sleep(1.2)
                rec.put("coop", case, replies=[decode(9, bb)[0] for ts, t, bb in new_since(run, "newa", i0, {9})],
                        other=sorted({t for ts, t, bb in new_since(run, "newa", i0)} - {13, 14, 106, 87}))
            run.console("changeoption AllowCoop false", wait=1.0)
            i0 = drain(run, "newa")
            run.send(b, 8, {"stage": 1, "index": 2, "name": "newa5", "x": 1.0, "y": 1.0})
            time.sleep(1.2)
            rec.put("coop", "coop_disabled", replies=[decode(9, bb)[0] for ts, t, bb in new_since(run, "newa", i0, {9})])
            run.console("changeoption AllowCoop true", wait=1.0)

        @scenario("ping")
        def _():
            b = S["newa"]
            i0 = drain(run, "newa")
            run.send(b, 116, {"text": "10.1.2.3"})
            time.sleep(1.0)
            rec.put("ping", "server_ping_answer", replies=[decode(116, bb)[0] for ts, t, bb in new_since(run, "newa", i0, {116})])
            rec.put("ping", "online_players", n=len(run.console("players", wait=1.0)))
            run.console("changeoption PingLimit 1", wait=1.0)
            c = raw_login(proxy, "plim", "x", wait=6.0)
            rec.put("ping", "login_with_limit_1ms", result=[x[0] for x in summary(c)[:4]], rtt_ms=getattr(c, "rtt_ms", None))
            c.s.close()
            run.console("changeoption PingLimit 0", wait=1.0)

        @scenario("second_factor")
        def _():
            key = "JBSWY3DPEHPK3PXP"
            h = LP.password_hash("gkpw")
            # 10: register a key; the client sends the version number without the trailing .0
            for ver in ("42.22.0", "42.22"):
                c = raw_client(proxy)
                c.game(10, P.encode_body("c2s", 10, {"user": "gk1", "password": h, "key": key, "version": ver, "auth_type": 2}))
                c.pump(5, until=lambda: any(r[1] in (10, 102) for r in c.received))
                rec.put("google", f"register_key_version_{ver}", result=summary(c)[:5])
                c.s.close()
                time.sleep(1)
            # login with authType 2: expect the code request (12), then answer with the code (11)
            c = raw_login(proxy, "gk1", "gkpw", auth_type=2, pwhash=h, wait=6.0)
            rec.put("google", "login_type2", result=[x[0] for x in summary(c)[:5]])
            if any(r[1] == 12 for r in c.received):
                for case, code in (("wrong_code", "000000"), ("right_code", totp(key))):
                    c2 = raw_login(proxy, "gk1", "gkpw", auth_type=2, pwhash=h, wait=6.0)
                    n0 = len(c2.received)
                    c2.game(11, P.encode_body("c2s", 11, {"user": "gk1", "code": code}))
                    c2.pump(6, until=lambda: any(r[1] in (102, 117) for r in c2.received[n0:]))
                    rec.put("google", f"code_{case}", code=code, result=[x[0] for x in summary(c2, n0)[:6]])
                    c2.s.close()
                    time.sleep(2)
            c.s.close()
            # 11 from a fully connected player without a key
            b = run.bot("gkx")
            i0 = drain(run, "gkx")
            run.send(b, 11, {"user": "gkx", "code": "123456"})
            time.sleep(2)
            rec.put("google", "code_from_online_player_without_key", packets=[(t, decode(t, bb)[0]) for ts, t, bb in new_since(run, "gkx", i0, {102})], closed=b.closed_reason)
            dump_db(run, rec, "after_google")

        @scenario("admin_packets")
        def _():
            adm, ann, newa = S["admin"], S["ann"], S["newa"]
            ids = {}
            for who in ("admin", "ann", "newa"):
                out = run.lua(pl_lua(who) + "emit('id=' .. p:getOnlineID())")
                ids[who] = int(out[0].split("=")[1]) if out and "=" in out[0] else None
            rec.put("admin", "online_ids", ids=ids)
            # roles (236 -> 235) and network users (230 -> 228)
            i0 = drain(run, "admin")
            run.send(adm, 236, b"")
            run.send(adm, 230, b"")
            time.sleep(2)
            rolesp = new_since(run, "admin", i0, {235, 228})
            for ts, t, body in rolesp:
                dec, st = decode(t, body)
                rt = None
                if st == "ok" or dec:
                    try:
                        w = P.Writer()
                        P.CODECS[("s2c", t)][1](w, dec)
                        rt = bytes(w.b) == body
                    except Exception as e:  # noqa: BLE001
                        rt = repr(e)
                rec.put("admin", f"packet_{t}", status=st, len=len(body), roundtrip=rt,
                        summary=({"roles": [(r["name"], r["position"], len(r["capabilities"]), r["read_only"]) for r in dec["roles"]], "defaults": dec["defaults"],
                                  "users": [(u["user"], u["role"], u["auth"], u["online"], u["conn"], u["listed"], u["ip_ban"], u["steam_ban"], u["ping"], u["last"], u["display"]) for u in dec.get("users", [])]}
                                 if isinstance(dec, dict) and "roles" in dec else dec))
                if t == 235:
                    S["roles_dec"] = dec
            if "roles_dec" in S:
                rec.put("admin", "role_capabilities", roles={r["name"]: r["capabilities"] for r in S["roles_dec"]["roles"]})
            # a plain user sends admin packets: what happens
            u = run.bot("plain1")
            i0 = drain(run, "plain1")
            run.send(u, 236, b"")
            time.sleep(2.5)
            rec.put("admin", "user_requests_roles", packets=[(t, decode(t, bb)[0]) for ts, t, bb in new_since(run, "plain1", i0, {115, 102, 235})], closed=u.closed_reason, kicked=u.kicked)
            # teleport tools
            i0 = drain(run, "ann")
            run.send(adm, 233, {"action": 0, "user": "ann", "argument": ""})
            time.sleep(1.5)
            rec.put("admin", "teleport_user_to_me", to_ann=[(t, decode(t, bb)[0]) for ts, t, bb in new_since(run, "ann", i0, {223})],
                    refreshed_users_to_admin=bool([1 for ts, t, bb in new_since(run, "admin", i0, {228})]))
            i0 = drain(run, "admin")
            run.send(adm, 234, {"action": 0, "user": "newa", "argument": ""})
            time.sleep(1.5)
            rec.put("admin", "teleport_me_to_user", to_admin=[(t, decode(t, bb)[0]) for ts, t, bb in new_since(run, "admin", i0, {223})])
            i0 = drain(run, "admin")
            run.send(adm, 223, {"player": ids["admin"], "x": 10650.5, "y": 9410.5, "z": 0.0})
            time.sleep(1.5)
            rec.put("admin", "teleport_coordinates_packet", to_admin=[(t, decode(t, bb)[0]) for ts, t, bb in new_since(run, "admin", i0, {223})])
            # user log, warnings, tickets
            for case, tid, body in (("add_userlog", 239, {"user": "newa", "type": "AdminLog", "text": "note one"}),
                                    ("add_warning", 241, {"user": "newa", "reason": "spam", "amount": 2}),
                                    ("add_userlog_bad_type", 239, {"user": "newa", "type": "Nonsense", "text": "x"})):
                i0 = drain(run, "newa")
                run.send(adm, tid, body)
                time.sleep(1.2)
                rec.put("admin", case, to_target=[(t, decode(t, bb)[0]) for ts, t, bb in new_since(run, "newa", i0)
                                                    if t not in (13, 14, 106, 87, 45, 46, 47, 48, 49, 55, 51, 52, 53)][:5])
            i0 = drain(run, "admin")
            run.send(adm, 238, {"user": "newa"})
            time.sleep(1.5)
            for ts, t, body in new_since(run, "admin", i0, {238}):
                dec, st = decode(238, body)
                w = P.Writer()
                P.CODECS[("s2c", 238)][1](w, dec)
                rec.put("admin", "user_log_answer", status=st, roundtrip=bytes(w.b) == body, decoded=dec)
            i0 = drain(run, "admin")
            run.send(adm, 240, {"user": "newa", "type": "AdminLog", "text": "note one"})
            time.sleep(1.0)
            run.send(adm, 238, {"user": "newa"})
            time.sleep(1.5)
            for ts, t, body in new_since(run, "admin", i0, {238}):
                rec.put("admin", "user_log_after_remove", decoded=decode(238, body)[0])
            # tickets
            i0 = drain(run, "ann")
            run.send(ann, 255, {"author": "ann", "message": "I am stuck", "ticket": -1})
            time.sleep(1.5)
            rec.put("admin", "ticket_added_to_author", viewtickets=[decode(257, bb)[0] for ts, t, bb in new_since(run, "ann", i0, {257})])
            rec.put("admin", "ticket_message_for_admin", packets=[(t, len(bb)) for ts, t, bb in new_since(run, "admin", i0) if t not in (13, 14, 106, 87, 45, 46, 47, 48, 49, 55, 51, 52, 53)])
            i0 = drain(run, "admin")
            run.send(adm, 257, {"author": ""})
            time.sleep(1.2)
            tk = [decode(257, bb)[0] for ts, t, bb in new_since(run, "admin", i0, {257})]
            rec.put("admin", "tickets_all", tickets=tk)
            tid = tk[0]["tickets"][0]["id"] if tk and tk[0]["tickets"] else 1
            run.send(adm, 256, {"author": "ann", "ticket": tid})
            time.sleep(1.0)
            run.send(adm, 255, {"author": "admin", "message": "Try again later", "ticket": tid})
            time.sleep(1.0)
            i0 = drain(run, "admin")
            run.send(adm, 257, {"author": ""})
            time.sleep(1.2)
            rec.put("admin", "tickets_after_answer", tickets=[decode(257, bb)[0] for ts, t, bb in new_since(run, "admin", i0, {257})])
            run.send(adm, 258, {"ticket": tid})
            time.sleep(1.0)
            i0 = drain(run, "admin")
            run.send(adm, 257, {"author": ""})
            time.sleep(1.2)
            rec.put("admin", "tickets_after_remove", tickets=[decode(257, bb)[0] for ts, t, bb in new_since(run, "admin", i0, {257})])
            dump_db(run, rec, "after_tickets")
            # ban lists
            i0 = drain(run, "admin")
            run.send(adm, 259, b"")
            run.send(adm, 260, b"")
            time.sleep(1.5)
            for ts, t, body in new_since(run, "admin", i0, {259, 260}):
                rec.put("admin", f"ban_list_{t}", decoded=decode(t, body)[0])
            # ban actions through packet 232
            b2 = run.bot("tgt1")
            i0 = drain(run, "tgt1")
            run.send(adm, 232, {"action": 0, "user": "tgt1", "argument": ""})
            time.sleep(1.5)
            rec.put("admin", "kick_no_reason", to_target=[(t, decode(t, bb)[0]) for ts, t, bb in new_since(run, "tgt1", i0, {115})])
            b2.close()
            time.sleep(1)
            b2 = run.bot("tgt1")
            i0 = drain(run, "tgt1")
            run.send(adm, 232, {"action": 0, "user": "tgt1", "argument": "spamming"})
            time.sleep(1.5)
            rec.put("admin", "kick_with_reason", to_target=[(t, decode(t, bb)[0]) for ts, t, bb in new_since(run, "tgt1", i0, {115})])
            b2.close()
            time.sleep(1)
            for case, act, arg in (("ban", 1, "cheating"), ("unban", 2, "ok")):
                i0 = drain(run, "admin")
                run.send(adm, 232, {"action": act, "user": "tgt1", "argument": arg})
                time.sleep(1.5)
                rec.put("admin", f"232_{case}", refreshed=[t for ts, t, bb in new_since(run, "admin", i0, {228})])
            # network user actions (231): add, set password, reset password, set role, delete
            for case, act, user, arg in (("add", 0, "nu1", "nupass"), ("set_password", 4, "nu1", "other"), ("reset_password", 3, "nu1", ""),
                                         ("set_role", 5, "nu1", "gm"), ("set_role_bogus", 5, "nu1", "nonrole"), ("reset_totp", 2, "nu1", ""),
                                         ("delete", 1, "nu1", ""), ("delete_admin_self_rank", 1, "admin", "")):
                i0 = drain(run, "admin")
                run.send(adm, 231, {"action": act, "user": user, "argument": arg})
                time.sleep(1.2)
                rec.put("admin", f"231_{case}", answered=[t for ts, t, bb in new_since(run, "admin", i0, {228})])
                if case in ("add", "set_password", "reset_password", "set_role", "delete"):
                    dump_db(run, rec, f"after_231_{case}")
            # stats change (227)
            i0 = drain(run, "newa")
            body = {"player": ids["ann"], "admin": "admin", "display": "Annie", "forename": "Ann", "surname": "Mp", "profession": "base:unemployed",
                    "has_tag": 1, "tag": "[T]", "muted": 1, "color": [1.0, 0.5, 0.25], "show_tag": 1, "faction_pvp": 0}
            run.send(adm, 227, body)
            time.sleep(1.5)
            rec.put("admin", "change_stats_relay_to_other_player", relayed=[decode(227, bb)[0] for ts, t, bb in new_since(run, "newa", i0, {227})])
            rec.put("admin", "change_stats_ann_state", lua=run.lua(pl_lua("ann") + "emit(tostring(p:getDisplayName()) .. '|' .. tostring(p:isAllChatMuted()))"))
            # a user changing another player's stats (observer role has the dispatcher capability only)
            run.console("setaccesslevel newa observer", wait=1.0)
            time.sleep(2.6)
            body2 = dict(body, player=ids["ann"], display="ByObserver", muted=0)
            run.send(newa, 227, body2)
            time.sleep(1.5)
            rec.put("admin", "observer_changes_stats", lua=run.lua(pl_lua("ann") + "emit(tostring(p:getDisplayName()) .. '|' .. tostring(p:isAllChatMuted()))"), closed=newa.closed_reason)
            run.console("setaccesslevel newa user", wait=1.0)
            time.sleep(1)
            # inventory tools (221, 224, 225)
            run.console("additem ann Base.Axe 2", wait=1.0)
            time.sleep(1)
            i0 = drain(run, "admin")
            run.send(adm, 221, {"id": ids["ann"], "user": "ann"})
            time.sleep(1.5)
            inv = [decode(221, bb) for ts, t, bb in new_since(run, "admin", i0, {221})]
            if inv:
                dec, st = inv[0]
                w = P.Writer()
                P.CODECS[("s2c", 221)][1](w, dec)
                rec.put("admin", "inventory_dump", status=st, roundtrip=bytes(w.b) == [bb for ts, t, bb in new_since(run, "admin", i0, {221})][0],
                        count=dec.get("count"), items=dec.get("items")[:6], weight=dec.get("weight"), max_weight=dec.get("max_weight"))
                axes = [it for it in dec["items"] if it["type"] == "Axe"]
                if axes:
                    run.send(adm, 224, {"by_type": 0, "item_id": axes[0]["item_id"], "caller": ids["admin"], "target": ids["ann"]})
                    time.sleep(1.5)
                    rec.put("admin", "take_item_224", lua=run.lua(pl_lua("admin") + "emit('admin axes ' .. p:getInventory():getCountType('Base.Axe'))"))
                    rec.put("admin", "take_item_224_target", lua=run.lua(pl_lua("ann") + "emit('ann axes ' .. p:getInventory():getCountType('Base.Axe'))"))
                    i0 = drain(run, "ann")
                    if len(axes) > 1:
                        run.send(adm, 225, {"item_id": axes[1]["item_id"], "target": ids["ann"]})
                        time.sleep(1.2)
                        rec.put("admin", "remove_item_225", to_target=[(t, decode(t, bb)[0]) for ts, t, bb in new_since(run, "ann", i0, {225})],
                                lua=run.lua(pl_lua("ann") + "emit('ann axes ' .. p:getInventory():getCountType('Base.Axe'))"))
                run.send(adm, 224, {"by_type": 1, "type": "Base.Pen", "caller": ids["admin"], "target": ids["ann"]})
                time.sleep(1.2)
                rec.put("admin", "take_item_by_type_224", lua=run.lua(pl_lua("admin") + "emit('admin pens ' .. p:getInventory():getCountType('Base.Pen'))"))
            # 220 as seen by the target of the additem command
            i0 = drain(run, "ann")
            run.console("additem ann Base.Hammer", wait=1.0)
            time.sleep(1.0)
            rec.put("admin", "additem_220", packets=[(t, decode(t, bb)[0]) for ts, t, bb in new_since(run, "ann", i0, {220, 125})])
            # extra info (222): god mode for self by admin relayed to others
            i0 = drain(run, "ann")
            dec = {"player": ids["admin"], "role": S["roles_dec"]["roles"][-1] if "roles_dec" in S else None, "flags": [0] * 27}
            if dec["role"]:
                dec["flags"][3] = 1       # god mode
                dec["flags"][4] = 1       # invisible
                dec["flags"][17] = 1      # no clip
                run.send(adm, 222, dec)
                time.sleep(1.5)
                got = [(decode(222, bb)[0]) for ts, t, bb in new_since(run, "ann", i0, {222})]
                rec.put("admin", "extra_info_relay_to_other", n=len(got), flags=[g["flags"] for g in got] if got else None, role=[g["role"]["name"] for g in got] if got else None)
                rec.put("admin", "extra_info_state", lua=run.lua(pl_lua("admin") + "emit(tostring(p:isGodMod()) .. '|' .. tostring(p:isInvisible()) .. '|' .. tostring(p:isNoClip()))"))
            # a plain user asks for god mode
            u2 = run.bot("plain2")
            i0 = drain(run, "plain2")
            ou = run.lua(pl_lua("plain2") + "emit('id=' .. p:getOnlineID())")
            uid = int(ou[0].split("=")[1])
            d2 = {"player": uid, "role": S["roles_dec"]["roles"][1], "flags": [0] * 27}
            d2["flags"][3] = 1
            run.send(u2, 222, d2)
            time.sleep(2.5)
            rec.put("admin", "user_sets_god_mode", packets=[(t, decode(t, bb)[0]) for ts, t, bb in new_since(run, "plain2", i0, {115, 222})], closed=u2.closed_reason, kicked=u2.kicked)

        @scenario("death")
        def _():
            d = run.bot("mortal")
            time.sleep(2)
            i0 = drain(run, "mortal")
            out = run.lua(pl_lua("mortal") + "p:getBodyDamage():setOverallBodyHealth(0) p:setHealth(0) emit('set')")
            time.sleep(6)
            ev = [(t, len(bb)) for ts, t, bb in new_since(run, "mortal", i0) if t in (22, 24, 167, 168, 169, 170, 222, 115, 102, 53)]
            rec.put("death", "after_health_zero", lua=out, packets=ev[:30], isdead=run.lua(pl_lua("mortal") + "emit(tostring(p:isDead()))"))
            time.sleep(3)
            dump_db(run, rec, "after_death")
            try:
                d.close()
            except Exception:  # noqa: BLE001
                pass
            time.sleep(2)
            c = raw_login(proxy, "mortal", "pwmortal", wait=4.0)
            n0 = len(c.received)
            c.game(2, b"")
            c.game(4, P.encode_body("c2s", 4, {"player_index": 0}))
            c.pump(4)
            prof = [(t, tid, d2) for t, tid, n, st, d2 in c.received[n0:] if tid == 4]
            rec.put("death", "profile_after_death", profile=[(x[0], (dict(x[2], buffer=None) if isinstance(x[2], dict) else x[2])) for x in prof])
            c.s.close()

        @scenario("idle")
        def _():
            # the idle bot never sends a player update: how long until the server kicks it
            end = time.time() + 170
            idle = S.get("idle")
            if idle is None:
                return
            while time.time() < end and not idle.kicked and not idle.closed_reason:
                time.sleep(1)
            kt = None
            for ts, t, bb in run.taps["idle"]:
                if t == 115:
                    kt = round(ts - S["idle_start"], 1)
            rec.put("idle", "kick_time_since_login_s", seconds=kt, kicked=idle.kicked, closed=idle.closed_reason,
                    packets=[(t, decode(t, bb)[0]) for ts, t, bb in run.taps["idle"] if t == 115])
            rec.put("idle", "log", lines=[ln for ln in (run.cache / "server.log").read_text(errors="replace").splitlines() if "idle" in ln and ("Anti" in ln or "kick" in ln.lower())][-8:])

        @scenario("full1")
        def _():
            run.console("adduser obs1 obspw", wait=1.0)
            run.console("setaccesslevel obs1 observer", wait=1.0)
            run.console("adduser pri1 pripw", wait=1.0)
            run.console("setaccesslevel pri1 priority", wait=1.0)
            rec.put("full1", "set_max", out=run.console("changeoption MaxPlayers 1", wait=1.0))
            try:
                for name, kw in (("user_when_full", dict(user="fulluser", plain="x")), ("priority_when_full", dict(user="pri1", plain="pripw")),
                                 ("observer_when_full", dict(user="obs1", plain="obspw"))):
                    c = raw_login(proxy, wait=5.0, **kw)
                    s = summary(c)
                    den = [d for tid, d in s if tid == 102]
                    rec.put("full1", name, result=den[0]["reason"] if den and isinstance(den[0], dict) else "accepted:" + ",".join(str(x[0]) for x in s[:4]))
                    c.s.close()
                    time.sleep(1)
            finally:
                run.console("changeoption MaxPlayers 32", wait=1.0)

        @scenario("ping_reason")
        def _():
            run.console("changeoption PingLimit 1", wait=1.0)
            try:
                for k in range(3):
                    c = raw_login(proxy, f"plim{k}", "x", wait=6.0)
                    s = summary(c)
                    den = [d for tid, d in s if tid == 102]
                    rec.put("ping", f"login_with_limit_1ms_{k}", result=den[0]["reason"] if den and isinstance(den[0], dict) else "accepted:" + ",".join(str(x[0]) for x in s[:4]))
                    c.s.close()
            finally:
                run.console("changeoption PingLimit 0", wait=1.0)

        @scenario("connect_timeout")
        def _():
            c = raw_client(proxy)
            t0 = time.time()
            c.pump(60, until=lambda: any(r[1] == -0x15 for r in c.received))
            gone = any(r[1] == -0x15 for r in c.received)
            rec.put("timeout", "no_login_dropped_after_s", seconds=round(time.time() - t0, 1), dropped=gone)
            c.s.close()

        @scenario("admin_extra")
        def _():
            adm, ann = S["admin"], S["ann"]
            roles = None
            i0 = drain(run, "admin")
            run.send(adm, 236, b"")
            time.sleep(1.5)
            for ts, t, body in new_since(run, "admin", i0, {235}):
                roles = decode(235, body)[0]["roles"]
            ids = {}
            for who in ("admin", "ann"):
                out = run.lua(pl_lua(who) + "emit('id=' .. p:getOnlineID())")
                ids[who] = int(out[0].split("=")[1])
            i0 = drain(run, "ann")
            dec = {"player": ids["admin"], "role": roles[-1], "flags": [0] * 27}
            dec["flags"][3] = 1
            dec["flags"][4] = 1
            dec["flags"][17] = 1
            run.send(adm, 222, dec)
            time.sleep(1.5)
            got = [decode(222, bb)[0] for ts, t, bb in new_since(run, "ann", i0, {222})]
            rec.put("admin", "extra_info_relay_to_other", n=len(got), flags=[g["flags"] for g in got], role=[g["role"]["name"] for g in got])
            rec.put("admin", "extra_info_state", lua=run.lua(pl_lua("admin") + "emit(tostring(p:isGodMod()) .. '|' .. tostring(p:isInvisible()) .. '|' .. tostring(p:isNoClip()))"))
            u2 = run.bot("plain2")
            i0 = drain(run, "plain2")
            ou = run.lua(pl_lua("plain2") + "emit('id=' .. p:getOnlineID())")
            uid = int(ou[0].split("=")[1])
            d2 = {"player": uid, "role": roles[1], "flags": [0] * 27}
            d2["flags"][3] = 1
            run.send(u2, 222, d2)
            time.sleep(2.5)
            rec.put("admin", "user_sets_god_mode", packets=[(t, decode(t, bb)[0]) for ts, t, bb in new_since(run, "plain2", i0, {115, 222})], closed=u2.closed_reason, kicked=u2.kicked)
            v = run.bot("plain3")
            i0 = drain(run, "plain3")
            run.send(v, 227, {"player": uid, "admin": "plain3", "display": "Hax", "forename": "A", "surname": "B", "profession": "base:unemployed",
                              "has_tag": 0, "muted": 0, "color": [1.0, 1.0, 1.0], "show_tag": 0, "faction_pvp": 0})
            time.sleep(2.5)
            rec.put("admin", "user_changes_stats_227", packets=[(t, decode(t, bb)[0]) for ts, t, bb in new_since(run, "plain3", i0, {115})], closed=v.closed_reason, kicked=v.kicked)
            u3 = run.bot("plain4")
            i0 = drain(run, "plain4")
            run.send(u3, 223, {"player": 0, "x": 1.0, "y": 1.0, "z": 0.0})
            time.sleep(2.5)
            rec.put("admin", "user_sends_teleport_223", packets=[(t, decode(t, bb)[0]) for ts, t, bb in new_since(run, "plain4", i0, {115, 223})], closed=u3.closed_reason)
            u4 = run.bot("plain5")
            i0 = drain(run, "plain5")
            run.send(u4, 255, {"author": "plain5", "message": "ticket from user", "ticket": -1})
            time.sleep(2.0)
            rec.put("admin", "user_adds_ticket", packets=[(t, decode(t, bb)[0]) for ts, t, bb in new_since(run, "plain5", i0, {115, 257})], closed=u4.closed_reason)
            i0 = drain(run, "plain5")
            run.send(u4, 257, {"author": "plain5"})
            time.sleep(1.5)
            rec.put("admin", "user_lists_own_tickets", packets=[(t, decode(t, bb)[0]) for ts, t, bb in new_since(run, "plain5", i0, {115, 257})], closed=u4.closed_reason)
            ids_msgs = [(t, len(bb), bb[:80].hex()) for ts, t, bb in new_since(run, "admin", 0) if t in (118, 112)][-4:]
            rec.put("admin", "message_for_admin_packets_seen_by_admin", packets=ids_msgs)

        @scenario("quit")
        def _():
            i0 = drain(run, "admin")
            run.console("quit", wait=8.0)
            rec.put("quit", "packets_to_admin", packets=[(t, len(bb)) for ts, t, bb in new_since(run, "admin", i0, {108, 115, 102})], closed=S["admin"].closed_reason)
        rec.put("meta", "end")
        if not a.check:
            logs = sorted((run.cache / "Logs").glob("*user*.txt")) if (run.cache / "Logs").exists() else []
            for lg in logs[-1:]:
                rec.put("serverlog", lg.name, lines=lg.read_text(errors="replace").splitlines()[-60:])
    print("results in", rec.path)


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, default=27644)
    ap.add_argument("--only", default="")
    ap.add_argument("--check", action="store_true")
    run_all(ap.parse_args())
