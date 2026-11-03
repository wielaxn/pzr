#!/usr/bin/env python3
"""Builds the invented scratch mods of experiments M1 to M3 (spec/data/mods-layout.md) and prints the
`--extra-mod` arguments in the order they must be given.

usage: mods_gen.py OUTDIR [set]      set = main (default) | prof | cycle
All mod ids and directory names start with `zzm`. Python 3 standard library only.
"""
import shutil, sys
from pathlib import Path

LOG = 'ZZM_LOG = ZZM_LOG or {}\nZZM_LOG[#ZZM_LOG + 1] = "%s"\n'


def put(root, rel, text):
    p = root / rel
    p.parent.mkdir(parents=True, exist_ok=True)
    if isinstance(text, bytes):
        p.write_bytes(text)
    else:
        p.write_text(text)


CREATED = []


def mod(out, name, files):
    if name not in CREATED:
        CREATED.append(name)
    root = out / name
    shutil.rmtree(root, ignore_errors=True)
    for rel, text in files.items():
        put(root, rel, text)
    return name


def marker(tag, folder="shared", name=None):
    return {f"media/lua/{folder}/{name or 'zzm_mark_' + tag.replace(':', '_').replace('/', '_')}.lua": LOG % tag}


def info(**kw):
    return "".join(f"{k}={v}\n" for k, v in kw.items())


def build_main(out):
    order = []
    # --- dependency chain, order of Mods= is c then a (b is pulled in)
    order.append(mod(out, "zzm_c", {"42/mod.info": info(name="C", id="zzm_c", require="zzm_b"),
                                    **{"42/" + k: v for k, v in marker("c").items()}}))
    order.append(mod(out, "zzm_a", {"42/mod.info": info(name="A", id="zzm_a"),
                                    **{"42/" + k: v for k, v in marker("a").items()}}))
    mod(out, "zzm_b", {"42/mod.info": info(name="B", id="zzm_b", require="zzm_a"),
                       **{"42/" + k: v for k, v in marker("b").items()}})
    order.append("zzm_b")  # listed after c and a: already loaded through c
    # --- keys of mod.info (all of them, see mods-layout section "mod.info")
    order.append(mod(out, "zzm_keys", {
        "42/mod.info": "name=  My Mod  \nid=zzm_keys\ndescription=first part \ndescription=second part\n"
                       "author=Some Author=x\nmodversion=1.2.3\ncategory=Cat\nurl=https://pzwiki.net/foo\n"
                       "poster=poster.png\nposter=other.png\nposter=  \nicon=icon.png\n"
                       "require=zzm_a\\\nincompatible=x,y\nloadModAfter=a,b\nloadModBefore=c\n"
                       "pack=mypack\npack=ui_pack type=ui\npack=floors.floor\ntiledef=mytiles 100\ntiledef=more 8189\n"
                       "versionMin=42.0\nversionMax=42.99\n",
        "42/poster.png": "x", "common/other.png": "x", "42/icon.png": "x"}))
    order.append(mod(out, "zzm_keys2", {
        "42/mod.info": "name=\nid= zzm_keys2 \nurl=http://example.com\ndescription=has name=inside\nauthor=A\n"
                       "modversion=\nversionMax= \n  id=ignored\nunknown=1\nName=other\nauthor=B\n"})); order.pop()
    # (zzm_keys2 has id with spaces: found by directory scan only, see the probe)
    order.append(mod(out, "zzm_keys3", {
        "42/mod.info": "id=zzm_keys3\nname=A name=B\nrequire=zzm_a, zzm_b\n"}))          # space after the comma
    order.append(mod(out, "zzm_reqblank", {"42/mod.info": "id=zzm_reqblank\nname=RB\nrequire=\n"}))
    order.append(mod(out, "zzm_idrep", {"42/mod.info": "id=zzm_id=x\nname=IdRep\n"}))     # replaces every `id=`
    order.append(mod(out, "zzm_noid", {"42/mod.info": "name=NoId\n"}))                     # id stays undefined_id
    order.append(mod(out, "zzm_spaceid", {"42/mod.info": "name=SpaceId\n id=zzm_spaceid\n"}))
    # --- availability
    order.append(mod(out, "zzm_vmin", {"42/mod.info": info(name="VMin", id="zzm_vmin", versionMin="42.23")}))
    order.append(mod(out, "zzm_vmax", {"42/mod.info": info(name="VMax", id="zzm_vmax", versionMax="42.21")}))
    order.append(mod(out, "zzm_vok", {"42/mod.info": info(name="VOk", id="zzm_vok", versionMin="42.22", versionMax="42.22"),
                                      **{"42/" + k: v for k, v in marker("vok").items()}}))
    order.append(mod(out, "zzm_vbad", {"42/mod.info": info(name="VBad", id="zzm_vbad", versionMin="42")}))
    order.append(mod(out, "zzm_vsuffix", {"42/mod.info": info(name="VSuf", id="zzm_vsuffix", versionMin="42.5abc")}))
    order.append(mod(out, "zzm_miss", {"42/mod.info": info(name="Miss", id="zzm_miss", require="zzm_none")}))
    order.append(mod(out, "zzm_depmiss", {"42/mod.info": info(name="DepMiss", id="zzm_depmiss", require="zzm_miss")}))
    order.append(mod(out, "zzm_case", {"42/mod.info": info(name="Case", id="zzm_case", require="ZZM_A")}))
    order.append(mod(out, "zzm_inc", {"42/mod.info": info(name="Inc", id="zzm_inc", incompatible="zzm_a"),
                                      **{"42/" + k: v for k, v in marker("inc").items()}}))
    order.append(mod(out, "zzm_after", {"42/mod.info": info(name="After", id="zzm_after", loadModAfter="zzm_inc"),
                                        **{"42/" + k: v for k, v in marker("after").items()}}))
    order.append(mod(out, "zzm_before", {"42/mod.info": info(name="Before", id="zzm_before", loadModBefore="zzm_c"),
                                         **{"42/" + k: v for k, v in marker("before").items()}}))
    # --- directory name differs from id, reached through `require`
    mod(out, "zzm_dirname", {"42/mod.info": info(name="DirName", id="zzm_realid"),
                             **{"42/" + k: v for k, v in marker("realid").items()}})
    order.append(mod(out, "zzm_userreal", {"42/mod.info": info(name="UseReal", id="zzm_userreal", require="zzm_realid")}))
    mod(out, "zzm_dup1", {"42/mod.info": info(name="Dup1", id="zzm_dupid")})
    mod(out, "zzm_dup2", {"42/mod.info": info(name="Dup2", id="zzm_dupid")})
    order.append(mod(out, "zzm_usedup", {"42/mod.info": info(name="UseDup", id="zzm_usedup", require="zzm_dupid")}))
    # --- layout: mod.info only in common, none anywhere, at the mod root, version folders
    order.append(mod(out, "zzm_commononly", {"common/mod.info": info(name="CommonOnly", id="zzm_commononly"),
                                             **{"common/" + k: v for k, v in marker("commononly").items()}}))
    order.append(mod(out, "zzm_rootinfo", {"mod.info": info(name="RootInfo", id="zzm_rootinfo"),
                                           **marker("rootinfo")}))
    order.append(mod(out, "zzm_both", {"common/mod.info": info(name="FromCommon", id="zzm_both", description="common desc"),
                                       "42/mod.info": info(name="FromVersion", id="zzm_both"),
                                       **{"common/" + k: v for k, v in marker("both_common").items()},
                                       **{"42/" + k: v for k, v in marker("both_42").items()}}))
    vers = {"41": 1, "42": 1, "42.13": 1, "42.22": 1, "42.23": 1, "43": 1, "common": 1, "v42": 1, "42.1.5": 1}
    files = {}
    for v in vers:
        files[f"{v}/mod.info"] = info(name="Ver" + v, id="zzm_ver")
        files.update({f"{v}/{k}": val for k, val in marker("ver_" + v).items()})
    order.append(mod(out, "zzm_ver", files))
    order.append(mod(out, "zzm_ver2", {"42/mod.info": info(name="Ver2-42", id="zzm_ver2"),
                                       "42.0/mod.info": info(name="Ver2-42.0", id="zzm_ver2"),
                                       "42.0/media/lua/shared/zzm_v2b.lua": LOG % "ver2_42.0",
                                       "42/media/lua/shared/zzm_v2c.lua": LOG % "ver2_42"}))
    order.append(mod(out, "zzm_verbare", {"42/mod.info": info(name="VerBare", id="zzm_verbare"),
                                          "42.22/media/lua/shared/zzm_vb.lua": LOG % "verbare_42.22",
                                          "42/media/lua/shared/zzm_vb2.lua": LOG % "verbare_42"}))
    # --- lua files with the same relative path in several mods / folders
    order.append(mod(out, "zzm_same1", {"42/mod.info": info(name="Same1", id="zzm_same1"),
                                        "42/media/lua/shared/zzm_same.lua": LOG % "same1_42",
                                        "common/media/lua/shared/zzm_same.lua": LOG % "same1_common",
                                        "common/media/lua/shared/zzm_only_common.lua": LOG % "same1_onlycommon",
                                        "42/media/lua/shared/Zzm_Case.lua": LOG % "same1_case",
                                        "42/media/lua/server/zzm_srv.lua": LOG % "same1_server",
                                        "42/media/lua/client/zzm_cli.lua": LOG % "same1_client"}))
    order.append(mod(out, "zzm_same2", {"42/mod.info": info(name="Same2", id="zzm_same2"),
                                        "42/media/lua/shared/zzm_same.lua": LOG % "same2_42",
                                        "42/media/lua/shared/zzm_case.lua": LOG % "same2_case"}))
    # --- translation of name and description
    order.append(mod(out, "zzm_tr", {
        "42/mod.info": info(name="Plain", id="zzm_tr", description="plain desc"),
        "42/media/lua/shared/Translate/EN/Mod.json": '{"name": "Translated", "description": "Translated desc"}',
        "common/media/lua/shared/Translate/EN/Mod.json": '{"name": "FromCommon", "description": ""}',
        "42/media/lua/shared/Translate/DE/Mod.json": '{"name": "Deutsch"}'}))
    order.append(mod(out, "zzm_trbad", {
        "42/mod.info": info(name="TrBad", id="zzm_trbad"),
        "42/media/lua/shared/Translate/EN/Mod.json": '{"name": '}))
    # --- the mod folder named examplemod is never listed
    order.append(mod(out, "ExampleMod", {"42/mod.info": info(name="Example", id="ExampleMod"),
                                         **{"42/" + k: v for k, v in marker("examplemod").items()}}))
    return order


def build_edge(out):
    """mod.info edge cases: byte order mark, CRLF, url forms, pack and tiledef lines, version forms."""
    for name, text in [
        ("zzm2_bom", b"\xef\xbb\xbfid=zzm2_bom\nname=Bom\n"),
        ("zzm2_bom2", b"\xef\xbb\xbfname=Bom2\nid=zzm2_bom2\n"),
        ("zzm2_crlf", b"id=zzm2_crlf\r\nname=Crlf\r\nrequire=zzm_a\r\n"),
        ("zzm2_url1", "id=zzm2_url1\nurl=https://steamcommunity.com.evil.example/x\n"),
        ("zzm2_url2", "id=zzm2_url2\nurl=https://pzwiki.net\n"),
        ("zzm2_url3", "id=zzm2_url3\nurl=HTTPS://pzwiki.net/x\n"),
        ("zzm2_url4", "id=zzm2_url4\nurl= https://pzwiki.net/x\n"),
        ("zzm2_url5", "id=zzm2_url5\nurl=https://theindiestone.com/a\nurl=http://bad\n"),
        ("zzm2_url6", "id=zzm2_url6\nurl=https://projectzomboid.com/forums\n"),
        ("zzm2_pack1", "id=zzm2_pack1\npack=x type=ui\npack=y type=zzz\npack=z.floor\n"),
        ("zzm2_pack2", "id=zzm2_pack2\npack=ztype=ui\n"),
        ("zzm2_pack3", "id=zzm2_pack3\npack=   \n"),
        ("zzm2_td1", "id=zzm2_td1\ntiledef=a\n"),
        ("zzm2_td2", "id=zzm2_td2\ntiledef=a 99\n"),
        ("zzm2_td3", "id=zzm2_td3\ntiledef=a 8190\n"),
        ("zzm2_td4", "id=zzm2_td4\ntiledef=a x\n"),
        ("zzm2_td5", "id=zzm2_td5\ntiledef=a 100 extra\n"),
        ("zzm2_td6", "id=zzm2_td6\ntiledef=  a   100  \ntiledef=b 100\ntiledef=c 8189\n"),
        ("zzm2_v1", "id=zzm2_v1\nversionMin=42.1000\n"),
        ("zzm2_v2", "id=zzm2_v2\nversionMin=-42.0\n"),
        ("zzm2_v3", "id=zzm2_v3\nversionMax=42.22.1\nversionMin=042.021\nversionMin=\n"),
        ("zzm2_v4", "id=zzm2_v4\nversionMin= 42.0 \nversionMax=43.0\n"),
        ("zzm2_v5", "id=zzm2_v5\nversionMin=42.22\nversionMax=42.22b\n"),
        ("zzm2_n1", "id=zzm2_n1\nname=   \nauthor=\ncategory=\n"),
        ("zzm2_n2", "id=zzm2_n2\nname=First\nname=   \nname=Second\ndescription=a\\\ndescription= b\n"),
        ("zzm2_n3", "id=zzm2_n3\nrequire=zzm_a,,zzm_b\n"),
        ("zzm2_n4", "id=zzm2_n4\nid=zzm2_n4b\nid=\nrequire=zzm_a\nrequire=zzm_b\n"),
        ("zzm2_n5", "   id=zzm2_n5\nid=zzm2_n5b # comment\nname=N5 // not a comment\n"),
        ("zzm2_n6", "id=zzm2_n6\ndescription=x=y=z\nauthor= padded \nmodversion=v 1\n"),
        ]:
        mod(out, name, {"42/mod.info": text})
    return CREATED


def build_over(out):
    """A mod file at the path of a shipped Lua file replaces it and runs in its place."""
    return [mod(out, "zzm_a", {"42/mod.info": info(name="A", id="zzm_a"),
                               **{"42/" + k: v for k, v in marker("a").items()}}),
            mod(out, "zzm_over", {
                "42/mod.info": info(name="Over", id="zzm_over"),
                "42/media/lua/shared/IWBUMSTempModelCompat.lua":
                    'ZZM_LOG = ZZM_LOG or {}\nZZM_LOG[#ZZM_LOG + 1] = "over_run"\nfunction getDir() return "OVR" end\n'})]


def build_oneof(out):
    """Files a mod can give in both folders: which one is read (version folder first, common as fallback, or both)."""
    sb = lambda n: "VERSION = 1,\n\noption %s\n{\n    type = boolean,\n    default = true,\n    page = Zzm,\n    translation = %s,\n}\n" % (n, n)
    return [mod(out, "zzm_oneof", {
        "42/mod.info": info(name="OneOf", id="zzm_oneof"),
        "42/media/sandbox-options.txt": sb("ZzmVersion"),
        "common/media/sandbox-options.txt": sb("ZzmCommon"),
        "42/media/registries.lua": LOG % "registries_42",
        "common/media/registries.lua": LOG % "registries_common"}),
        mod(out, "zzm_oneof2", {
        "42/mod.info": info(name="OneOf2", id="zzm_oneof2"),
        "common/media/sandbox-options.txt": sb("ZzmOnlyCommon"),
        "common/media/registries.lua": LOG % "registries2_common"})]


def build_prof(out):
    """Replaces the English profanity word list through the file overlay, with a lower case file name."""
    return [mod(out, "zzm_prof", {
        "42/mod.info": info(name="Prof", id="zzm_prof"),
        "42/media/Profanity/Locales/blacklist_en.txt": "zzmbadword\nfrobnicate\n"})]


def build_cycle(out):
    return [mod(out, "zzm_cy1", {"42/mod.info": info(name="Cy1", id="zzm_cy1", require="zzm_cy2")}),
            mod(out, "zzm_cy2", {"42/mod.info": info(name="Cy2", id="zzm_cy2", require="zzm_cy1")})]


if __name__ == "__main__":
    out = Path(sys.argv[1])
    which = sys.argv[2] if len(sys.argv) > 2 else "main"
    out.mkdir(parents=True, exist_ok=True)
    names = {"main": build_main, "prof": build_prof, "cycle": build_cycle, "edge": build_edge, "over": build_over, "oneof": build_oneof}[which](out)
    print(" ".join(f"--extra-mod {out}/{d}" for d in CREATED))
    (out / "order.txt").write_text(",".join(CREATED))  # the Mods= order after pzr_oracle, read by mod_ref.py check
