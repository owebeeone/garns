"""Replay one registry pair at its declared sizes, or list the registry.

Run from the root architecture records with a resolver-redesign lane argument.
Set CARGO_TARGET_DIR to reuse a release build. Large pairs can exhaust memory.
"""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent


def build(native, target, binary):
    registry = native / "conformance/cases/growth-generators.txt"
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), GROWTH_DATA=str(registry))
    messages = subprocess.check_output(
        ["cargo", "build", "--release", "--locked", "--offline", "--lib",
         "-p", "garns_conformance", "--message-format=json-render-diagnostics"],
        cwd=native, env=env, text=True,
    )
    libs = {"garns_cases": [], "garns_conformance": [], "serde_json": []}
    for line in messages.splitlines():
        event = json.loads(line)
        if event["reason"] == "compiler-artifact":
            name = event["target"]["name"]
            if name in libs:
                libs[name].extend(x for x in event["filenames"] if x.endswith(".rlib"))
    cmd = ["rustc", "--edition=2024", "-O", "-L", f"dependency={target}/release/deps"]
    for name, paths in libs.items():
        if len(paths) != 1:
            raise ValueError(f"Expected one library for {name}, found {paths}")
        cmd.extend(["--extern", f"{name}={paths[0]}"])
    subprocess.run([*cmd, "driver.rs", "-o", binary], cwd=HERE, env=env, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("lane", type=Path)
    parser.add_argument("mode", choices=("plan", "work", "orders"))
    parser.add_argument("name", nargs="?")
    args = parser.parse_args()
    if (args.mode == "plan") != (args.name is None):
        parser.error("Only work and orders require a generator name")
    with tempfile.TemporaryDirectory() as folder:
        binary = Path(folder) / "driver"
        target = Path(os.environ.get("CARGO_TARGET_DIR", Path(folder) / "target")).resolve()
        build(args.lane.resolve() / "garns/native", target, binary)
        output = subprocess.check_output([binary, args.mode, *([args.name] if args.name else [])])
    row = json.loads(output)
    print(output.decode().strip())
    if args.mode == "work":
        return bool(row["failures"]) or row["correct"] != [True, True]
    if args.mode == "orders":
        return len(row["orders"]) != 2 or any(
            len(group) != 6 or any(result["failures"] for result in group) for group in row["orders"]
        )
    return False


if __name__ == "__main__":
    raise SystemExit(main())
