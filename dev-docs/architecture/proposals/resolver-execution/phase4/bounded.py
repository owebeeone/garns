"""Run a resolver benchmark with an elapsed-time limit on the driver.

The historical measure.py is pinned. Reuse its build and driver unmodified.
The build is outside the per-run budget. Each invocation runs once.
"""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from measure import build

DEFAULT_SECONDS = 300


def execute(command, seconds):
    try:
        result = subprocess.run(command, stdout=subprocess.PIPE, check=True, timeout=seconds)
    except subprocess.TimeoutExpired:
        print(f"Stopped after {seconds}s. No completed result for {command[-1]}.", file=sys.stderr)
        return 124
    row = json.loads(result.stdout)
    print(result.stdout.decode().strip())
    if "correct" in row:
        return int(bool(row["failures"]) or row["correct"] != [True, True])
    if "orders" in row:
        return int(len(row["orders"]) != 2 or any(
            len(group) != 6 or any(result["failures"] for result in group) for group in row["orders"]
        ))
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("lane", type=Path)
    parser.add_argument("mode", choices=("plan", "work", "orders"))
    parser.add_argument("name", nargs="?")
    parser.add_argument("--seconds", type=int, default=DEFAULT_SECONDS)
    parser.add_argument("--reason", help="Explain any longer run before starting it")
    args = parser.parse_args()
    if (args.mode == "plan") != (args.name is None):
        parser.error("Only work and orders require a generator name")
    if args.seconds <= 0:
        parser.error("Use a positive number of seconds")
    if args.seconds > DEFAULT_SECONDS:
        if not (args.reason or "").strip():
            parser.error("A longer run needs a reason")
        print(f"Extending this run to {args.seconds}s for {args.reason}", file=sys.stderr)
    native = args.lane.resolve() / "garns/native"
    with tempfile.TemporaryDirectory() as folder:
        binary = Path(folder) / ("driver.exe" if os.name == "nt" else "driver")
        target = Path(os.environ.get("CARGO_TARGET_DIR", Path(folder) / "target")).resolve()
        build(native, target, binary)
        return execute([binary, args.mode, *([args.name] if args.name else [])], args.seconds)


if __name__ == "__main__":
    raise SystemExit(main())
