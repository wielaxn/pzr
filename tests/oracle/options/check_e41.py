#!/usr/bin/env python3
"""Check the server option file experiment E41a against the rules of spec/data/server-options.md.
usage: check_e41.py RUN  (an explore run of server_dump.lua whose ini got inputs/e41a_server.ini.txt appended)"""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import lib

LONG_NAME = "This name is far longer than sixty four characters and so it should show whether the limit is applied at all"
EXPECT = {  # option: (expected value, rule)
    "PVP": ("true", "key with trailing space is another key: ignored"),
    "PVPLogToolChat": ("false", "plain boolean"),
    "PVPLogToolFile": ("true", "option names are case sensitive"),
    "SafetyToggleTimer": ("2", "above max: rejected, default kept"),
    "SafetyCooldownTimer": ("3", "not a number: default kept"),
    "SafetyDisconnectDelay": ("30", "decimal text read as number then cut"),
    "MaxPlayers": ("32", "below min: rejected"),
    "PublicName": (LONG_NAME, "text longer than the declared length is kept whole"),
    "PublicDescription": ("line one\\nline two", "backslash-n stays two characters"),
    "Open": ("false", "later line wins over the runner's Open=true"),
    "GlobalChat": ("true", "yes is not a boolean word"),
    "AntiCheatSafety": ("2", "enum above its count: rejected"),
    "SpeedLimit": ("70.0", "double below min: rejected"),
    "VoiceMinDistance": ("1000.0", "exponent form accepted"),
    "Map": ("Muldraugh, KY;Rosewood, KY", "text value with spaces and semicolon"),
    "ServerWelcomeMessage": ("a=b=c", "line split at the first equals sign only"),
    "ChatStreams": ("", "empty value"),
    "BadWordReplacement": ("0123456789abcdefXYZ", "text longer than the declared length is kept whole"),
    "PVPMeleeDamageModifier": ("30.55", "double"),
    "FastForwardMultiplier": ("40.0", "below min: rejected"),
    "SafehouseDaySurvivedToClaim": ("0", "negative below min: rejected"),
    "DiscordEnable": ("true", "1 is true"),
    "UsernameDisguises": ("true", "TRUE is true"),
    "ChatMessageCharacterLimit": ("200", "below min 64: rejected"),
    "Password": ("  spaced pw", "line trimmed as a whole, value spaces kept"),
    "SpawnPoint": ("1,2,3", "text"),
    "RCONPort": ("27015", "above 65535: rejected"),
    "ShowSafety": ("true", "space in the value makes the boolean invalid"),
    "SafetySystem": ("true", "key with trailing space ignored"),
    "KnockedDownAllowed": ("false", "last duplicate wins"),
    "SleepAllowed": ("false", "no inline comments: value invalid"),
}


def main(run):
    state = lib.server_state(run)
    bad = 0
    for name, (want, why) in EXPECT.items():
        got = state[name]["value"]
        if got != want:
            bad += 1
            print(f"DIFF {name}: expected {want!r} got {got!r} ({why})")
    print(f"{len(EXPECT)} expectations, {bad} differences")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
