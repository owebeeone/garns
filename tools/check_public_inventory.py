#!/usr/bin/env python3
"""Audit source-feature accounting against independently authored GARNS declarations.

This checks the inventory/mapping contract, not whether source discovery was
exhaustive or whether a backend executes the declared semantics. Gaps remain
visible even when their owning field has a valid structural target.
"""
from __future__ import annotations

import argparse
import ast
from collections import Counter
import json
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from garns import make_parser, parse_text, tree_document, ValidationError
from garns.cst import (children, tokens, scalar, declared_syntax, declaration_body,
                       reference_spine, static_names, static_path_uses,
                       require_static_names, CSTError)


def child(node, kind):
    return next(iter(children(node, kind)), None)


def walk(node, kind=None):
    pending = [node]
    while pending:
        current = pending.pop()
        if kind is None or current.get("node") == kind:
            yield current
        pending.extend(reversed(children(current)))


def token_items(node):
    pending = [node]
    while pending:
        current = pending.pop()
        if "token" in current:
            yield current
        else:
            pending.extend(reversed(current.get("children", ())))


def features(node):
    return {item["text"] for item in token_items(node) if item["token"].startswith("KW_")}


def name(node):
    named = child(node, "name")
    return tokens(named)[0] if named is not None else ""


def literal(node):
    if node is None:
        return False, None
    node = scalar(node)
    kind = node.get("node")
    if kind in {"true", "false", "null"}:
        return True, {"true": True, "false": False, "null": None}[kind]
    if kind == "string":
        return True, json.loads(tokens(node)[0])
    if kind == "number":
        return True, ast.literal_eval(tokens(node)[0])
    return False, None


def type_paths(node):
    """Inspect an owning type expression, retaining native application roles."""
    if node is None:
        return []
    node = scalar(node)
    reference = reference_spine(node)
    paths = []
    if reference is not None:
        if reference.name is not None:
            parts = [reference.name, *(step.name for step in reference.steps if step.kind == "member")]
            paths.append(".".join(parts))
        else:
            paths.extend(type_paths(reference.root))
        for step in reference.steps:
            for argument in step.arguments:
                paths.extend(type_paths(argument))
    else:
        for part in children(node):
            paths.extend(type_paths(part))
    return list(dict.fromkeys(paths))


def declaration_type_paths(node):
    paths = []
    typed_roles = {"alias_decl", "intent_decl", "value_decl", "format_decl", "field_decl",
                   "relationship_decl", "use_field", "member_decl", "parameter",
                   "template_parameter", "signature_member", "host_requirement"}
    for part in walk(node):
        if part["node"] in typed_roles:
            paths.extend(type_paths(declared_syntax(part)))
        elif part["node"] == "type_ref":
            paths.extend(type_paths(part))
        elif part["node"] == "primitive_property" and tokens(part)[:1] == ["base"]:
            for reference in children(part, "path"):
                paths.extend(type_paths(reference))
    return list(dict.fromkeys(paths))


def module_subtrees(node):
    """Inspect one module body without attributing a nested module's members to it."""
    pending = list(reversed(children(node)))
    while pending:
        part = pending.pop()
        if part["node"] == "module_decl":
            continue
        yield part
        pending.extend(reversed(children(part)))


def declarations(directory):
    """Find authored declaration/field names with the canonical syntax parser."""
    parser = make_parser()
    found = {}
    for path in sorted(directory.rglob("*.garns")):
        source = path.read_text(encoding="utf-8")
        tree = tree_document(parse_text(source, parser), source, str(path))["root"]
        for syntax, role in static_path_uses(tree):
            try:
                require_static_names(syntax)
            except CSTError as error:
                span = syntax['span']
                raise ValidationError(
                    f"{path}:{span['line']}:{span['column']}: {role} {error}",
                    span['line'], span['column'], span['start']) from error
        for module in walk(tree, "module_decl"):
            module_name = name(module)
            body = declaration_body(module)
            if body is module:
                continue
            for definition in module_subtrees(body):
                kind = definition["node"]
                if kind not in {
                    "record_decl", "resource_decl", "enum_decl", "value_decl",
                    "alias_decl", "primitive_decl", "source_decl", "view_decl", "intent_decl",
                    "format_decl", "predicate_decl", "query_decl", "signature_decl",
                    "trait_decl", "create_decl",
                }:
                    continue
                declaration = name(definition)
                fields, defaults, field_types, field_kinds, field_nodes = {}, {}, {}, {}, {}
                key_fields, unique_keys = [], []
                record_body = declaration_body(definition)
                if record_body["node"] == "record_body":
                    for field in children(record_body):
                        if field["node"] not in {"field_decl", "relationship_decl", "use_field", "derived_decl"}:
                            continue
                        field_name = name(field)
                        if not field_name and field["node"] == "derived_decl":
                            path_node = child(field, "path")
                            names = static_names(path_node) if path_node is not None else None
                            field_name = names[-1] if names else ""
                        fields[field_name] = features(field)
                        field_kinds[field_name] = field["node"]
                        type_node = declared_syntax(field)
                        if type_node is None and field["node"] == "use_field":
                            type_node = next((part for part in children(field) if part["node"] != "name"), None)
                        field_types[field_name] = type_paths(type_node)
                        field_nodes[field_name] = type_node
                        for modifier in walk(field, "field_modifier"):
                            if tokens(modifier)[:1] == ["default"]:
                                defaults[field_name] = literal(children(modifier)[-1])
                if kind == "enum_decl":
                    for variant in walk(definition, "enum_name"):
                        fields["-".join(item["text"] for item in token_items(variant)
                                        if item["token"] == "NAME")] = set()
                for key in [*walk(definition, "identity_clause"), *walk(definition, "collection_key")]:
                    paths = child(key, "path_list")
                    if paths is not None:
                        for reference in children(paths):
                            key_fields.extend(static_names(reference) or ())
                for unique in walk(definition, "unique_clause"):
                    paths = child(unique, "path_list")
                    unique_tokens = tokens(unique)
                    unique_keys.append({
                        "fields": [".".join(static_names(reference) or ()) for reference in children(paths)]
                                  if paths is not None else [],
                        "conditional": "when" in unique_tokens,
                        "absence_equal": "absence" in unique_tokens,
                    })
                found[(path.resolve(), module_name, declaration)] = {
                    "fields": fields, "defaults": defaults, "key_fields": key_fields,
                    "field_kinds": field_kinds, "field_type_nodes": field_nodes,
                    "declared_type_node": declared_syntax(definition),
                    "unique_keys": unique_keys, "field_types": field_types,
                    "type_paths": declaration_type_paths(definition),
                    "length_bounds": [int(value) for value in re.findall(
                        r"length\s*\(\s*(?:\$|value)\s*\)\s*<=\s*([0-9]+)", " ".join(tokens(definition)))],
                    "integer_bounds": [(operator, int(value.replace(" ", "")))
                        for operator, value in re.findall(
                            r"(?:\$|value)\s*(>=|<=)\s*(-?\s*[0-9]+)", " ".join(tokens(definition)))],
                    "features": features(definition), "kind": kind}
                if kind == "query_decl":
                    found[(path.resolve(), module_name, declaration)]["parameters"] = {
                        name(parameter) for parameter in walk(definition, "parameter")}
                if kind == "signature_decl":
                    found[(path.resolve(), module_name, declaration)]["methods"] = {
                        name(member) for member in walk(definition, "signature_member")
                        if {"method", "function"}.intersection(tokens(member))}
        for kind in ["module_decl", "world_decl", "deployment_decl"]:
            for definition in walk(tree, kind):
                authorities = []
                for placement in walk(definition, "placement"):
                    paths = children(placement, "path")
                    store = ".".join(static_names(paths[0]) or ()) if paths else ""
                    for placed in walk(placement, "placement_path"):
                        authority_path = child(placed, "path")
                        if authority_path is not None:
                            authorities.append((store, ".".join(static_names(authority_path) or ())))
                found[(path.resolve(), "", name(definition))] = {
                    "fields": {}, "defaults": {}, "key_fields": [], "unique_keys": [],
                    "field_types": {}, "type_paths": [], "length_bounds": [],
                    "features": features(definition), "kind": kind, "authorities": authorities}
    return found


def fact_present(value):
    """Normalize authored absence encodings without confusing literal false/0 defaults."""
    if value is None:
        return False
    if isinstance(value, dict):
        if value.get("absent") is True or value.get("kind") in {"none", "absent"}:
            return False
        if value and set(value) <= {"auto_created", "auto_now", "auto_now_add"}:
            return any(value.values())
        return bool(value)
    return True


def mapping_gaps(entry):
    """Normalize explicit partial mappings; never count a semantic_gap as exact."""
    gaps = []
    if not isinstance(entry, dict):
        return ["mapping entry is not an object"]
    if entry.get("status") == "gap":
        gaps.append(entry.get("reason", "unspecified gap"))
    for key, value in entry.items():
        if key in {"semantic_gap", "encoding_gap", "realization_gap"} and value:
            gaps.append(str(value))
        elif isinstance(value, dict):
            gaps.extend(mapping_gaps(value))
        elif isinstance(value, list):
            for item in value:
                if isinstance(item, dict):
                    gaps.extend(mapping_gaps(item))
    return list(dict.fromkeys(gaps))


def direct_field(target, declaration, fields, module=None):
    """Accept an exact direct field, optionally qualified by its owning record."""
    if not isinstance(target, str):
        return None
    parts = target.split(".")
    if len(parts) == 1 and parts[0] in fields:
        return parts[0]
    if len(parts) == 2 and parts[0] == declaration and parts[1] in fields:
        return parts[1]
    if (len(parts) == 3 and parts[:2] == [module, declaration]
            and parts[2] in fields):
        return parts[2]
    return None


def field_destination(entry, model_target, authored, directory):
    value = entry.get("target_field", entry.get("target"))
    target = model_target
    if isinstance(value, dict):
        target = {**model_target, **value}
        value = value.get("field", value.get("name"))
    if not isinstance(target, dict):
        return None, None
    key = ((directory / target.get("file", "")).resolve(), target.get("module"),
           target.get("declaration"))
    declaration = authored.get(key)
    if declaration is None:
        return None, None
    field = direct_field(value, key[2], declaration["fields"], key[1])
    return declaration, field


def query_projection(entry, model_target, authored, directory):
    value = entry.get("target")
    if not isinstance(value, dict) or value.get("clause") != "query_result":
        return False
    target = {**model_target, **value}
    declaration = authored.get(((directory / target.get("file", "")).resolve(),
                               target.get("module"), target.get("declaration")))
    return bool(declaration and declaration["kind"] == "query_decl"
                and value.get("parameter") in declaration.get("parameters", set()))


def bound_field_lengths(destination, field, authored):
    """Follow the actually bound type, never a similarly named unused intent."""
    pending = list(destination.get("field_types", {}).get(field, []))
    seen, bounds = set(), []
    while pending:
        path = pending.pop()
        if path in seen:
            continue
        seen.add(path)
        parts = path.split(".")
        candidates = [declaration for (_, module, named), declaration in authored.items()
                      if named == parts[-1] and (len(parts) == 1 or module == parts[-2])]
        if not candidates and len(parts) > 1:
            candidates = [declaration for (_, _, named), declaration in authored.items()
                          if named == parts[-1]]
        if len(candidates) != 1:
            continue
        definition = candidates[0]
        if definition["kind"] not in {"intent_decl", "alias_decl", "primitive_decl", "format_decl"}:
            continue
        bounds.extend(definition["length_bounds"])
        pending.extend(definition["type_paths"])
    return bounds


def type_parts(node):
    if node is None:
        return "", []
    node = scalar(node)
    kind = node["node"]
    nested = children(node)
    if kind in {"optional_generic", "prefix_optional"}:
        if kind == 'optional_generic' and nested:
            nested = children(nested[0])
        if len(nested) == 1 and scalar(nested[0]).get('node') == 'list_literal':
            nested = children(scalar(nested[0]))
        return "optional", nested
    if kind in {"null_type", "null"}:
        return "null", []
    if kind in {"type_union", "type_expr", "argument_type_expr"}:
        return "union", nested
    view = reference_spine(node)
    if view is not None and view.name is not None:
        path = ".".join((view.name, *(step.name for step in view.steps if step.kind == "member")))
        application = next((step for step in reversed(view.steps) if step.kind == "bracket"), None)
        return path, list(application.arguments) if application is not None else []
    return kind, nested


def type_definition(path, authored):
    parts = path.split(".")
    candidates = [value for (_, module, named), value in authored.items()
                  if named == parts[-1] and (len(parts) == 1 or module == parts[-2])]
    if not candidates and len(parts) > 1:
        candidates = [value for (_, _, named), value in authored.items() if named == parts[-1]]
    return candidates[0] if len(candidates) == 1 else None


def array_element_policy(node, authored):
    """Inspect actual nested element types, keeping container size separate."""
    seen = set()
    while node is not None:
        path, arguments = type_parts(node)
        if path == "list" and len(arguments) == 1:
            node = arguments[0]
            break
        if path == "optional" and len(arguments) == 1:
            node = arguments[0]
            continue
        definition = type_definition(path, authored)
        if definition is None or path in seen:
            return None
        seen.add(path)
        node = definition.get("declared_type_node")
    else:
        return None
    pending, seen = [node], set()
    policy = {"nullable": False, "lengths": [], "minimums": [], "maximums": []}
    while pending:
        node = pending.pop()
        path, arguments = type_parts(node)
        if path in {"optional", "null"}:
            policy["nullable"] = True
        pending.extend(arguments)
        if path in seen:
            continue
        seen.add(path)
        definition = type_definition(path, authored)
        if definition is not None:
            policy["lengths"].extend(definition.get("length_bounds", []))
            for operator, value in definition.get("integer_bounds", []):
                policy["minimums" if operator == ">=" else "maximums"].append(value)
            if definition.get("declared_type_node") is not None:
                pending.append(definition["declared_type_node"])
    return policy


def source_literal(value):
    if isinstance(value, dict):
        if value.get("kind") == "literal" or "value" in value:
            return True, value.get("value")
        if "literal" in value:
            return True, value["literal"]
        if "expression" in value:
            try:
                return True, ast.literal_eval(value["expression"])
            except (ValueError, SyntaxError, TypeError):
                return False, None
        return False, None
    if isinstance(value, (str, bool, int, float)) or value is None:
        return True, value
    return False, None


def literals_equal(left, right):
    # Python bool is an int subclass; persisted Boolean false is not numeric zero.
    if isinstance(left, bool) or isinstance(right, bool):
        return type(left) is type(right) and left == right
    return left == right


def constraint_target(entry, target, authored, directory, source, field_mappings,
                      field_owner=None):
    """Validate narrow existing declaration/field contracts; reject prose targets."""
    value = entry.get("target")
    field_owner = field_owner or target
    if not isinstance(target, dict):
        return False
    if query_projection(entry, target, authored, directory):
        return "relationship" in source.get("kind", "")
    if isinstance(value, dict):
        resolved_target = {**target, **value}
        candidate = authored.get(((directory / resolved_target.get("file", "")).resolve(),
                                  resolved_target.get("module") or "",
                                  resolved_target.get("declaration")))
        if candidate is None:
            return False
        if value.get("field"):
            rewritten = {**entry, "target": resolved_target["declaration"] + "." + value["field"]}
            return constraint_target(rewritten, resolved_target, authored, directory,
                                     source, field_mappings, field_owner)
        kind = source.get("kind", "")
        clause = value.get("clause")
        if clause == "method":
            return (candidate["kind"] == "signature_decl"
                    and value.get("member") in candidate.get("methods", set()))
        if clause == "preserve_unknown":
            return (candidate["kind"] == "format_decl"
                    and "preserve_unknown" in candidate["features"])
        if clause == "shape":
            return candidate["kind"] in {"record_decl", "enum_decl", "value_decl", "alias_decl",
                                         "trait_decl"}
        if clause == "enum":
            return candidate["kind"] == "enum_decl"
        if clause == "authority":
            return (value.get("store"), value.get("resource")) in candidate.get("authorities", [])
        if not clause:
            if "primary_key" in kind:
                clause = "identity"
            elif "unique" in kind:
                clause = "unique"
        if clause:
            rewritten = {**entry, "target": resolved_target["declaration"] + "." + clause}
            return constraint_target(rewritten, resolved_target, authored, directory,
                                     source, field_mappings, field_owner)
        destinations = [field_destination(field_mappings.get(field, {}), field_owner,
                                          authored, directory) for field in source.get("fields", [])]
        if not destinations or any(declaration is None or field is None
                                   for declaration, field in destinations):
            return False
        if kind in {"nullability", "storage_type"}:
            # Actual type existence is checked here; detailed codec/type equivalence is reviewed.
            return True
        if any(term in kind for term in ["default", "generation", "onupdate"]):
            for declaration, field in destinations:
                if {"default", "assigned"} & declaration["fields"][field]:
                    continue
                resource = authored.get(((directory / target.get("file", "")).resolve(),
                                         target.get("module"), target.get("resource")))
                if ("generation" in kind and resource and "generated" in resource["features"]
                        and field in resource["key_fields"]):
                    continue
                return False
            return True
        return False
    if not isinstance(value, str):
        return False
    parts = value.split(".")
    if len(parts) == 3 and parts[0] == target.get("module"):
        parts = parts[1:]
    if len(parts) != 2:
        return False
    key = ((directory / target.get("file", "")).resolve(), target.get("module"), parts[0])
    declaration = authored.get(key)
    if declaration is None:
        return False
    if parts[1] in declaration["fields"]:
        return True
    required = {"identity": "identity", "key": "key", "unique": "unique",
                "rule": "rule", "requires": "requires"}.get(parts[1])
    if not required or required not in declaration["features"]:
        return False
    mapped_fields = []
    for source_field in source.get("fields", []):
        mapping = field_mappings.get(source_field, {})
        if "target" not in mapping and "target_field" not in mapping:
            mapping = {**mapping, "target": source_field}
        destination, mapped_name = field_destination(mapping, field_owner, authored, directory)
        if destination is None or mapped_name is None:
            return False
        mapped_fields.append(mapped_name)
    if required in {"identity", "key"} and mapped_fields:
        actual = set(declaration["key_fields"])
        if source.get("kind") == "primary_key_component":
            return set(mapped_fields) <= actual
        return set(mapped_fields) == actual
    if required == "unique" and mapped_fields:
        candidates = [key for key in declaration["unique_keys"]
                      if set(key["fields"]) == set(mapped_fields)]
        semantics = source.get("semantics", {})
        condition = source.get("condition")
        if isinstance(semantics, dict):
            condition = condition or semantics.get("condition") or semantics.get("when")
        candidates = [key for key in candidates if key["conditional"] == bool(condition)]
        if isinstance(semantics, dict) and "nulls_distinct" in semantics:
            candidates = [key for key in candidates
                          if key["absence_equal"] == (semantics["nulls_distinct"] is False)]
        return bool(candidates)
    return True


def check_selections(directory, inventory, mapping, cache=None):
    """Resolve concrete targets and prove reachability from an authored world.

    This follows selected instances/shared aliases, not declaration-name guesses.
    It does not prove the source profile chose the right optional world.
    """
    from garns.frontend import Resolver, load
    from garns.frontend.model import first, children, tokens, StopResolution
    from garns.frontend.templates import canonical

    documents, errors = load([directory], cache)
    if errors:
        return {"passed": False, "diagnostics": [
            {"code": "E_SELECTION_INPUT", "message": message} for message in errors]}
    resolver = Resolver(documents)
    report = resolver.run()
    if report["diagnostics"]:
        return {"passed": False, "diagnostics": report["diagnostics"]}
    diagnostics, worlds = [], {}
    probe = {"span": {"line": 1, "column": 1}}

    def resolve(path):
        parts = path.split(".")
        for scope in resolver.files.values():
            if parts[0] in scope.names:
                try:
                    ref = resolver.lookup(parts[0], scope, {}, probe)
                    for part in parts[1:]:
                        ref = resolver.dereference(ref, scope, probe)
                        # Inventory reflection checks private implementation facts too;
                        # it does not grant those members to application consumers.
                        author = (ref.symbol.members if ref.symbol.kind != "world"
                                  else scope)
                        ref = resolver.member(ref, part, author or scope, probe)
                    return resolver.dereference(ref, scope, probe), scope
                except StopResolution:
                    continue
        return None, None

    def reachable(root, scope):
        pending, visited, resources = [root], set(), set()
        while pending:
            ref = resolver.dereference(pending.pop(), scope, probe)
            identity = ref.identity()
            if identity in visited:
                continue
            visited.add(identity)
            if len(visited) > 100000:
                raise ValueError("Selection graph exceeds audit bound")
            if ref.symbol.kind in {"target", "source", "view"}:
                resources.add(identity)
                continue
            definitions, names, expanded = [ref], set(), set()
            while definitions:
                definition = definitions.pop()
                if definition.identity() in expanded:
                    continue
                expanded.add(definition.identity())
                if definition.symbol.members is not None:
                    names.update(definition.symbol.members.names)
                definitions.extend(resolver.bases(definition, scope, probe))
            for member_name in names:
                try:
                    # Resolve on the selected derived instance, retaining overrides
                    # and selected-instance identity rather than collecting base rows.
                    author = ref.symbol.members if ref.symbol.kind != "world" else scope
                    member = resolver.member(ref, member_name, author or scope, probe)
                    if member.symbol.kind in {"instance", "shared", "target", "source", "view"}:
                        pending.append(member)
                except StopResolution:
                    continue
        return resources

    symbols = {symbol.uid: symbol for symbol in resolver.symbols}
    for root in list(resolver.components.values()):
        if root.symbol.kind != "world":
            continue
        scope = resolver.files[root.symbol.file]
        name = ".".join(symbols[uid].name for uid in root.instance if uid in symbols)
        try:
            worlds[name] = reachable(root, scope)
        except (StopResolution, ValueError) as exc:
            diagnostics.append({"code": "E_WORLD_SELECTION", "message": str(exc)})
    selected, selected_refs = [], []
    source_models = {model["id"]: model for model in inventory.get("models", [])}
    for entry in mapping.get("models", []):
        target = entry.get("target", {})
        if not isinstance(target, dict) or not target.get("resource"):
            continue
        model = source_models.get(entry.get("source"), {})
        selection = entry.get("selection", target.get("selected", {}))
        if isinstance(selection, dict) and selection.get("status") in {"abstract", "schema-only"}:
            if not selection.get("reason"):
                diagnostics.append({"code": "E_SELECTION_REASON", "message": entry["source"]})
            continue
        path = selection.get("path") if isinstance(selection, dict) else None
        prefix = (target.get("instance") or target.get("selected_instance")
                  or (selection.get("instance") if isinstance(selection, dict) else None))
        if not path and prefix:
            path = prefix + "." + target["resource"]
        if not path:
            diagnostics.append({"code": "E_RESOURCE_SELECTION", "message": entry["source"]})
            continue
        ref, scope = resolve(path)
        if ref is None or ref.symbol.kind not in {"target", "source", "view"}:
            diagnostics.append({"code": "E_SELECTED_RESOURCE", "message": path})
            continue
        expected_file = (directory / target.get("file", "")).resolve()
        if (ref.symbol.file.resolve() != expected_file
                or ref.symbol.name != target["resource"] or not ref.instance):
            diagnostics.append({"code": "E_SELECTED_IDENTITY", "message": path})
            continue
        owners = [world for world, identities in worlds.items() if ref.identity() in identities]
        if not owners:
            diagnostics.append({"code": "E_WORLD_REACHABILITY", "message": path})
            continue
        selected.append({"source": entry["source"], "path": path, "worlds": owners})
        selected_refs.append((ref, scope, path))
    selected_families = {}
    for identities in worlds.values():
        for identity in identities:
            # One source declaration may legitimately have separately selected
            # default/optional-profile instances; either must be world-reachable.
            selected_families.setdefault(identity[0], set()).add(identity)
    reference_count = 0
    for resource, scope, path in selected_refs:
        shape = first(resource.symbol.node, "type_ref")
        if shape is None:
            continue
        try:
            row = resolver.declaration_type(resource, shape)
            definitions, field_names, seen = [row], set(), set()
            while definitions:
                definition = definitions.pop()
                if definition.identity() in seen:
                    continue
                seen.add(definition.identity())
                if definition.symbol.members is not None:
                    field_names.update(definition.symbol.members.names)
                definitions.extend(resolver.bases(definition, scope, probe))
            for field_name in field_names:
                field = resolver.member(resource, field_name, row.symbol.members or scope, probe)
                if field.symbol.kind != "field":
                    continue
                typed = resolver.value_type(field, scope, probe)
                pending, expanded = [typed] if typed is not None else [], set()
                while pending:
                    value = canonical(resolver, pending.pop())
                    if value.identity() in expanded:
                        continue
                    expanded.add(value.identity())
                    if value.symbol.name == "identity" and len(value.args) == 1:
                        target = resolver.dereference(value.args[0], scope, probe)
                        families = selected_families.get(target.symbol.uid)
                        if families is not None:
                            reference_count += 1
                            if target.identity() not in families:
                                diagnostics.append({"code": "E_REFERENCE_FAMILY", "message":
                                    f"{path}.{field_name}: {target.symbol.name} references "
                                    "a different or unselected instance of a canonical resource"})
                    pending.extend(value.args)
        except StopResolution as exc:
            diagnostics.append({"code": "E_REFERENCE_RESOLUTION", "message":
                                f"{path}: {exc}"})
    return {"passed": not diagnostics, "resources": selected,
            "worlds": sorted(worlds), "diagnostics": diagnostics,
            "canonical_identity_references_checked": reference_count,
            "frontend_passed": report["passed"], "frontend_complete": report["complete"],
            "dependent_obligations": len(report["dependent_obligations"])}


def audit(directory, semantic_selections=False, cache=None):
    directory = Path(directory).resolve()
    diagnostics = []
    counts = Counter()

    def error(code, message):
        diagnostics.append({"code": code, "message": message})

    try:
        inventory = json.loads((directory / "inventory.json").read_text(encoding="utf-8"))
        mapping = json.loads((directory / "mapping.json").read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        return {"application": directory.name, "passed": False,
                "diagnostics": [{"code": "E_INPUT", "message": str(exc)}]}
    for document, expected in [(inventory, "garns.public-inventory.v1"),
                               (mapping, "garns.public-mapping.v1")]:
        if document.get("schema") != expected:
            error("E_SCHEMA", f"Expected {expected}")
        if document.get("application") != directory.name:
            error("E_APPLICATION", "Application identity must match its corpus directory")
    try:
        authored = declarations(directory)
    except (OSError, ValidationError) as exc:
        return {"application": directory.name, "passed": False,
                "diagnostics": [{"code": "E_GARNS", "message": str(exc)}]}
    source_models = inventory.get("models", [])
    mapped_models = mapping.get("models", [])
    if not isinstance(source_models, list) or not isinstance(mapped_models, list):
        error("E_MODELS", "Model inventories and mappings must be arrays")
        source_models, mapped_models = [], []
    by_id = {}
    for item in mapped_models:
        identity = item.get("source")
        if identity in by_id:
            error("E_DUPLICATE_MAPPING", str(identity))
        by_id[identity] = item
    source_ids = set()
    for model in source_models:
        identity = model.get("id")
        counts["models"] += 1
        if identity in source_ids:
            error("E_DUPLICATE_MODEL", str(identity))
        source_ids.add(identity)
        selected = by_id.get(identity)
        if selected is None:
            error("E_MODEL_UNMAPPED", str(identity))
            continue
        target = selected.get("target")
        target_fields, target_declaration = None, None
        if isinstance(target, dict):
            target_path = (directory / target.get("file", "")).resolve()
            if not target_path.is_relative_to(directory):
                error("E_TARGET_BOUNDARY", str(identity))
            key = (target_path, target.get("module"), target.get("declaration"))
            if key not in authored:
                error("E_TARGET_DECLARATION", f"{identity}: {key[1:]}")
            else:
                target_declaration = authored[key]
                target_fields = target_declaration["fields"]
        elif selected.get("status") != "gap" or not selected.get("reason"):
            error("E_TARGET_MODEL", f"{identity}: target or explicit gap required")
        source_fields = model.get("fields", [])
        constraints = model.get("constraints", [])
        if not isinstance(source_fields, list) or not isinstance(constraints, list):
            error("E_FEATURES", f"{identity}: fields/constraints must be arrays")
            continue
        field_names = [field.get("name") for field in source_fields]
        constraint_ids = [constraint.get("id") for constraint in constraints]
        if len(set(field_names)) != len(field_names):
            error("E_DUPLICATE_FIELD", str(identity))
        if len(set(constraint_ids)) != len(constraint_ids):
            error("E_DUPLICATE_CONSTRAINT", str(identity))
        for kind, names, entries in [
            ("field", field_names, selected.get("fields", {})),
            ("constraint", constraint_ids, selected.get("constraints", {})),
        ]:
            if not isinstance(entries, dict):
                error("E_MAPPING_SHAPE", f"{identity}: {kind} mapping must be an object")
                continue
            if set(names) != set(entries):
                error("E_FEATURE_ACCOUNTING", f"{identity} {kind}: "
                      f"missing={sorted(set(names) - set(entries))}; "
                      f"extra={sorted(set(entries) - set(names))}")
            for feature in names:
                counts[kind + "s"] += 1
                entry = entries.get(feature, {})
                if not isinstance(entry, dict) or entry.get("status") not in {"modeled", "gap"}:
                    error("E_MAPPING_STATUS", f"{identity} {kind} {feature}")
                    continue
                if kind == "field" and "field_provider" in entry:
                    provider = entry["field_provider"]
                    label = f"{identity} {feature}"
                    if not isinstance(provider, dict) or provider.get("status") not in {"modeled", "gap"}:
                        error("E_FIELD_PROVIDER_STATUS", label)
                    elif provider["status"] == "gap":
                        if not provider.get("reason"):
                            error("E_FIELD_PROVIDER_REASON", label)
                    else:
                        provider_file = provider.get("file")
                        provider_path = (directory / provider_file).resolve() if isinstance(provider_file, str) else directory
                        provider_key = (provider_path, provider.get("module"), provider.get("instance"))
                        declared = authored.get(provider_key)
                        if (not provider_path.is_relative_to(directory) or declared is None
                                or declared["kind"] != "create_decl"):
                            error("E_FIELD_PROVIDER_TARGET", f"{label}: {provider_key[1:]}")
                gaps = mapping_gaps(entry)
                if gaps:
                    counts[kind + "s_with_gaps"] += 1
                    if entry.get("status") == "gap" and not entry.get("reason"):
                        error("E_GAP_REASON", f"{identity} {kind} {feature}")
                else:
                    counts[kind + "s_without_recorded_gaps"] += 1
                if kind == "field" and entry.get("status") == "modeled":
                    effective_entry = entry if "target" in entry or "target_field" in entry else {
                        **entry, "target": feature}
                    destination, mapped_field = field_destination(
                        effective_entry, target, authored, directory)
                    projection = query_projection(effective_entry, target, authored, directory)
                    if (destination is None or mapped_field is None) and not projection:
                        error("E_TARGET_FIELD", f"{identity} {feature}: {entry.get('target')}")
                    source_field = next(item for item in source_fields if item["name"] == feature)
                    source_type = str(source_field.get("source_type", source_field.get("type", "")))
                    is_many_to_many = "ManyToMany" in source_type
                    if (is_many_to_many and target.get("resource") and destination is not None
                            and mapped_field is not None
                            and destination.get("field_kinds", {}).get(mapped_field) == "field_decl"):
                        error("E_M2M_STORED_NAVIGATION", f"{identity}.{feature}: "
                              "many-to-many navigation cannot be an independent stored owner field; "
                              "map the join resource and read-only projection/derived relationship")
                    domain = source_field.get("array_element_domain")
                    if "ArrayField" in source_type and target.get("resource") and not isinstance(domain, dict):
                        error("E_ARRAY_DOMAIN", f"{identity}.{feature}: normalized storage element "
                              "domain required separately from Django input validation")
                    if isinstance(domain, dict) and destination is not None and mapped_field is not None:
                        policy = array_element_policy(
                            destination.get("field_type_nodes", {}).get(mapped_field), authored)
                        if policy is None:
                            error("E_ARRAY_DOMAIN", f"{identity}.{feature}: actual list element "
                                  "type could not be verified")
                        else:
                            if domain.get("storage_nullable") is not policy["nullable"]:
                                error("E_ARRAY_ELEMENT_NULL", f"{identity}.{feature}: source "
                                      "storage element nullability differs from actual element type")
                            if "max_length" in domain and domain["max_length"] is not None:
                                if not policy["lengths"] or min(policy["lengths"]) != domain["max_length"]:
                                    error("E_ARRAY_ELEMENT_BOUND", f"{identity}.{feature}: "
                                          "actual element type does not bind source VARCHAR width")
                            for fact, values, choose in [
                                ("minimum", policy["minimums"], max),
                                ("maximum", policy["maximums"], min),
                            ]:
                                if fact in domain and (not values or choose(values) != domain[fact]):
                                    error("E_ARRAY_ELEMENT_BOUND", f"{identity}.{feature}: "
                                          f"actual element type does not bind source {fact}")
                if kind == "constraint" and entry.get("status") == "modeled":
                    source_constraint = next((item for item in constraints
                                              if item.get("id") == feature), {})
                    if not constraint_target(entry, target, authored, directory,
                                             source_constraint, selected.get("fields", {})):
                        error("E_CONSTRAINT_TARGET", f"{identity} {feature}: "
                              "requires an existing narrow field/rule/key/unique target")
                    if source_constraint.get("kind") == "max_length":
                        source_bound = source_constraint.get("semantics")
                        if isinstance(source_bound, dict):
                            source_bound = source_bound.get("max_length", source_bound.get("limit"))
                        if isinstance(source_bound, int) and not isinstance(source_bound, bool):
                            for source_field in source_constraint.get("fields", []):
                                destination, mapped_field = field_destination(
                                    selected.get("fields", {}).get(source_field, {}), target,
                                    authored, directory)
                                if destination is not None and mapped_field is not None:
                                    bounds = bound_field_lengths(destination, mapped_field, authored)
                                    if not bounds and source_constraint.get("database_enforced") is True:
                                        error("E_BOUND_LENGTH", f"{identity}.{source_field}: "
                                              f"source max_length={source_bound} is database-enforced; "
                                              "actual bound field type has no verified length policy")
                                    if bounds and min(bounds) != source_bound:
                                        error("E_BOUND_LENGTH", f"{identity}.{source_field}: "
                                              f"source max_length={source_bound}; actual bound type "
                                              f"max_length={min(bounds)}")
        for field in source_fields:
            field_name = field.get("name")
            field_map = selected.get("fields", {}).get(field_name, {})
            for fact in ["default", "generation", "server_default"]:
                if not fact_present(field.get(fact)):
                    continue
                destination, destination_field = field_destination(
                    field_map, target, authored, directory)
                if fact in {"default", "server_default"} and destination_field is not None:
                    source_known, source_value = source_literal(field[fact])
                    target_known, target_value = destination["defaults"].get(
                        destination_field, (False, None))
                    if source_known and target_known and not literals_equal(source_value, target_value):
                        error("E_DEFAULT_VALUE", f"{identity}.{field_name}: "
                              "source and authored literal defaults differ")
                covered = mapping_gaps(field_map) or any(
                    field_name in constraint.get("fields", []) and any(
                        token in str(constraint.get("kind", "")).lower()
                        for token in [fact, "default", "generat"])
                    and constraint.get("id") in selected.get("constraints", {})
                    for constraint in constraints
                )
                if not covered:
                    # A metadata flag alone is no evidence that an authored policy exists.
                    covered = False
                if not covered and target_fields is not None:
                    field_target = field_map.get("target_field", field_map.get("target", field_name))
                    mapped_name = direct_field(field_target, target.get("declaration"), target_fields,
                                               target.get("module"))
                    if mapped_name is not None:
                        covered = (fact == "default" and "default" in target_fields[mapped_name]
                                   or fact == "generation" and bool(
                                       {"assigned", "default"} & target_fields[mapped_name]))
                        if fact == "default" and covered:
                            source_known, source_value = source_literal(field[fact])
                            target_known, target_value = target_declaration["defaults"].get(
                                mapped_name, (False, None))
                            if source_known and target_known and not literals_equal(
                                    source_value, target_value):
                                error("E_DEFAULT_VALUE", f"{identity}.{field_name}: "
                                      "source and authored literal defaults differ")
                        if fact == "generation" and not covered and isinstance(target, dict):
                            resource = authored.get(((directory / target.get("file", "")).resolve(),
                                                     target.get("module"), target.get("resource")))
                            covered = bool(resource and "generated" in resource["features"]
                                           and mapped_name in resource["key_fields"])
                if not covered:
                    error("E_FIELD_POLICY_UNACCOUNTED", f"{identity}.{field_name}: {fact}")
    extra = set(by_id) - source_ids
    if extra:
        error("E_EXTRA_MODELS", str(sorted(extra)))
    selections = None
    if semantic_selections:
        selections = check_selections(directory, inventory, mapping, cache)
        diagnostics.extend(selections["diagnostics"])
    return {"application": directory.name, "passed": not diagnostics,
            "discovery_complete": inventory.get("discovery", {}).get("complete", False),
            "counts": dict(counts), "diagnostics": diagnostics, "selections": selections,
            "limits": "Checks authored accounting/targets; independent source discovery and "
                      "semantic review remain required. Recorded mapping claims are not "
                      "automatically verified source semantics or backend proofs."}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("applications", nargs="+", type=Path)
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--check-selections", action="store_true")
    parser.add_argument("--cache-dir", type=Path)
    args = parser.parse_args(argv)
    results = [audit(path, args.check_selections, args.cache_dir) for path in args.applications]
    report = {"schema": "garns.public-coverage.v1", "passed": all(
        result["passed"] for result in results), "applications": results}
    if args.json:
        print(json.dumps(report, indent=2))
    else:
        for result in results:
            print(f"{result['application']}: {result.get('counts', {})}")
            for diagnostic in result["diagnostics"]:
                print(f"  {diagnostic['code']}: {diagnostic['message']}")
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
