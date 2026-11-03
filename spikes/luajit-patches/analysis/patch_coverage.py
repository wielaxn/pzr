#!/usr/bin/env python3
"""Line coverage of the lines the patch series adds (step 6.1a).

Usage: patch_coverage.py <gcov-object-dir> <work-tree> [file ...]
  <gcov-object-dir>  the directory with the .gcda/.gcno files of a coverage build (build.sh with LJP_COVERAGE=1), i.e.
                     target-<variant>/release/build/mlua-sys/<hash>/out/luajit-build/src
  <work-tree>        the git work tree of the series (.local/spikes/luajit-patches/work); the base commit is the first
                     commit's parent
Runs gcov in a scratch copy, takes the added lines of each source file from `git diff`, and prints per file: added
lines, executable ones (gcov counts them), covered ones. Lines of generated tables and comments are not executable.
"""
import os, re, subprocess, sys, tempfile, shutil

objdir, work = sys.argv[1], sys.argv[2]
only = set(sys.argv[3:])
base = subprocess.check_output(["git", "-C", work, "rev-list", "--max-parents=0", "HEAD"], text=True).split()[0]
diff = subprocess.check_output(["git", "-C", work, "diff", "-U0", base, "HEAD"], text=True)

added = {}   # path -> set of line numbers in the new file
cur = None
for line in diff.splitlines():
    if line.startswith("+++ b/"):
        cur = line[6:]
        added[cur] = set()
    elif line.startswith("@@") and cur:
        m = re.match(r"@@ -\d+(?:,\d+)? \+(\d+)(?:,(\d+))? @@", line)
        start, n = int(m.group(1)), int(m.group(2) or 1)
        added[cur].update(range(start, start + n))

tmp = tempfile.mkdtemp()
# gcov looks for the sources where the compiler saw them (relative to the build directory): work on a copy
shutil.copytree(objdir, tmp, dirs_exist_ok=True)
for g in sorted(os.listdir(tmp)):
    if g.endswith(".gcda"):
        subprocess.run(["gcov", "-o", ".", g[:-5] + ".c"], cwd=tmp, capture_output=True, text=True)
total = {"added": 0, "exec": 0, "cov": 0}
rows = []
try:
    for path, lines in sorted(added.items()):
        name = os.path.basename(path)
        if not path.endswith((".c", ".h")) or name == "lj_numtext_tab.h":
            continue
        if only and name not in only:
            continue
        counts = {}
        gf = os.path.join(tmp, name + ".gcov")
        if not os.path.exists(gf):
            continue
        for l in open(gf, errors="replace"):
            parts = l.split(":", 2)
            if len(parts) < 3:
                continue
            c, no = parts[0].strip(), parts[1].strip()
            if not no.isdigit() or c == "-":
                continue
            executed = c not in ("#####", "=====")
            counts[int(no)] = executed
        ex = [n for n in lines if n in counts]
        cv = [n for n in ex if counts[n]]
        rows.append((name, len(lines), len(ex), len(cv)))
        if os.environ.get("LJP_COV_LIST"):   # list the added lines no run reached
            for n in sorted(set(ex) - set(cv)):
                print(f"  not reached: {name}:{n}")
        total["added"] += len(lines); total["exec"] += len(ex); total["cov"] += len(cv)
finally:
    shutil.rmtree(tmp, ignore_errors=True)

print(f"{'file':<18}{'added':>7}{'executable':>12}{'covered':>9}{'%':>7}")
for name, a, e, c in rows:
    print(f"{name:<18}{a:>7}{e:>12}{c:>9}{(100*c/e if e else 0):>7.1f}")
print(f"{'total':<18}{total['added']:>7}{total['exec']:>12}{total['cov']:>9}{(100*total['cov']/total['exec'] if total['exec'] else 0):>7.1f}")
