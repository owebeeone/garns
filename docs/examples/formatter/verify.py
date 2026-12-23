"""Run with the matching GARNS installation. No checkout or writes needed."""
from pathlib import Path
import subprocess
import sys

root = Path(__file__).resolve().parent
source = (root / "input.garns").read_bytes()
expected = (root / "expected.garns").read_bytes()
cmd = [sys.executable, "-m", "garns", "fmt"]
actual = subprocess.run(cmd, input=source, stdout=subprocess.PIPE, check=True).stdout
if actual != expected:
    raise SystemExit("Formatted output differs from expected.garns")
subprocess.run([*cmd, "--check"], input=actual, check=True)
print("Output matches and a second pass makes no changes.")
