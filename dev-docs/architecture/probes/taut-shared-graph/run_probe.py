"""Reproduce with existing installed compiler, cached Cargo crates and selected Python."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).parent
os.chdir(HERE)


def run(args, **kwargs):
    result = subprocess.run(args, text=True, capture_output=True, **kwargs)
    if result.returncode:
        raise RuntimeError(result.stdout + result.stderr)
    return result.stdout + result.stderr


commands = [
    ["tautc", "gen", "graph.taut.py", "--lang", "python,rust", "--api-only", "--with-runtime", "-o", "generated"],
    ["tautc", "gen", "parity.taut.py", "--lang", "python,rust", "--api-only", "--with-runtime", "-o", "parity-generated"],
    ["cargo", "build", "--offline"],
    [sys.executable, "test_probe.py"],
    [sys.executable, "test_parity.py"],
    [sys.executable, "write_parity_matrix.py"],
    [sys.executable, "validate_records.py"],
]
env = dict(os.environ, PYO3_PYTHON=sys.executable,
           RUSTFLAGS="-C link-arg=-undefined -C link-arg=dynamic_lookup")
outputs = [run(command, env=env) for command in commands]
from access import Graph
(HERE / "example.json").write_text(Graph.build().to_json() + "\n")
sources = [p for p in HERE.rglob("*") if p.is_file()
           and "target" not in p.parts and "__pycache__" not in p.parts
           and p.name not in {"receipt.json", "gyld.snapshot.json", "gyld-validation.json"}]
receipt = {
    "scope": "synthetic payload-sharing feasibility only",
    "compiler": run(["tautc", "--version"]).strip(),
    "python": sys.version,
    "cargo": run(["cargo", "--version"]).strip(),
    "commands": commands,
    "environment": {k: env[k] for k in ("PYO3_PYTHON", "RUSTFLAGS")},
    "outputs": outputs,
    "sha256": {str(p.relative_to(HERE)): hashlib.sha256(p.read_bytes()).hexdigest() for p in sources},
}
(HERE / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
for output in outputs[3:]:
    print(output)
