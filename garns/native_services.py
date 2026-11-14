"""Native semantic services over loaded CST snapshots, without Python fallback.

These preparatory services preserve the supplied document JSON and logical paths.
They do not reload source files or claim parity with the production frontend.
Unsupported native coverage remains visible in the returned diagnostics.
"""
from collections.abc import Mapping
import importlib
import json
import os
from pathlib import Path

from .parser import CST_SCHEMA


class NativeServiceUnavailable(RuntimeError):
    """The extension is unavailable or does not export the requested service."""


class NativeReportError(ValueError):
    """A native service returned an incompatible or malformed report."""


def _path(value):
    value = os.fspath(value)
    if not isinstance(value, str):
        raise TypeError("Document paths must be text")
    if not value:
        raise ValueError("Document paths must not be empty")
    return value


class SnapshotPathError(ValueError):
    """Filesystem consumer snapshots contain colliding canonical paths."""


def _canonical_documents(documents):
    """Canonicalize established filesystem consumers without rereading source.

    Explicit native services retain logical paths. Header copies share the exact
    loaded root and digest; already canonical documents need no header copy.
    """
    normalized = {}
    for path, document in documents.items():
        path = Path(path).resolve()
        if path in normalized:
            raise SnapshotPathError(f"Duplicate canonical document path: {path}")
        normalized[path] = (document if document.get("file") == str(path) else
                            dict(document, file=str(path)))
    return normalized


def _request(documents, max_depth):
    if type(max_depth) is not int or max_depth < 1:
        raise ValueError("max_depth must be a positive integer")
    if not isinstance(documents, Mapping):
        raise TypeError("documents must map paths to parsed CST documents")
    pairs = []
    paths = set()
    for path, document in documents.items():
        path = _path(path)
        if path in paths:
            raise ValueError(f"Duplicate document path: {path}")
        paths.add(path)
        if not isinstance(document, dict):
            raise TypeError("Each document must be a parsed CST dictionary")
        if document.get("schema") != CST_SCHEMA or not isinstance(document.get("root"), dict):
            raise ValueError(f"Each document must use {CST_SCHEMA} and contain a root")
        if document.get("file") != path:
            raise ValueError("Document file must match its mapping path")
        # Serialize the loaded snapshot, including its original spans and digest.
        # The native CST decoder owns detailed node/grammar/depth validation.
        pairs.append((path, json.dumps(document, allow_nan=False)))
    return pairs, paths


def _service(name):
    try:
        module = importlib.import_module("_garns_native")
    except (ImportError, OSError) as error:
        raise NativeServiceUnavailable("Native semantic services are unavailable; build/install the extension") from error
    service = getattr(module, name, None)
    if getattr(module, "NATIVE_REPORT_API_VERSION", None) != 1 or not callable(service):
        raise NativeServiceUnavailable(f"Native {name} service is unavailable; rebuild the extension")
    return service


_LIST_FIELDS = (
    "template_applications", "dependent_obligations", "external_bindings",
    "selection_trace", "candidate_rejections", "representation_checks",
    "renamer_proposals", "relation_checks", "read_dependencies",
    "diagnostics",
)


def _report(text, *, files, entry=None):
    def invalid():
        raise NativeReportError("Native service returned an incompatible garns.frontend.v1 report")

    if not isinstance(text, str):
        invalid()
    try:
        report = json.loads(text)
    except (ValueError, RecursionError) as error:
        raise NativeReportError("Native service returned invalid report JSON") from error
    if not isinstance(report, dict) or report.get("schema") != "garns.frontend.v1":
        invalid()
    for key in ("files", "declarations", "resolutions"):
        if type(report.get(key)) is not int or report[key] < 0:
            invalid()
    if report["files"] != files:
        invalid()
    for key in _LIST_FIELDS:
        if not isinstance(report.get(key), list):
            invalid()
    if not isinstance(report.get("relation_references"), dict):
        invalid()
    for key in ("passed", "complete"):
        if type(report.get(key)) is not bool:
            invalid()
    if report["passed"] != (not report["diagnostics"]):
        invalid()
    if report["complete"] and (not report["passed"] or report["dependent_obligations"]):
        invalid()
    for diagnostic in report["diagnostics"]:
        if not isinstance(diagnostic, dict):
            invalid()
        for key in ("code", "message", "file"):
            if not isinstance(diagnostic.get(key), str):
                invalid()
        for key in ("line", "column"):
            if type(diagnostic.get(key)) is not int or diagnostic[key] < 1:
                invalid()
        if not isinstance(diagnostic.get("related"), list) or any(
                not isinstance(note, dict) for note in diagnostic["related"]):
            invalid()
    for obligation in report["dependent_obligations"]:
        if not isinstance(obligation, dict) or any(
                not isinstance(obligation.get(key), str) for key in ("parameter", "member", "reason", "file")):
            invalid()
        if type(obligation.get("line")) is not int or obligation["line"] < 1:
            invalid()
    if entry is not None:
        if report.get("mode") != "analysis" or report.get("entry_file") != entry:
            invalid()
        for key in ("analysis_targets", "reference_groups", "reference_inventory", "reference_edges"):
            if not isinstance(report.get(key), list):
                invalid()
        if not isinstance(report.get("coverage_status"), str) or type(report.get("coverage_complete")) is not bool:
            invalid()
        for group in report["reference_groups"]:
            if not isinstance(group, dict) or not isinstance(group.get("diagnostic"), dict):
                invalid()
    return report


def _complete_naming(report, documents):
    from .renamers.native import complete_naming

    try:
        return complete_naming(report, documents)
    except (KeyError, IndexError, TypeError, ValueError) as error:
        raise NativeReportError("Native service returned invalid naming inputs") from error


def check_documents(documents, *, max_depth=128):
    """Check loaded CST documents in Rust; native failures propagate unchanged."""
    pairs, paths = _request(documents, max_depth)
    report = _report(_service("check_documents")(pairs, max_depth), files=len(paths))
    return _complete_naming(report, documents)


def analyze_documents(documents, entry, *, max_depth=128):
    """Analyze a loaded entry snapshot in Rust, retaining incomplete diagnostics."""
    pairs, paths = _request(documents, max_depth)
    entry = _path(entry)
    if entry not in paths:
        raise ValueError("Analysis entry must be present in documents")
    report = _report(_service("analyze_documents")(pairs, entry, max_depth), files=len(paths), entry=entry)
    return _complete_naming(report, documents)
