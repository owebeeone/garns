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


def main(app):
    folder = Path(__file__).resolve().parent.parent / app
    inventory = json.loads((folder / "inventory.json").read_text())
    mapping_path = folder / "mapping.json"
    mapping = json.loads(mapping_path.read_text())
    documents = [m for m in inventory["models"] if m["kind"] in {
        "document", "document_fragment"}]
    names = A.names_for(documents, app)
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
             "    requires pure function encodeBsonId(id: BsonId) returns Bytes",
             "    requires pure function decodeBsonId(bytes: Bytes) returns BsonId",
             "    requires pure function encodeBsonTime(time: BsonTimestamp) returns Bytes",
             "    requires pure function decodeBsonTime(bytes: Bytes) returns BsonTimestamp"]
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
                  "        returns AnalysisReportRoot",
                  "    requires pure function readDocumentField(raw: object<Text, DocumentValue>, key: Text)",
                  "        returns DocumentField"]
    lookup = {(m["repository"], m["path"], m["line"], m.get("column")): m
              for m in documents if m["kind"] == "document_fragment"}
    starts = {(m["repository"], m["path"], m["storage"].get("start")): m
              for m in documents if m["kind"] == "document_fragment"}
    for model in documents:
        name = names[model["id"]]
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
        for constraint in model["constraints"]:
            model_map["constraints"][constraint["id"]] = {
                "status": "gap", "category": "provider/backend realization",
                "reason": "Physical index key order, sparsity, collation and TTL have no admitted "
                          "index DDL/lowering declaration; exact provider semantics remain inventoried",
                "evidence": constraint["evidence"]}
        mapping["models"].append(model_map)
    lines.append("}")
    (folder / "documents.garns").write_text("\n".join(lines) + "\n")
    mapping_path.write_text(json.dumps(mapping, indent=2) + "\n")
    print(app, "document records", len(documents), "fields", sum(
        len(m["fields"]) for m in documents))


if __name__ == "__main__":
    main(sys.argv[1])
