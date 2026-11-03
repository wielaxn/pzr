#!/usr/bin/env bash
# Runs the sanitizer build (LJP_REAL) and keeps a copy of its stderr in $LJP_SAN_REPORTS/stderr.<pid>; the sanitizer
# libraries print to stderr whatever log_path says here, and run_tests.sh filters stderr.
exec "$LJP_REAL" "$@" 2> >(tee -a "$LJP_SAN_REPORTS/stderr.$$" >&2)
