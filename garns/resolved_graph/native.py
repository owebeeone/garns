"""Read-only views over live or imported Rust graphs, with no resolver fallback.

Flat-record construction is in records.py. These entry points keep graph nodes
owned by Rust and expose them through the existing consumer ABCs.
"""

from collections.abc import Mapping
import importlib
import os

from . import api
from typing import NamedTuple


class ConstantReference(NamedTuple):
    identity: object
    constant_value: object
    name = "<constant>"

    @property
    def value(self):
        return getattr(self.constant_value, "value", None)


class Attachment(NamedTuple):
    module: object
    owner_path: tuple
    origin: object


api.TargetAttachment.register(Attachment)


class NativeGraphUnavailable(RuntimeError):
    """The native extension is absent or lacks this graph binding contract."""


def _bindings():
    try:
        module = importlib.import_module("_garns_native")
    except (ImportError, OSError) as error:
        raise NativeGraphUnavailable("Build/install the native extension to use Rust graph views") from error
    required = ("NativeResolvedGraph", "NativeGraphDeclaration", "NativeGraphType",
                "NativeGraphField", "NativeGraphRoot", "NativeGraphIdentity",
                "NativeGraphRelation", "NativeGraphCallable", "NativeGraphConcept", "NativeGraphResource", "NativeGraphWorld",
                "resolve_graph_sources", "import_graph_json", "read_graph_json")
    if getattr(module, "RESOLVED_GRAPH_API_VERSION", None) != 4 or any(
            not hasattr(module, name) for name in required):
        raise NativeGraphUnavailable("The native graph bindings are incompatible; rebuild the extension")
    # Virtual ABC registration preserves the existing consumer interface without
    # constructing a parallel Python declaration/type/field object model.
    api.ResolvedGraph.register(module.NativeResolvedGraph)
    api.Declaration.register(module.NativeGraphDeclaration)
    api.Type.register(module.NativeGraphType)
    api.Field.register(module.NativeGraphField)
    api.Callable.register(module.NativeGraphCallable)
    api.Concept.register(module.NativeGraphConcept)
    if hasattr(module, "NativeGraphWorld"):
        api.World.register(module.NativeGraphWorld)
    if hasattr(module, "NativeGraphResource"):
        api.Resource.register(module.NativeGraphResource)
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


def parse_application_documents(documents):
    """Parse supplied source pairs once. Call snapshot.resolve(entry) on the frozen CSTs.

    This preparatory entry takes logical text paths. It does not accept untrusted
    dictionaries as trees or replace the public from_documents contract.
    """
    parse = getattr(_bindings(), "parse_application_documents", None)
    if not callable(parse):
        raise NativeGraphUnavailable("Rebuild the native extension for application snapshots")
    pairs = documents.items() if isinstance(documents, Mapping) else documents
    return parse([(_path(path), source) for path, source in pairs])


def resolve_application_sources(documents, entry, *, max_depth=128):
    """Select conventional consumers and publish supported worlds in Rust.

    The source and document entries use the same checked session and graph.
    An incomplete selection or unsupported publication raises before returning
    a graph. Imported views link the same records without consulting source.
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


def from_graph_json(text):
    """Import/link the graph in Rust and return its native read-only views."""
    return _bindings().import_graph_json(text)


def read_graph_json(path):
    """Have Rust read and import a graph JSON file."""
    return _bindings().read_graph_json(path)
