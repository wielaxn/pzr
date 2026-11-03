# Sourced: sanitizer options for runs of the sanitizer build. $1 = report directory.
rep=$1
export ASAN_OPTIONS="detect_leaks=0:abort_on_error=0:check_initialization_order=1:strict_string_checks=1:detect_stack_use_after_return=1:malloc_context_size=30"
export UBSAN_OPTIONS="print_stacktrace=0:halt_on_error=0"
