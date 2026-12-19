"""Native application boundary. Only file discovery and CST transport live here."""
from pathlib import Path
import os
import re

from .native_parser import load_native, NativeUnavailable
from .resolved_graph.native import _bindings


class NoInput(ValueError):
    code = "E_NO_INPUT"


def bindings():
    module, _ = load_native()
    if (module is not _bindings() or
            not callable(getattr(module, "import_application_documents", None)) or
            not callable(getattr(module, "load_library_documents", None)) or
            not callable(getattr(getattr(module, "NativeApplicationDocuments", None),
                                 "checked_graph", None))):
        raise NativeUnavailable("Rebuild the GARNS native extension for checked snapshots")
    return module


def load(paths, cache_dir=None):
    files = []
    for path in paths:
        path = Path(path).resolve()
        if path.is_dir():
            found = sorted(path.rglob("*.garns"))
            if not found:
                raise NoInput(f"no *.garns files in {path}")
            files.extend(map(str, found))
        else:
            files.append(str(path))
    return bindings().load_library_documents(files, None if cache_dir is None else os.fspath(cache_dir))


def _items(node, depth=1):
    if not isinstance(node, dict) or depth > 129:
        raise ValueError("invalid CST depth or node")
    token = "token" in node
    keys = {"token", "text", "span"} if token else {"node", "children", "span"}
    if set(node) != keys:
        raise ValueError("invalid CST fields")
    span = node["span"]
    if not isinstance(span, dict) or set(span) != {
            "start", "line", "column", "end", "end_line", "end_column"} or any(
            type(value) is not int or value < 0 for value in span.values()):
        raise ValueError("invalid CST span")
    start = span["start"], span["line"], span["column"]
    end = span["end"], span["end_line"], span["end_column"]
    if token:
        if not isinstance(node["text"], str):
            raise ValueError("expected CST token text")
        yield node["token"], node["text"], 0, start, end
    else:
        children = node["children"]
        if not isinstance(children, list):
            raise ValueError("expected CST children")
        for child in children:
            yield from _items(child, depth + 1)
        yield node["node"], None, len(children), start, end


def snapshots(documents):
    files = []
    for path, doc in documents.items():
        name = os.fspath(path)
        if (not isinstance(doc, dict) or doc.get("schema") != "garns.cst.v3" or
                doc.get("file") != name or not isinstance(doc.get("source_sha256"), str) or
                not re.fullmatch("[a-f0-9]{64}", doc["source_sha256"])):
            raise ValueError(f"invalid CST header for {name}")
        files.append((name, list(_items(doc.get("root")))))
    return bindings().import_application_documents(files)
