"""Author the canonical full ORM domain from audited inventory facts.

The mapping reports preserve unsupported vendor constraints as individual gaps.
No application imports, dependency installation, runtime or schema migration occurs.
"""
from __future__ import annotations

import copy
import json
from pathlib import Path
import re
import sys

BASE = Path(__file__).resolve().parent.parent


def identifier(text):
    name = re.sub(r"[^A-Za-z0-9_]", "_", str(text))
    if not name or name[0].isdigit():
        name = "N_" + name
    return name


def quoted(value):
    return json.dumps(value, ensure_ascii=False)


def literal(value):
    if isinstance(value, bool):
        return "true" if value else "false"
    if value is None:
        return "null"
    if isinstance(value, str):
        pieces = []
        current = ""
        for char in value:
            if current and len(quoted(current + char)) > 65:
                pieces.append(quoted(current))
                current = ""
            current += char
        pieces.append(quoted(current))
        return " ++ ".join(pieces)
    if isinstance(value, list):
        return "[" + ", ".join(literal(v) for v in value) + "]"
    if isinstance(value, dict):
        return "{" + ", ".join(identifier(k) + "=" + literal(v)
                                for k, v in value.items()) + "}"
    return quoted(value)


def wrap_line(line):
    result = []
    while len(line) > 100:
        inside = False
        escaped = False
        positions = []
        for index, char in enumerate(line):
            if char == '"' and not escaped:
                inside = not inside
            if not inside and char == " " and 12 < index <= 96:
                positions.append(index)
            escaped = char == "\\" and not escaped
            if char != "\\":
                escaped = False
        if not positions:
            break
        split = positions[-1]
        result.append(line[:split])
        line = "            " + line[split:].strip()
    result.append(line)
    return result


def scalar(field):
    if field.get("pg_array_max_length"):
        return "PgVarchar" + str(field["pg_array_max_length"])
    if field.get("pg_array_signed_width"):
        return "PgInt" + str(field["pg_array_signed_width"])
    if field.get("source_type") in {"DecimalField", "Decimal", "Numeric"}:
        return "ExactNumber"
    if field.get("source_type") == "UUIDField":
        return "UUID"
    if field.get("source_type") == "TimeField":
        return "TimeOfDay"
    if field.get("source_type") == "DateField":
        return "DateValue"
    if field.get("source_type") == "DurationField":
        return "Duration"
    if field.get("source_type") == "DateTimeField":
        return "ZonedTimestamp"
    if field.get("source_type") in {"DateTime", "datetime"}:
        return "NaiveTimestamp"
    types = {"integer": "Integer", "text": "Text", "boolean": "Boolean",
             "number": "Float64", "bytes": "Bytes", "timestamp": "Timestamp",
             "json": "Json"}
    if field["type"] == "array":
        element = field.get("element_contract")
        inner = scalar(element) if element else types.get(field.get("element_type"), "Text")
        if element and field.get("source_type") in {"ArrayField", "ARRAY"}:
            inner = "optional " + inner
        return "list<" + inner + ">"
    return types.get(field["type"], "Text")


def effective_default(field):
    result = field.get("default_literal", field.get("default"))
    known_references = {
        "TerminalShellChoices.CMD": "cmd", "TerminalShellChoices.BASH": "bash",
        "default_task_supported_platforms": ["windows"],
    }
    if isinstance(result, dict) and result.get("reference") in known_references:
        return known_references[result["reference"]]
    if result == {"reference": "list"}:
        return []
    if result == {"reference": "dict"}:
        return {}
    server = field.get("server_default")
    if result == {"absent": True} and server != {"absent": True}:
        result = server
        if isinstance(result, str):
            if field["type"] == "integer" and re.fullmatch(r"-?\d+", result):
                result = int(result)
            elif field["type"] == "boolean" and result.lower() in {"true", "false", "0", "1"}:
                result = result.lower() in {"true", "1"}
    return result


def container_default(field, default):
    return isinstance(default, (list, dict)) and (
        "default_literal" in field or field.get("default_syntax_kind") in {"Dict", "List", "Tuple"}
        or field.get("default") in ({"reference": "dict"}, {"reference": "list"},
                                    {"reference": "default_task_supported_platforms"}))


def names_for(models, app):
    names = {}
    used = set()
    ordered = sorted(models, key=lambda m: (
        m["repository"] not in {"tacticalrmm", "CAPEv2"},
        "dist_db" in m["path"], m["id"]))
    for model in ordered:
        name = identifier(model["name"])
        if name in used:
            prefix = "Distributed" if "dist_db" in model["path"] else (
                "Framework" if model["repository"] == "django" else
                identifier(model["repository"]).capitalize())
            name = prefix + name
        number = 2
        original = name
        while name in used:
            name = original + str(number)
            number += 1
        names[model["id"]] = name
        used.add(name)
    return names


def resolve_target(target, model, models):
    if isinstance(target, dict):
        target = target.get("reference", "")
    if not target:
        return None
    if target in {"self", model["name"]}:
        return model
    if target == "User":
        return next((m for m in models if m["name"] == "User"
                     and m["repository"] == model.get("application_repository")), None) or next(
            (m for m in models if m["name"] == "User" and m["repository"] == "django"), None)
    exact = next((m for m in models if m["id"] == target), None)
    if exact:
        return exact
    if target in {"settings.AUTH_USER_MODEL", "AUTH_USER_MODEL"}:
        return next((m for m in models if m["name"] == "User"
                     and m["repository"] == model.get("application_repository")), None) or next(
            (m for m in models if m["name"] == "User" and m["repository"] == "django"), None)
    if isinstance(target, str) and "." in target:
        parts = target.split(".")
        # SQL references are actual table.column; Django references app.Model.
        table = ".".join(parts[:-1])
        candidates = [m for m in models if m["storage"].get("table") == table]
        if candidates:
            return next((m for m in candidates if m["path"] == model["path"]), candidates[0])
        name = parts[-1]
        candidates = [m for m in models if m["name"] == name]
        app_label = parts[-2]
        scoped = [m for m in candidates if "/" + app_label + "/" in "/" + m["path"]]
        if scoped:
            return scoped[0]
    else:
        name = target
        candidates = [m for m in models if m["name"] == name]
    return next((m for m in candidates if m["path"] == model["path"]), None) or next(
        (m for m in candidates if m["repository"] == model["repository"]), None) or (
            candidates[0] if candidates else None)


def entry_gap(reason, evidence, limitation):
    return {"status": "gap", "reason": reason, "evidence": evidence,
            "limitation": limitation}


def navigation_bindings(models):
    result = {}
    concrete = [m for m in models if not m["abstract"] and m["storage"].get("active", True)
                and m["kind"] not in {"enum", "document", "document_fragment"}]
    for model in concrete:
        for field in model["fields"]:
            relation = field.get("relationship", {})
            if not relation.get("orm_navigation") or relation.get("cardinality") == "many":
                continue
            target = resolve_target(relation.get("target"), model, models)
            if not target:
                continue
            candidates = [f for f in model["fields"] if not f.get("relationship", {}).get(
                "orm_navigation") and resolve_target(f.get("relationship", {}).get("target"),
                                                    model, models) is target]
            owner = next((f for f in candidates if f["name"] == field["name"] + "_id"), None)
            if owner is None and len(candidates) == 1:
                owner = candidates[0]
            if owner:
                result[(model["id"], field["name"])] = {
                    "mode": "alias", "owner": model, "field": owner["name"]}
                if relation.get("inverse"):
                    owner["logical_inverse"] = relation["inverse"]
                    owner["inverse_evidence"] = field["evidence"]
    for model in concrete:
        for field in model["fields"]:
            key = (model["id"], field["name"])
            if key in result:
                continue
            relation = field.get("relationship", {})
            if not relation.get("orm_navigation") and relation.get("cardinality") != "many":
                continue
            target = resolve_target(relation.get("target"), model, models)
            if not target:
                continue
            through = relation.get("through")
            if isinstance(through, dict):
                through = through.get("reference")
            association = next((m for m in models if m["id"] == model["id"]
                                + ":implicit:" + field["name"]), None)
            association = association or next((m for m in models if through in {
                m["name"], m["storage"].get("table")}), None) if through else association
            if association:
                ends = [(f, resolve_target(f.get("relationship", {}).get("target"), association,
                                          models)) for f in association["fields"]
                        if f.get("relationship")]
                left = next((f for f, end in ends if end is model), None)
                right = next((f for f, end in ends if end is target), None)
                if left and right and left is not right:
                    result[key] = {"mode": "through", "association": association,
                                   "left": left["name"], "right": right["name"], "target": target}
                    continue
            for child in target["fields"]:
                end = resolve_target(child.get("relationship", {}).get("target"), target, models)
                if end is model and child.get("logical_inverse") == field["name"]:
                    result[key] = {"mode": "inverse", "owner": target, "field": child["name"]}
                    break
    return result


def main(app):
    folder = BASE / app
    inventory_path = folder / "inventory.json"
    inventory = json.loads(inventory_path.read_text())
    models = inventory["models"]
    names = names_for(models, app)
    module = "TacticalPersistence" if app == "tacticalrmm" else "CapePersistence"
    lines = ["// Independently authored full ORM field graph; source facts: inventory.json.",
             "// Vendor refinements and nonstored ORM navigation: see mapping.json.",
             "export module " + module + " {",
             "    public primitive ZonedTimestamp {}",
             "    public primitive NaiveTimestamp {}",
             "    public primitive TimeOfDay {}",
             "    public primitive DateValue {}",
             "    public primitive Duration {}",
             "    public intent UUID: Text",
             "    public intent PgInt16: Integer requires value >= -32768 and value <= 32767",
             "    public intent PgInt32: Integer requires value >= -2147483648 and value <= 2147483647",
             "    public intent PgInt64: Integer requires value >= -9223372036854775808",
             "        and value <= 9223372036854775807",
             "    public type Timestamp = " + ("ZonedTimestamp" if app == "tacticalrmm"
                                             else "NaiveTimestamp"),
             "    // Recursive JSON retains native scalar, list and object structure.",
             "    public value Json = null | Boolean | ExactNumber | Text",
             "        | list<Json> | object<Text, Json>"]
    lengths = sorted({field["element_contract"]["pg_array_max_length"]
                      for model in models for field in model["fields"]
                      if field.get("element_contract", {}).get("pg_array_max_length")})
    for length in lengths:
        lines.append("    public intent PgVarchar" + str(length)
                     + ": Text requires length(value) <= " + str(length))
    generation_methods = {}
    for model in models:
        if model["kind"] == "enum":
            continue
        for field in model["fields"]:
            default = effective_default(field)
            generated = field.get("generation")
            callback = (isinstance(default, dict) and default != {"absent": True}
                        and not container_default(field, default))
            timestamp = generated in ("application update timestamp", "application insert timestamp")
            if callback or timestamp:
                reference = default.get("reference") if isinstance(default, dict) else None
                if timestamp or reference == "timezone.now":
                    method = "currentTime"
                elif reference in {"uuid.uuid4", "uuid4"}:
                    method = "newUuid"
                else:
                    method = "initial_" + names[model["id"]] + "_" + identifier(field["name"])
                generation_methods[(model["id"], field["name"])] = method
    if generation_methods:
        lines.append("    public signature ApplicationDefaults {")
        declared_methods = set()
        for model in models:
            for field in model["fields"]:
                method = generation_methods.get((model["id"], field["name"]))
                if method and method not in declared_methods:
                    ftype = scalar(field)
                    lines.append("        function " + method + "(): " + ftype)
                    declared_methods.add(method)
        lines += ["    }", "    requires context applicationDefaults: ApplicationDefaults"]
    for model in models:
        for field in model["fields"]:
            if not field.get("codec"):
                continue
            codec_name = names[model["id"]] + "_" + identifier(field["name"])
            logical = ("optional " if field.get("nullable") else "") + scalar(field)
            wire = ("optional " if field.get("nullable") else "") + "Text"
            lines += ["    // Host codec follows the inventoried source transform; no inverse law is assumed.",
                      "    requires pure function encode_" + codec_name + "(value: " + logical + "): " + wire,
                      "    requires pure function decode_" + codec_name + "(wire: " + wire + "): " + logical]
    mappings = []
    current_repo = "tacticalrmm" if app == "tacticalrmm" else "CAPEv2"
    for model in models:
        model["application_repository"] = current_repo
    navigations = navigation_bindings(models)
    for model in models:
        if model["kind"] in {"document", "document_fragment"}:
            continue
        name = names[model["id"]]
        if model["kind"] == "enum":
            members = [identifier(f["name"]) for f in model["fields"]]
            lines += ["", "    public enum " + name + " {",
                      "        " + ",\n        ".join(members), "    }"]
            mappings.append({"source": model["id"], "target": {
                "file": "persistence.garns", "module": module, "declaration": name},
                "fields": {f["name"]: {"status": "modeled", "target": name + "."
                           + identifier(f["name"]), "wire_value": f["wire_value"],
                           "evidence": f["evidence"]} for f in model["fields"]},
                "constraints": {}})
            continue
        is_table = (not model["abstract"] and model["storage"].get("active", True)
                    and not model["storage"].get("meta", {}).get("proxy"))
        mapping = {"source": model["id"], "target": {
            "file": "persistence.garns", "module": module, "declaration": name + "Row"},
                   "fields": {}, "constraints": {}}
        if is_table:
            mapping["target"]["resource"] = name
        lines += ["", "    // " + model["repository"] + ": " + model["name"],
                  "    public record " + name + "Row {"]
        present = set()
        record_rules = {}
        validation_lines = []
        for field in model["fields"]:
            if field.get("activation", "").startswith("SITES_ENABLED; false"):
                mapping["fields"][field["name"]] = entry_gap(
                    "Field is absent in the configured sites-disabled source branch",
                    field["evidence"], "Alternative installed-app branches are not simultaneous fields")
                continue
            navigation = navigations.get((model["id"], field["name"]))
            if navigation:
                mode = navigation["mode"]
                if mode == "alias":
                    endpoint = name + "Row." + identifier(navigation["field"])
                elif mode == "inverse":
                    endpoint = {"declaration": names[navigation["owner"]["id"]] + "Row",
                                "field": identifier(navigation["field"])}
                else:
                    endpoint = "navigate_" + name + "_" + identifier(field["name"])
                    association = names[navigation["association"]["id"]]
                    target_name = names[navigation["target"]["id"]]
                    validation_lines += [
                        "    public query " + endpoint + "(owner: identity<" + name + ">) {",
                        "        select { " + target_name + " as target",
                        "            where exists " + association + " edge where edge."
                        + identifier(navigation["left"]) + " == owner and edge."
                        + identifier(navigation["right"]) + " == target }", "    }"]
                mapping["fields"][field["name"]] = {
                    "status": "modeled", "target": ({"declaration": endpoint,
                        "clause": "query_result", "parameter": "owner"} if mode == "through"
                        else endpoint), "navigation_kind": mode,
                    "semantics": "nonstored navigation over the authoritative FK/through rows",
                    "evidence": field["evidence"]}
                continue
            fname = identifier(field["name"])
            present.add(field["name"])
            target = resolve_target(field.get("relationship", {}).get("target"), model, models)
            if target and not target["abstract"] and target["storage"].get("active", True):
                ftype = "identity<" + names[target["id"]] + ">"
                if field.get("relationship", {}).get("cardinality") == "many":
                    ftype = "set<" + ftype + ">"
            else:
                ftype = scalar(field)
            if field.get("nullable") is True:
                ftype = "optional " + ftype
            prefix = "identity " if field.get("relationship") else ""
            line = "        " + prefix + fname + ": " + ftype
            type_end = len(line)
            default = effective_default(field)
            callback_method = generation_methods.get((model["id"], field["name"]))
            # Only literal scalar defaults are admitted here; callbacks stay explicit gaps.
            if callback_method:
                expression = "applicationDefaults." + callback_method + "()"
                if field.get("generation") in ("application update timestamp",
                                               "application insert timestamp"):
                    events = "create, update" if field["generation"] == (
                        "application update timestamp") else "create"
                    line += " assigned " + expression + " on " + events
                else:
                    line += " default " + expression
            elif default is None and field.get("nullable") is True:
                line += " default null"
            elif (isinstance(default, (str, bool, int, float)) or container_default(
                    field, default)) and not field.get("relationship"):
                rendered = literal(default)
                line += " default " + rendered
            field_line_index = len(lines)
            lines.append(line)
            mapping["fields"][field["name"]] = {
                "status": "modeled", "target": name + "Row." + fname,
                "carrier": ftype,
                "evidence": field["evidence"]}
            if field.get("type") == "json":
                mapping["fields"][field["name"]]["representation"] = (
                    "recursive JSON value; known document substructures inventoried separately")
            if field.get("relationship") and not target:
                mapping["fields"][field["name"]]["relationship_resolution"] = "unresolved source target"
            if field.get("source_type") in {
                    "PositiveIntegerField", "PositiveSmallIntegerField", "PositiveBigIntegerField"}:
                condition = fname + " >= 0"
                if field.get("nullable"):
                    condition = fname + " == null or " + condition
                lines.append("        rule: " + condition)
                record_rules[(field["name"], "nonnegative_database_check")] = name + "Row.rule"
            if model["kind"] == "django" and field.get("persisted", True):
                for validation_kind in ["blank_validation", "builtin_validation"]:
                    if not any(c["kind"] == validation_kind and c["fields"] == [field["name"]]
                               for c in model["constraints"]):
                        continue
                    rule_name = "validate_" + validation_kind + "_" + name + "_" + fname
                    if validation_kind == "blank_validation" and field["type"] in {
                            "text", "integer", "boolean", "timestamp", "relationship"}:
                        conditions = []
                        if field.get("nullable"):
                            conditions.append("value != null")
                        if field["type"] == "text":
                            conditions.append('value != ""')
                        condition = " and ".join(conditions) or "true"
                        validation_lines.append("    public predicate " + rule_name + "(value: "
                                                + ftype + ") = " + condition)
                    else:
                        validation_lines.append("    requires pure function " + rule_name + "(value: "
                                                + ftype + "): Boolean")
                    record_rules[(field["name"], validation_kind)] = rule_name
            if field.get("element_contract"):
                rule_name = "validate_elements_" + name + "_" + fname
                validation_lines.append("    requires pure function " + rule_name + "(value: "
                                        + ftype + "): Boolean")
                record_rules[(field["name"], "array_element_contract")] = rule_name
            if field.get("options", {}).get("size"):
                rule_name = "validate_array_size_" + name + "_" + fname
                condition = "length(value) <= " + str(field["options"]["size"])
                if field.get("nullable"):
                    condition = "value == null or " + condition
                validation_lines.append("    public predicate " + rule_name + "(value: "
                                        + ftype + ") = " + condition)
                record_rules[(field["name"], "array_size_validation")] = rule_name
            maximum = field.get("options", {}).get("max_length")
            if isinstance(maximum, int) and field["type"] == "text":
                condition = "length(value) <= " + str(maximum)
                if field.get("nullable") is True:
                    condition = "value == null or " + condition
                rule_name = "validate_length_" + name + "_" + fname
                validation_lines.append("    public predicate " + rule_name
                                        + "(value: " + ftype + ") = " + condition)
                record_rules[(field["name"], "max_length")] = rule_name
            choices = field.get("literal_choices")
            if choices and all(isinstance(v, (str, int, float, bool)) for v in choices):
                condition = "value in {" + ", ".join(literal(v) for v in choices) + "}"
                if field.get("nullable") is True:
                    condition = "value == null or " + condition
                if field.get("blank") and field["type"] == "text":
                    condition = 'value == "" or ' + condition
                rule_name = "validate_choices_" + name + "_" + fname
                validation_lines.append("    public predicate " + rule_name + "(value: "
                                        + ftype + ") = " + condition)
                record_rules[(field["name"], "choices")] = rule_name
            if field.get("options", {}).get("choices") and (field["name"], "choices") not in record_rules:
                rule_name = "validate_choices_" + name + "_" + fname
                source_choices = {
                    "validate_choices_LogEntry_action_flag": "value in {1, 2, 3}",
                    "validate_choices_CoreSettings_default_shell_windows":
                        'value in {"cmd", "powershell", "custom"}',
                    "validate_choices_CoreSettings_default_shell_linux":
                        'value in {"bash", "custom"}',
                    "validate_choices_CoreSettings_default_shell_darwin":
                        'value in {"bash", "custom"}',
                    "validate_choices_WinUpdatePolicy_run_time_hour":
                        "value >= 0 and value <= 23",
                    "validate_choices_WinUpdatePolicy_run_time_day":
                        "value >= 1 and value <= 31",
                }
                if rule_name in source_choices:
                    validation_lines.append("    public predicate " + rule_name + "(value: "
                                            + ftype + ") = " + source_choices[rule_name])
                else:
                    validation_lines.append("    requires pure function " + rule_name + "(value: "
                                            + ftype + "): Boolean")
                record_rules[(field["name"], "choices")] = rule_name
            validators = field.get("options", {}).get("validators")
            if isinstance(validators, list) and validators:
                for index, validator in enumerate(validators):
                    vname = "validate_" + name + "_" + fname + "_" + str(index)
                    function = validator.get("call", "") if isinstance(validator, dict) else ""
                    arguments = validator.get("arguments", []) if isinstance(validator, dict) else []
                    comparison = {"MinValueValidator": ">=", "MaxValueValidator": "<="}.get(
                        function.split(".")[-1])
                    if comparison and arguments and isinstance(arguments[0], (int, float)):
                        condition = "value " + comparison + " " + literal(arguments[0])
                        if field.get("nullable"):
                            condition = "value == null or " + condition
                        validation_lines.append("    public predicate " + vname + "(value: "
                                                + ftype + ") = " + condition)
                    else:
                        validation_lines.append("    requires pure function " + vname
                                                + "(value: " + ftype + "): Boolean")
                    record_rules[(field["name"], "validators")] = vname
            values = field.get("database_enum_values")
            if values:
                condition = "value in {" + ", ".join(literal(v) for v in values) + "}"
                if field.get("nullable") is True:
                    condition = "value == null or " + condition
                rule_name = "validate_enum_" + name + "_" + fname
                validation_lines.append("    public predicate " + rule_name + "(value: "
                                        + ftype + ") = " + condition)
                record_rules[(field["name"], "database_enum")] = rule_name
            if (field.get("relationship") and target and not target["abstract"]
                    and target["storage"].get("active", True)):
                relation = field["relationship"]
                inverse = field.get("logical_inverse", relation.get("inverse"))
                if isinstance(inverse, str) and inverse != "+":
                    lines[field_line_index] += " inverse " + identifier(inverse)
                delete = relation.get("delete")
                if isinstance(delete, dict):
                    delete = delete.get("reference", "").split(".")[-1]
                if isinstance(delete, str):
                    delete = delete.upper().replace(" ", "_")
                    deletion = {"CASCADE": "cascade", "RESTRICT": "restrict",
                                "PROTECT": "restrict", "SET_NULL": "detach"}.get(delete)
                    if deletion:
                        lines[field_line_index] += " deletion " + deletion
            if prefix and len(lines[field_line_index]) > type_end:
                current = lines[field_line_index]
                lines[field_line_index] = current[:type_end] + " {" + current[type_end:] + " }"
        lines.append("    }")
        lines.extend(validation_lines)
        primary = [f["name"] for f in model["fields"]
                   if f["options"].get("primary_key") and f["name"] in present]
        if is_table:
            lines.append("    public resource " + name + " of " + name + "Row {")
            if primary:
                generated = len(primary) == 1 and any(
                    f["name"] == primary[0] and f.get("generation") == "database sequence"
                    for f in model["fields"])
                mode = "generated" if generated else "supplied"
                lines.append("        identity(" + ", ".join(map(identifier, primary)) + ") " + mode)
            emitted = set()
            for constraint in model["constraints"]:
                cid = constraint["id"]
                kind = constraint["kind"]
                fields = constraint["fields"]
                if kind == "primary_key_component" and primary:
                    mapping["constraints"][cid] = {
                        "status": "modeled", "target": name + ".identity",
                        "evidence": constraint["evidence"]}
                elif kind == "relationship" and fields and (model["id"], fields[0]) in navigations:
                    mapped_navigation = copy.deepcopy(mapping["fields"][fields[0]])
                    destination = mapped_navigation.get("target")
                    if isinstance(destination, dict) and destination.get("field"):
                        mapped_navigation["target"] = (destination["declaration"] + "."
                                                       + destination["field"])
                    mapping["constraints"][cid] = {**mapped_navigation,
                                                  "evidence": constraint["evidence"]}
                elif kind == "nullability" and fields and fields[0] in present:
                    mapping["constraints"][cid] = {
                        "status": "modeled", "target": name + "Row." + fields[0],
                        "evidence": constraint["evidence"]}
                elif kind == "generation" and fields and fields[0] in primary and any(
                        f["name"] == fields[0] and f.get("generation") == "database sequence"
                        for f in model["fields"]):
                    mapping["constraints"][cid] = {
                        "status": "modeled", "target": name + ".identity",
                        "evidence": constraint["evidence"]}
                elif kind == "generation" and fields and (model["id"], fields[0]) in (
                        generation_methods):
                    mapping["constraints"][cid] = {
                        "status": "modeled", "target": name + "Row." + fields[0],
                        "host_factory": "ApplicationDefaults." + generation_methods[(model["id"], fields[0])],
                        "enforcement_locus": "source model-save/default callback lifecycle",
                        "evidence": constraint["evidence"]}
                elif kind == "generation" and fields and isinstance(effective_default(
                        next(f for f in model["fields"] if f["name"] == fields[0])), (str, int, float, bool)):
                    mapping["constraints"][cid] = {
                        "status": "modeled", "target": name + "Row." + fields[0],
                        "semantics": "Resolved source constant is a literal default, not an invoked factory",
                        "evidence": constraint["evidence"]}
                elif kind == "generation" and constraint["semantics"] is None:
                    mapping["constraints"][cid] = {
                        "status": "modeled", "target": name + "Row." + fields[0],
                        "semantics": "No source generation rule declared",
                        "evidence": constraint["evidence"]}
                elif kind == "generation" and fields and container_default(
                        next(f for f in model["fields"] if f["name"] == fields[0]),
                        effective_default(next(f for f in model["fields"] if f["name"] == fields[0]))):
                    mapping["constraints"][cid] = {
                        "status": "modeled", "target": name + "Row." + fields[0],
                        "semantics": "Fresh immutable container value per row construction",
                        "evidence": constraint["evidence"]}
                elif kind == "default" and fields:
                    field = next(f for f in model["fields"] if f["name"] == fields[0])
                    default = effective_default(field)
                    if (isinstance(default, (str, bool, int, float)) or default is None
                            or container_default(field, default)):
                        mapping["constraints"][cid] = {
                            "status": "modeled", "target": name + "Row." + fields[0],
                            "evidence": constraint["evidence"]}
                    elif default == {"absent": True} and field.get("server_default") == {
                            "absent": True}:
                        mapping["constraints"][cid] = {
                            "status": "modeled", "target": name + "Row." + fields[0],
                            "semantics": "No source default is declared",
                            "evidence": constraint["evidence"]}
                    elif (model["id"], fields[0]) in generation_methods:
                        mapping["constraints"][cid] = {
                            "status": "modeled", "target": name + "Row." + fields[0],
                            "host_factory": "ApplicationDefaults." + generation_methods[(model["id"], fields[0])],
                            "enforcement_locus": "source field default callback",
                            "evidence": constraint["evidence"]}
                    else:
                        mapping["constraints"][cid] = entry_gap(
                            "Callback/server expression default needs an explicit host generation contract",
                            constraint["evidence"],
                            "Python callback identity and invocation effects are not literal defaults")
                elif len(fields) == 1 and (fields[0], kind) in record_rules:
                    mapping["constraints"][cid] = {
                        "status": "modeled", "target": (name + "Row.rule"
                        if kind == "nonnegative_database_check" else name + "Row." + fields[0]),
                        "validation_predicate": record_rules[(fields[0], kind)],
                        "enforcement_locus": "source field validation/backend type admission; "
                        "not a new unconditional persisted-state invariant" if kind in {
                            "max_length", "choices", "validators", "blank_validation", "builtin_validation",
                            "array_element_contract", "array_size_validation"} else (
                            "database CHECK" if kind == "nonnegative_database_check" else
                            "SQLAlchemy enum protocol; PostgreSQL native enum admission; "
                            "SQLite fallback has no inferred CHECK"),
                        "evidence": constraint["evidence"]}
                elif kind == "codec" and fields and fields[0] in present:
                    codec_name = name + "_" + identifier(fields[0])
                    mapping["constraints"][cid] = {
                        "status": "modeled", "target": name + "Row." + fields[0],
                        "encode_contract": "encode_" + codec_name,
                        "decode_contract": "decode_" + codec_name,
                        "semantics": constraint["semantics"],
                        "enforcement_locus": "source TypeDecorator host codec; intentionally no round-trip law",
                        "evidence": constraint["evidence"]}
                elif kind == "conditional_unique" and fields and all(f in present for f in fields):
                    condition = constraint["semantics"].get("condition", {})
                    terms = condition.get("options", {}) if isinstance(condition, dict) else {}
                    if terms and all(k in present and isinstance(v, (bool, str, int))
                                     for k, v in terms.items()):
                        clause = " and ".join("row." + identifier(k) + " == " + literal(v)
                                              for k, v in terms.items())
                        lines.append("        unique(" + ", ".join(map(identifier, fields))
                                     + ") when " + clause)
                        mapping["constraints"][cid] = {
                            "status": "modeled", "target": name + ".unique",
                            "source_condition": constraint["semantics"].get("source_condition"),
                            "selection": "allauth UNIQUE_EMAIL defaults true in selected settings",
                            "evidence": constraint["evidence"]}
                    else:
                        mapping["constraints"][cid] = entry_gap(
                            "Conditional unique expression still needs native predicate authoring",
                            constraint["evidence"], "unfinished authoring")
                elif kind in {"unique", "unique_together"} and fields and all(
                        f in present for f in fields) and constraint["semantics"].get(
                            "source_setting", True) is True:
                    key = tuple(fields)
                    if key not in emitted:
                        lines.append("        unique(" + ", ".join(map(identifier, fields)) + ")")
                        emitted.add(key)
                    mapping["constraints"][cid] = {
                        "status": "modeled", "target": name + ".unique",
                        "evidence": constraint["evidence"]}
                else:
                    if kind == "relationship" and fields and fields[0] in present:
                        mapping["constraints"][cid] = {
                            "status": "modeled", "target": name + "Row." + fields[0],
                            "evidence": constraint["evidence"]}
                        continue
                    limitation = {
                        "index": "No backend index DDL/lowering in the admitted resource grammar",
                        "indexes": "No backend index DDL/lowering in the admitted resource grammar",
                        "ordering": "Model-wide default ordering needs explicit query ordering",
                        "max_length": "Backend length/collation validation is not a native carrier contract",
                        "choices": "Source settings/choice enum domain needs independent literal binding",
                        "validators": "Imperative Python validators are not executable frontend predicates",
                        "relationship": "ORM relationship loading, inverse, deletion need host realization",
                        "table_args": "SQLAlchemy vendor index/constraint DDL has no automatic GARNS lowering",
                    }.get(kind, "Vendor field/schema option has no automatic frontend realization")
                    mapping["constraints"][cid] = entry_gap(
                        "Source " + kind + " retained in inventory, not falsely claimed as enforced",
                        constraint["evidence"], limitation)
            lines.append("    }")
        else:
            for constraint in model["constraints"]:
                fields = constraint["fields"]
                kind = constraint["kind"]
                if len(fields) == 1 and (fields[0], kind) in record_rules:
                    mapping["constraints"][constraint["id"]] = {
                        "status": "modeled", "target": (name + "Row.rule"
                        if kind == "nonnegative_database_check" else name + "Row." + fields[0]),
                        "validation_predicate": record_rules[(fields[0], kind)],
                        "evidence": constraint["evidence"]}
                    continue
                if kind in {"nullability", "default", "generation", "relationship"} and fields:
                    mapping["constraints"][constraint["id"]] = {
                        "status": "modeled", "target": name + "Row." + fields[0],
                        "semantics": "abstract/configured-variant field contract; no new table",
                        "evidence": constraint["evidence"]}
                    continue
                mapping["constraints"][constraint["id"]] = entry_gap(
                    model["storage"].get("activation") or (
                        "Abstract/proxy model has no independent storage target"),
                    constraint["evidence"], "Configured variants/inheritors own storage constraints")
        mappings.append(mapping)
    lines.append("}")
    wrapped = [part for line in lines for part in wrap_line(line)]
    wrapped = [line.rstrip() for line in wrapped]
    (folder / "persistence.garns").write_text("\n".join(wrapped) + "\n")
    mapping_doc = {"schema": "garns.public-mapping.v1", "application": app,
                   "models": mappings,
                   "coverage": {"status": "in_progress",
                                "remaining": ["document/provider models", "migration reconciliation",
                                              "ORM inverse query authoring"]}}
    (folder / "mapping.json").write_text(json.dumps(mapping_doc, indent=2) + "\n")
    inventory_path.write_text(json.dumps(inventory, indent=2) + "\n")
    print(app, "mapped", len(mappings), "declarations", "lines", len(lines))


if __name__ == "__main__":
    main(sys.argv[1])
