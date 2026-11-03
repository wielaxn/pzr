#!/usr/bin/env bash
# Linker wrapper for the sanitizer build (build.sh, LJP_SANITIZE=1). rustc links with -nodefaultlibs and puts extra
# link arguments last, which makes the sanitizer runtimes come after libc in the library list: the system `malloc`
# would then not be intercepted and AddressSanitizer would see nothing. This puts them first.
exec cc -fuse-ld=bfd -Wl,--no-as-needed -lasan -lubsan "$@"
