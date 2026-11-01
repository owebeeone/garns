"""Regenerate checked-in transport records; Taut is a development-only tool.

Run with the selected Taut package on PYTHONPATH (or installed in the developer
environment). --check compares output without modifying the working tree.
"""

import argparse
import difflib
from pathlib import Path
import re
import tempfile

from taut.gen.scaffold import emit
from taut.ir.load import load_schema
from taut.ir.validate import validate


ROOT = Path(__file__).resolve().parents[1]
SCHEMA = ROOT / "native/resolver/src/resolved_graph/resolved_graph.taut.py"
RUST = ROOT / "native/resolver/src/resolved_graph/generated"
PYTHON = ROOT / "garns/resolved_graph/generated"


def outputs():
    schema = load_schema(SCHEMA)
    errors = validate(schema)
    if errors:
        raise ValueError("\n".join(errors))
    with tempfile.TemporaryDirectory(prefix="garns-graph-codegen-") as scratch:
        directory = Path(scratch)
        emit(schema, directory, langs=["rust", "python"], services=[], runtime=True)
        rust = (directory / "rust/api.rs").read_text()
        # Mechanical projection of Taut's types, not a second authored schema.
        # Retain its CBOR methods; Serde handles the graph JSON projection.
        rust = re.sub(r"#\[derive\(([^\n]+)\)\]", r"#[derive(\1, serde::Serialize, serde::Deserialize)]", rust)
        rust = rust.replace("pub enum ", '#[serde(rename_all = "snake_case")]\npub enum ')
        rust = rust.replace("pub struct ", "#[serde(deny_unknown_fields)]\npub struct ")
        yield RUST / "api.rs", rust
        yield RUST / "cbor.rs", (directory / "rust/cbor.rs").read_text()
        yield PYTHON / "api.py", (directory / "python/api.py").read_text().rstrip() + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    stale = []
    for path, content in outputs():
        existing = path.read_text() if path.exists() else ""
        if args.check:
            if existing != content:
                stale.append(str(path.relative_to(ROOT)))
                print("".join(difflib.unified_diff(existing.splitlines(True), content.splitlines(True), fromfile=str(path), tofile="regenerated")))
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content)
            print(path.relative_to(ROOT))
    if stale:
        raise SystemExit("Stale generated files: " + ", ".join(stale))


if __name__ == "__main__":
    main()
