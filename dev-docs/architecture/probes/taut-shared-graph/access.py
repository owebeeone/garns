"""Probe consumer contract; payloads remain generated records, not view copies."""
import importlib.machinery
import importlib.util
from dataclasses import asdict
from pathlib import Path
import sys

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE / "generated/python"))
import api as messages
from taut.wire import jsoncodec

def native_module():
    loader = importlib.machinery.ExtensionFileLoader(
        "_taut_shared_graph_probe", str(HERE / "target/debug/lib_taut_shared_graph_probe.dylib"))
    spec = importlib.util.spec_from_loader(loader.name, loader)
    native = importlib.util.module_from_spec(spec)
    loader.exec_module(native)
    return native


class ReadOnly:
    __slots__ = ()

    def __setattr__(self, name, value):
        raise AttributeError("read-only consumer view")

    def __delattr__(self, name):
        raise AttributeError("read-only consumer view")


class Graph(ReadOnly):
    __slots__ = ("_payload", "_index", "_native")

    def __init__(self, payload, native_backend):
        object.__setattr__(self, "_payload", payload)
        object.__setattr__(self, "_native", native_backend)
        index = None if native_backend else {n.id: n for n in payload.nodes}
        object.__setattr__(self, "_index", index)
        if not native_backend:
            if payload.version != 1:
                raise ValueError("unsupported graph version")
            if len(index) != len(payload.nodes):
                raise ValueError("duplicate node ID")
            refs = list(payload.roots)
            for n in payload.nodes:
                refs.extend(n.children)
                if n.target is not None:
                    refs.append(n.target)
            if any(ref not in index for ref in refs):
                raise ValueError("dangling reference")

    @classmethod
    def build(cls):
        return cls(native_module().Graph.build(), True)

    @classmethod
    def from_json(cls, text, *, native_backend=True):
        if native_backend:
            return cls(native_module().Graph.from_cbor(jsoncodec.json_to_cbor(messages.SCHEMA, "Graph", text)), True)
        data = jsoncodec.from_json(messages.SCHEMA, "Graph", text)
        nodes = [messages.Node(**n) for n in data.pop("nodes")]
        return cls(messages.Graph(nodes=nodes, **data), False)

    def to_json(self):
        if not self._native:
            return jsoncodec.to_json(messages.SCHEMA, "Graph", asdict(self._payload))
        return jsoncodec.cbor_to_json(messages.SCHEMA, "Graph", bytes(self._payload.to_cbor()))

    def node(self, id):
        raw = self._payload.node(id) if self._native else self._index[id]
        return Node(self, raw)

    @property
    def roots(self):
        ids = [n.id for n in self._payload.roots()] if self._native else self._payload.roots
        return tuple(self.node(id) for id in ids)

    @property
    def nodes(self):
        raw = self._payload.nodes() if self._native else self._payload.nodes
        return tuple(Node(self, n) for n in raw)


class Node(ReadOnly):
    __slots__ = ("_graph", "_raw")

    def __init__(self, graph, raw):
        object.__setattr__(self, "_graph", graph)
        object.__setattr__(self, "_raw", raw)

    @property
    def id(self):
        return self._raw.id

    @property
    def kind(self):
        return self._raw.kind

    @property
    def name(self):
        return self._raw.name

    @property
    def boolean(self):
        return self._raw.boolean

    @property
    def integer(self):
        return None if self._raw.integer is None else int(self._raw.integer)

    @property
    def target(self):
        target = self._raw.target() if self._graph._native else self._raw.target
        return None if target is None else self._graph.node(target.id if self._graph._native else target)

    @property
    def children(self):
        raw = self._raw.children() if self._graph._native else self._raw.children
        return tuple(self._graph.node(n.id if self._graph._native else n) for n in raw)
