"""Taut-generated records and the single current graph-JSON profile.

The checked-in Taut runtime is used without its compiler or Python resolver.
These functions validate transport records; Rust links them when importing a graph.
These functions project typed transport records. Rust performs semantic-category
and structural graph linking.
"""

from dataclasses import fields, is_dataclass
from enum import Enum
from functools import lru_cache
import json
from types import UnionType
from typing import get_args, get_origin, get_type_hints

if __package__:
    from .generated import api
else:
    # Standalone fixture CLI needs only Python's standard library. It uses the
    # same generated types/functions and does not import the GARNS frontend.
    from generated import api


def _exact(value, keys):
    if type(value) is not dict or set(value) != set(keys):
        raise ValueError(f"Required fields: {keys}")


def _refs(value, flat):
    if isinstance(value, list):
        return [_refs(x, flat) for x in value]
    if isinstance(value, dict):
        before, after = ("node_id", "ref") if flat else ("ref", "node_id")
        if set(value) == {before}:
            return {after: value[before]}
        return {k: _refs(v, flat) for k, v in value.items()}
    return value


def _origin(value, flat):
    if value is None:
        return None
    before, after = ("source_id", "source") if flat else ("source", "source_id")
    _exact(value, [before, "line", "column", "end_line", "end_column"])
    return {after if k == before else k: v for k, v in value.items()}


def _diagnostic_origins(value, flat):
    if isinstance(value, list):
        for item in value:
            _diagnostic_origins(item, flat)
    elif isinstance(value, dict):
        for key, item in value.items():
            if key in ("origin", "failure_origin"):
                value[key] = _origin(item, flat)
            else:
                _diagnostic_origins(item, flat)


_DECLARATION_KEYS = ("view", "kind", "name", "path", "origin", "bindings", "arguments",
                     "template_requirements", "target_scopes", "alias_target", "constant_value",
                     "owner", "component_view", "referent", "role_owner", "semantic_reference")
_DECLARATIONS = {
    "declaration": ("declaration", "", ()),
    "world": ("world", "world", ("declarations", "primary_view", "lookups")),
    "type": ("type_view", "type_details", ("base_type", "requires", "fields")),
    "resource": ("resource", "resource", ("row_type", "fields", "identity_paths", "constraints", "target_name")),
    "relation": ("relation", "relation", ("declared_row", "key_paths", "query", "forwarded_fields")),
    "field": ("field", "field", ("declared_type", "default_expressions", "policy_expressions")),
    "callable": ("callable", "callable", ("parameters", "body", "implementation_kind")),
    "concept": ("concept", "concept", ("condition",)),
}
_EXPRESSIONS = {
    "structural": ("", ()), "name": ("name_details", ("referenced_declaration",)),
    "call": ("call", ("callee", "arguments")),
    "concept_application": ("concept_application", ("concept", "arguments")),
    "literal": ("literal", ("value",)),
    "validation_input": ("validation_input", ("validation_owner",)),
}
_SIMPLE = {
    "binding": ("formal", "actual"), "call_argument": ("label", "expression"),
    "target_attachment": ("module", "owner_path", "origin"),
    "syntax": ("form", "kind", "text", "children", "origin"),
    "requirement": ("role", "expression", "origin"),
    "symbolic_input": ("formal", "role", "constraint", "origin"),
    "generic_dependency": ("pending", "symbolic_inputs", "dependents", "origin", "causes"),
    "cause": ("kind", "label", "origin", "causes"),
    "component_view": ("role", "component", "facade", "definition", "bindings", "members", "edges", "lexical_scopes",
                       "projection_of", "projection_members", "member_lookup_status"),
    "component_edge": ("source_view", "target_view", "role", "alias", "visibility", "origin", "binding_formal"),
    "lookup": ("root_world", "context_view", "mode", "path", "outcome", "selected_source", "target",
               "continuation_view", "candidates", "unavailable_reason"),
}
_VALUES = {"integer": "integer_value", "boolean": "boolean_value", "text": "text_value",
           "decimal_literal": "decimal_literal", "null_literal": "null_literal", "list_value": "list_value"}


def _version(document):
    if type(document) is not dict or type(document.get("version")) is not int or document["version"] != 2:
        raise ValueError("Unsupported graph version; expected 2")


def _paths(value, flat, required=False):
    if value is None and not required:
        return None
    if type(value) is not list or (required and not value):
        raise ValueError("Expected nonempty relation keys" if required else "Expected name paths")
    result = []
    seen = set()
    for path in value:
        if flat:
            _exact(path, ("components",))
            path = path["components"]
        if type(path) is not list or not path or any(type(part) is not str or not part for part in path):
            raise ValueError("Expected nonempty name path")
        identity = tuple(path)
        if required and identity in seen:
            raise ValueError("Duplicate relation key path")
        seen.add(identity)
        result.append(path if flat else {"components": path})
    return result


def _selected(payload, arm, arms):
    details = {} if not arm else payload.pop(arm, None)
    if details is None:
        raise ValueError("Missing selected payload")
    if any(payload.pop(other, None) is not None for other in arms):
        raise ValueError("Mismatched selected payload")
    return details


def _simple(payload, tag, flat):
    _exact(payload, _SIMPLE[tag])
    if "origin" in payload:
        payload["origin"] = _origin(payload["origin"], flat)
    if tag == "symbolic_input":
        if not flat and payload["role"] == "type_role":
            raise ValueError("Symbolic type role must use the JSON spelling type")
        before, after = ("type_role", "type") if flat else ("type", "type_role")
        if payload["role"] == before:
            payload["role"] = after
    if tag == "component_view":
        if type(payload["lexical_scopes"]) is not list or type(payload["projection_members"]) is not list:
            raise ValueError("Expected inline namespace lists")
        for scope in payload["lexical_scopes"]:
            _exact(scope, ("members", "bindings"))
        for member in payload["projection_members"]:
            _exact(member, ("name", "public_sources"))
    return payload


def _literal(kind, value):
    if kind == "list_value":
        _exact(value, ("element_type", "items"))
        _exact(value["element_type"], ("scalar_kind", "list_depth"))
        depth = value["element_type"]["list_depth"]
        if type(depth) is not str or not depth or any(char < "0" or char > "9" for char in depth) or (len(depth) > 1 and depth[0] == "0"):
            raise ValueError("List depth must be a canonical nonnegative decimal string")
    elif kind == "decimal_literal":
        _exact(value, ("sign", "coefficient", "exponent"))
    elif kind == "null_literal":
        _exact(value, ())


def _sequence(payload, flat):
    if not flat:
        _exact(payload, ("length", "representation"))
        if type(payload["representation"]) is not dict:
            raise ValueError("Expected sequence representation")
    kind = payload["representation"] if flat else payload["representation"].get("kind")
    if type(kind) is not str:
        raise ValueError("Expected sequence representation kind")
    keys = {"items": ("items",), "slice": ("source", "start"), "concat": ("parts",)}.get(kind)
    if keys is None:
        raise ValueError("Unknown sequence representation")
    if flat:
        details = _selected(payload, kind, ("items", "slice", "concat"))
        _exact(details, keys)
        return {"length": payload["length"], "representation": {"kind": kind, **details}}
    _exact(payload, ("length", "representation"))
    details = payload["representation"]
    _exact(details, ("kind", *keys))
    return {"length": payload["length"], "representation": kind,
            kind: {key: details[key] for key in keys}}


def _pending(payload, flat):
    cases = {"application": ("application", ("family", "segments")),
             "value": ("evaluation", ("syntax", "bindings")),
             "expansion": ("evaluation", ("syntax", "bindings")),
             "member": ("member", ("receiver", "name")),
             "index": ("index", ("receiver", "index"))}
    if type(payload.get("operation")) is not str or payload["operation"] not in cases:
        raise ValueError("Unknown pending operation")
    arm, keys = cases[payload["operation"]]
    if flat:
        details = _selected(payload, arm, ("application", "evaluation", "member", "index"))
    else:
        _exact(payload, ("operation", "symbolic_inputs", "origin", "details"))
        details = payload.pop("details")
    _exact(details, keys)
    if arm == "application":
        if type(details["segments"]) is not list:
            raise ValueError("Pending segments must be an array")
        for segment in details["segments"]:
            if type(segment) is not dict or type(segment.get("kind")) is not str:
                raise ValueError("Expected pending segment")
            selected = {"known": "items", "expansion": "expansion"}.get(segment.get("kind"))
            if selected is None:
                raise ValueError("Unknown pending segment kind")
            if flat:
                other = "expansion" if selected == "items" else "items"
                if segment.pop(other, None) is not None:
                    raise ValueError("Mismatched pending segment payload")
            _exact(segment, ("kind", selected))
    payload["origin"] = _origin(payload["origin"], flat)
    payload["details" if flat else arm] = details
    return payload


def _expand(document):
    _version(document)
    _exact(document, ("format", "version", "state", "sources", "roots", "nodes", "diagnostics", "generic_dependencies"))
    if document["format"] != "garns.resolved-graph" or document["state"] not in ("complete", "pending", "failed"):
        raise ValueError("Expected graph v2")
    if any(type(document[key]) is not list for key in ("sources", "roots", "diagnostics", "generic_dependencies")) or type(document["nodes"]) is not dict:
        raise ValueError("Invalid graph collections")
    for source in document["sources"]:
        _exact(source, ("id", "path"))
        source["source_id"] = source.pop("id")
    for root in document["roots"]:
        if type(root) is not dict:
            raise ValueError("Expected root record")
        keys = ["role", "selector", "state", "node", "diagnostics", "generic_dependencies"]
        if "source" in root:
            keys.append("source")
        _exact(root, keys)
        if root["role"] not in ("library", "world") or root["state"] not in ("complete", "pending", "failed"):
            raise ValueError("Unsupported root shape")
        root["source_id"] = root.pop("source", None)
    for diagnostic in document["diagnostics"]:
        _exact(diagnostic, ("id", "severity", "code", "message", "origin", "related", "candidates", "provenance"))
        diagnostic["diagnostic_id"] = diagnostic.pop("id")
        _diagnostic_origins(diagnostic, False)
    for node_id, node in document["nodes"].items():
        if type(node) is not dict:
            raise ValueError("Expected node record")
        payload = dict(node)
        tag = payload.pop("tag", None)
        if type(tag) is not str:
            raise ValueError("Expected node tag")
        if tag == "declaration":
            _exact(payload, (*_DECLARATION_KEYS, "details"))
            view = payload["view"]
            if type(view) is not str or view not in _DECLARATIONS:
                raise ValueError("Unsupported declaration view")
            native, arm, keys = _DECLARATIONS[view]
            details = payload.pop("details")
            _exact(details, keys)
            if view == "resource":
                details["identity_paths"] = _paths(details["identity_paths"], False)
            if view == "relation":
                details["key_paths"] = _paths(details["key_paths"], False, required=True)
            if arm:
                payload[arm] = details
            payload["view"] = native
            payload["origin"] = _origin(payload["origin"], False)
        elif tag == "expression":
            _exact(payload, ("view", "syntax_kind", "children", "result_type", "syntax", "details"))
            if type(payload["view"]) is not str or payload["view"] not in _EXPRESSIONS:
                raise ValueError("Unsupported expression view")
            arm, keys = _EXPRESSIONS[payload["view"]]
            details = payload.pop("details")
            _exact(details, keys)
            if arm:
                payload[arm] = details
        elif tag == "value":
            kind = payload.get("kind")
            if kind == "list":
                _exact(payload, ("kind", "element_type", "items"))
                value = {"element_type": payload["element_type"], "items": payload["items"]}
                _literal("list_value", value)
                payload = {"kind": "list_value", "list_value": value}
            elif type(kind) is not str or kind not in _VALUES or kind == "list_value":
                raise ValueError("Unsupported value kind")
            else:
                _exact(payload, ("kind", "value"))
                _literal(kind, payload["value"])
                payload = {"kind": kind, _VALUES[kind]: payload["value"]}
        elif tag == "sequence":
            payload = _sequence(payload, False)
        elif tag == "pending":
            payload = _pending(payload, False)
        elif tag in _SIMPLE:
            payload = _simple(payload, tag, False)
        else:
            raise ValueError("Unsupported node kind")
        document["nodes"][node_id] = {"tag": tag, tag: payload}
    return _refs(document, False)


def _flatten(document):
    _version(document)
    for root in document["roots"]:
        source = root.pop("source_id")
        if source is not None:
            root["source"] = source
    for diagnostic in document["diagnostics"]:
        diagnostic["id"] = diagnostic.pop("diagnostic_id")
        _diagnostic_origins(diagnostic, True)
    for source in document["sources"]:
        source["id"] = source.pop("source_id")
    for node_id, node in document["nodes"].items():
        tag = node["tag"]
        if any(value is not None for key, value in node.items() if key not in ("tag", tag)) or node.get(tag) is None:
            raise ValueError("Missing, extra or mismatched tagged payload")
        payload = node[tag]
        if tag == "declaration":
            view = "type" if payload["view"] == "type_view" else payload["view"]
            if view not in _DECLARATIONS:
                raise ValueError("Unsupported declaration view")
            _, arm, _ = _DECLARATIONS[view]
            details = _selected(payload, arm, [value[1] for value in _DECLARATIONS.values() if value[1]])
            if view == "resource":
                details["identity_paths"] = _paths(details["identity_paths"], True)
            if view == "relation":
                details["key_paths"] = _paths(details["key_paths"], True, required=True)
            payload["view"] = view
            payload["details"] = details
            payload["origin"] = _origin(payload["origin"], True)
        elif tag == "expression":
            arm, _ = _EXPRESSIONS[payload["view"]]
            payload["details"] = _selected(payload, arm, [value[0] for value in _EXPRESSIONS.values() if value[0]])
        elif tag == "value":
            kind = payload["kind"]
            if kind not in _VALUES:
                raise ValueError("Unsupported value kind")
            value = _selected(payload, _VALUES[kind], _VALUES.values())
            _literal(kind, value)
            payload = ({"kind": "list", **value} if kind == "list_value"
                       else {"kind": kind, "value": value})
        elif tag == "sequence":
            payload = _sequence(payload, True)
        elif tag == "pending":
            payload = _pending(payload, True)
        elif tag in _SIMPLE:
            payload = _simple(payload, tag, True)
        else:
            raise ValueError("Unsupported node kind")
        document["nodes"][node_id] = {"tag": tag, **payload}
    return _refs(document, True)


@lru_cache(maxsize=None)
def _hints(cls):
    return get_type_hints(cls)


def _typed(cls, value):
    origin = get_origin(cls)
    if origin is UnionType:
        actual = [arg for arg in get_args(cls) if arg is not type(None)]
        return None if value is None else _typed(actual[0], value)
    if origin is list:
        if type(value) is not list:
            raise ValueError("Expected an array")
        return [_typed(get_args(cls)[0], item) for item in value]
    if origin is dict:
        if type(value) is not dict:
            raise ValueError("Expected a map")
        key_type, value_type = get_args(cls)
        return {_typed(key_type, key): _typed(value_type, item) for key, item in value.items()}
    if isinstance(cls, type) and issubclass(cls, Enum):
        if type(value) is not str or value not in cls.__members__:
            raise ValueError("Unknown enum member")
        return cls[value]
    if is_dataclass(cls):
        if type(value) is not dict or set(value) - {f.name for f in fields(cls)}:
            raise ValueError("Unknown record fields")
        return cls(**{f.name: _typed(_hints(cls)[f.name], value.get(f.name)) for f in fields(cls)})
    if type(value) is not cls or (cls is int and not -(2**63) <= value < 2**63):
        raise ValueError(f"Expected {cls}")
    if cls is str:
        value.encode("utf-8")
    return value


def _native(value):
    if isinstance(value, Enum):
        return value.name
    if is_dataclass(value):
        return {f.name: _native(getattr(value, f.name)) for f in fields(value)}
    if isinstance(value, list):
        return [_native(item) for item in value]
    if isinstance(value, dict):
        return {key: _native(item) for key, item in value.items()}
    return value


def _unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"Duplicate key: {key}")
        result[key] = value
    return result


def loads_records(text):
    """Read the supported JSON profile into schema-generated transport types."""
    value = json.loads(text, object_pairs_hook=_unique,
                       parse_constant=lambda _: (_ for _ in ()).throw(ValueError("Nonfinite JSON")))
    document = _typed(api.GraphDocument, _expand(value))
    _validate(document)
    return document


def _validate(document):
    report = document.validate()
    if not report.is_valid() or not report.is_complete():
        raise ValueError(f"Invalid Taut graph records: {report}")


def dumps_records(document):
    """Write transport records; Rust still owns semantic graph import/linking."""
    if not isinstance(document, api.GraphDocument):
        raise TypeError("Expected a generated GraphDocument")
    _validate(document)
    text = json.dumps(_flatten(_native(document)), sort_keys=True, indent=2, ensure_ascii=False, allow_nan=False) + "\n"
    loads_records(text)
    return text


def read_records(path):
    from pathlib import Path
    return loads_records(Path(path).read_text(encoding="utf-8"))


def write_records(document, path):
    from pathlib import Path
    Path(path).write_text(dumps_records(document), encoding="utf-8", newline="\n")


if __name__ == "__main__":
    import sys
    sys.stdout.write(dumps_records(loads_records(sys.stdin.read())))
