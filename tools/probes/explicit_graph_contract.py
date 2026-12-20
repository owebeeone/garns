"""Self-contained graph-reference contract comparison over real Taut records.

No names are implicit in the generic Rust compiler: map, key, unions, paths,
null policy and generated entry points are declared here. Production schema,
resolver and importer are unchanged.
"""

import argparse
from dataclasses import replace
import json
from pathlib import Path

from taut.ir.dsl import Ref
from taut_app_probe import F, Msg, annotate, from_probe_json, to_probe_json
from graph_contract_probe import (
    GraphIndex, GraphLink, GraphRules, ReferenceCheck, Tagged, compile_graph_contract,
)
from resolved_graph_rules import ROOT, load

NS = "garns.graph"
OUTPUT = ROOT / "native/resolver/tests/data/resolved_graph/direct_rules_probe.rs"


def contract_schema(schema, *, node_map="nodes", reference_key="node_id"):
    messages = dict(schema.messages)
    # The graph collection is explicitly a map, and the identity lives in the
    # named field of the named reference record. Alternate names are testable.
    graph = messages["GraphDocument"]
    messages[graph.name] = replace(graph, fields=tuple(
        annotate(replace(field, name=node_map), GraphIndex(NS, reference="NodeRef", key=reference_key))
        if field.name == "nodes" else field for field in graph.fields
    ))
    reference = messages["NodeRef"]
    messages[reference.name] = replace(reference, fields=tuple(
        replace(field, name=reference_key) if field.name == "node_id" else field for field in reference.fields
    ))
    index = f"GraphDocument.{node_map}"
    node = messages["NodeRecord"]
    messages[node.name] = annotate(node, GraphRules(NS, tagged=Tagged("tag", {
        "declaration": "declaration",
        "binding": "binding",
        "sequence": "sequence",
        "target_attachment": "target_attachment",
        "expression": "expression",
        "call_argument": "call_argument",
        "syntax": "syntax",
        "requirement": "requirement",
        "value": "value",
        "symbolic_input": "symbolic_input",
        "pending": "pending",
        "generic_dependency": "generic_dependency",
        "cause": "cause",
    })))
    declaration = messages["DeclarationRecord"]
    declaration = replace(declaration, fields=tuple(
        annotate(field, GraphLink(NS, index=index, select=[], null="absent"))
        if field.name == "alias_target" else field for field in declaration.fields
    ))
    messages[declaration.name] = annotate(declaration, GraphRules(NS,
        tagged=Tagged("view", {
            "declaration": None,
            "world": "world",
            "resource": "resource",
            "type_view": "type_details",
            "field": "field",
            "relationship": "relationship",
            "callable": "callable",
            "concept": "concept",
            "relation": "relation",
        }),
        references=ReferenceCheck("GraphDocument", "validate_alias_reference"),
    ))
    messages["FieldDetails"] = Msg(
        "FieldDetails",
        GraphRules(NS, references=ReferenceCheck("GraphDocument", "validate_field_reference")),
        declared_type=F(1, Ref.NodeRef, GraphLink(
            NS, index=index, select=["declaration", "type_view"], null="reject",
        )),
        next_id=2,
    )
    root = messages["RootOutcome"]
    root = replace(root, fields=tuple(
        annotate(field, GraphLink(NS, index=index, select=["declaration", "type_view"], null="reject"))
        if field.name == "node" else field for field in root.fields
    ))
    # Explicitly a required complete type-root check, not all pending/failed
    # root outcomes. The probe does not apply it as a universal root policy.
    messages[root.name] = annotate(root, GraphRules(NS,
        references=ReferenceCheck("GraphDocument", "validate_required_type_root")))
    return replace(schema, messages=messages)


def compile_probe(*, node_map="nodes", reference_key="node_id"):
    schema, _ = load()
    annotated = contract_schema(schema, node_map=node_map, reference_key=reference_key)
    restored = from_probe_json(json.loads(json.dumps(to_probe_json(annotated))))
    return restored, compile_graph_contract(restored, NS)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--output", type=Path, default=OUTPUT)
    args = parser.parse_args()
    _, source = compile_probe()
    if args.check:
        if not args.output.exists() or args.output.read_text() != source:
            raise SystemExit("Stale direct graph-rule probe")
    else:
        args.output.write_text(source)
        print(args.output.relative_to(ROOT) if args.output.is_relative_to(ROOT) else args.output)


if __name__ == "__main__":
    main()
