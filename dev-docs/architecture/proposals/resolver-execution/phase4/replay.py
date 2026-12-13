"""Build and check the approved Phase 4 differential against a frozen executable."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
EXT = ".exe" if os.name == "nt" else ""


def compile_tools(native, target, probe):
    messages = subprocess.check_output(
        ["cargo", "build", "--release", "--locked", "--offline", "--lib",
         "--bin", "resolver_slice", "-p", "garns_conformance", "--message-format=json-render-diagnostics"],
        cwd=native, env=dict(os.environ, CARGO_TARGET_DIR=str(target)), text=True,
    )
    crates = {"garns_cases": set(), "garns_conformance": set(), "serde_json": set()}
    for line in messages.splitlines():
        event = json.loads(line)
        if event["reason"] == "compiler-artifact":
            name = event["target"]["name"]
            if name in crates:
                crates[name].update(path for path in event["filenames"] if path.endswith(".rlib"))
    cmd = ["rustc", "--edition=2024", "-O", "-L", f"dependency={target}/release/deps"]
    for name, paths in crates.items():
        if len(paths) != 1:
            raise ValueError(f"Expected one library for {name}, found {paths}")
        cmd.extend(["--extern", f"{name}={next(iter(paths))}"])
    unions = probe.with_name("unions" + EXT)
    subprocess.run([*cmd, HERE / "unions.rs", "-o", unions], cwd=native, check=True)
    subprocess.run([unions], cwd=native, check=True)
    subprocess.run([*cmd, HERE / "intended.rs", "-o", probe], cwd=native, check=True)
    return target / "release" / ("resolver_slice" + EXT)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("lane", type=Path)
    parser.add_argument("oracle", type=Path, help="Frozen garns_oracle_replay")
    args = parser.parse_args()
    native = args.lane.resolve() / "garns/native"
    target = Path(os.environ.get("CARGO_TARGET_DIR", native / "target")).resolve()
    env = dict(os.environ, GARNS_REQUIRE_ORACLE="1", GARNS_ORACLE_REPLAY=str(args.oracle.resolve(strict=True)))
    with tempfile.TemporaryDirectory() as folder:
        probe = Path(folder) / ("intended" + EXT)
        binary = compile_tools(native, target, probe)
        subprocess.run([sys.executable, "-B", "conformance/phase4/differential.py", binary, "--intended", probe],
                       cwd=native, env=env, check=True)


if __name__ == "__main__":
    main()
