"""Add reviewed persistence-boundary facts beyond literal constructor syntax.

All names below describe public pinned source fields, not captured application data.
"""
from __future__ import annotations

import copy
import importlib.util
import json
from pathlib import Path
import ast

BASE = Path(__file__).resolve().parent.parent
SPEC = importlib.util.spec_from_file_location("source_builder", Path(__file__).with_name("inventory_builder.py"))
B = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(B)


def document(repo, path, line, name, collection, fields, role):
    return {"id": f"{repo}:{path}:{name}", "name": name, "repository": repo,
            "path": path, "line": line, "kind": "document", "abstract": False,
            "bases": [], "storage": {"engine": "document interface", "table": collection,
                                        "role": role},
            "fields": [{"name": field, "type": kind, "nullable": True, "optional": True,
                        "default": {"absent": True}, "server_default": {"absent": True},
                        "generation": None, "options": {}, "persisted": True,
                        "evidence": [{"repository": repo, "path": path, "line": line}]}
                       for field, kind in fields.items()], "constraints": []}


def mesh(inventory):
    models = {model["name"]: model for model in inventory["models"]}
    main = document("MeshCentral", "db.js", 1030, "Mesh_main", "mongodbcol or meshcentral",
        {"_id": "json", "type": "json", "domain": "json", "meshid": "json", "email": "json",
         "name": "json", "nodeid": "json", "intelamt": "json"},
        "indexed-field projection of extensible polymorphic main documents; not closed validation")
    inventory["models"].append(main)
    models[main["name"]] = main
    # Ordered key lists, source direction, sparsity, collation and TTL are independently expressed.
    definitions = [
        ("main", 1037, ["type", "domain", "meshid"], [1, 1, 1], True, None, None),
        ("main", 1040, ["email"], [1], True, None, None),
        ("main", 1043, ["meshid"], [1], True, None, None),
        ("main", 1046, ["intelamt.uuid"], [1], True, None, None),
        ("main", 1051, ["type", "domain", "meshid", "name"], [1, 1, 1, 1], False, None, {"locale": "en", "strength": 2}),
        ("main", 1054, ["type", "domain", "_id", "name"], [1, 1, 1, 1], False, None, {"locale": "en", "strength": 2}),
        ("main", 1059, ["domain"], [1], True, None, None),
        ("main", 1062, ["type", "domain", "nodeid"], [1, 1, 1], True, None, None),
        ("events", 1145, ["userid", "action"], [1, 1], True, None, None),
        ("events", 1148, ["domain", "nodeid", "time"], [1, 1, -1], True, None, None),
        ("events", 1151, ["ids", "time"], [1, -1], True, None, None),
        ("events", 1154, ["time"], [1], False, "expireEventsSeconds", None),
        ("events", 1164, ["domain", "ids", "time"], [1, 1, -1], False, None, None),
        ("events", 1167, ["domain", "userid", "time"], [1, 1, -1], True, None, None),
        ("events", 1170, ["domain", "userid", "action", "time"], [1, 1, 1, -1], False, None, None),
        ("power", 1181, ["nodeid", "time"], [1, 1], True, None, None),
        ("power", 1184, ["domain"], [1], True, None, None),
        ("power", 1187, ["time"], [1], False, "expirePowerEventsSeconds", None),
        ("serverstats", 1207, ["time"], [1], False, "expireServerStatsSeconds", None),
        ("serverstats", 1216, ["expire"], [1], False, 0, None),
        ("plugins", 1228, ["type", "name"], [1, 1], False, None, None),
    ]
    for number, (collection, line, keys, directions, sparse, ttl, collation) in enumerate(definitions):
        model = models["Mesh_" + collection]
        model["constraints"].append({"id": "mongo_index:" + str(number), "kind": "index",
            "fields": [key.split(".")[0] for key in keys], "semantics": {
                "providers": ["MongoDB", "MongoJS"], "keys": keys, "directions": directions,
                "unique": False, "sparse": sparse, "ttl_seconds": ttl, "collation": collation,
                "installation": "add missing; accept recognized legacy names; replace changed TTL"},
            "evidence": [{"repository": "MeshCentral", "path": "db.js", "line": line}]})
    inventory["provider_profiles"] = {
        "MongoDB_MongoJS": {"distinct_index_definitions": 21,
            "ttl_defaults_seconds": {"events": 1728000, "power": 864000, "serverstats": 2592000},
            "overrides_evidence": {"path": "db.js", "lines": [31, 32, 33, 723, 724, 725]}},
        "NeDB": {"index_definitions": 12, "main_single_fields": ["type", "domain", "meshid", "nodeid", "email"],
            "events_single_fields": ["ids", "nodeid", "time"], "power_single_fields": ["nodeid", "time"],
            "stats_single_fields": ["time", "expire"], "time_indices_are_TTL": True,
            "smbios": "intentionally disabled; old file removed", "evidence": {"path": "db.js", "lines": [1411, 1420, 1427, 1432, 1437]}},
        "plugin_permissions": {
            "SQLite": {"accessors": [1979, 1980], "storage": "pluginpermissions"},
            "AceBase": {"accessors": [2269, 2270], "storage": "dedicated path"},
            "PostgreSQL": {"accessors": [2532, 2533], "storage": "pluginpermissions"},
            "MongoDB": {"accessors": [3084, 3085], "storage": "pluginpermissions collection"},
            "NeDB_MongoJS": {"accessors": [3293, 3294], "storage": "plugins document family"},
            "MariaDB_MySQL": {"storage": "table exists", "finding": "no paired permission accessors in source branch2535-2787"}},
        "plugin_document_type": {"stamped_plugin": ["MongoDB", "NeDB", "MongoJS", "AceBase"],
            "SQL": "input payload is stored without automatically adding type"},
    }


def cape(inventory):
    root = B.SCRATCH / "CAPEv2"
    producers = []
    for file in sorted((root / "modules/processing").rglob("*.py")):
        tree = ast.parse(file.read_text())
        for cls in tree.body:
            if not isinstance(cls, ast.ClassDef) or not any(B.dotted(base) == "Processing" for base in cls.bases):
                continue
            keys = [(item.lineno, item.value.value) for item in ast.walk(cls)
                    if isinstance(item, ast.Assign) and isinstance(item.value, ast.Constant)
                    and isinstance(item.value.value, str) and any(
                        isinstance(target, ast.Name) and target.id == "key"
                        or isinstance(target, ast.Attribute) and B.dotted(target) == "self.key"
                        for target in item.targets)]
            if keys:
                producers.append({"class": cls.name, "key": keys[0][1],
                    "path": str(file.relative_to(root)), "line": keys[0][0],
                    "activation": "processing configuration, platform and optional minproc filter",
                    "root_presence": "conditional; a successful None result is still stored under key",
                    "known_shape_ids": [model["id"] for model in inventory["models"]
                        if model["path"] == str(file.relative_to(root)) and model["kind"] == "document_fragment"]})
    inventory["document_flow"] = {
        "processing_producers": producers, "producer_count": len(producers),
        "distinct_processing_root_keys": sorted({item["key"] for item in producers}),
        "merge_boundary": {"path": "lib/cuckoo/core/plugins.py", "lines": [324, 328, 367]},
        "persist_boundary": {"path": "modules/reporting/report_doc.py", "line": 65,
                             "semantics": "shallow results copy; section list is not a whitelist"},
        "extra_root_keys": ["signatures", "malscore", "malstatus", "ttps", "feeds", "statistics", "detections",
                            "detections2pid", "target", "capa_summary", "qr_urls", "ransom_exclude_files", "url",
                            "dropped", "procdump"],
        "temporary_exclusions": {"pefiles": "plugins.py821-825 removed before persistence",
                                 "temp_processing_stats": "plugins.py378 removed"},
        "nested_bindings": {"network": "NetworkAnalysis.run exports Pcap helper results; helper self.results is local",
            "behavior": ["processes", "processtree", "anomaly", "summary", "enhanced", "encryptedbuffers", "network_map"]},
        "null_branches": {"dumptls": "successful binary-file write falls through to None; missing log returns empty object",
                          "antiransomware": "run falls through to None; separate ransom_exclude_files root survives"},
        "open_interfaces": ["external decoder/plugin results", "legacy CAPE_REPORT JSON import",
                            "signature evidence payloads", "custom task attributes"],
        "provider_transforms": {
            "MongoDB": {"path": "modules/reporting/mongodb.py", "lines": [452, 458, 502, 517, 520, 523, 556, 596, 614, 625, 643, 685],
                "semantics": "partial loop_saver rows, bridged info IDs, MT-only stamping/reconciliation, calls chunk IDs, size pruning"},
            "Elasticsearch": {"path": "modules/reporting/elasticsearchdb.py", "lines": [79, 97, 100, 108, 114, 120, 141, 163, 164, 165, 166, 170, 174],
                "semantics": "JSON/date hook, normalized signature data and nulls, provider date values, call chunks without task_id"}},
    }
    fields = {key: "json" for key in inventory["document_flow"]["distinct_processing_root_keys"]
              + inventory["document_flow"]["extra_root_keys"]}
    fields.update({"shots": "array", "mlist_cnt": "integer", "f_mlist_cnt": "integer"})
    for key in ["tls", "alert", "file", "http", "ssh", "dns"]:
        fields["suri_" + key + "_cnt"] = "integer"
    known = [
        ("MappedTtp", "lib/cuckoo/common/mapTTPs.py", 47,
         {"signature": "text", "ttps": "array", "mbcs": "array"},
         {"ttps": "list<Text>", "mbcs": "list<Text>"}),
        ("FamilyDetection", "lib/cuckoo/common/utils.py", 642,
         {"family": "text", "details": "array"},
         {"details": "list<object<Text, Text>>"}),
        ("ProcessingStatistic", "lib/cuckoo/core/plugins.py", 324,
         {"name": "text", "time": "number"}, {}),
        ("ReportStatistics", "utils/process.py", 132,
         {"processing": "array", "signatures": "array", "reporting": "array"},
         {key: "list<ProcessingStatistic>" for key in ["processing", "signatures", "reporting"]}),
    ]
    for name, path, line, members, carriers in known:
        shape = document("CAPEv2", path, line, name, "analysis subtree",
                         members, "known producer projection; not an independent collection")
        for field in shape["fields"]:
            field["nullable"] = False
            field["optional"] = False
            if field["name"] in carriers:
                field["declared_carrier"] = carriers[field["name"]]
        inventory["models"].append(shape)
    model = document("CAPEv2", "lib/cuckoo/core/plugins.py", 367, "AnalysisReportRoot", "analysis",
        fields, "conditionally present persisted root keys; native open provider value interfaces for dynamic payloads")
    root_carriers = {"ttps": "list<MappedTtp>", "detections": "list<FamilyDetection>",
                     "statistics": "ReportStatistics", "feeds": "object<Text, Text>",
                     "qr_urls": "list<Text>", "ransom_exclude_files": "list<Text>"}
    for field in model["fields"]:
        if field["name"] in root_carriers:
            field["declared_carrier"] = root_carriers[field["name"]]
    model["storage"]["projection_contract"] = {
        "authority": "CapeAnalysis.analysis source; AnalysisDocument.payload is the original open BSON map",
        "binding": "CapeAnalysis.known_reports calls CapeDocuments.projectAnalysisRoot(report.payload)",
        "presence": "Each slot.present is true iff the exact wire key exists; present null has value=null and present=true",
        "absent": "Missing key gives present=false; slot.value is ignored and no missing key is inserted into raw payload",
        "typed_views": "projected is populated only when the retained raw value admits the known shape; otherwise null",
        "id_codec": "decodeAnalysis projects native _id as the source key without adding or deleting payload keys",
        "task_id": "reportTaskId is optional; missing or noninteger info.id returns null and is excluded by equality filter"}
    model["storage"]["key_notes"] = "Mongo driver adds _id; source may store partial info-only rows and prune optional payloads"
    model["constraints"].append({"id": "index:tenant_user", "kind": "index", "fields": ["info"],
        "semantics": {"keys": ["info.tenant_id", "info.visibility", "info.user_id"], "directions": [1, 1, 1],
                      "background": True, "name": "tenant_scope_idx",
                      "condition": "only when multitenancy is enabled"},
        "evidence": [{"repository": "CAPEv2", "path": "modules/reporting/mongodb.py", "line": 490}]})
    inventory["models"].append(model)
    inventory["migration_reconciliation"]["active_core_alembic"] = {
        "revisions": ["4e000e02a409", "2b3c4d5e6f7g", "3a1b_tenant_visibility",
                      "errors_task_id_cascade", "4a6c2b_machine_attributes"],
        "verified_current_correspondences": ["tasks_tags FK CASCADE", "samples.file_size BigInteger",
            "removed legacy parent/shrike/username fields", "tasks.tenant_id nullable/indexed",
            "tasks.visibility nonnull/private server default", "errors.task_id FK CASCADE",
            "machines/tasks.attributes nullable JSON with PostgreSQL JSONB variant"],
        "scope": "current five-file upgrade chain; Deprecated and downgrade operations remain distinct evidence"}


def main(app):
    folder = BASE / app
    inventory = json.loads((folder / "inventory.json").read_text())
    mesh(inventory) if app == "tacticalrmm" else cape(inventory)
    (folder / "inventory.json").write_text(json.dumps(inventory, indent=2) + "\n")


if __name__ == "__main__":
    import sys
    main(sys.argv[1])
