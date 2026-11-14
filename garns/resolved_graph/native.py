"""Read-only views over live or imported Rust graphs, with no resolver fallback.

Flat-record construction is in records.py. These entry points keep graph nodes
owned by Rust and expose them through the existing consumer ABCs.
"""

from collections.abc import Mapping
import importlib
import os

from . import api


class NativeGraphUnavailable(RuntimeError):
    """The native extension is absent or lacks this graph binding contract."""


def _bindings():
    try:
        module = importlib.import_module("_garns_native")
    except ImportError as error:
        raise NativeGraphUnavailable("Build/install the native extension to use Rust graph views") from error
    required = ("NativeResolvedGraph", "NativeGraphDeclaration", "NativeGraphType",
                "NativeGraphField", "NativeGraphRoot", "NativeGraphIdentity",
                "resolve_graph_sources", "resolve_application_sources", "resolve_application_documents",
                "import_graph_json", "read_graph_json")
    if getattr(module, "RESOLVED_GRAPH_API_VERSION", None) != 2 or any(
            not hasattr(module, name) for name in required):
        raise NativeGraphUnavailable("The native graph bindings are incompatible; rebuild the extension")
    # Virtual ABC registration preserves the existing consumer interface without
    # constructing a parallel Python declaration/type/field object model.
    api.ResolvedGraph.register(module.NativeResolvedGraph)
    api.Declaration.register(module.NativeGraphDeclaration)
    api.Type.register(module.NativeGraphType)
    api.Field.register(module.NativeGraphField)
    if hasattr(module, "NativeGraphWorld"):
        api.World.register(module.NativeGraphWorld)
    if hasattr(module, "NativeGraphResource"):
        api.Resource.register(module.NativeGraphResource)
    for name in ("Callable", "Concept", "Requirement", "TargetAttachment", "Expression", "NameExpression", "CallExpression", "ConceptApplicationExpression", "LiteralExpression", "ValidationInputExpression"):
        native = getattr(module, "NativeGraph" + name, None)
        if native is not None:
            getattr(api, name).register(native)
    return module


def _path(value):
    value = os.fspath(value)
    if not isinstance(value, str):
        raise TypeError("Logical source paths must be text")
    return value


def resolve_sources(documents, roots, *, max_depth=128):
    """Resolve source pairs and (file, name-components) roots in Rust.

    documents can also be a mapping of logical file paths to source text.
    Paths retain their supplied spelling; no filesystem resolution is implied.
    Unsupported native coverage raises an error instead of invoking Python.
    Resolution errors reached in a requested root become failed root outcomes;
    loading/linking, malformed requests and internal failures still raise.
    """
    if type(max_depth) is not int or max_depth < 1:
        raise ValueError("max_depth must be a positive integer")
    pairs = documents.items() if isinstance(documents, Mapping) else documents
    files = []
    for path, source in pairs:
        if not isinstance(source, str):
            raise TypeError("Sources must be text")
        files.append((_path(path), source))
    requests = []
    for path, selector in roots:
        if isinstance(selector, (str, bytes)):
            raise TypeError("A selector is a sequence of name components, not a dotted string")
        components = tuple(selector)
        if not components or any(not isinstance(name, str) or not name for name in components):
            raise ValueError("A selector needs nonempty text components")
        requests.append((_path(path), components))
    return _bindings().resolve_graph_sources(files, requests, max_depth)


def resolve_library_sources(documents, *, max_depth=128):
    """Have Rust discover and resolve every authored library declaration.

    This is a native consumer-building entry, not the production whole-language
    checker. Unsupported application roots and declaration forms fail explicitly.
    No Python frontend is imported to collect roots or retry a native failure.
    """
    if type(max_depth) is not int or max_depth < 1:
        raise ValueError("max_depth must be a positive integer")
    pairs = documents.items() if isinstance(documents, Mapping) else documents
    files = []
    for path, source in pairs:
        if not isinstance(source, str):
            raise TypeError("Sources must be text")
        files.append((_path(path), source))
    resolve = getattr(_bindings(), "resolve_library_sources", None)
    if not callable(resolve):
        raise NativeGraphUnavailable("Native library-root discovery is unavailable; rebuild the extension")
    return resolve(files, max_depth)


def resolve_application_sources(documents, entry, *, max_depth=128):
    """Select conventional consumers and publish supported worlds in Rust.

    This preparatory graph entry is not the production analyzer. Selected-body
    publication coverage is checked explicitly; unsupported worlds raise rather
    than appearing as empty results. No Python semantic fallback is used.
    """
    if type(max_depth) is not int or max_depth < 1:
        raise ValueError("max_depth must be a positive integer")
    pairs = documents.items() if isinstance(documents, Mapping) else documents
    files = []
    for path, source in pairs:
        if not isinstance(source, str):
            raise TypeError("Sources must be text")
        files.append((_path(path), source))
    resolve = getattr(_bindings(), "resolve_application_sources", None)
    if not callable(resolve):
        raise NativeGraphUnavailable("Native application-world publication is unavailable; rebuild the extension")
    return resolve(files, _path(entry), max_depth)


def resolve_application_documents(documents, entry, *, max_depth=128):
    """Publish the current graph format from supplied immutable CST snapshots.

    Paths are logical here. Production filesystem normalization belongs at the
    public from_documents boundary; this entry never opens or parses sources.
    """
    from garns.native_services import _request

    pairs, paths = _request(documents, max_depth)
    entry = _path(entry)
    if entry not in paths:
        raise ValueError("Entry must identify a supplied document")
    module = _bindings()
    resolve = getattr(module, "resolve_application_documents", None)
    if not callable(resolve):
        raise NativeGraphUnavailable("Native CST graph publication is unavailable; rebuild the extension")
    return resolve(pairs, entry, max_depth)


def from_graph_json(text):
    """Import/link the graph in Rust and return its native read-only views."""
    return _bindings().import_graph_json(text)


def read_graph_json(path):
    """Have Rust read and import a graph JSON file."""
    return _bindings().read_graph_json(path)
