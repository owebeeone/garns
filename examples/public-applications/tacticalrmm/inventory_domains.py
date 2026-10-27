"""Inventory enum literals, settings domains and known structured JSON defaults."""
from __future__ import annotations

import ast
import importlib.util
import json
from pathlib import Path
import sys

SPEC = importlib.util.spec_from_file_location(
    "public_inventory_builder", Path(__file__).with_name("inventory_builder.py"))
B = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(B)


def main(app):
    folder = Path(__file__).resolve().parent.parent / app
    inventory = json.loads((folder / "inventory.json").read_text())
    repo = "tacticalrmm" if app == "tacticalrmm" else "CAPEv2"
    root = B.SCRATCH / repo
    roots = [root / "api/tacticalrmm"] if app == "tacticalrmm" else [
        root / "lib/cuckoo/core/data", root / "lib/cuckoo/common/dist_db.py", root / "web"]
    enums = []
    constants = {}
    default_shapes = {}
    for start in roots:
        files = [start] if start.is_file() else sorted(start.rglob("*.py"))
        for file in files:
            if any(p in file.parts for p in {"tests", "migrations", "versions", "test_data"}):
                continue
            try:
                tree = ast.parse(file.read_text())
            except (SyntaxError, UnicodeError):
                continue
            path = str(file.relative_to(root))
            for name, expr, node in B.assigns(tree.body):
                if isinstance(expr, (ast.Constant, ast.List, ast.Tuple, ast.Dict)):
                    constants[(path, name)] = B.value(expr)
            for node in ast.walk(tree):
                if isinstance(node, ast.FunctionDef):
                    returns = [n for n in node.body if isinstance(n, ast.Return)]
                    if len(returns) == 1 and isinstance(returns[0].value, ast.Dict):
                        pure_body = all(isinstance(item, ast.Return) or (
                            isinstance(item, ast.Expr) and isinstance(item.value, ast.Constant)
                            and isinstance(item.value.value, str)) for item in node.body)
                        if pure_body:
                            default_shapes[(path, node.name)] = returns[0].value
                if not isinstance(node, ast.ClassDef):
                    continue
                if not any(B.dotted(base).split(".")[-1] in {
                        "Enum", "TextChoices", "IntegerChoices"} for base in node.bases):
                    continue
                members = []
                for name, expression, assignment in B.assigns(node.body):
                    if name.startswith("_"):
                        continue
                    actual = B.value(expression)
                    if isinstance(actual, list) and actual:
                        actual = actual[0]
                    members.append({"name": name, "type": "integer" if isinstance(actual, int)
                                    else "text", "nullable": False, "generation": None,
                                    "wire_value": actual, "default": {"absent": True}, "server_default": {"absent": True},
                                    "persisted": False, "options": {"enum_value": actual},
                                    "evidence": [B.evidence(repo, path, assignment)]})
                if members:
                    enums.append({"id": f"{repo}:{path}:{node.name}@{node.lineno}",
                                  "name": node.name, "repository": repo, "path": path,
                                  "line": node.lineno, "kind": "enum", "abstract": False,
                                  "storage": {"engine": "domain", "table": None,
                                              "role": "wire/database choice domain"},
                                  "bases": [B.dotted(n) for n in node.bases],
                                  "fields": members, "constraints": []})
    by_name = {m["name"]: m for m in enums}
    def resolve_constant(item, path, seen=None):
        seen = set() if seen is None else seen
        if isinstance(item, dict) and set(item) == {"reference"}:
            name = item["reference"]
            key = (path, name)
            candidates = [value for (p, n), value in constants.items() if n == name]
            found = constants.get(key, candidates[0] if len(candidates) == 1 else item)
            if key not in seen and found is not item:
                return resolve_constant(found, path, seen | {key})
        if isinstance(item, list):
            return [resolve_constant(value, path, seen) for value in item]
        return item
    for model in inventory["models"]:
        if model["repository"] != repo:
            continue
        for field in model["fields"]:
            reference = field.get("default")
            if isinstance(reference, dict) and "reference" in reference:
                parts = reference["reference"].split(".")
                if len(parts) == 2 and parts[0] in by_name:
                    domain = by_name[parts[0]]
                    member = next((f for f in domain["fields"] if f["name"] == parts[1]), None)
                    if member:
                        field["default_literal"] = member["wire_value"]
                elif (model["path"], parts[-1]) in constants:
                    field["default_literal"] = constants[(model["path"], parts[-1])]
                else:
                    candidates = [v for (p, name), v in constants.items() if name == parts[-1]]
                    if len(candidates) == 1:
                        field["default_literal"] = candidates[0]
            choice = field.get("options", {}).get("choices")
            if isinstance(choice, dict) and "reference" in choice:
                name = choice["reference"].removesuffix(".choices")
                if name in by_name:
                    field["choice_domain"] = by_name[name]["id"]
                    field["literal_choices"] = [f["wire_value"] for f in by_name[name]["fields"]]
                else:
                    candidates = [v for (p, key), v in constants.items() if key == name]
                    if len(candidates) == 1 and isinstance(candidates[0], list):
                        field["literal_choices"] = [item[0] if isinstance(item, list) and item else item
                                                   for item in candidates[0]]
            elif isinstance(choice, list):
                field["literal_choices"] = [item[0] if isinstance(item, list) and item else item
                                           for item in choice]
            for contract in field.get("type_contracts", []):
                if contract.get("call", "").split(".")[-1] == "Enum":
                    values = []
                    for item in contract.get("arguments", []):
                        if isinstance(item, dict) and "reference" in item:
                            item = constants.get((model["path"], item["reference"]), item)
                        values.append(item)
                    if values and all(isinstance(v, (str, int)) for v in values):
                        field["database_enum_values"] = values
                        B.add_constraint(model, "database_enum", [field["name"]],
                                         {"values": values}, field["evidence"])
            if "literal_choices" in field:
                field["literal_choices"] = resolve_constant(field["literal_choices"], model["path"])
            field_name = field["name"]
            if field["type"] == "json":
                default = field.get("default")
                if isinstance(default, dict) and "reference" in default:
                    shape = default_shapes.get((model["path"], default["reference"]))
                    if shape:
                        field["known_default_shape"] = {
                            str(B.value(k)): B.value(v) for k, v in zip(shape.keys, shape.values)}
                        if all(isinstance(v, (str, int, float, bool)) or v is None
                               for v in field["known_default_shape"].values()):
                            field["default_literal"] = field["known_default_shape"]
                            field["default_resolution_evidence"] = B.evidence(repo, model["path"], shape)
            if model["kind"] == "sqlalchemy" and field.get("relationship", {}).get("orm_navigation"):
                owner = next((f for f in model["fields"] if f["name"] == field_name + "_id"), None)
                if owner:
                    field["storage_optional_from"] = owner["name"]
                    field["nullable"] = owner["nullable"]
    inventory["models"] += enums
    inventory["enum_binding_count"] = len(enums)
    (folder / "inventory.json").write_text(json.dumps(inventory, indent=2) + "\n")
    print(app, "enum declarations", len(enums))


if __name__ == "__main__":
    main(sys.argv[1])
