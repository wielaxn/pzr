#!/usr/bin/env python3
"""Chat experiments on the stock dedicated server (spec/protocol/chat.md): the chat set-up at join, who receives each channel and from
what distance, text rules, the whisper chats, role-driven admin chat membership, speech colour, world and admin messages, slash
commands, the bad-word filter. Run: python3 tools/oracle/mp_people_chat.py [--port 27620]. Results: .local/golden/multiplayer/people/chat-*.jsonl.
Three bots (ann, bob and the admin account) on one scratch server, default options except a bad-word list file.
"""
import argparse
import os
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from mp_people_common import *  # noqa: F401,F403,E402
from mp_run import MpRun  # noqa: E402
import packets as P  # noqa: E402

SCRATCH = Path(os.environ.get("MP_SCRATCH", "/tmp/claude-1000/-home-user-Desktop-horse-pzr/2f2e5ce2-0694-444d-90f7-cd9af2880896/scratchpad"))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, default=27620)
    args = ap.parse_args()
    log = Log("chat")
    SCRATCH.mkdir(parents=True, exist_ok=True)
    bad = SCRATCH / "badwords.txt"
    bad.write_text("zork\nblargh\n")
    with MpRun(args.port, ini=[f"BadWordListFile={bad}"], debug=False) as run:
        t_start = time.time()
        ann = run.bot("ann")
        bob = run.bot("bob")
        adm = run.admin_bot()
        users = ["ann", "bob", "admin"]
        ids = {u: player_id(run, u) for u in users}
        log("online_ids", ids=ids)

        # 1. chat set-up at join
        for u in users:
            rows = []
            first = None
            for ts, t, body in run.taps[u]:
                if t in (269, 270, 271, 275, 276, 277, 278):
                    first = first or ts
                    rows.append({"dt": round(ts - first, 3), "type": t, "body": dec("s2c", t, body), "len": len(body)})
            log("join_packets", user=u, rows=rows)
        chat_ids = {}
        for ts, t, body in run.taps["ann"]:
            if t == 270:
                d = dec("s2c", 270, body)
                chat_ids[d["chat_type"]] = d["chat"]
        log("chat_ids", ids=chat_ids)
        # world entry order: first time of each type relative to the 269 packet
        order = []
        t269 = next(ts for ts, t, _ in run.taps["ann"] if t == 269)
        seen_t = set()
        for ts, t, _ in run.taps["ann"]:
            if ts >= t269 and t not in seen_t and ts - t269 < 5:
                seen_t.add(t)
                order.append((t, round(ts - t269, 3)))
        log("first_packet_order_after_269", order=order)

        # 2. put bob and admin near ann
        ax, ay, az = where(run, "ann")
        bob._set_position(ax + 3, ay, az)
        adm._set_position(ax, ay + 3, az)
        time.sleep(3)
        log("positions", ann=where(run, "ann"), bob=where(run, "bob"), admin=where(run, "admin"))

        def say(sender, who, cid, text, tail=None, wait=1.3, extra=None):
            """Send a chat line as `who` through `sender`; returns what each other bot received."""
            body = {"chat": cid, "author": who, "text": text}
            if tail is not None:
                body["_tail"] = tail
            t0 = time.time()
            run.send(sender, 272, body)
            time.sleep(wait)
            got = {u: seen(run, u, t0, {273, 278}) for u in users}
            return t0, got

        TAIL_GENERAL = "00"
        # 3. delivery matrix
        cases = [
            ("general", chat_ids.get(0), "ann", "hello general", TAIL_GENERAL),
            ("say", chat_ids.get(2), "ann", "hello say", None),
            ("shout", chat_ids.get(3), "ann", "hello shout", None),
            ("radio (member, no range)", chat_ids.get(6), "ann", "hello radio", (93200).to_bytes(4, "big").hex() + "010100"),
            ("admin chat as non-member", chat_ids.get(7), "ann", "hello admin", None),
            ("server chat as member", chat_ids.get(8), "ann", "hello server", "0000"),
            ("unknown id 999", 999, "ann", "nobody home", None),
            ("negative id", -1, "ann", "negative", None),
            ("forged author bob via ann", chat_ids.get(0), "bob", "forged", TAIL_GENERAL),
            ("author in other case", chat_ids.get(0), "ANN", "caps author", TAIL_GENERAL),
            ("empty author", chat_ids.get(0), "", "no author", TAIL_GENERAL),
        ]
        for label, cid, who, text, tail in cases:
            if cid is None:
                log("chat", label=label, skipped=True)
                continue
            t0, got = say(ann, who, cid, text, tail)
            log("chat", label=label, chat=cid, author=who, got={u: g for u, g in got.items()}, ann_types=types_since(run, "ann", t0))
        # admin chat as the admin
        if chat_ids.get(7) is not None:
            t0, got = say(adm, "admin", chat_ids[7], "admin to admin", None)
            log("chat", label="admin chat as admin (only member)", chat=chat_ids[7], got=got)

        # 4. text rules (general chat; bob receives)
        gid = chat_ids.get(0)
        texts = ["", " ", "  padded  ", "a" * 200, "b" * 201, "c" * 1024, "d" * 5000, "line1\nline2", "tab\there",
                 "<RGB:1,0,0>red", "[img=music] [col=255,0,0]x", "*music*", "emoji \U0001F600 日本語", "ctl\x01\x07x", "/roll 6", "a<b>c&amp;d"]
        for text in texts:
            t0, got = say(ann, "ann", gid, text, TAIL_GENERAL, wait=1.0)
            rec = [{"dt": g["dt"], "text": g["body"].get("text") if isinstance(g["body"], dict) else None} for g in got["bob"] if g["type"] == 273]
            log("text_rule", sent_len=len(text), sent_repr=text[:40], bob_got_len=[len(r["text"] or "") for r in rec],
                bob_repr=[(r["text"] or "")[:40] for r in rec], kicked=bool(run.kicked(ann)))

        # 5. burst
        t0 = time.time()
        for i in range(60):
            run.send(ann, 272, {"chat": gid, "author": "ann", "text": f"burst {i}", "_tail": TAIL_GENERAL})
        time.sleep(4)
        got = [g for g in seen(run, "bob", t0, {273})]
        log("burst", sent=60, bob_got=len(got), first=got[0]["dt"] if got else None, last=got[-1]["dt"] if got else None, kicked=bool(run.kicked(ann)))

        # 6. bad words
        for text in ["you zork person", "ZORK", "z.o.r.k", "zo*rk", "azorkb", "clean text", "blarghzork", "zork zork"]:
            t0, got = say(ann, "ann", gid, text, TAIL_GENERAL, wait=1.0)
            log("badword", sent=text, bob_got=[g["body"].get("text") for g in got["bob"] if g["type"] == 273], kicked=bool(run.kicked(ann)))

        # 7. whisper chats
        def whisper(frm, who, to):
            t0 = time.time()
            run.send(frm, 274, {"author": who, "destination": to})
            time.sleep(1.5)
            return t0, {u: seen(run, u, t0, {270, 275, 278, 271}) for u in users}
        t0, got = whisper(ann, "ann", "bob")
        log("whisper_start", got=got)
        wid = next((g["body"]["chat"] for g in got["ann"] if g["type"] == 270 and g["body"]["chat_type"] == 1), None)
        if wid is not None:
            t0, got = say(ann, "ann", wid, "psst from ann")
            log("whisper_msg_ann_to_bob", chat=wid, got=got)
            t0, got = say(bob, "bob", wid, "reply from bob")
            log("whisper_msg_bob_to_ann", chat=wid, got=got)
            t0, got = say(adm, "admin", wid, "admin intrudes")
            log("whisper_msg_non_member", chat=wid, got=got)
        t0, got = whisper(ann, "ann", "bob")
        log("whisper_start_again", got=got)
        t0, got = whisper(ann, "ann", "BOB")
        log("whisper_start_other_case", got=got)
        t0, got = whisper(ann, "ann", "ann")
        log("whisper_start_self", got=got)
        t0, got = whisper(ann, "ann", "nobody")
        log("whisper_missing", got=got)
        t0, got = whisper(ann, "bob", "admin")
        log("whisper_forged_author", got=got)

        # 8. speech colour (213)
        t0 = time.time()
        run.send(ann, 213, {"player": 0, "r": 0.25, "g": 0.5, "b": 0.75})
        time.sleep(1.5)
        log("text_color", bob=seen(run, "bob", t0, {213}), admin=seen(run, "admin", t0, {213}), ann=seen(run, "ann", t0, {213}))

        # 9. range deliveries: bob at distances from ann
        def set_dist(bot, d, dz=0):
            cx, cy, cz = where(run, "bob")
            ax, ay, az = where(run, "ann")
            # steps of at most 12 tiles per second
            tx, ty = ax + d, ay
            while abs(tx - bot.x) > 12:
                bot._set_position(bot.x + (12 if tx > bot.x else -12), bot.y, bot.z)
                time.sleep(1.2)
            bot._set_position(tx, ty, az + dz)
            time.sleep(2.0)
            bx, by, bz = where(run, "bob")
            return round(((bx - ax) ** 2 + (by - ay) ** 2) ** 0.5, 2), bz - az

        # move the admin away so it does not confuse the ranges
        adm._set_position(ax + 200, ay, az)
        time.sleep(2)
        rows = []
        for d in (5, 15, 25, 29.5, 29.9, 30.1, 30.5, 40, 55, 59.5, 59.9, 60.1, 61, 80):
            dist, dz = set_dist(bob, d)
            row = {"want": d, "dist": dist}
            for name, cid, tail in (("say", chat_ids[2], None), ("shout", chat_ids[3], None), ("general", chat_ids[0], TAIL_GENERAL)):
                t0 = time.time()
                run.send(ann, 272, {"chat": cid, "author": "ann", "text": f"{name} {d}", **({"_tail": tail} if tail else {})})
                time.sleep(1.0)
                row[name] = len([g for g in seen(run, "bob", t0, {273})])
            rows.append(row)
            log("range", **row, kicked=bool(run.kicked(bob)))
        dist, dz = set_dist(bob, 10, dz=4)
        for name, cid in (("say", chat_ids[2]), ("shout", chat_ids[3])):
            t0 = time.time()
            run.send(ann, 272, {"chat": cid, "author": "ann", "text": "z test"})
            time.sleep(1.0)
            log("range_z", name=name, dist=dist, dz=dz, got=len(seen(run, "bob", t0, {273})))
        set_dist(bob, 3)

        # 10. role-driven admin chat
        t0 = time.time()
        out = run.console('setaccesslevel "bob" "admin"', wait=3)
        log("console_setaccess", out=out, bob=seen(run, "bob", t0, {270, 271, 275, 276}))
        if chat_ids.get(7) is not None:
            t0, got = say(adm, "admin", chat_ids[7], "now two admins")
            log("chat", label="admin chat with two members", got=got)
        t0 = time.time()
        out = run.console('setaccesslevel "bob" "user"', wait=3)
        log("console_unsetaccess", out=out, bob=seen(run, "bob", t0, {270, 271, 275, 276}))

        # 11. world message 112 (admin), ticket 255 -> 109
        t0 = time.time()
        run.send(adm, 112, {"username": "admin", "message": "world hello"})
        time.sleep(1.5)
        log("world_message_admin", ann=seen(run, "ann", t0, {112}), bob=seen(run, "bob", t0, {112}), admin=seen(run, "admin", t0, {112}),
            ann_chat=seen(run, "ann", t0, {273}))
        t0 = time.time()
        w = P.Writer()
        w.utf("ann"); w.utf("help me please"); w.i32(-1)
        run.send(ann, 255, bytes(w.b))
        time.sleep(2)
        log("ticket_109", admin=seen(run, "admin", t0, {109}), ann=seen(run, "ann", t0, {109}), admin_types=types_since(run, "admin", t0),
            ann_types=types_since(run, "ann", t0))

        # 12. slash commands
        for cmd in ["/roll 6", "/roll 0", "/roll abc", "/roll -5", "/roll 1000000", "/roll", "/ROLL 6", "!roll 6", "/card", "/dragons", "/dance",
                    "/safehouse", "/safehouse release", "/help", "/changepwd", "/players", "/nonsense", "/", "//", "/servermsg hi there"]:
            t0 = time.time()
            run.send(ann, 113, {"text": cmd})
            time.sleep(1.4)
            log("command", cmd=cmd, ann=seen(run, "ann", t0, {273}), bob=seen(run, "bob", t0, {273}), admin=seen(run, "admin", t0, {273}),
                kicked=bool(run.kicked(ann)))
        t0 = time.time()
        run.send(adm, 113, {"text": "/servermsg hello everyone"})
        time.sleep(1.5)
        log("command_servermsg_admin", ann=seen(run, "ann", t0, {273}), bob=seen(run, "bob", t0, {273}), admin=seen(run, "admin", t0, {273}))
        t0 = time.time()
        out = run.console("servermsg \"console says hi\"", wait=2)
        log("console_servermsg", out=out, ann=seen(run, "ann", t0, {273}))
        # roll randomness: 40 rolls of d6
        rolls = []
        for _ in range(40):
            t0 = time.time()
            run.send(ann, 113, {"text": "/roll 6"})
            time.sleep(0.5)
            for g in seen(run, "ann", t0, {273}):
                rolls.append(g["body"]["text"])
        log("roll_samples", n=len(rolls), values=sorted({r.rsplit(" ", 1)[-1] for r in rolls}), sample=rolls[:3])

        # 13. disconnect bob: whisper chats close
        t0 = time.time()
        bob.close()
        time.sleep(3)
        log("bob_left", ann=seen(run, "ann", t0, {271, 105}), admin=seen(run, "admin", t0, {271, 105}))

        # 14. a throwaway account sends 112 (needs a capability): what the server does
        zed = run.bot("zed")
        t0 = time.time()
        run.send(zed, 112, {"username": "zed", "message": "zed tries world"})
        time.sleep(2.5)
        log("world_message_plain_user", kicked=bool(run.kicked(zed)), ann=seen(run, "ann", t0, {112}), lines=run.server_log_lines("Anti-cheat")[-3:])
        log("server_log_chat", lines=[ln for ln in run.server_log_lines("") if "hat" in ln][-20:])
        log("done", seconds=round(time.time() - t_start, 1), run_id=run.run_id)


if __name__ == "__main__":
    main()
