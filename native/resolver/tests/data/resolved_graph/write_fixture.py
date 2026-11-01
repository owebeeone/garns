"""Synthetic resolved records, authored with the generated Python bindings.

This is transport fixture construction, not a GARNS parser or resolver.
"""
from dataclasses import fields
import hashlib
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[5] / "garns/resolved_graph"))
import records

r = records.api


def make(cls, **values):
    return cls(**{f.name: values.get(f.name) for f in fields(cls)})


def node_id(label):
    return "n-" + hashlib.sha256(("synthetic-fixture:" + label).encode()).hexdigest()


ids = {name: node_id(name) for name in ("empty", "fields", "Integer", "User", "id", "owner_id")}
source_id = "s-" + hashlib.sha256(b"synthetic-fixture:source").hexdigest()


def ref(name):
    return r.NodeRef(ids[name])


def sequence(items):
    return make(r.NodeRecord, tag=r.NodeTag.sequence, sequence=make(r.SequenceRecord,
        length=str(len(items)), representation=r.SequenceKind.items,
        items=r.SequenceItems([ref(item) for item in items])))


def declaration(name, view, kind, path, origin=None, **details):
    value = make(r.DeclarationRecord, view=view, kind=kind, name=name, path=path,
        origin=origin, bindings=ref("empty"), arguments=ref("empty"),
        template_requirements=ref("empty"), target_scopes=ref("empty"), **details)
    return make(r.NodeRecord, tag=r.NodeTag.declaration, declaration=value)


def position(line):
    return r.OriginRecord(source_id, line, 9, line, 20)


nodes = {
    ids["empty"]: sequence([]),
    ids["fields"]: sequence(["id", "owner_id"]),
    ids["Integer"]: declaration("Integer", r.DeclarationView.type_view, "builtin_type", ["Integer"],
        type_details=r.TypeDetails(None, ref("empty"), ref("empty"))),
    ids["User"]: declaration("User", r.DeclarationView.type_view, "record", ["Data", "User"], position(2),
        type_details=r.TypeDetails(None, ref("empty"), ref("fields"))),
    ids["id"]: declaration("id", r.DeclarationView.field, "field", ["Data", "User", "id"], position(3),
        field=r.FieldDetails(ref("Integer"))),
    ids["owner_id"]: declaration("owner_id", r.DeclarationView.field, "field", ["Data", "User", "owner_id"], position(4),
        field=r.FieldDetails(ref("Integer"))),
}
document = r.GraphDocument("garns.resolved-graph", 1, r.ResultState.complete,
    [r.SourceRecord(source_id, "synthetic.garns")],
    [r.RootOutcome(r.RootRole.library, ["Data", "User"], r.ResultState.complete, ref("User"), [], [])],
    nodes, [], [])
sys.stdout.write(records.dumps_records(document))
