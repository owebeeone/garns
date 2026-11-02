"""Regenerate checked-in graph records using the sibling Taut source checkout.

Normal builds use checked-in source; the Taut compiler is development-only.
--taut-repo selects another source checkout. An installed compiler is never used.
--check compares output without modifying the working tree.
"""

import argparse
import difflib
from pathlib import Path
import re
import sys
import tempfile


ROOT = Path(__file__).resolve().parents[1]
SCHEMA = ROOT / "native/resolver/src/resolved_graph/resolved_graph.taut.py"
RUST = ROOT / "native/resolver/src/resolved_graph/generated"
PYTHON = ROOT / "garns/resolved_graph/generated"
TAUT = ROOT.parent / "taut"


def compiler(repository):
    source = (repository / "src").resolve()
    if not (source / "taut/gen/scaffold.py").is_file():
        raise ValueError(f"Taut source checkout required: {repository}")
    loaded = sys.modules.get("taut")
    if loaded is not None and not Path(loaded.__file__).resolve().is_relative_to(source):
        raise ValueError("A different Taut package is already loaded; run generation in a fresh process")
    sys.path.insert(0, str(source))
    from taut.gen.scaffold import emit
    from taut.ir.load import load_schema
    from taut.ir.validate import validate_or_raise
    return emit, load_schema, validate_or_raise


def rust_projection(text, schema):
    """Serde projects the generated record fields; Taut retains its CBOR codec."""
    text = re.sub(r"#\[derive\(([^\n]+)\)\]", r"#[derive(\1, serde::Serialize, serde::Deserialize)]", text)
    text = text.replace("pub enum ", '#[serde(rename_all = "snake_case")]\npub enum ')
    text = text.replace("pub struct ", "#[serde(deny_unknown_fields)]\npub struct ")
    current = None
    lines = []
    for line in text.splitlines():
        match = re.match(r"pub struct (\w+) \{", line)
        if match:
            current = schema.messages.get(match.group(1))
        field = re.match(r"    pub (\w+):", line)
        if current is not None and field:
            definition = next(f for f in current.fields if f.name == field.group(1))
            if definition.cases:
                lines.append('    #[serde(default, skip_serializing_if = "Option::is_none")]')
        lines.append(line)
        if line == "}":
            current = None
    return "\n".join(lines) + "\n"


def outputs(repository=TAUT):
    emit, load_schema, validate = compiler(repository)
    schema = load_schema(SCHEMA)
    validate(schema)
    # Resolve the host's temporary-directory alias before Taut's owner checks.
    with tempfile.TemporaryDirectory(prefix="garns-graph-codegen-", dir=Path(tempfile.gettempdir()).resolve()) as scratch:
        directory = Path(scratch)
        emit(schema, directory, langs=["rust", "python"], services=[], runtime=True,
             validation=True, schema_identity="garns.resolved_graph.v1",
             runtime_bindings={"rust": {"module": "crate::resolved_graph::generated"}})
        yield RUST / "api.rs", rust_projection((directory / "rust/api.rs").read_text(), schema)
        for name in ("cbor.rs", "descriptors.rs", "ext.rs", "validation.rs"):
            yield RUST / name, (directory / "rust" / name).read_text()
        yield PYTHON / "api.py", (directory / "python/api.py").read_text().rstrip() + "\n"
        # Canonical source runtime: no compiler, generators or installed Taut needed.
        for path in sorted((directory / "python/taut").rglob("*.py")):
            yield PYTHON / path.relative_to(directory / "python"), path.read_text()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--taut-repo", type=Path, default=TAUT)
    args = parser.parse_args()
    stale = []
    for path, content in outputs(args.taut_repo):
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
