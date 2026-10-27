"""Inventory public document construction sites and independently author their shapes.

Literal-key structure is recovered without evaluating application Python or JavaScript.
Dynamic values retain recursive JSON contracts instead of being coerced to text.
"""
from __future__ import annotations

import ast
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import subprocess
import sys

SPEC = importlib.util.spec_from_file_location(
    "public_inventory_builder", Path(__file__).with_name("inventory_builder.py"))
B = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(B)


def ident(value):
    result = re.sub(r"[^A-Za-z0-9_]", "_", str(value))
    return result if result and not result[0].isdigit() else "N_" + result


def python_value_kind(node, scope=None, seen=None):
    seen = set() if seen is None else seen
    if isinstance(node, ast.Constant):
        return {str: "text", bool: "boolean", int: "integer", float: "number"}.get(type(node.value), "json")
    if isinstance(node, ast.Dict):
        return "document"
    if isinstance(node, (ast.List, ast.ListComp, ast.Tuple, ast.Set)):
        return "array"
    if isinstance(node, ast.Compare) or isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.Not):
        return "boolean"
    if isinstance(node, ast.UnaryOp):
        return python_value_kind(node.operand, scope, seen)
    if isinstance(node, ast.IfExp):
        left = python_value_kind(node.body, scope, seen)
        return left if left == python_value_kind(node.orelse, scope, seen) else "json"
    if isinstance(node, ast.Call):
        called = B.dotted(node.func).split(".")[-1]
        if called in {"int", "len", "ord"}:
            return "integer"
        if called in {"float", "round", "total_seconds"}:
            return "number"
        if called in {"bool", "had_timeout"}:
            return "boolean"
        if called in {"str", "isoformat", "strftime", "hexdigest", "hex", "decode", "get_package"}:
            return "text"
        if called in {"dict", "get_options"}:
            return "document"
        if called in {"list", "set", "tuple"}:
            return "array"
        if called in {"bytes", "digest", "b64decode", "fromhex"}:
            return "bson_binary"
    if isinstance(node, ast.Attribute) and node.attr in {"seconds", "microseconds", "days"}:
        return "integer"
    if isinstance(node, ast.Name) and scope is not None and node.id not in seen:
        values = [assignment.value for assignment in ast.walk(scope)
                  if isinstance(assignment, ast.Assign) and any(isinstance(target, ast.Name)
                      and target.id == node.id for target in assignment.targets)]
        kinds = {python_value_kind(value, scope, seen | {node.id}) for value in values}
        if len(kinds) == 1:
            return next(iter(kinds))
    return "json"


def python_fragments(root):
    files = sorted((root / "modules/processing").rglob("*.py"))
    files += [root / "modules/reporting/report_doc.py", root / "modules/reporting/mongodb.py",
              root / "modules/reporting/elasticsearchdb.py",
              root / "lib/cuckoo/common/job_directory.py",
              root / "lib/cuckoo/core/plugins.py", root / "lib/cuckoo/common/abstracts.py",
              root / "lib/cuckoo/common/objects.py"]
    result = []
    for file in files:
        if not file.is_file():
            continue
        try:
            tree = ast.parse(file.read_text())
        except (SyntaxError, UnicodeError):
            continue
        parents = {child: parent for parent in ast.walk(tree) for child in ast.iter_child_nodes(parent)}
        def output_fragment(node):
            parent = parents.get(node)
            if parent is None:
                return False
            if isinstance(parent, (ast.Dict, ast.List, ast.Tuple, ast.IfExp)):
                return output_fragment(parent)
            if isinstance(parent, ast.Return):
                return True
            if isinstance(parent, ast.Call):
                called = B.dotted(parent.func)
                if called == "mongo_insert_one":
                    return len(parent.args) > 1 and parent.args[1] is node
                if called == "mongo_update_one":
                    return len(parent.args) > 2 and parent.args[2] is node
                return called.split(".")[-1] in {"append", "extend", "update", "insert"}
            if isinstance(parent, (ast.Assign, ast.AnnAssign)):
                scope = parents.get(parent)
                while scope is not None and not isinstance(scope, (ast.FunctionDef, ast.ClassDef)):
                    scope = parents.get(scope)
                if scope is None:
                    return False
                enclosing = parents.get(scope)
                while enclosing is not None and not isinstance(enclosing, ast.ClassDef):
                    enclosing = parents.get(enclosing)
                scope = enclosing or scope
                returned = {B.dotted(n.value) for n in ast.walk(scope)
                            if isinstance(n, ast.Return) and isinstance(n.value, (ast.Name, ast.Attribute))}
                for use in ast.walk(scope):
                    if isinstance(use, ast.Return) and isinstance(use.value, (ast.List, ast.Tuple)):
                        returned.update(B.dotted(item) for item in use.value.elts
                                        if isinstance(item, (ast.Name, ast.Attribute)))
                    if isinstance(use, ast.Call) and B.dotted(use.func).split(".")[-1] in {
                            "append", "extend", "update", "insert"}:
                        returned.update(B.dotted(item) for item in use.args
                                        if isinstance(item, (ast.Name, ast.Attribute)))
                targets = parent.targets if isinstance(parent, ast.Assign) else [parent.target]
                for target in targets:
                    while isinstance(target, ast.Subscript):
                        target = target.value
                    if B.dotted(target) in returned | {"results", "self.results", "report"}:
                        return True
                return False
            return False
        report_key = None
        for node in ast.walk(tree):
            if isinstance(node, ast.Assign):
                if any(isinstance(t, ast.Attribute) and t.attr == "key" for t in node.targets):
                    if isinstance(node.value, ast.Constant) and isinstance(node.value.value, str):
                        report_key = node.value.value
        for node in ast.walk(tree):
            owner = parents.get(node)
            while owner is not None and not isinstance(owner, (ast.FunctionDef, ast.AsyncFunctionDef)):
                owner = parents.get(owner)
            if file.name == "abstracts.py" and (owner is None or owner.name != "as_result"):
                continue
            if file.name == "objects.py" and (owner is None or owner.name not in {"get_all", "get_all_hashes"}):
                continue
            if not output_fragment(node):
                continue
            if isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and node.func.id == "dict":
                node = ast.copy_location(ast.Dict(
                    keys=[ast.copy_location(ast.Constant(k.arg), k.value) for k in node.keywords if k.arg],
                    values=[k.value for k in node.keywords if k.arg]), node)
                node.col_offset = node.col_offset
            if not isinstance(node, ast.Dict):
                continue
            keys = [k.value for k in node.keys if isinstance(k, ast.Constant)
                    and isinstance(k.value, str)]
            if not keys or any(key.startswith("$") for key in keys):
                continue
            parent = parents.get(node)
            role = "literal data-construction fragment"
            if isinstance(parent, ast.Return):
                role = "returned processing/document fragment"
            if isinstance(parent, ast.Call):
                role = "call argument document fragment"
            fields = []
            for key, value in zip(node.keys, node.values):
                if not isinstance(key, ast.Constant) or not isinstance(key.value, str):
                    continue
                field_type = python_value_kind(value, owner)
                fields.append({"name": key.value, "type": field_type,
                               "nullable": True, "optional": False, "generation": None,
                               "default": {"absent": True}, "server_default": {"absent": True},
                               "options": {}, "persisted": "fragment reachability dependent",
                               "value_shape": {"syntax_kind": type(value).__name__,
                                               "nested_line": value.lineno,
                                               "nested_column": value.col_offset},
                               "evidence": [B.evidence("CAPEv2", str(file.relative_to(root)), key)]})
            path = str(file.relative_to(root))
            result.append({"id": f"CAPEv2:{path}:document@{node.lineno}:{node.col_offset}",
                           "name": "Shape_" + file.stem + "_" + str(node.lineno)
                           + "_" + str(node.col_offset),
                           "repository": "CAPEv2", "path": path, "line": node.lineno,
                           "kind": "document_fragment", "abstract": False, "bases": [],
                           "storage": {"engine": "report document", "table": None,
                                       "possible_collection": "analysis",
                                       "role": role, "processing_key": report_key,
                                       "activation": "processing plugin/configuration dependent"},
                           "column": node.col_offset,
                           "fields": list({f["name"]: f for f in fields}.values()),
                           "constraints": []})
    result += python_mutation_fragments(root, files)
    return result


def python_mutation_fragments(root, files):
    output = []
    for file in files:
        if not file.is_file():
            continue
        tree = ast.parse(file.read_text())
        parents = {child: parent for parent in ast.walk(tree) for child in ast.iter_child_nodes(parent)}
        scopes = {}
        for node in ast.walk(tree):
            if not isinstance(node, (ast.Assign, ast.AnnAssign)):
                continue
            targets = node.targets if isinstance(node, ast.Assign) else [node.target]
            owner = parents.get(node)
            while owner is not None and not isinstance(owner, ast.FunctionDef):
                owner = parents.get(owner)
            if owner is None:
                continue
            returned = {B.dotted(n.value) for n in ast.walk(owner)
                        if isinstance(n, ast.Return) and isinstance(n.value, (ast.Name, ast.Attribute))}
            for target in targets:
                components = []
                current = target
                while isinstance(current, ast.Subscript):
                    if not isinstance(current.slice, ast.Constant) or not isinstance(current.slice.value, str):
                        break
                    components.insert(0, current.slice.value)
                    current = current.value
                else:
                    root_name = B.dotted(current)
                    if not components or root_name not in (returned | {"results", "self.results", "report"}):
                        continue
                    if file.name in {"abstracts.py", "objects.py"}:
                        continue
                    key = (owner.lineno, root_name, tuple(components[:-1]))
                    group = scopes.setdefault(key, {"line": node.lineno, "fields": {}, "owner": owner.name})
                    value = node.value
                    kind = python_value_kind(value, owner)
                    group["fields"][components[-1]] = {"name": components[-1], "type": kind,
                        "nullable": True, "optional": True, "generation": None,
                        "default": {"absent": True}, "server_default": {"absent": True}, "options": {},
                        "persisted": "processing/report-return mutation facet",
                        "value_shape": {"syntax_kind": type(value).__name__,
                                        "nested_line": value.lineno, "nested_column": value.col_offset},
                        "evidence": [B.evidence("CAPEv2", str(file.relative_to(root)), node)]}
        for (scope, root_name, components), group in scopes.items():
            path = str(file.relative_to(root))
            suffix = ident(root_name + "_" + "_".join(components))
            output.append({"id": f"CAPEv2:{path}:mutation@{scope}:{suffix}",
                "name": "Mutation_" + file.stem + "_" + str(scope) + "_" + suffix,
                "repository": "CAPEv2", "path": path, "line": group["line"],
                "kind": "document_fragment", "abstract": False, "bases": [],
                "storage": {"engine": "report document", "table": None,
                    "possible_collection": "analysis", "role": "literal-key returned/result mutation facet",
                    "root_expression": root_name, "nested_path": list(components),
                    "producer": group["owner"]}, "fields": list(group["fields"].values()), "constraints": []})
    return output


TOKEN = re.compile(
    r"(?P<space>\s+)|(?P<comment>//[^\n]*|/\*[\s\S]*?\*/)"
    r"|(?P<string>'(?:\\.|[^'\\])*'|\"(?:\\.|[^\"\\])*\"|`(?:\\.|[^`\\])*`)"
    r"|(?P<word>[A-Za-z_$][A-Za-z0-9_$]*)|(?P<number>\d+(?:\.\d+)?)|(?P<mark>.)")


def js_string(text):
    if text[0] == "`":
        return None if "${" in text else text[1:-1]
    try:
        return ast.literal_eval(text)
    except (SyntaxError, ValueError):
        return text[1:-1]


def javascript_fragments(root):
    results = []
    files = [p for p in sorted(root.glob("*.js")) if p.name in {
        "db.js", "meshuser.js", "meshagent.js", "meshcentral.js", "webserver.js",
        "amtmanager.js", "meshrelay.js", "meshdevicefile.js", "meshscanner.js",
        "mpsserver.js", "amtscanner.js", "pluginHandler.js", "apprelays.js",
        "amtprovisioningserver.js", "meshipkvm.js", "meshdesktopmultiplex.js", "meshmail.js"}]
    for file in files:
        text = file.read_text(errors="replace")
        tokens = [(m.group(), m.start(), m.lastgroup) for m in TOKEN.finditer(text)
                  if m.lastgroup not in {"space", "comment"}]
        stack = []
        parentheses = []
        call_contexts = {}
        objects = []
        metadata = {}
        closing = {}
        for index, (token, offset, kind) in enumerate(tokens):
            if token == "(":
                parentheses.append(index)
            elif token == ")" and parentheses:
                parentheses.pop()
            if token == "{":
                call_contexts[index] = [tokens[p - 1][0] for p in parentheses if p > 0]
                stack.append(index)
            elif token == "}" and stack:
                start = stack.pop()
                closing[start] = index
                binding = tokens[start - 2][0] if start > 1 and (
                    tokens[start - 1][0] == "=" and tokens[start - 2][2] == "word") else None
                metadata[tokens[start][1]] = {
                    "binding": binding, "scope": stack[-1] if stack else None,
                    "call_context": call_contexts[start],
                    "start_index": start, "end_index": index}
                fields = []
                depth = 0
                i = start + 1
                while i < index - 1:
                    current, location, category = tokens[i]
                    if current in {"{", "[", "("}:
                        depth += 1
                    elif current in {"}", "]", ")"}:
                        depth -= 1
                    if depth == 0 and category in {"word", "string"} and tokens[i + 1][0] == ":":
                        name = js_string(current) if category == "string" else current
                        if name is not None:
                            next_token = tokens[i + 2] if i + 2 < index else ("", 0, "")
                            literal = js_string(next_token[0]) if next_token[2] == "string" else None
                            ftype = "text" if literal is not None else "json"
                            if next_token[2] == "number":
                                ftype = "number"
                            if next_token[0] in {"true", "false"}:
                                ftype = "boolean"
                            if next_token[0] == "{":
                                ftype = "document"
                            if next_token[0] == "[":
                                ftype = "array"
                            fields.append({"name": name, "type": ftype, "literal": literal,
                                           "nullable": True, "optional": False, "generation": None,
                                           "default": {"absent": True},
                                           "server_default": {"absent": True}, "options": {},
                                           "persisted": "document construction before provider encoding",
                                           "value_shape": {"start": next_token[1]},
                                           "evidence": [{"repository": "MeshCentral", "path": file.name,
                                                         "line": text.count("\n", 0, location) + 1}]})
                    i += 1
                if fields:
                    objects.append((tokens[start][1], tokens[index][1], fields))
        # Only typed document roots; nested object shapes are attached recursively below.
        selected = set()
        for i, (start, end, fields) in enumerate(objects):
            names = {f["name"] for f in fields}
            info = metadata[start]
            start_index = info["start_index"]
            call = tokens[start_index - 2][0] if start_index > 1 and (
                tokens[start_index - 1][0] == "(") else None
            writers = {"Set", "SetUser", "StoreEvent", "DispatchEvent", "storePowerEvent",
                       "SetSMBIOS", "SetServerStats", "addPlugin", "updatePlugin",
                       "setPluginStatus", "setPluginConfig", "setPluginPermissions"}
            finish = closing.get(info["scope"], len(tokens))
            used_by_writer = call in writers or any(c in writers for c in info["call_context"])
            binding = info["binding"]
            if binding:
                for position in range(info["end_index"] + 1, finish - 2):
                    if tokens[position][0] not in writers or tokens[position + 1][0] != "(":
                        continue
                    depth = 1
                    cursor = position + 2
                    while cursor < finish and depth:
                        if tokens[cursor][0] == "(":
                            depth += 1
                        elif tokens[cursor][0] == ")":
                            depth -= 1
                        elif tokens[cursor][0] == binding:
                            used_by_writer = True
                        cursor += 1
            is_root = ("_id" in names and "type" in names) or {"etype", "action"} <= names
            is_root = is_root or {"time", "expire", "mem", "conn", "traffic"} <= names
            is_root = is_root or call in {"SetSMBIOS", "storePowerEvent", "SetServerStats", "Set"}
            is_root = is_root and used_by_writer
            if file.name == "apprelays.js" and {"u", "p"} <= names:
                is_root = True
            if file.name == "apprelays.js" and {"u", "k"} <= names:
                is_root = True
            if file.name == "pluginHandler.js" and ({"name", "shortName", "version"} <= names
                    or {"pluginName", "permissions", "defaults"} <= names):
                is_root = True
            if is_root:
                selected.add(i)
                selected.update(j for j, (a, b, _) in enumerate(objects) if start < a < b < end)
        by_offset = {start: fields for start, _, fields in objects}
        for i in sorted(selected):
            start, end, fields = objects[i]
            info = metadata[start]
            binding = info["binding"]
            if not binding:
                continue
            finish = closing.get(info["scope"], len(tokens))
            for cursor in range(info["end_index"] + 1, finish - 3):
                if tokens[cursor][0] != binding or tokens[cursor + 1][0] != ".":
                    continue
                path = []
                j = cursor + 1
                while j + 1 < finish and tokens[j][0] == "." and tokens[j + 1][2] == "word":
                    path.append(tokens[j + 1][0])
                    j += 2
                if j >= finish or not path or tokens[j][0] not in {"=", "+", "-"}:
                    continue
                destination = fields
                for part in path[:-1]:
                    parent = next((f for f in destination if f["name"] == part), None)
                    if not parent:
                        break
                    nested = parent.get("value_shape", {}).get("start")
                    if nested not in by_offset:
                        break
                    destination = by_offset[nested]
                else:
                    if not any(f["name"] == path[-1] for f in destination):
                        location = tokens[cursor][1]
                        destination.append({"name": path[-1], "type": "json", "literal": None,
                            "nullable": True, "optional": True, "generation": None,
                            "default": {"absent": True}, "server_default": {"absent": True},
                            "options": {}, "persisted": "mutable document property assignment",
                            "evidence": [{"repository": "MeshCentral", "path": file.name,
                                          "line": text.count("\n", 0, location) + 1}]})
        for i in sorted(selected):
            start, end, fields = objects[i]
            line = text.count("\n", 0, start) + 1
            doc_type = next((f["literal"] for f in fields if f["name"] == "type"), None)
            fields = list({f["name"]: f for f in fields}.values())
            results.append({"id": f"MeshCentral:{file.name}:document@{line}:{start}",
                            "name": "Shape_" + file.stem + "_" + str(start),
                            "repository": "MeshCentral", "path": file.name, "line": line,
                            "kind": "document_fragment", "abstract": False, "bases": [],
                            "storage": {"engine": "MeshCentral provider", "table": None,
                                        "logical_relation": "polymorphic main document family",
                                        "providers": {"MongoDB": "mongodbcol or meshcentral",
                                                      "SQL alternatives": "main"},
                                        "role": "typed document constructor or nested structure",
                                        "discriminator": doc_type, "start": start, "end": end},
                            "fields": fields, "constraints": []})
    return results


def model_doc(repo, path, line, name, collection, fields, engine="document"):
    facts = []
    for field, ftype in fields.items():
        facts.append({"name": field, "type": ftype, "nullable": True, "optional": True,
                      "generation": None, "default": {"absent": True},
                      "server_default": {"absent": True}, "options": {},
                      "persisted": True, "evidence": [{"repository": repo, "path": path,
                                                       "line": line}]})
    return {"id": f"{repo}:{path}:{name}", "name": name, "repository": repo,
            "path": path, "line": line, "kind": "document", "abstract": False,
            "bases": [], "storage": {"engine": engine, "table": collection,
                                      "role": "provider document contract"},
            "fields": facts, "constraints": []}


def main(app):
    folder = Path(__file__).resolve().parent.parent / app
    path = folder / "inventory.json"
    inventory = json.loads(path.read_text())
    if app == "cape":
        root = B.SCRATCH / "CAPEv2"
        models = python_fragments(root)
        models += [
            model_doc("CAPEv2", "modules/reporting/mongodb.py", 477, "CuckooSchema",
                      "cuckoo_schema", {"_id": "bson_id", "version": "text"}),
            model_doc("CAPEv2", "modules/reporting/report_doc.py", 168, "CallsDocument",
                      "calls", {"_id": "bson_id", "pid": "integer", "task_id": "integer",
                                "calls": "array"}),
            model_doc("CAPEv2", "lib/cuckoo/common/job_directory.py", 101, "BrokerJobItem",
                      "configured broker table", {"job_id": "text", "sandbox_worker_ip": "text",
                                                  "cape_task_id": "integer"}, "DynamoDB or HTTP"),
        ]
    else:
        root = B.SCRATCH / "MeshCentral-1.3.1"
        models = javascript_fragments(root)
        revision = subprocess.check_output(["git", "-C", str(root), "rev-parse", "HEAD"],
                                           text=True).strip()
        inventory["source_repositories"].append({"id": "MeshCentral",
            "url": "https://github.com/Ylianst/MeshCentral.git", "revision": revision,
            "license_evidence": {"path": "LICENSE", "sha256": hashlib.sha256(
                (root / "LICENSE").read_bytes()).hexdigest()}})
        for collection, line, fields in [
            ("events", 1138, {"_id": "bson_id", "userid": "text", "action": "text",
                              "domain": "text", "nodeid": "text", "ids": "array", "time": "timestamp"}),
            ("power", 1175, {"_id": "bson_id", "nodeid": "text", "domain": "text",
                             "time": "timestamp"}),
            ("smbios", 1198, {"_id": "text"}),
            ("serverstats", 1201, {"_id": "bson_id", "time": "timestamp", "expire": "timestamp"}),
            ("plugins", 1222, {"_id": "bson_id", "type": "text", "name": "text"}),
            ("pluginpermissions", 1223, {"_id": "bson_id"}),
        ]:
            models.append(model_doc("MeshCentral", "db.js", line,
                                    "Mesh_" + collection, collection, fields))
    inventory["models"] += models
    inventory["document_discovery"] = {
        "method": "Python AST and JavaScript token/brace literal-key construction inventory",
        "status": "in_progress", "fragments": len(models),
        "remaining": ["mutable/dynamic assignment reachability and provider-specific physical schema",
                      "complete persistence-root association for every construction fragment"]}
    path.write_text(json.dumps(inventory, indent=2) + "\n")
    print(app, "document fragments/providers", len(models))


if __name__ == "__main__":
    main(sys.argv[1])
