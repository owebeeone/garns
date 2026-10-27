"""Express the pinned MeshCentral SQL alternatives independently of Tactical SQL.

Provider facts were checked against db.js table/index statements. No source SQL is
copied, executed, installed or imported. Alternatives have independent worlds.
"""
from __future__ import annotations

import json
from pathlib import Path

DIRECTORY = Path(__file__).resolve().parent


def main():
    inventory = json.loads((DIRECTORY / "inventory.json").read_text())
    mapping = json.loads((DIRECTORY / "mapping.json").read_text())
    replaced = {model["id"] for model in inventory["models"] if model["kind"] == "provider_sql"}
    inventory["models"] = [model for model in inventory["models"] if model["id"] not in replaced]
    mapping["models"] = [model for model in mapping["models"] if model["source"] not in replaced]
    columns = {
        "main": [("id", "text", 256), ("type", "text", 32), ("domain", "text", 64),
                 ("extra", "text", 255), ("extraex", "text", 255), ("doc", "json", None)],
        "events": [("id", "integer", None), ("time", "timestamp", None),
                   ("domain", "text", 64), ("action", "text", 255),
                   ("nodeid", "text", 255), ("userid", "text", 255), ("doc", "json", None)],
        "eventids": [("fkid", "integer", None), ("target", "text", 255)],
        "serverstats": [("time", "timestamp", None), ("expire", "timestamp", None),
                        ("doc", "json", None)],
        "power": [("id", "integer", None), ("time", "timestamp", None),
                  ("nodeid", "text", 255), ("doc", "json", None)],
        "smbios": [("id", "text", 255), ("time", "timestamp", None),
                   ("expire", "timestamp", None), ("doc", "json", None)],
        "plugin": [("id", "integer", None), ("doc", "json", None)],
        "pluginpermissions": [("id", "text", 255), ("doc", "json", None)],
    }
    keys = {"main": "id", "events": "id", "serverstats": "time", "power": "id",
            "smbios": "id", "plugin": "id", "pluginpermissions": "id"}
    indices = [
        ("main", ["type", "domain", "extra"]), ("main", ["extra"]), ("main", ["extraex"]),
        ("events", ["time"]), ("events", ["domain", "userid", "time"]),
        ("events", ["domain", "nodeid", "time"]), ("eventids", ["target"]),
        ("eventids", ["fkid"]), ("serverstats", ["time"]), ("serverstats", ["expire"]),
        ("power", ["nodeid", "time"]), ("smbios", ["time"]), ("smbios", ["expire"]),
    ]
    output = ["// Separate MeshCentral SQL provider alternatives; db.js facts in inventory.json."]
    for provider, start, index_start in [
            ("MariaDB", 751, 761), ("SQLite", 811, 819), ("PostgreSQL", 1497, 1507)]:
        module = "Mesh" + provider
        output += ["", "export module " + module + " {", "    public primitive SqlTime {}",
                   "    public value Json = null | Boolean | ExactNumber | Text",
                   "        | list<Json> | object<Text, Json>"]
        if provider != "SQLite":
            for width in [32, 64, 255, 256]:
                output.append("    public intent StoredText" + str(width)
                              + ": Text requires length(value) <= " + str(width))
        resources = []
        for offset, (table, fields) in enumerate(columns.items()):
            line = start + offset
            evidence = [{"repository": "MeshCentral", "path": "db.js", "line": line}]
            source = "MeshCentral:db.js:" + provider + ":" + table
            name = "Rows_" + table
            record = "Row_" + table
            model = {"id": source, "name": name, "repository": "MeshCentral", "path": "db.js",
                     "line": line, "kind": "provider_sql", "abstract": False, "bases": [],
                     "storage": {"engine": provider, "table": table,
                                 "role": "alternative MeshCentral provider storage"},
                     "fields": [], "constraints": []}
            mapped = {"source": source, "target": {"file": "mesh-providers.garns",
                      "module": module, "declaration": record, "resource": name},
                      "fields": {}, "constraints": {}, "selection": {
                          "status": "optional-variant", "assembly": module + "Application",
                          "world": module + "Application", "instance": module + "Application.data",
                          "resource": module + "Application.data." + name,
                          "reason": "Alternative MeshCentral SQL provider; separate from Tactical DB"}}
            output.append("    public record " + record + " {")
            key = keys.get(table)
            sqlite_nullable_key = provider == "SQLite" and table in {
                "serverstats", "smbios", "pluginpermissions"}
            for field, kind, length in fields:
                primary = field == key
                generated = primary and table in {"events", "power", "plugin"}
                nullable = not ((primary and not sqlite_nullable_key) or field == "fkid")
                field_type = {"text": "Text", "integer": "Integer", "timestamp": "SqlTime",
                              "json": "Json"}[kind]
                sql_type = "VARCHAR" if (table, field) in {
                    ("main", "id"), ("pluginpermissions", "id")} else "CHAR"
                if length and provider != "SQLite":
                    field_type = "StoredText" + str(length)
                relation = table == "eventids" and field == "fkid"
                if relation:
                    field_type = "identity<Rows_events>"
                if nullable and kind != "json":
                    field_type = "optional " + field_type
                output.append("        " + ("identity " if relation else "") + field + ": "
                              + field_type + (" { deletion cascade }" if relation else ""))
                fact = {"name": field, "type": kind, "source_type": kind,
                        "nullable": nullable, "optional": False,
                        "generation": "database sequence" if generated else None,
                        "default": {"absent": True}, "server_default": {"absent": True},
                        "options": {"primary_key": primary}, "persisted": True,
                        "evidence": evidence}
                if length:
                    fact["options"]["declared_length"] = length
                    fact["options"]["sql_type"] = sql_type
                    if provider != "SQLite":
                        fact["options"]["max_length"] = length
                    fact["string_storage_contract"] = {
                        "provider": provider, "type": sql_type, "declared_characters": length,
                        "stored_character_bound": None if provider == "SQLite" else length,
                        "locus": "SQLite type affinity; length annotation ignored" if provider == "SQLite"
                            else "stored/read text after provider input coercion; not raw-input rejection policy"}
                if relation:
                    fact["relationship"] = {"target": "MeshCentral:db.js:" + provider + ":events",
                        "cardinality": "one", "delete": "CASCADE", "update": "RESTRICT",
                        "enforcement_locus": "database foreign key"}
                model["fields"].append(fact)
                mapped["fields"][field] = {"status": "modeled", "target": record + "." + field,
                                            "evidence": evidence}
                for constraint_kind, semantics in [
                        ("nullability", {"nullable": nullable}),
                        ("generation", fact["generation"])]:
                    cid = constraint_kind + ":" + field
                    model["constraints"].append({"id": cid, "kind": constraint_kind,
                        "fields": [field], "semantics": semantics, "evidence": evidence})
                    mapped["constraints"][cid] = {"status": "modeled",
                        "target": name + ".identity" if generated else record + "." + field,
                        "evidence": evidence}
                if primary:
                    cid = "primary_key_component:" + field
                    model["constraints"].append({"id": cid, "kind": "primary_key_component",
                        "fields": [field], "semantics": {"sqlite_nullable_key": sqlite_nullable_key},
                        "evidence": evidence})
                    mapped["constraints"][cid] = ({"status": "gap", "category": "provider/backend realization",
                        "reason": "SQLite noninteger PRIMARY KEY permits NULL; modeled nullable unique "
                        "column cannot claim a total logical identity", "evidence": evidence}
                        if sqlite_nullable_key else {"status": "modeled", "target": name + ".identity",
                                                     "evidence": evidence})
                if length:
                    cid = "max_length:" + field
                    model["constraints"].append({"id": cid,
                        "kind": "declared_type_length" if provider == "SQLite" else "max_length",
                        "fields": [field], "semantics": fact["string_storage_contract"],
                        "evidence": evidence})
                    mapped["constraints"][cid] = {"status": "modeled",
                        "target": record + "." + field,
                        "enforcement_locus": fact["string_storage_contract"]["locus"],
                        "semantics": "Unbounded text carrier; no SQLite length CHECK" if provider == "SQLite"
                            else "Native stored-text length intent; provider input coercion is a separate codec obligation",
                        "evidence": evidence}
                    if provider != "SQLite":
                        codec_id = "string_provider_codec:" + field
                        semantics = {
                            "sql_type": sql_type, "provider": provider,
                            "padding": "CHAR blank padding; trailing-space comparison/conversion behavior" if sql_type == "CHAR"
                                else "VARCHAR preserves variable width; provider collation controls equality",
                            "input_policy": "PostgreSQL excess-space/cast truncation" if provider == "PostgreSQL"
                                else "MariaDB configured SQL mode governs reject versus truncation",
                            "collation": "not fixed by MeshCentral CREATE TABLE; deployment/database configuration"}
                        model["constraints"].append({"id": codec_id, "kind": "provider_string_codec",
                            "fields": [field], "semantics": semantics, "evidence": evidence})
                        mapped["constraints"][codec_id] = {
                            "status": "gap", "category": "provider/backend realization",
                            "reason": "Native Text length expresses stored width; provider CHAR padding, "
                                "truncation and collation equality need backend codec/comparison binding, "
                                "which has no admitted SQL physical-string declaration",
                            "evidence": evidence}
                if relation:
                    cid = "relationship:" + field
                    model["constraints"].append({"id": cid, "kind": "relationship", "fields": [field],
                        "semantics": fact["relationship"], "evidence": evidence})
                    mapped["constraints"][cid] = {"status": "modeled", "target": record + "." + field,
                        "enforcement_locus": "database ON DELETE CASCADE; ON UPDATE RESTRICT",
                        "evidence": evidence}
            output += ["    }", "    public resource " + name + " of " + record + " {"]
            if key:
                generated = table in {"events", "power", "plugin"}
                output.append("        " + ("unique(" + key + ")" if sqlite_nullable_key else
                    "identity(" + key + ") " + ("generated" if generated else "supplied")))
            output.append("    }")
            for number, (owner, fields) in enumerate(indices):
                if owner != table:
                    continue
                cid = "index:" + str(number)
                where = [{"repository": "MeshCentral", "path": "db.js",
                          "line": index_start + number}]
                model["constraints"].append({"id": cid, "kind": "index", "fields": fields,
                    "semantics": {"unique": False, "order": ["ASC"] * len(fields)}, "evidence": where})
                mapped["constraints"][cid] = {"status": "gap", "category": "provider/backend realization",
                    "reason": "Physical nonunique index ordering has no admitted index DDL declaration",
                    "evidence": where}
            if provider == "MariaDB" and table != "pluginpermissions" and table != "eventids":
                cid = "check:json_valid"
                model["constraints"].append({"id": cid, "kind": "check", "fields": ["doc"],
                    "semantics": {"json_valid": True}, "evidence": evidence})
                mapped["constraints"][cid] = {"status": "modeled", "target": record + ".doc",
                    "semantics": "Native recursive Json admission", "evidence": evidence}
            inventory["models"].append(model)
            mapping["models"].append(mapped)
            resources.append(name)
        output += ["}", "world " + module + "World {", "    public create " + module + " as data",
                   "    durability durable", "    writers governed", "    publication local_atomic", "}",
                   "export create " + module + "World as " + module + "Application",
                   "representation_catalogue " + module + "Providers { backend " + provider + " {} }",
                   "deployment " + module + "Deployment {", "    world " + module + "Application",
                   '    store database = backend(' + json.dumps(provider) + ', "source-unspecified")',
                   "    authority database for " + module + "Application.data.*", "}"]
    (DIRECTORY / "mesh-providers.garns").write_text("\n".join(output) + "\n")
    (DIRECTORY / "inventory.json").write_text(json.dumps(inventory, indent=2) + "\n")
    (DIRECTORY / "mapping.json").write_text(json.dumps(mapping, indent=2) + "\n")


if __name__ == "__main__":
    main()
