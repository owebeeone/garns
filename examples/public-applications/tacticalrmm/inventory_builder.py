"""Read public Python declarations without importing or executing applications.

This source audit helper emits factual inventories and independently authored GARNS.
It does not run migrations or claim dynamic provider-schema completeness.
"""
from __future__ import annotations

import ast
import copy
import json
import hashlib
from pathlib import Path
import re
import subprocess
import sys

WORK = Path(__file__).resolve().parents[4]
SCRATCH = WORK / "scratch/public-applications"
OUTPUT = Path(__file__).resolve().parent.parent


def value(node):
    if node is None:
        return None
    if isinstance(node, ast.Constant):
        if isinstance(node.value, str) and len(node.value) > 160:
            return {"literal_sha256": hashlib.sha256(node.value.encode()).hexdigest(),
                    "characters": len(node.value), "evidence_line": node.lineno}
        return node.value
    if isinstance(node, (ast.List, ast.Tuple, ast.Set)):
        return [value(item) for item in node.elts]
    if isinstance(node, ast.Dict):
        return {str(value(k)): value(v) for k, v in zip(node.keys, node.values)}
    if isinstance(node, ast.Call):
        return {"call": dotted(node.func), "arguments": [value(a) for a in node.args],
                "options": {k.arg or "unpacked": value(k.value) for k in node.keywords}}
    if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
        result = value(node.operand)
        return -result if isinstance(result, (int, float)) else {"negative": result}
    if isinstance(node, ast.BinOp):
        return {"operator": type(node.op).__name__, "left": value(node.left),
                "right": value(node.right)}
    if isinstance(node, ast.Subscript):
        return {"generic": value(node.value), "arguments": value(node.slice)}
    if isinstance(node, (ast.Name, ast.Attribute)):
        return {"reference": dotted(node)}
    return {"expression_kind": type(node).__name__, "line": getattr(node, "lineno", 0)}


def dotted(node):
    if isinstance(node, ast.Name):
        return node.id
    if isinstance(node, ast.Attribute):
        return dotted(node.value) + "." + node.attr
    return "dynamic"


def assigns(body):
    for node in body:
        if isinstance(node, ast.Assign):
            for target in node.targets:
                if isinstance(target, ast.Name):
                    yield target.id, node.value, node
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
            yield node.target.id, node.value, node
        elif isinstance(node, ast.If):
            yield from assigns(node.body)
            yield from assigns(node.orelse)


def evidence(repo, path, node):
    return {"repository": repo, "path": path, "line": getattr(node, "lineno", 1)}


def kw(call):
    return {item.arg: value(item.value) for item in call.keywords if item.arg
            and item.arg not in {"help_text", "verbose_name", "error_messages"}}


def name_of_type(call, annotation=None):
    name = dotted(call.func).split(".")[-1]
    if name in {"mapped_column", "Column"}:
        for arg in call.args:
            candidate = dotted(arg.func) if isinstance(arg, ast.Call) else dotted(arg)
            candidate = candidate.split(".")[-1]
            if candidate not in {"ForeignKey", "dynamic"}:
                name = candidate
                break
        if name in {"mapped_column", "Column", "dynamic"} and annotation:
            text = ast.unparse(annotation)
            for candidate in ["datetime", "bool", "int", "float", "str", "dict", "bytes"]:
                if re.search(r"\b" + candidate + r"\b", text):
                    name = candidate
                    break
    return name


def normalized_type(name):
    if name in {"ForeignKey", "OneToOneField", "ManyToManyField", "relationship"}:
        return "relationship"
    if name in {"ArrayField", "ARRAY"}:
        return "array"
    if "JSON" in name or name in {"dict", "MutableDict"}:
        return "json"
    if "Bool" in name or name == "bool":
        return "boolean"
    if any(part in name for part in ["Integer", "AutoField"]) or name in {"int", "BigInteger"}:
        return "integer"
    if any(part in name for part in ["Date", "Time", "Duration"]) or name == "datetime":
        return "timestamp"
    if any(part in name for part in ["Float", "Decimal", "Numeric", "Real"]) or name == "float":
        return "number"
    if any(part in name for part in ["Binary", "Bytes"]) or name == "bytes":
        return "bytes"
    return "text"


def field_fact(repo, path, name, call, node, dialect):
    options = kw(call)
    constructor = dotted(call.func).split(".")[-1]
    annotation = node.annotation if isinstance(node, ast.AnnAssign) else None
    source_type = name_of_type(call, annotation)
    type_contracts = []
    for arg in call.args:
        if isinstance(arg, ast.Call):
            type_name = dotted(arg.func).split(".")[-1]
            if dialect == "sqlalchemy" and type_name != "ForeignKey":
                type_contracts.append(value(arg))
            if type_name in {"String", "Unicode", "CHAR", "VARCHAR"} and arg.args:
                length = value(arg.args[0])
                if isinstance(length, int):
                    options["max_length"] = length
    if any(isinstance(n, ast.Call) and dotted(n.func).split(".")[-1] in {"JSON", "JSONB"}
           for n in ast.walk(call)):
        source_type = "JSON"
    if dialect == "django":
        defaults = {"EmailField": {"max_length": 254}, "URLField": {"max_length": 200},
                    "SlugField": {"max_length": 50, "db_index": True},
                    "FileField": {"max_length": 100},
                    "GenericIPAddressField": {"max_length": 39}}
        for key, expected in defaults.get(source_type, {}).items():
            options.setdefault(key, expected)
        if source_type in {"ForeignKey", "OneToOneField"}:
            options.setdefault("db_index", True)
    nullable = options.get("nullable", options.get("null", False))
    if dialect == "sqlalchemy" and "nullable" not in options:
        nullable = bool(re.search(r"Optional|None", ast.unparse(annotation))) if annotation else (
            not bool(options.get("primary_key")))
    fact = {"name": name, "type": normalized_type(source_type),
            "source_type": source_type, "nullable": nullable,
            "blank": options.get("blank", False), "generation": None,
            "default": options.get("default", {"absent": True}),
            "server_default": options.get("server_default", {"absent": True}),
            "options": options, "evidence": [evidence(repo, path, node)],
            "persisted": constructor not in {"relationship", "ManyToManyField"}}
    if dialect == "sqlalchemy" and isinstance(fact["server_default"], str):
        raw = fact["server_default"]
        if fact["type"] == "boolean" and raw.lower() in {"true", "false", "0", "1"}:
            fact["server_default_expression"] = raw
            fact["server_default"] = raw.lower() in {"true", "1"}
        elif fact["type"] == "integer" and re.fullmatch(r"-?\d+", raw):
            fact["server_default_expression"] = raw
            fact["server_default"] = int(raw)
    fact["default_syntax_kind"] = next((type(k.value).__name__ for k in call.keywords
                                          if k.arg == "default"), None)
    if type_contracts:
        fact["type_contracts"] = type_contracts
    if annotation:
        fact["source_annotation"] = value(annotation)
        if source_type == "StringList":
            fact["type"] = "array"
            fact["element_type"] = "text"
            fact["codec"] = {"logical": "list of text", "storage": "Text",
                             "bind_separator": ", ", "result_separator": ",", "strip_items": True,
                             "empty_list_decodes_as": [""], "round_trip_law": False,
                             "source": "StringList TypeDecorator"}
    if source_type in {"ArrayField", "ARRAY"}:
        inner = call.args[0] if call.args else next((keyword.value for keyword in call.keywords
                                                   if keyword.arg == "base_field"), None)
        if isinstance(inner, ast.Call):
            element = field_fact(repo, path, "element", inner, inner, dialect)
            fact["element_type"] = element["type"]
            widths = {"SmallIntegerField": 16, "PositiveSmallIntegerField": 16,
                      "IntegerField": 32, "PositiveIntegerField": 32,
                      "BigIntegerField": 64, "PositiveBigIntegerField": 64}
            if element["source_type"] in widths:
                element["pg_array_signed_width"] = widths[element["source_type"]]
            domain = {"storage_nullable": True,
                      "logical_type": {"text": "Text", "integer": "Integer",
                                       "boolean": "Boolean", "number": "Float64"}.get(element["type"], element["type"])}
            if element["options"].get("max_length"):
                domain["max_length"] = element["options"]["max_length"]
                element["pg_array_max_length"] = domain["max_length"]
            if element.get("pg_array_signed_width"):
                bits = element["pg_array_signed_width"]
                domain.update(minimum=-(2 ** (bits - 1)), maximum=2 ** (bits - 1) - 1)
            fact["array_element_domain"] = domain
            fact["element_contract"] = element
            fact["physical_element_nullable"] = True
            fact["element_nullability_locus"] = (
                "PostgreSQL array admits NULL elements independently of base_field.null; "
                "the declared base null option is enforced by Django ArrayField validation")
    if source_type in {"AutoField", "BigAutoField", "SmallAutoField"}:
        fact["generation"] = "database sequence"
    elif options.get("auto_now"):
        fact["generation"] = "application update timestamp"
    elif options.get("auto_now_add"):
        fact["generation"] = "application insert timestamp"
    elif "default" in options and isinstance(options["default"], dict):
        fact["generation"] = {"application_default": options["default"]}
    if constructor in {"ForeignKey", "OneToOneField", "ManyToManyField", "relationship"}:
        target = value(call.args[0]) if call.args else options.get("to")
        annotation_text = ast.unparse(annotation) if annotation else ""
        if constructor == "relationship" and target is None and annotation:
            declared = [n.value for n in ast.walk(annotation)
                        if isinstance(n, ast.Constant) and isinstance(n.value, str)]
            if declared:
                target = declared[-1]
        many = constructor == "ManyToManyField" or (
            constructor == "relationship" and bool(re.search(r"List|list|Set|set", annotation_text)))
        fact["relationship"] = {
            "target": target, "cardinality": "many" if many else "one",
            "inverse": options.get("related_name", options.get("back_populates")),
            "inverse_query": options.get("related_query_name"),
            "delete": options.get("on_delete", options.get("cascade")),
            "through": options.get("through", options.get("secondary")),
            "one_to_one": constructor == "OneToOneField",
            "orm_navigation": constructor == "relationship",
            "enforcement_locus": "ORM relationship lifecycle" if constructor == "relationship"
            else "Django ORM collector (raw DB default NO ACTION)"}
    for arg in ast.walk(call):
        if (dialect == "sqlalchemy" and isinstance(arg, ast.Call)
                and dotted(arg.func).split(".")[-1] == "ForeignKey"):
            target = value(arg.args[0]) if arg.args else None
            fact["relationship"] = {"target": target, "cardinality": "one",
                                    "delete": kw(arg).get("ondelete"), "update": kw(arg).get("onupdate"),
                                    "inverse": None, "enforcement_locus": "database foreign key",
                                    "absent_action": "NO ACTION"}
    return fact


def class_models(repo, root, files, dialect):
    parsed = []
    for file in files:
        try:
            tree = ast.parse(file.read_text())
        except (SyntaxError, UnicodeError):
            continue
        for node in tree.body:
            if isinstance(node, ast.ClassDef):
                parsed.append((file, node))
    known = {"Model", "Base", "AbstractUser", "AbstractBaseUser", "PermissionsMixin",
             "AbstractBaseSession", "AbstractAuthToken", "BaseAuditModel"}
    changed = True
    while changed:
        changed = False
        for _, node in parsed:
            if any(dotted(base).split(".")[-1] in known for base in node.bases):
                if node.name not in known:
                    known.add(node.name)
                    changed = True
    result = []
    for file, node in parsed:
        if node.name not in known or node.name in {"Base", "Model"}:
            continue
        path = str(file.relative_to(root))
        meta = {}
        meta_evidence = {}
        for child in node.body:
            if isinstance(child, ast.ClassDef) and child.name == "Meta":
                meta = {n: value(v) for n, v, _ in assigns(child.body)}
                meta_evidence = {n: evidence(repo, str(file.relative_to(root)), item)
                                 for n, _, item in assigns(child.body)}
                parent_nodes = {n: parent for parent in ast.walk(child)
                                for n in ast.iter_child_nodes(parent)}
                for appended in ast.walk(child):
                    if not isinstance(appended, ast.Call) or not appended.args:
                        continue
                    function = dotted(appended.func)
                    if function not in {"constraints.append", "indexes.append"}:
                        continue
                    item = value(appended.args[0])
                    if not isinstance(item, dict):
                        continue
                    owner = parent_nodes.get(appended)
                    while owner is not None and not isinstance(owner, ast.If):
                        owner = parent_nodes.get(owner)
                    if owner is not None:
                        item["source_condition"] = value(owner.test)
                    meta.setdefault(function.split(".")[0], []).append(item)
        # Both pinned application settings install DRF authtoken. Resolve this
        # explicit public dependency branch rather than bool(expression_metadata).
        if repo == "drf" and node.name in {"Token", "TokenProxy"}:
            meta["abstract"] = False
            if node.name == "TokenProxy":
                meta["proxy"] = True
        declarations = list(assigns(node.body))
        table = next((value(v) for n, v, _ in declarations if n == "__tablename__"), None)
        model = {"id": f"{repo}:{path}:{node.name}", "name": node.name,
                 "repository": repo, "path": path, "line": node.lineno,
                 "kind": "sqlalchemy" if dialect == "sqlalchemy" else "django",
                 "storage": {"engine": "SQL", "table": table or meta.get("db_table"),
                             "role": "application persistence", "meta": meta},
                 "abstract": bool(meta.get("abstract", False)),
                 "meta_evidence": meta_evidence,
                 "bases": [dotted(b) for b in node.bases], "fields": [], "constraints": []}
        for name, expr, declaration in declarations:
            if not isinstance(expr, ast.Call):
                continue
            constructor = dotted(expr.func).split(".")[-1]
            if constructor.endswith("Field") or constructor in {
                    "ForeignKey", "mapped_column", "Column", "relationship"}:
                fact = field_fact(repo, path, name, expr, declaration, dialect)
                local_constants = {key: value(item) for key, item, _ in declarations
                                   if isinstance(item, (ast.Constant, ast.List, ast.Tuple, ast.Dict))}
                for contract in fact.get("type_contracts", []):
                    if contract.get("call", "").split(".")[-1] not in {"String", "Unicode", "VARCHAR", "CHAR"}:
                        continue
                    argument = next(iter(contract.get("arguments", [])), None)
                    if isinstance(argument, dict) and argument.get("reference") in local_constants:
                        resolved = local_constants[argument["reference"]]
                        if isinstance(resolved, int):
                            fact["options"]["max_length"] = resolved
                            fact["options"]["max_length_source"] = argument
                model["fields"].append(fact)
        if model["fields"] or dialect == "django":
            result.append(model)
    return result


def add_constraint(model, kind, fields, semantics, source):
    number = sum(1 for c in model["constraints"] if c["kind"] == kind) + 1
    model["constraints"].append({"id": kind + ":" + str(number), "kind": kind,
                                 "fields": fields, "semantics": semantics,
                                 "evidence": source})


def inherit(models):
    lookup = {m["name"]: m for m in models}
    def expand(model, visited=None):
        visited = set() if visited is None else visited
        if model["id"] in visited:
            return model["fields"]
        merged = {}
        for base in model["bases"]:
            parent = lookup.get(base.split(".")[-1])
            if parent and parent is not model:
                for field in expand(parent, visited | {model["id"]}):
                    copied = copy.deepcopy(field)
                    copied["inherited_from"] = parent["id"]
                    merged[field["name"]] = copied
        merged.update({f["name"]: f for f in model["fields"]})
        model["fields"] = list(merged.values())
        return model["fields"]
    for model in models:
        expand(model)
        if model["kind"] == "django" and not model["abstract"] and not any(
                f["options"].get("primary_key") for f in model["fields"]):
            model["fields"].insert(0, {
                "name": "id", "type": "integer", "source_type": "AutoField",
                "nullable": False, "blank": True, "generation": "database sequence",
                "default": {"absent": True}, "server_default": {"absent": True},
                "options": {"primary_key": True}, "persisted": True,
                "implicit": "Django automatic primary key",
                "evidence": [{"repository": "django", "path": "django/db/models/options.py",
                              "line": 330 if "4.2.30" in str(model.get("framework_version", ""))
                              else 319}]})
        if model["kind"] == "django":
            for field in model["fields"]:
                relation = field.get("relationship")
                if not relation:
                    continue
                inverse = relation.get("inverse")
                if isinstance(inverse, str) and "%(" in inverse:
                    relation["inverse_template"] = inverse
                    try:
                        relation["inverse"] = inverse % {
                            "app_label": Path(model["path"]).parent.name,
                            "class": model["name"].lower(), "model_name": model["name"].lower()}
                    except (KeyError, TypeError, ValueError):
                        pass
                if relation.get("inverse") is not None:
                    continue
                related = model["storage"].get("meta", {}).get("default_related_name")
                relation["inverse"] = related or model["name"].lower() + (
                    "" if relation.get("one_to_one") else "_set")
                relation["inverse_query"] = model["name"].lower()
                relation["inverse_origin"] = "Django implicit reverse accessor/query name"
        if model["abstract"] or model["storage"].get("meta", {}).get("proxy"):
            model["storage"]["table"] = None
        elif not model["storage"]["table"]:
            parts = Path(model["path"]).parts
            app_label = parts[-2] if len(parts) > 1 else model["repository"]
            if app_label == "auth":
                app_label = "auth"
            model["storage"]["table"] = app_label + "_" + model["name"].lower()


def constraints(models, sources):
    for model in models:
        for field in model["fields"]:
            options = field["options"]
            name = field["name"]
            if options.get("primary_key"):
                add_constraint(model, "primary_key_component", [name],
                               {"generation": field["generation"]}, field["evidence"])
            if model["kind"] == "django" and field.get("persisted", True):
                if not field.get("blank", False):
                    add_constraint(model, "blank_validation", [name],
                                   {"blank": False, "enforcement_locus": "Django field/full-clean validation"},
                                   field["evidence"])
                if field.get("source_type") in {"EmailField", "URLField", "SlugField", "GenericIPAddressField"}:
                    add_constraint(model, "builtin_validation", [name],
                                   {"field_class": field["source_type"],
                                    "enforcement_locus": "Django built-in field validators; not raw DB CHECK"},
                                   field["evidence"])
            if field.get("source_type") in {
                    "PositiveIntegerField", "PositiveSmallIntegerField", "PositiveBigIntegerField"}:
                framework = sources["django"]
                checks_path = "django/db/backends/sqlite3/base.py"
                check_line = next(i for i, text in enumerate(
                    (framework / checks_path).read_text().splitlines(), 1)
                    if '"' + field["source_type"] + '":' in text and ">= 0" in text)
                add_constraint(model, "nonnegative_database_check", [name],
                               {"operator": ">=", "bound": 0,
                                "enforcement_locus": "database check in SQLite/PostgreSQL"},
                               field["evidence"] + [{"repository": "django", "path": checks_path,
                                                     "line": check_line}])
            if options.get("unique") or field.get("relationship", {}).get("one_to_one"):
                add_constraint(model, "unique", [name],
                               {"source_setting": options.get("unique", True)}, field["evidence"])
            if options.get("db_index") or options.get("index"):
                add_constraint(model, "index", [name], {"ordered": True}, field["evidence"])
            for key in ["max_length", "max_digits", "decimal_places", "choices", "validators",
                        "db_collation", "db_column", "db_default"]:
                if key in options:
                    add_constraint(model, key, [name], options[key], field["evidence"])
            if field.get("type_contracts"):
                add_constraint(model, "storage_type", [name], field["type_contracts"],
                               field["evidence"])
            if field.get("element_contract"):
                add_constraint(model, "array_element_contract", [name], field["element_contract"],
                               field["element_contract"]["evidence"])
            if options.get("size"):
                add_constraint(model, "array_size_validation", [name], {"maximum": options["size"],
                               "enforcement_locus": "Django ArrayField validation; PostgreSQL size is not enforced"},
                               field["evidence"])
            if field.get("codec"):
                add_constraint(model, "codec", [name], field["codec"], field["evidence"])
            if field.get("relationship"):
                add_constraint(model, "relationship", [name], field["relationship"], field["evidence"])
        meta = model["storage"].get("meta", {})
        for key in ["unique_together", "index_together", "constraints", "indexes", "ordering"]:
            if key in meta:
                fact = meta[key]
                where = [model.get("meta_evidence", {}).get(key) or {
                    "repository": model["repository"], "path": model["path"],
                    "line": model["line"]}]
                if key in {"unique_together", "index_together"} and isinstance(fact, list):
                    groups = [fact] if fact and isinstance(fact[0], str) else fact
                    for group in groups:
                        add_constraint(model, key, group, {"fields": group},
                                       where)
                else:
                    add_constraint(model, key, [], fact,
                                   where)
                if key in {"constraints", "indexes"} and isinstance(fact, list):
                    for item in fact:
                        if not isinstance(item, dict) or "call" not in item:
                            continue
                        kind = item["call"].split(".")[-1]
                        options = item.get("options", {})
                        relevant = options.get("fields", [])
                        if kind == "UniqueConstraint":
                            ckind = "conditional_unique" if options.get("condition") else "unique"
                            if item.get("source_condition"):
                                options["source_condition"] = item["source_condition"]
                            add_constraint(model, ckind, relevant, options,
                                           where)
                        elif kind in {"Index", "GinIndex", "GistIndex"}:
                            add_constraint(model, "index", relevant, item,
                                           where)
        root = sources[model["repository"]]
        tree = ast.parse((root / model["path"]).read_text())
        declaration = next((n for n in tree.body if isinstance(n, ast.ClassDef)
                            and n.name == model["name"]), None)
        if declaration:
            for name, expression, node in assigns(declaration.body):
                if name == "__table_args__":
                    add_constraint(model, "table_args", [], value(expression),
                                   [evidence(model["repository"], model["path"], node)])
                    for item in ast.walk(expression):
                        if not isinstance(item, ast.Call):
                            continue
                        kind = dotted(item.func).split(".")[-1]
                        options = kw(item)
                        if kind not in {"Index", "UniqueConstraint", "CheckConstraint"}:
                            continue
                        args = [value(a) for a in item.args]
                        relevant = args[1:] if kind == "Index" else args
                        relevant = [a for a in relevant if isinstance(a, str)]
                        ckind = "unique" if kind == "UniqueConstraint" or options.get("unique") else (
                            "check" if kind == "CheckConstraint" else "index")
                        add_constraint(model, ckind, relevant,
                                       {"constructor": kind, "arguments": args, "options": options},
                                       [evidence(model["repository"], model["path"], item)])


def associations(models):
    extras = []
    for model in models:
        if model["abstract"] or model["kind"] != "django":
            continue
        for field in model["fields"]:
            relation = field.get("relationship", {})
            if relation.get("cardinality") != "many" or relation.get("through"):
                continue
            source = copy.deepcopy(field["evidence"])
            target = relation.get("target")
            if isinstance(target, dict):
                target = target.get("reference", "unresolved")
            target = str(target).split(".")[-1]
            left = model["name"].lower()
            right = target.lower()
            if left == right or target == "self":
                left, right = "from_" + left, "to_" + left
            join = {"id": model["id"] + ":implicit:" + field["name"],
                    "name": model["name"] + "_" + field["name"],
                    "repository": model["repository"], "path": model["path"],
                    "line": field["evidence"][0]["line"], "kind": "implicit_association",
                    "storage": {"engine": "SQL", "table": model["storage"]["table"]
                                + "_" + field["name"], "role": "Django many-to-many join"},
                    "abstract": False, "bases": [], "fields": [], "constraints": []}
            for name, dest, primary in [("id", None, True),
                                        (left, model["id"], False), (right, target, False)]:
                fact = {"name": name, "type": "integer", "source_type": "AutoField"
                        if primary else "ForeignKey", "nullable": False,
                        "generation": "database sequence" if primary else None,
                        "default": {"absent": True}, "server_default": {"absent": True},
                        "options": {"primary_key": True} if primary else {"db_index": True},
                        "persisted": True, "evidence": source,
                        "implicit": "Django ManyToManyField intermediate model"}
                if not primary:
                    fact["relationship"] = {"target": dest, "cardinality": "one",
                                             "delete": "CASCADE", "inverse": "+",
                                             "enforcement_locus": "Django ORM collector"}
                join["fields"].append(fact)
            add_constraint(join, "unique_together", [left, right],
                           {"fields": [left, right]}, source)
            extras.append(join)
    return extras


def table_models(repo, root, files):
    result = []
    for path in files:
        tree = ast.parse(path.read_text())
        for name, expression, node in assigns(tree.body):
            if not isinstance(expression, ast.Call) or dotted(expression.func) != "Table":
                continue
            table_name = value(expression.args[0])
            model = {"id": f"{repo}:{path.relative_to(root)}:{name}", "name": name,
                     "repository": repo, "path": str(path.relative_to(root)),
                     "line": node.lineno, "kind": "sqlalchemy_association",
                     "storage": {"engine": "SQL", "table": table_name,
                                 "role": "SQLAlchemy association table"},
                     "abstract": False, "bases": [], "fields": [], "constraints": []}
            for arg in expression.args:
                if isinstance(arg, ast.Call) and dotted(arg.func) == "Column":
                    field_name = value(arg.args[0])
                    copied = copy.deepcopy(arg)
                    copied.args = copied.args[1:]
                    model["fields"].append(field_fact(repo, model["path"], field_name,
                                                      copied, arg, "sqlalchemy"))
            result.append(model)
    return result


def migration_ledger(repo, root):
    output = []
    for file in sorted(root.rglob("*.py")):
        parts = file.parts
        if not any(p in {"migrations", "versions"} for p in parts):
            continue
        if "tests" in parts:
            continue
        try:
            tree = ast.parse(file.read_text())
        except (SyntaxError, UnicodeError):
            continue
        parents = {child: parent for parent in ast.walk(tree) for child in ast.iter_child_nodes(parent)}
        revisions = {name: value(item) for name, item, _ in assigns(tree.body)
                     if name in {"revision", "down_revision"}}
        for node in ast.walk(tree):
            if isinstance(node, ast.Call):
                function = dotted(node.func)
                if function.startswith("migrations.") or function.startswith(("op.", "batch_op.")):
                    owner = parents.get(node)
                    while owner is not None and not isinstance(owner, ast.FunctionDef):
                        owner = parents.get(owner)
                    output.append({"operation": function.split(".")[-1],
                                   "phase": owner.name if owner is not None else "Django operation declaration",
                                   "revisions": revisions, "deprecated": "Deprecated" in parts,
                                   "arguments": [value(a) for a in node.args],
                                   "options": kw(node),
                                   "evidence": evidence(repo, str(file.relative_to(root)), node)})
    return output


def contract_inventory(repo, root):
    result = []
    for file in sorted(root.rglob("*.py")):
        if any(p in file.parts for p in {"tests", "test_data", "migrations", "versions",
                                        "analyzer", "vendor"}):
            continue
        try:
            tree = ast.parse(file.read_text())
        except (SyntaxError, UnicodeError):
            continue
        for node in ast.walk(tree):
            if not isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
                continue
            calls = {dotted(n.func) for n in ast.walk(node) if isinstance(n, ast.Call)}
            persistence_calls = {
                c for c in calls if any(marker in c for marker in [
                    ".objects.", "db.session.", "self.session.", "mongo_", "redis.",
                    "cache.", "create_engine", "dynamodb", "sqlDb", "boto3."])
                or c.startswith(("db.", "session.", "sql_session."))}
            roles = []
            if any(any(x in c for x in ["filter", "get", "select", "query", "view_", "list_",
                                        "mongo_find", "count", "find"])
                   for c in persistence_calls):
                roles.append("query")
            if any(any(x in c.split(".") for x in ["save", "add", "delete", "commit", "update",
                                                  "create", "mongo_insert_one", "put_item"])
                   for c in persistence_calls):
                roles.append("mutation")
            if any("task" in dotted(d.func if isinstance(d, ast.Call) else d)
                   for d in node.decorator_list):
                roles.append("job")
            if any("backend" in c.lower() or "MongoClient" in c or "create_engine" in c
                   or "dynamodb" in c.lower() for c in calls):
                roles.append("provider")
            if file.stem in {"storage_backend", "job_directory"}:
                roles.append("provider")
            if file.name == "models.py" and node.name in {"save", "delete"}:
                roles.append("mutation")
            if roles:
                path = str(file.relative_to(root))
                result.append({"id": f"{repo}:{path}:{node.lineno}:{node.name}",
                               "kind": roles, "repository": repo, "path": path,
                               "line": node.lineno, "signature": {
                                   "name": node.name,
                                   "parameters": [a.arg for a in node.args.args],
                                   "keyword_parameters": [a.arg for a in node.args.kwonlyargs]},
                               "roles": {"observed_persistence_calls": sorted(persistence_calls)}})
    return result


def dump(path, document):
    path.write_text(json.dumps(document, indent=2, ensure_ascii=False) + "\n")


def main(app):
    repo = "tacticalrmm" if app == "tacticalrmm" else "CAPEv2"
    root = SCRATCH / repo
    django = "django-4.2.30" if app == "tacticalrmm" else "django-5.1.14"
    allauth = "django-allauth-65.2.0" if app == "tacticalrmm" else "django-allauth-65.13.0"
    sources = {repo: root, "django": SCRATCH / django,
               "allauth": SCRATCH / allauth,
               "drf": SCRATCH / "django-rest-framework-3.15.2"}
    framework_files = {
        "django": ["django/contrib/auth/models.py", "django/contrib/auth/base_user.py",
                   "django/contrib/contenttypes/models.py", "django/contrib/sessions/models.py",
                   "django/contrib/sessions/base_session.py", "django/contrib/sites/models.py"],
        "allauth": ["allauth/account/models.py", "allauth/socialaccount/models.py"],
        "drf": ["rest_framework/authtoken/models.py"]}
    if app == "tacticalrmm":
        sources["knox"] = SCRATCH / "django-rest-knox-4.2.0"
        framework_files["knox"] = ["knox/models.py"]
        sources["silk"] = SCRATCH / "django-silk-5.4.0"
        framework_files["silk"] = ["silk/models.py"]
        sources["extensions"] = SCRATCH / "django-extensions-4.1"
        framework_files["extensions"] = ["django_extensions/models.py"]
        framework_files["django"].append("django/contrib/admin/models.py")
        app_files = sorted((root / "api/tacticalrmm").rglob("models.py"))
        app_models = class_models(repo, root, app_files, "django")
    else:
        sources["extensions"] = SCRATCH / "django-extensions-3.2.3"
        framework_files["extensions"] = ["django_extensions/models.py"]
        framework_files["django"].append("django/contrib/admin/models.py")
        app_files = sorted((root / "lib/cuckoo/core/data").glob("*.py"))
        app_files += [root / "lib/cuckoo/core/database.py", root / "lib/cuckoo/common/dist_db.py"]
        app_models = class_models(repo, root, app_files, "sqlalchemy")
        app_models += table_models(repo, root, app_files)
        web_files = sorted((root / "web").rglob("models.py"))
        app_models += class_models(repo, root, web_files, "django")
    models = []
    for name, files in framework_files.items():
        models += class_models(name, sources[name], [sources[name] / f for f in files], "django")
    models += app_models
    for model in models:
        model["framework_version"] = "4.2.30" if app == "tacticalrmm" else "5.1.14"
    inherit(models)
    for model in models:
        primary = [f for f in model["fields"] if f["options"].get("primary_key")]
        if model["kind"] == "sqlalchemy" and len(primary) == 1:
            field = primary[0]
            if field["type"] == "integer" and field["options"].get("autoincrement") is not False:
                field["generation"] = "database sequence"
    models += associations(models)
    constraints(models, sources)
    revisions = []
    for name, source in sources.items():
        sha = subprocess.check_output(["git", "-C", str(source), "rev-parse", "HEAD"],
                                      text=True).strip()
        url = subprocess.check_output(["git", "-C", str(source), "remote", "get-url", "origin"],
                                      text=True).strip()
        revisions.append({"id": name, "url": url, "revision": sha})
    document = {"schema": "garns.public-inventory.v1", "application": app,
                "source_repositories": revisions,
                "discovery": {"roots": [str(p.relative_to(root)) for p in app_files],
                              "method": "Python AST declarations; no application imports",
                              "exclusions": ["test fixtures and executable analyses",
                                             "frontend and runtime implementation"]},
                "models": models, "contracts": contract_inventory(repo, root),
                "external_dependencies": revisions[1:],
                "migration_operations": migration_ledger(repo, root),
                "coverage": {"status": "in_progress", "remaining": [
                    "dynamic document/provider construction audit",
                    "migration terminal-state reconciliation"]}}
    dump(OUTPUT / app / "inventory.json", document)
    print(app, "models", len(models), "fields", sum(len(m["fields"]) for m in models),
          "constraints", sum(len(m["constraints"]) for m in models),
          "contracts", len(document["contracts"]))


if __name__ == "__main__":
    main(sys.argv[1])
