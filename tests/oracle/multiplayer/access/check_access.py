#!/usr/bin/env python3
"""Check the login refusal strings and the shipped role table against the stock server (multiplayer research, written for this project).

    python3 tests/oracle/multiplayer/access/check_access.py [--port 27650]

Starts a scratch stock server (tools/oracle/mp_run.py), logs in the bot "newa", asks for every refusal of
spec/protocol/accounts-and-access.md A2 that a raw client can reach, asks the admin account for the roles packet (235) and compares the
answers with the expected values below (all observed in run 20261108T040615Z-61730f). Exit status 1 when one differs.
"""
import argparse
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
import mp_access_run as A  # noqa: E402
from mp_run import MpRun  # noqa: E402
import packets as P  # noqa: E402

EXPECTED_REFUSALS = {
    "wrong_password": "InvalidUsernamePassword",
    "case_variant_name": "InvalidUsername",
    "same_account_twice": "AlreadyConnected",
    "empty_password_new": "UserPasswordRequired",
    "version_mismatch": "ClientVersionMismatch##41.78.16##42.22.0",
    "version_no_dot_zero": "ClientVersionMismatch##42.22##42.22.0",
    "non_ascii": "NonAsciiCharacters",
    "name_one_char": "InvalidUsername",
    "name_semicolon": "InvalidUsername",
    "name_dot": "InvalidUsername",
    "name_at": "InvalidUsername",
    "name_starts_admin": "InvalidUsername",
    "name_33_chars": "InvalidUsername",
    "auth_type_2_password_account": "WrongAuthenticationMethod",
    "auth_type_3_password_account": "WrongAuthenticationMethod",
}
EXPECTED_ACCEPTED = ["name_32_chars_new", "name_with_space"]
EXPECTED_ROLES = [("banned", 1000, 0), ("user", 2000, 1), ("priority", 3000, 3), ("observer", 4000, 22), ("gm", 5000, 34),
                  ("moderator", 6000, 90), ("admin", 7000, 98)]
EXPECTED_DEFAULTS = ["banned", "user", "user", "priority", "observer", "gm", "gm", "moderator", "admin"]


class Quiet:
    def put(self, *a, **k):
        pass


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, default=27650)
    a = ap.parse_args()
    bad = 0
    with MpRun(port=a.port) as run:
        adm = run.admin_bot()
        run.bot("newa")
        got = A.refusals(run, Quiet(), a.port + 100)
        for name, want in EXPECTED_REFUSALS.items():
            if got.get(name) != want:
                bad += 1
                print("DIFF refusal", name, "want", want, "got", got.get(name))
        for name in EXPECTED_ACCEPTED:
            if not str(got.get(name, "")).startswith("accepted"):
                bad += 1
                print("DIFF accepted", name, got.get(name))
        i0 = len(run.taps["admin"])
        run.send(adm, 236, b"")
        time.sleep(2)
        roles = None
        for ts, t, body in run.taps["admin"][i0:]:
            if t == 235:
                dec, st = P.decode_body("s2c", 235, body)
                roles = dec
        if roles is None:
            bad += 1
            print("DIFF no roles packet")
        else:
            seen = [(r["name"], r["position"], len(r["capabilities"])) for r in roles["roles"]]
            if seen != EXPECTED_ROLES or roles["defaults"] != EXPECTED_DEFAULTS:
                bad += 1
                print("DIFF roles", seen, roles["defaults"])
    print(f"checked {len(EXPECTED_REFUSALS) + len(EXPECTED_ACCEPTED) + 1} items, {bad} differ")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
