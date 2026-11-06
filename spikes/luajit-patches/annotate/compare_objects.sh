#!/usr/bin/env bash
# Proof that the marks change no code: builds two LuaJIT trees (for example the old series and the annotated one, both
# applied to the pinned source) with the same flags and compares the generated assembler tables and every object file.
# Usage: compare_objects.sh <tree-without-marks> <tree-with-marks>      (each has luajit2/src; copies are built)
# Prints one line per compared file group and exits non-zero on any difference.
set -euo pipefail
a=$1; b=$2
scratch=$(mktemp -d "${TMPDIR:-/tmp}/ljcmp.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
for side in a b; do
  src=${!side}
  cp -r "$src/luajit2" "$scratch/$side"
  # the build embeds nothing path-specific; -j keeps it short, nice keeps the machine usable
  (cd "$scratch/$side/src" && nice -n 10 make -e -j3 BUILDMODE=static XCFLAGS="-fPIC" STATIC_CC=cc TARGET_AR="ar rcus" TARGET_SYS=Linux >/dev/null 2>&1)
done
status=0
# DynASM copies the assembler source lines into buildvm_arch.h as comments and adds #line numbers: the marks and the
# shifted line numbers are the only expected difference there, so compare it with both removed.
norm() { grep -v '^[[:space:]]*//|// pzr:' "$1" | sed -E 's/^#line [0-9]+ /#line N /'; }
if diff <(norm "$scratch/a/src/host/buildvm_arch.h") <(norm "$scratch/b/src/host/buildvm_arch.h") >/dev/null; then
  echo "same  host/buildvm_arch.h (without the pzr comment lines and #line numbers)"; else echo "DIFF  host/buildvm_arch.h"; status=1; fi
for f in lj_bcdef.h lj_ffdef.h lj_libdef.h lj_recdef.h lj_folddef.h jit/vmdef.lua lj_vm.o libluajit.a; do
  if [ -e "$scratch/a/src/$f" ] && [ -e "$scratch/b/src/$f" ]; then
    if cmp -s "$scratch/a/src/$f" "$scratch/b/src/$f"; then echo "same  $f"; else echo "DIFF  $f"; status=1; fi
  fi
done
count=0; bad=0
for o in "$scratch"/a/src/*.o "$scratch"/a/src/host/*.o; do
  rel=${o#"$scratch/a/"}
  count=$((count+1))
  if ! cmp -s "$o" "$scratch/b/$rel"; then echo "DIFF  $rel"; bad=$((bad+1)); status=1; fi
done
echo "objects compared: $count, different: $bad"
exit $status
