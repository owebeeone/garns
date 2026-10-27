"""Author explicit known document fragment shapes, keeping source wire keys in mappings."""
from __future__ import annotations

import importlib.util
import json
from pathlib import Path
import re
import sys

SPEC = importlib.util.spec_from_file_location(
    "public_author_inventory", Path(__file__).with_name("author_inventory.py"))
A = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(A)


def document_names(documents):
    """Name shapes by writer, discriminator and the fields that distinguish them."""
    def word(value):
        parts = re.findall(r"[A-Za-z0-9]+", str(value))
        return "".join(part[:1].upper() + part[1:] for part in parts) or "Value"

    def discriminator(model):
        return next((f["literal"] for f in model["fields"]
                     if f["name"] in {"action", "type"}
                     and isinstance(f.get("literal"), str)), "Data")

    starts = {(m["path"], m.get("storage", {}).get("start")): m for m in documents}
    groups = {}
    names = {}
    for model in documents:
        if model["kind"] != "document_fragment":
            names[model["id"]] = A.identifier(model["name"])
        else:
            groups.setdefault((model["path"], discriminator(model)), []).append(model)
    for (path, action), group in groups.items():
        presence = {}
        types = {}
        for model in group:
            for field in model["fields"]:
                key = field["name"]
                presence[key] = presence.get(key, 0) + 1
                types.setdefault(key, set()).add((field["type"], field.get("nullable")))
        for model in group:
            name = word(Path(path).stem) + word(action)
            name += "".join(word(f["name"]) for f in model["fields"]
                            if presence[f["name"]] < len(group))
            name += "".join(word(f["name"]) + word(f["type"])
                            + ("Nullable" if f.get("nullable") else "Required")
                            for f in model["fields"] if len(types[f["name"]]) > 1)
            for field in model["fields"]:
                if field["name"] != "intelamt" or field["type"] != "document":
                    continue
                target = starts.get((path, field.get("value_shape", {}).get("start")))
                if target and any(child["name"] == "agent" for child in target["fields"]):
                    name += "WithAgent"
            names[model["id"]] = name + "Shape"
    concise_names = {
        'MeshuserAccountchangeMsgidMsgArgsMsgDelGroupDomainTokenNameTokenUserMsgidNumberNullableMsgTextNullableShape': 'MeshuserGroupRemovalAccountEventShape',
        'MeshuserChangenodeMsgMsgidMsgArgsTokenNameTokenUserMsgTextNullableMsgidNumberNullableMsgArgsArrayNullableShape': 'MeshuserNodeChangeMessageEventShape',
        'MeshuserAccountchangeMsgidMsgEnabledEmailTwoFactorAuthenticationDomainTokenNameTokenUserMsgidJsonNullableMsgJsonNullableShape': 'MeshuserEmailTwoFactorAccountEventShape',
        'MeshuserAccountchangeMsgidMsgEnabledDuoTwoFactorAuthenticationDomainTokenNameTokenUserMsgidJsonNullableMsgJsonNullableShape': 'MeshuserDuoTwoFactorAccountEventShape',
        'MeshuserAccountchangeMsgidMsgArgsMsgDomainAccountImageChangeTokenNameTokenUserMsgidNumberNullableMsgTextNullableShape': 'MeshuserAccountImageChangeEventShape',
        'PluginHandlerDataNameShortNameVersionDescriptionHasAdminPanelHomepageChangelogUrlConfigUrlDownloadUrlRepositoryMeshCentralCompatVersionHistoryUrlStatusShape': 'PluginHandlerMetadataShape',
    }
    return {source: concise_names.get(name, name) for source, name in names.items()}


def wrap_declaration(line):
    """Break long generated declarations only at whitespace outside strings."""
    if len(line) <= 100 or line.lstrip().startswith("//"):
        return [line]
    tokens = []
    start = None
    quoted = False
    escaped = False
    for index, char in enumerate(line):
        if char.isspace() and not quoted:
            if start is not None:
                tokens.append(line[start:index])
                start = None
            continue
        if start is None:
            start = index
        if char == '"' and not escaped:
            quoted = not quoted
        if char == "\\" and not escaped:
            escaped = True
        else:
            escaped = False
    if start is not None:
        tokens.append(line[start:])
    indent = line[:len(line) - len(line.lstrip())]
    result = []
    current = indent
    for token in tokens:
        separator = " " if current.strip() else ""
        if current.strip() and len(current) + len(separator) + len(token) > 100:
            result.append(current.rstrip())
            current = indent if len(indent) + len(token) <= 100 else ""
            separator = ""
        current += separator + token
    if current.strip():
        result.append(current.rstrip())
    return result


def main(app):
    folder = Path(__file__).resolve().parent.parent / app
    inventory = json.loads((folder / "inventory.json").read_text())
    mapping_path = folder / "mapping.json"
    mapping = json.loads(mapping_path.read_text())
    documents = [m for m in inventory["models"] if m["kind"] in {
        "document", "document_fragment"}]
    names = document_names(documents) if app == "tacticalrmm" else A.names_for(documents, app)
    module = "MeshDocuments" if app == "tacticalrmm" else "CapeDocuments"
    lines = ["// Explicit literal-key document structures from pinned public source sites.",
             "// These fragments do not claim complete runtime persistence reachability.",
             "export module " + module + " {",
             "    public value Json = null | Boolean | ExactNumber | Text",
             "        | list<Json> | object<Text, Json>",
             "    public intent BsonId: Bytes",
             "    public intent BsonBinary: Bytes",
             "    // BSON UTC datetime is represented by signed epoch milliseconds at the codec boundary.",
             "    public intent BsonTimestamp: Integer",
             "    public value DocumentValue = null | Boolean | ExactNumber | Float64 | Text",
             "        | BsonId | BsonBinary | BsonTimestamp",
             "        | list<DocumentValue> | object<Text, DocumentValue>",
             "    public intent EpochMillis: Integer",
             "    requires pure function encodeBsonId(id: BsonId): Bytes",
             "    requires pure function decodeBsonId(bytes: Bytes): BsonId",
             "    requires pure function encodeBsonTime(time: BsonTimestamp): Bytes",
             "    requires pure function decodeBsonTime(bytes: Bytes): BsonTimestamp"]
    if app == "cape":
        lines += ["    // Presence is a wire-key fact; null remains an ordinary present BSON value.",
                  "    public record DocumentField { present: Boolean value: DocumentValue }"]
        root_model = next(model for model in documents if model["name"] == "AnalysisReportRoot")
        for field in root_model["fields"]:
            if not field.get("declared_carrier") and field["type"] in {"integer", "array"}:
                field["declared_carrier"] = {"integer": "Integer", "array": "list<DocumentValue>"}[field["type"]]
            if field.get("declared_carrier"):
                slot = "RootField_" + A.identifier(field["name"])
                lines += ["    public record " + slot + " {", "        present: Boolean",
                          "        value: DocumentValue",
                          "        projected: optional " + field["declared_carrier"], "    }"]
        lines += ["    requires pure function projectAnalysisRoot(raw: object<Text, DocumentValue>)",
                  "        : AnalysisReportRoot",
                  "    requires pure function readDocumentField(raw: object<Text, DocumentValue>, key: Text)",
                  "        : DocumentField"]
    lookup = {(m["repository"], m["path"], m["line"], m.get("column")): m
              for m in documents if m["kind"] == "document_fragment"}
    starts = {(m["repository"], m["path"], m["storage"].get("start")): m
              for m in documents if m["kind"] == "document_fragment"}
    emitted = {}
    for model in documents:
        name = names[model["id"]]
        record_start = len(lines)
        lines += ["", "    public record " + name + " {"]
        model_map = {"source": model["id"], "target": {
            "file": "documents.garns", "module": module, "declaration": name},
                     "fields": {}, "constraints": {}}
        used = set()
        for field in model["fields"]:
            fname = A.identifier(field["name"])
            while fname in used:
                fname += "_alias"
            used.add(fname)
            ftype = {"text": "Text", "integer": "Integer", "number": "Float64",
                     "boolean": "Boolean", "bson_id": "BsonId",
                     "bson_binary": "BsonBinary", "bson_time": "BsonTimestamp",
                     "timestamp": "EpochMillis", "array": "list<DocumentValue>"}.get(field["type"], "DocumentValue")
            ftype = field.get("declared_carrier", ftype)
            nested = field.get("value_shape", {})
            target = lookup.get((model["repository"], model["path"],
                                 nested.get("nested_line"), nested.get("nested_column")))
            target = target or starts.get((model["repository"], model["path"], nested.get("start")))
            if field["type"] == "document" and target and target["id"] != model["id"]:
                ftype = names[target["id"]]
            # Dynamic constructors can contain null/missing values; literals are only shapes.
            if field.get("nullable") and ftype not in {"DocumentValue", "list<DocumentValue>"}:
                ftype = "optional " + ftype
            if model["name"] == "AnalysisReportRoot":
                ftype = "RootField_" + fname if field.get("declared_carrier") else "DocumentField"
            lines.append("        " + fname + ": " + ftype)
            model_map["fields"][field["name"]] = {
                "status": "modeled", "target": name + "." + fname,
                "wire_key": field["name"], "carrier": ftype,
                "evidence": field["evidence"]}
            if model["name"] == "AnalysisReportRoot":
                model_map["fields"][field["name"]]["representation"] = {
                    "role": "auxiliary read-only projection of actual open analysis payload",
                    "presence": "present iff wire key exists; present-null differs from absent",
                    "value": "exact source BSON value retained independently of typed projection",
                    "binding": "CapeAnalysis.known_reports -> projectAnalysisRoot(report.payload)",
                    "typed_projection": "when source value admits known shape; otherwise projected null"}
        lines.append("    }")
        record = lines[record_start:]
        if name in emitted:
            if emitted[name] != record:
                raise ValueError("Non-equivalent document shapes share " + name)
            del lines[record_start:]
        else:
            emitted[name] = record
        for constraint in model["constraints"]:
            model_map["constraints"][constraint["id"]] = {
                "status": "gap", "category": "provider/backend realization",
                "reason": "Physical index key order, sparsity, collation and TTL have no admitted "
                          "index DDL/lowering declaration; exact provider semantics remain inventoried",
                "evidence": constraint["evidence"]}
        mapping["models"].append(model_map)
    lines.append("}")
    (folder / "documents.garns").write_text(
        "\n".join(part for line in lines for part in wrap_declaration(line)) + "\n")
    mapping_path.write_text(json.dumps(mapping, indent=2) + "\n")
    print(app, "document records", len(documents), "fields", sum(
        len(m["fields"]) for m in documents))


if __name__ == "__main__":
    main(sys.argv[1])
