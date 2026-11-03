"""Running a command with its output in a log file, a time limit and group-wide cleanup."""
import os
import signal
import subprocess

TIMEOUT_EXIT = -9999
TERM_GRACE_S = 5


def kill_group(process):
    """Stops the whole process group: TERM, then KILL after a short grace period."""
    for sig in (signal.SIGTERM, signal.SIGKILL):
        try:
            os.killpg(process.pid, sig)
        except ProcessLookupError:
            return
        try:
            process.wait(timeout=TERM_GRACE_S)
            return
        except subprocess.TimeoutExpired:
            continue


def run_logged(argv, cwd, log_path, timeout_s, append=False, env=None):
    """Runs argv from cwd with stdout and stderr appended to log_path. Returns the exit status, or
    TIMEOUT_EXIT after the time limit (the process group is killed) or -1 when it cannot start."""
    log_path.parent.mkdir(parents=True, exist_ok=True)
    with open(log_path, "ab" if append else "wb") as log:
        log.write(f"$ {' '.join(argv)}\n".encode())
        log.flush()
        try:
            process = subprocess.Popen(argv, cwd=cwd, stdout=log, stderr=subprocess.STDOUT, env=env,
                                       stdin=subprocess.DEVNULL, start_new_session=True)
        except OSError as error:
            log.write(f"cannot start: {error}\n".encode())
            return -1
        try:
            return process.wait(timeout=timeout_s)
        except subprocess.TimeoutExpired:
            kill_group(process)
            log.write(f"timed out after {timeout_s}s\n".encode())
            return TIMEOUT_EXIT
