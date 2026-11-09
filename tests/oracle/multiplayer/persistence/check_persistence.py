#!/usr/bin/env python3
"""Checks spec/protocol/server-persistence.md (PS2, PS3.5, PS4, PS5) against a kept cache directory of a stock dedicated server.

    python3 tests/oracle/multiplayer/persistence/check_persistence.py [cache dir]

The default is the sample copied to .local/golden/multiplayer/persistence/cache-sample (db/, the two world databases, backups/, logs) from the
kept cache directory of tools/oracle/mp_persist.py; pass a cache directory to check a live one. Prints one line per check, exits 1 on a failure.
Standard library only.
"""
import sqlite3
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
failures = []


def check(name, ok, detail=""):
    print(("ok   " if ok else "FAIL ") + name + (" " + detail if detail else ""))
    if not ok:
        failures.append(name)


EXPECTED_TABLES = {
    "whitelist": ["id", "world", "username", "password", "lastConnection", "role", "authType", "googleKey", "steamid", "ownerid", "displayName"],
    "role": ["id", "name", "description", "colorR", "colorG", "colorB", "readonly", "position"],
    "capabilities": ["name", "role"], "defaultRoles": ["name", "role"], "bannedip": ["ip", "username", "reason"],
    "bannedid": ["steamid", "reason"], "allowedsteamid": ["steamid"],
    "userlog": ["id", "username", "type", "text", "issuedBy", "amount", "lastUpdate"],
    "tickets": ["id", "message", "author", "answeredID", "viewed"],
}
ROLES = [(1, "banned", 1000, 0), (2, "user", 2000, 1), (3, "priority", 3000, 3), (4, "observer", 4000, 22), (5, "gm", 5000, 34),
         (6, "moderator", 6000, 90), (7, "admin", 7000, 98)]
DEFAULT_ROLES = {"defaultForBanned": 1, "defaultForNewUser": 2, "defaultForUser": 2, "defaultForPriorityUser": 3, "defaultForObserver": 4,
                 "defaultForGM": 5, "defaultForOverseer": 5, "defaultForModerator": 6, "defaultForAdmin": 7}


def columns(c, table):
    return [r[1] for r in c.execute(f"pragma table_info({table})")]


def main():
    cache = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / ".local" / "golden" / "multiplayer" / "persistence" / "cache-sample"
    db = next((cache / "db").glob("*.db"))
    name = db.stem
    c = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    for t, cols in EXPECTED_TABLES.items():
        check(f"PS2 table {t} columns", columns(c, t) == cols, str(columns(c, t)))
    for rid, rname, pos, ncap in ROLES:
        row = c.execute("select name, position, readonly from role where id=?", (rid,)).fetchone()
        n = c.execute("select count(*) from capabilities where role=?", (rid,)).fetchone()[0]
        check(f"PS2.10-16 role {rid} {rname}", row == (rname, pos, 1) and n == ncap, f"{row} capabilities {n}")
    got = dict(c.execute("select name, role from defaultRoles"))
    check("PS2 defaultRoles", got == DEFAULT_ROLES, str(got))
    admin = c.execute("select role, password from whitelist where username='admin'").fetchone()
    check("PS2 admin account role 7 and bcrypt password", admin and admin[0] == 7 and admin[1].startswith("$2"), str(admin and admin[0]))
    pdb = sqlite3.connect(f"file:{cache / 'Saves' / 'Multiplayer' / name / 'players.db'}?mode=ro", uri=True)
    check("PS3.5 networkPlayers columns", columns(pdb, "networkPlayers") == ["id", "world", "username", "playerIndex", "name", "steamid", "x", "y", "z",
                                                                             "worldversion", "data", "isDead", "splitUsername"])
    vdb = sqlite3.connect(f"file:{cache / 'Saves' / 'Multiplayer' / name / 'vehicles.db'}?mode=ro", uri=True)
    check("PS3.7 vehicles columns", columns(vdb, "vehicles") == ["id", "wx", "wy", "x", "y", "inMeta", "worldversion", "data"])
    startup = sorted((cache / "backups" / "startup").glob("backup_*.zip"))
    check("PS5.1 startup backups present", len(startup) >= 1, str([p.name for p in startup]))
    check("PS5.2 last_server_version.txt", (cache / "backups" / "last_server_version.txt").read_text().strip() == "42.22")
    z = zipfile.ZipFile(startup[0])
    readme = z.read("readme.txt").decode().splitlines()
    check("PS5.4 readme lines", len(readme) == 5 and readme[1] == f"ServerName: {name}" and readme[3].startswith("Current world version:"), str(readme))
    names = z.namelist()
    check("PS5.4 backup holds Server, db, Saves", any(n.startswith("Server/") for n in names) and any(n.startswith("db/") for n in names)
          and any(n.startswith("Saves/Multiplayer/") for n in names))
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
