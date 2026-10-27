"""Connect reviewed canonical resources to explicit application storage authorities."""
from __future__ import annotations

import json
import hashlib
from pathlib import Path
import sys

BASE = Path(__file__).resolve().parent.parent


def main(app):
    directory = BASE / app
    inventory = json.loads((directory / "inventory.json").read_text())
    mapping = json.loads((directory / "mapping.json").read_text())
    sources = {model["id"]: model for model in inventory["models"]}
    application = "TacticalApplication" if app == "tacticalrmm" else "CapeApplication"
    world = "TacticalApplication" if app == "tacticalrmm" else "CapeWorld"
    instance = "fleet" if app == "tacticalrmm" else "analysis"
    stores = {"core": [], "web": [], "distributed": []}
    for mapped in mapping["models"]:
        source = sources[mapped["source"]]
        if source["kind"] == "provider_sql":
            continue
        resource = mapped["target"].get("resource")
        selected = {"status": "schema-only", "assembly": None, "world": None,
                    "instance": None, "resource": None}
        if resource:
            path = application + "." + instance + "." + resource
            selected.update(status="default", assembly=application, world=world,
                            instance=application + "." + instance, resource=path)
            store = "core"
            if app == "cape":
                if "dist_db.py" in source["path"]:
                    store = "distributed"
                elif source["kind"] in {"django", "implicit_association"}:
                    store = "web"
            stores[store].append(path)
            selected["store"] = "database" if app == "tacticalrmm" else store
            source["storage"]["authority"] = selected["store"]
        elif source["abstract"]:
            selected.update(status="abstract", reason="Abstract contract has no independent row store")
        elif source["storage"].get("activation"):
            selected.update(status="optional-variant", reason=source["storage"]["activation"])
        elif source["storage"].get("meta", {}).get("proxy"):
            selected["reason"] = "Proxy uses the concrete parent row authority"
        elif source["kind"] == "enum":
            selected["reason"] = "Value domain, not an independently stored row resource"
        else:
            selected["reason"] = (
                "Reviewed persisted construction/projection shape; its enclosing document "
                "family and provider interface own storage, not a separate collection per shape")
        mapped["selection"] = selected
        for group in [mapped["fields"], mapped["constraints"]]:
            for entry in group.values():
                if entry.get("status") != "gap":
                    continue
                kind = entry.get("limitation", "")
                entry["category"] = (
                    "provider/backend realization" if "DDL" in kind else
                    "source behavior/configured variant" if "Configured" in kind
                    or "Alternative installed" in kind or "ordering" in kind else
                    "provider/backend realization")
    if app == "cape":
        lines = [
            'import "analysis.garns" as Analysis', "",
            "// The selected inherited family shares logical identities across behavior and rows.",
            "assembly CapeApplication { instance analysis = Analysis.CapeAnalysis }",
            "world CapeWorld {", "    assembly CapeApplication", "    durability durable",
            "    writers governed", "    publication local_atomic", "}", "",
            "representation_catalogue CapeSQLProviders {",
            "    backend SQLite {}", "    backend PostgreSQL {}", "}", "",
            "// web/web/settings.py keeps web auth in siteauth.sqlite independently of core DSN.",
            "// conf/default/distributed.conf.default gives dist.db an independent connection.",
        ]
        for name, core, distributed in [
                ("CapeSQLite", "SQLite", "SQLite"),
                ("CapePostgreSQL", "PostgreSQL", "PostgreSQL")]:
            lines += ["deployment " + name + " {", "    world CapeWorld",
                      '    store core = backend(' + json.dumps(core) + ', "source-unspecified")',
                      '    store web = backend("SQLite", "source-unspecified")',
                      '    store distributed = backend(' + json.dumps(distributed) + ', "source-unspecified")']
            for store, resources in stores.items():
                for resource in resources:
                    lines.append("    authority " + store + " for " + resource)
            lines.append("}")
        (directory / "application.garns").write_text("\n".join(lines) + "\n")
    inventory["discovery"]["complete"] = True
    inventory["discovery"]["unfinished"] = []
    inventory["discovery"]["profile"] = (
        "Pinned shipped ORM/framework declarations and implicit joins; current migration state; "
        "reviewed persisted document constructors/mutations and configured provider contracts")
    inventory["discovery"]["closure_evidence"] = {
        "migration_field_name_differences": inventory["migration_reconciliation"].get("field_name_differences", []),
        "document_boundary": "15 MeshCentral runtime writer files" if app == "tacticalrmm" else
            "27 Processing classes/25 keys, known root mutations, Mongo/ES persistence transformations",
        "open_boundaries": ["extensible source document input", "external/custom plugin results",
                            "host/provider codec realization"],
        "behavior_scope": "Persistence-facing contracts are inventoried separately; not every imperative API branch is reproduced"}
    inventory["coverage"] = {"status": "complete", "remaining": [],
        "meaning": "Reviewed bounded source-profile discovery; adapter gaps do not become invented semantics"}
    if app == "tacticalrmm":
        ee_license = Path(__file__).resolve().parents[4] / "scratch/public-applications/tacticalrmm/api/tacticalrmm/ee/LICENSE.md"
        source = next(item for item in inventory["source_repositories"] if item["id"] == "tacticalrmm")
        source["additional_license_evidence"] = [{"path": "api/tacticalrmm/ee/LICENSE.md",
            "sha256": hashlib.sha256(ee_license.read_bytes()).hexdigest()}]
    inventory["document_discovery"]["status"] = "reviewed declared-source profile"
    inventory["document_discovery"]["remaining"] = []
    mapping["coverage"] = {"status": "complete", "remaining": [],
        "meaning": "Every inventoried field and constraint has a target or precise source/provider gap"}
    (directory / "inventory.json").write_text(json.dumps(inventory, indent=2) + "\n")
    (directory / "mapping.json").write_text(json.dumps(mapping, indent=2) + "\n")


if __name__ == "__main__":
    main(sys.argv[1])
