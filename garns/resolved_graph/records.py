"""Taut-generated flat records and the graph-JSON profile.

The checked-in Taut runtime is used without its compiler or Python resolver.
These functions validate transport records; Rust links them when importing a graph.
The admitted profile includes library and selected world roots, declarations,
expressions, syntax, naming attachments, values, bindings and item sequences. Rust performs graph linking.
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
    if flat and value.get("start") is None:
        value.pop("start", None)
    _exact(value, [before, "line", "column", "end_line", "end_column"] + (["start"] if "start" in value else []))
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


def _expand(document):
    _exact(document, ["format", "version", "state", "sources", "roots", "nodes", "diagnostics", "generic_dependencies"])
    if document["format"] != "garns.resolved-graph" or type(document["version"]) is not int or document["version"] not in (1, 2) or document["state"] not in ("complete", "failed"):
        raise ValueError("Only complete or failed graph v1 or v2 is supported in this slice")
    if document["generic_dependencies"] != []:
        raise ValueError("Generic dependencies are not yet supported")
    for source in document["sources"]:
        _exact(source, ["id", "path"])
        source["source_id"] = source.pop("id")
    for root in document["roots"]:
        keys = ["role", "selector", "state", "node", "diagnostics", "generic_dependencies"]
        if "source" in root:
            keys.append("source")
        _exact(root, keys)
        if root["role"] not in ("library", "world") or root["state"] not in ("complete", "failed") or root["generic_dependencies"] != []:
            raise ValueError("Only complete or failed library or world roots are supported")
        root["source_id"] = root.pop("source", None)
    for diagnostic in document["diagnostics"]:
        _exact(diagnostic, ["id", "severity", "code", "message", "origin", "related", "candidates", "provenance"])
        diagnostic["diagnostic_id"] = diagnostic.pop("id")
        _diagnostic_origins(diagnostic, False)
    signatures = False
    for node_id, node in document["nodes"].items():
        tag = node.get("tag")
        if tag == "declaration":
            _exact(node, ["tag", "view", "kind", "name", "path", "origin", "bindings", "arguments", "template_requirements", "target_scopes", "alias_target", "constant_value", "details"])
            view = node["view"]
            if node["kind"] == "value" and node["constant_value"] is not None:
                signatures = True
            if view == "type":
                if "operators" in node["details"]:
                    signatures = True
                    if document["version"] != 2 or not node["details"]["operators"]:
                        raise ValueError("Invalid operator table")
                for key in ("rules", "variants", "operators"):
                    if key in node["details"] and node["details"][key] is None:
                        raise ValueError("Missing type sequence")
                    node["details"].setdefault(key, None)
                _exact(node["details"], ["base_type", "requires", "fields", "rules", "variants", "operators"])
                node["view"] = "type_view"
                node["type_details"] = node.pop("details")
            elif view == "declaration":
                _exact(node.pop("details"), [])
            elif view in ("world", "resource", "callable", "concept", "relation"):
                details = node.pop("details")
                _exact(details, {
                    "world": ["declarations"],
                    "resource": ["row_type", "fields", "identity_paths", "constraints", "target_name"],
                    "callable": ["parameters", "body", "implementation_kind"],
                    "concept": ["condition"],
                    "relation": ["row_type", "body", "keys"],
                }[view])
                if view == "resource" and details["identity_paths"] is not None:
                    details["identity_paths"] = [{"components": p} for p in details["identity_paths"]]
                node[view] = details
            elif view == "relationship":
                if isinstance(node["details"], dict):
                    node["details"].setdefault("inverse_order", None)
                _exact(node["details"], ["declared_type", "target", "inverse", "deletion", "optional", "target_scope", "inverse_order"])
                node["relationship"] = node.pop("details")
            elif view == "field":
                _exact(node["details"], ["declared_type"])
                node["field"] = node.pop("details")
            else:
                raise ValueError("Declaration view not yet supported")
            node["origin"] = _origin(node["origin"], False)
            node.pop("tag")
            payload = node
        elif tag in ("syntax", "target_attachment", "requirement", "expression", "call_argument"):
            payload = {k: v for k, v in node.items() if k != "tag"}
            if tag in ("syntax", "target_attachment", "requirement"):
                payload["origin"] = _origin(payload["origin"], False)
            if tag == "expression":
                view = payload["view"]
                arm = "name_details" if view == "name" else view
                if "arithmetic" in payload and (document["version"] != 2 or not payload["arithmetic"]):
                    raise ValueError("Invalid arithmetic evidence")
                payload.setdefault("arithmetic", None)
                _exact(payload, ["arithmetic", "view", "syntax_kind", "syntax", "children", "result_type"]
                       + ([] if view == "structural" else [arm]))
        elif tag == "binding":
            _exact(node, ["tag", "formal", "actual"])
            payload = {key: value for key, value in node.items() if key != "tag"}
        elif tag == "value":
            _exact(node, ["tag", "kind", "value"])
            kind = node["kind"]
            arm = {"integer": "integer_value", "boolean": "boolean_value", "text": "text_value", "list_value": "list_value"}.get(kind)
            if arm is None:
                raise ValueError("Value kind not yet supported")
            payload = {"kind": kind, arm: node["value"]}
        elif tag == "sequence":
            _exact(node, ["tag", "length", "representation"])
            _exact(node["representation"], ["kind", "items"])
            if node["representation"]["kind"] != "items":
                raise ValueError("Only item sequences are supported")
            payload = {"length": node["length"], "representation": "items", "items": {"items": node["representation"]["items"]}}
        else:
            raise ValueError("Node kind not yet supported")
        document["nodes"][node_id] = {"tag": tag, tag: payload}
    if signatures != (document["version"] == 2):
        raise ValueError("Operator table and graph version disagree")
    return _refs(document, False)


def _flatten(document):
    for root in document["roots"]:
        source = root.pop("source_id", None)
        if source is not None:
            root["source"] = source
    for diagnostic in document["diagnostics"]:
        diagnostic["id"] = diagnostic.pop("diagnostic_id")
        _diagnostic_origins(diagnostic, True)
    for source in document["sources"]:
        source["id"] = source.pop("source_id")
    for node_id, node in document["nodes"].items():
        tag = node["tag"]
        if any(v is not None for k, v in node.items() if k not in ("tag", tag)) or node.get(tag) is None:
            raise ValueError("Missing, extra or mismatched tagged payload")
        payload = node[tag]
        if tag == "declaration":
            view = payload["view"]
            arm = "type_details" if view == "type_view" else view
            if view == "declaration":
                details = {}
            else:
                if arm is None or payload[arm] is None:
                    raise ValueError("Missing or unsupported declaration details")
                details = payload.pop(arm)
            for other in ("world", "resource", "type_details", "field", "callable", "concept", "relation", "relationship"):
                if payload.pop(other, None) is not None:
                    raise ValueError("Mismatched declaration details")
            if view == "resource" and details["identity_paths"] is not None:
                details["identity_paths"] = [p["components"] for p in details["identity_paths"]]
            if view == "type_view":
                for key in ("rules", "variants", "operators"):
                    if details[key] is None:
                        del details[key]
            if view == "relationship" and details["inverse_order"] is None:
                del details["inverse_order"]
            payload["details"] = details
            payload["view"] = "type" if view == "type_view" else view
            payload["origin"] = _origin(payload["origin"], True)
        elif tag in ("syntax", "target_attachment", "requirement"):
            payload["origin"] = _origin(payload["origin"], True)
        elif tag == "expression":
            payload = {k: v for k, v in payload.items() if k == "result_type" or v is not None}
        elif tag in ("binding", "call_argument"):
            pass
        elif tag == "value":
            kind = payload["kind"]
            arm = {"integer": "integer_value", "boolean": "boolean_value", "text": "text_value", "list_value": "list_value"}.get(kind)
            if arm is None or payload[arm] is None:
                raise ValueError("Missing or unsupported scalar value")
            payload = {"kind": kind, "value": payload[arm]}
        elif tag == "sequence":
            if payload["representation"] != "items" or payload["slice"] is not None or payload["concat"] is not None or payload["items"] is None:
                raise ValueError("Missing or unsupported sequence payload")
            payload = {"length": payload["length"], "representation": {"kind": "items", "items": payload["items"]["items"]}}
        else:
            raise ValueError("Node kind not yet supported")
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
