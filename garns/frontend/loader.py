"""Use the supported parser CLI and follow explicit import paths, with content-addressed cache."""

from pathlib import Path
import hashlib
import json
import subprocess
import sys

from ..diagnostics import SCHEMA, human, location, record
from .model import walk
from .import_paths import import_path_error

PARSER = Path(__file__).resolve().parents[1] / "parser.py"


class LoadDiagnostic(str):
    """Retain string-compatible load errors while exposing structured records."""

    def __new__(cls, diagnostic):
        value = super().__new__(cls, human(diagnostic))
        value.diagnostic = diagnostic
        return value


def load(paths, cache=None):
    pending = []
    for path in paths:
        path = Path(path).resolve()
        if path.is_dir():
            matches = sorted(path.rglob("*.garns"))
            if not matches:
                return {}, [
                    LoadDiagnostic(record("E_NO_INPUT", "no *.garns files", path))
                ]
            pending.extend((p, None) for p in matches)
        else:
            pending.append((path, None))
    documents, errors = {}, []
    fingerprint = hashlib.sha256(
        PARSER.read_bytes() + PARSER.with_name("grammar.lark").read_bytes()
    ).hexdigest()
    while pending:
        path, origin = pending.pop(0)
        path = path.resolve()
        if path in documents:
            continue
        try:
            raw = path.read_bytes()
            key = hashlib.sha256(raw + fingerprint.encode()).hexdigest()
            saved = Path(cache) / (key + ".json") if cache else None
            if saved and saved.exists():
                doc = json.loads(saved.read_text())
            else:
                result = subprocess.run(
                    [
                        sys.executable,
                        str(PARSER),
                        "--dump-tree",
                        "--diagnostic-format=jsonl",
                        str(path),
                    ],
                    capture_output=True,
                    timeout=35,
                )
                if result.returncode:
                    try:
                        diagnostics = [
                            json.loads(line)
                            for line in result.stderr.decode().splitlines()
                            if line
                        ]
                        if not diagnostics or any(
                            d.get("schema") != SCHEMA for d in diagnostics
                        ):
                            raise ValueError("invalid parser diagnostics")
                    except (ValueError, AttributeError):
                        diagnostics = [
                            record("E_PARSER_WORKER", "parser worker failed", path)
                        ]
                    for diagnostic in diagnostics:
                        if origin:
                            importer, span = origin
                            diagnostic["related"].append(
                                dict(
                                    location=location(
                                        importer, span["line"], span["column"]
                                    ),
                                    message="imported here",
                                )
                            )
                        errors.append(LoadDiagnostic(diagnostic))
                    documents[path] = None
                    continue
                doc = json.loads(result.stdout)
                if saved:
                    saved.parent.mkdir(parents=True, exist_ok=True)
                    saved.write_text(json.dumps(doc))
            if doc["source_sha256"] != hashlib.sha256(raw).hexdigest():
                raise ValueError("cached source digest does not match input")
            doc["file"] = str(path)
            documents[path] = doc
            for node in walk(doc["root"]):
                if node.get("node") == "import_decl":
                    value = next(
                        n["text"]
                        for n in node["children"]
                        if n.get("token") == "STRING"
                    )
                    imported_path = json.loads(value)
                    message = import_path_error(imported_path)
                    if message:
                        span = node["span"]
                        errors.append(LoadDiagnostic(record(
                            "E_IMPORT_PATH", message, path, span["line"], span["column"]
                        )))
                        continue
                    pending.append(
                        (path.parent / imported_path, (path, node["span"]))
                    )
        except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
            if origin:
                importer, span = origin
                errors.append(
                    LoadDiagnostic(
                        record(
                            "E_IMPORT_LOAD",
                            f"{path}: {exc}",
                            importer,
                            span["line"],
                            span["column"],
                        )
                    )
                )
            else:
                errors.append(
                    LoadDiagnostic(
                        record("E_INPUT", f"input/budget error: {exc}", path, 1, 1)
                    )
                )
            documents[path] = None
    return {p: d for p, d in documents.items() if d}, errors
