"""Apply the isolated Taut property probe to the real graph schema.

This is a comparison input, not the authoritative production schema. The old
rule table remains a frozen baseline for this experiment.
"""

from dataclasses import replace
import json

from taut.ir.dsl import Ref
from taut_app_probe import F, Msg, annotate, app, from_probe_json, properties, to_probe_json

NAMESPACE = "garns.graph"


def annotated_schema(schema):
    messages = dict(schema.messages)
    messages["FieldDetails"] = Msg(
        "FieldDetails",
        app(NAMESPACE, {"reference_check": "check_field_type"}),
        declared_type=F(1, Ref.NodeRef, app(NAMESPACE, {
            "target": {"tag": "declaration", "view": "type_view"},
        })),
        next_id=2,
    )
    messages["BindingRecord"] = Msg(
        "BindingRecord",
        app(NAMESPACE, {"reference_check": "check_binding"}),
        formal=F(1, Ref.NodeRef, app(NAMESPACE, {"target": {"tag": "declaration", "kind": "parameter"}})),
        actual=F(2, Ref.NodeRef, app(NAMESPACE, {"target": {}})),
        next_id=3,
    )
    declaration = messages["DeclarationRecord"]
    members = tuple(annotate(item, app(NAMESPACE, {"target": {}}))
                    if item.name == "alias_target" else item for item in declaration.fields)
    messages[declaration.name] = annotate(replace(declaration, fields=members),
                                        app(NAMESPACE, {"reference_check": "check_alias"}))
    node = messages["NodeRecord"]
    messages[node.name] = annotate(node, app(NAMESPACE, {"tagged_payload": {
        "check": "check_node_payload", "discriminator": "tag", "arms": "enum_member_names",
    }}))
    return replace(schema, messages=messages)


def rules_from_annotations(schema):
    rules = {"version": 1, "references": {}, "tagged_payloads": {}}
    for record in schema.messages.values():
        metadata = properties(record).get(NAMESPACE, {})
        if set(metadata) - {"reference_check", "tagged_payload"}:
            raise ValueError("Unknown GARNS record property")
        references = {}
        for field in record.fields:
            field_metadata = properties(field).get(NAMESPACE, {})
            if field_metadata:
                if set(field_metadata) != {"target"}:
                    raise ValueError("Unknown GARNS field property")
                references[field.name] = field_metadata["target"]
        check = metadata.get("reference_check")
        if check:
            if check in rules["references"]:
                raise ValueError("Duplicate reference check name")
            rules["references"][check] = {"record": record.name, "fields": references}
        elif references:
            raise ValueError("Annotated references require an explicit check name")
        tagged = metadata.get("tagged_payload")
        if tagged:
            if set(tagged) != {"check", "discriminator", "arms"}:
                raise ValueError("Unknown tagged-payload property")
            name = tagged["check"]
            if name in rules["tagged_payloads"]:
                raise ValueError("Duplicate tagged check name")
            rules["tagged_payloads"][name] = {
                "record": record.name, "discriminator": tagged["discriminator"], "arms": tagged["arms"],
            }
    return rules


def probe(schema):
    annotated = annotated_schema(schema)
    # Exercise neutral JSON transport before compiling the annotations.
    envelope = json.loads(json.dumps(to_probe_json(annotated)))
    restored = from_probe_json(envelope)
    return restored, rules_from_annotations(restored)
