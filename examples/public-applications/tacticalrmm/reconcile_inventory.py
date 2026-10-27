"""Resolve source settings and reconcile shipped Django migration state, without imports."""
from __future__ import annotations

import ast
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import sys

PATH = Path(__file__).with_name("inventory_builder.py")
SPEC = importlib.util.spec_from_file_location("public_inventory_builder", PATH)
BUILDER = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BUILDER)


def latest_django_state(root):
    states = {}
    operations = []
    migrations = {}
    for file in sorted(root.rglob("*.py")):
        if "migrations" not in file.parts or any(p in file.parts for p in {"tests", "test_data"}):
            continue
        try:
            tree = ast.parse(file.read_text())
        except (SyntaxError, UnicodeError):
            continue
        migration = next((n for n in tree.body if isinstance(n, ast.ClassDef)
                          and n.name == "Migration"), None)
        if migration is None:
            continue
        dependencies = next((BUILDER.value(v) for n, v, _ in BUILDER.assigns(migration.body)
                             if n == "dependencies"), [])
        migrations[(file.parent.parent.name, file.stem)] = (file, tree, dependencies)
    ordered = []
    remaining = dict(migrations)
    while remaining:
        ready = [key for key, (_, _, dependencies) in remaining.items()
                 if not any(isinstance(dependency, list) and len(dependency) == 2
                            and tuple(dependency) in remaining for dependency in dependencies)]
        if not ready:
            raise ValueError("Shipped migration dependency graph contains an unresolved cycle")
        for key in sorted(ready):
            file, tree, dependencies = remaining.pop(key)
            ordered.append((file, tree))
    for file, tree in ordered:
        app = file.parent.parent.name
        for node in ast.walk(tree):
            if not isinstance(node, ast.Call):
                continue
            func = BUILDER.dotted(node.func)
            if not func.startswith("migrations."):
                continue
            kind = func.split(".")[-1]
            options = {k.arg: k.value for k in node.keywords if k.arg}
            def literal(key, default=None):
                return BUILDER.value(options[key]) if key in options else default
            name = str(literal("model_name", literal("name", ""))).lower()
            key = (app, name)
            where = {"path": str(file.relative_to(root)), "line": node.lineno}
            operations.append({"operation": kind, "model": key, "evidence": where})
            if kind == "CreateModel":
                fields = {}
                field_list = options.get("fields")
                if isinstance(field_list, (ast.List, ast.Tuple)):
                    for item in field_list.elts:
                        if isinstance(item, ast.Tuple) and len(item.elts) == 2:
                            fields[BUILDER.value(item.elts[0])] = {
                                "definition": BUILDER.value(item.elts[1]), "evidence": where}
                states[key] = fields
            elif kind in {"AddField", "AlterField"}:
                name = str(literal("model_name", "")).lower()
                key = (app, name)
                states.setdefault(key, {})[literal("name")] = {
                    "definition": BUILDER.value(options.get("field")), "evidence": where}
            elif kind == "RemoveField":
                states.setdefault((app, str(literal("model_name", "")).lower()), {}).pop(
                    literal("name"), None)
            elif kind == "RenameField":
                state = states.setdefault((app, str(literal("model_name", "")).lower()), {})
                old = state.pop(literal("old_name"), None)
                if old:
                    old["rename_evidence"] = where
                    state[literal("new_name")] = old
            elif kind == "DeleteModel":
                states.pop(key, None)
            elif kind == "RenameModel":
                old_key = (app, str(literal("old_name", "")).lower())
                if old_key in states:
                    states[(app, str(literal("new_name", "")).lower())] = states.pop(old_key)
    return states, operations


def main(app):
    folder = Path(__file__).resolve().parent.parent / app
    path = folder / "inventory.json"
    inventory = json.loads(path.read_text())
    repo = "tacticalrmm" if app == "tacticalrmm" else "CAPEv2"
    root = BUILDER.SCRATCH / repo
    states, operations = latest_django_state(root)
    differences = []
    option_differences = []
    checked_options = ["null", "unique", "primary_key", "max_length", "db_index"]
    def normalized_options(constructor, options):
        defaults = {"null": False, "unique": constructor == "OneToOneField", "primary_key": False,
                    "max_length": {"EmailField": 254, "URLField": 200, "SlugField": 50,
                                   "FileField": 100, "GenericIPAddressField": 39}.get(constructor),
                    "db_index": constructor in {"ForeignKey", "OneToOneField", "SlugField"}}
        return {key: options.get(key, default) for key, default in defaults.items()}
    for model in inventory["models"]:
        if app == "tacticalrmm" and model["repository"] == "django":
            if model["name"] == "User":
                model["storage"]["active"] = False
                model["storage"]["activation"] = "AUTH_USER_MODEL=accounts.User swaps auth.User"
            if model["name"] == "Site":
                model["storage"]["active"] = False
                model["storage"]["activation"] = "django.contrib.sites is not installed"
            if model["name"] == "LogEntry":
                model["storage"]["active"] = False
                model["storage"]["activation"] = "ADMIN_ENABLED optional; shipped default is false"
        if app == "tacticalrmm" and model["repository"] == "silk":
            model["storage"]["active"] = False
            model["storage"]["activation"] = "DEBUG and not DEMO; shipped DEBUG is false"
        if app == "tacticalrmm" and model["kind"] == "implicit_association":
            if model["repository"] == "django" and model["name"].startswith("User_"):
                model["storage"]["active"] = False
                model["storage"]["activation"] = "swapped auth.User; accounts.User owns joins"
            if model["repository"] == "allauth" and model["name"] == "SocialApp_sites":
                model["storage"]["active"] = False
                model["storage"]["activation"] = "SITES_ENABLED false without installed sites app"
        for field in model["fields"]:
            settings_values = {
                "app_settings.EMAIL_MAX_LENGTH": (254, "allauth", "allauth/account/app_settings.py"),
                "CONSTANTS.DIGEST_LENGTH": (128, "knox", "knox/settings.py"),
                "CONSTANTS.TOKEN_KEY_LENGTH": (8, "knox", "knox/settings.py"),
            }
            bound = field.get("options", {}).get("max_length")
            reference = bound.get("reference") if isinstance(bound, dict) else None
            if reference in settings_values:
                bound_value, owner, settings_path = settings_values[reference]
                field["options"]["max_length_source"] = bound
                field["options"]["max_length"] = bound_value
                for constraint in model["constraints"]:
                    if constraint["kind"] == "max_length" and constraint["fields"] == [field["name"]]:
                        constraint["source_expression"] = constraint["semantics"]
                        constraint["semantics"] = bound_value
            if field.get("implicit") and field["name"] == "id":
                config = root / Path(model["path"]).parent / "apps.py"
                if config.is_file() and 'default_auto_field = "django.db.models.BigAutoField"' in (
                        config.read_text()):
                    field["source_type"] = "BigAutoField"
                    field["evidence"].append({"repository": repo,
                                              "path": str(config.relative_to(root)),
                                              "line": next(i for i, line in enumerate(
                                                  config.read_text().splitlines(), 1)
                                                  if "default_auto_field" in line)})
            if app == "tacticalrmm" and model["repository"] == "allauth" and (
                    model["name"] == "SocialApp" and field["name"] == "sites"):
                field["activation"] = "SITES_ENABLED; false in shipped Tactical settings"
            for kind, semantics in ([] if not field.get("persisted", True) else [
                ("nullability", {"nullable": field.get("nullable"), "blank": field.get("blank")}),
                ("default", {"application": field.get("default"),
                             "server": field.get("server_default")}),
                ("generation", field.get("generation"))]):
                BUILDER.add_constraint(model, kind, [field["name"]], semantics, field["evidence"])
        if model["repository"] == repo and model["kind"] == "django":
            key = (Path(model["path"]).parent.name, model["name"].lower())
            state = states.get(key)
            if state is not None:
                model["migration_state"] = {"method": "topologically ordered shipped migration dependency graph",
                                             "fields": state}
                field_names = {f["name"] for f in model["fields"]}
                for field in model["fields"]:
                    migrated = state.get(field["name"], {}).get("definition")
                    if not isinstance(migrated, dict):
                        continue
                    source_options = normalized_options(field["source_type"], field["options"])
                    migration_options = normalized_options(migrated.get("call", "").split(".")[-1],
                                                           migrated.get("options", {}))
                    for option in checked_options:
                        if source_options[option] != migration_options[option]:
                            option_differences.append({"model": model["id"], "field": field["name"],
                                "option": option, "declaration": source_options[option],
                                "migration": migration_options[option],
                                "evidence": state[field["name"]]["evidence"]})
                if field_names != set(state):
                    differences.append({"model": model["id"],
                                        "model_only_fields": sorted(field_names - set(state)),
                                        "migration_only_fields": sorted(set(state) - field_names)})
    for source in inventory["source_repositories"]:
        if source["id"] == repo:
            source_root = root
        else:
            candidates = sorted(BUILDER.SCRATCH.glob({
                "django": "django-4.2.30" if app == "tacticalrmm" else "django-5.1.14",
                "allauth": "django-allauth-65.2.0" if app == "tacticalrmm"
                else "django-allauth-65.13.0", "drf": "django-rest-framework-3.15.2",
                "knox": "django-rest-knox-4.2.0", "silk": "django-silk-5.4.0",
                "extensions": "django-extensions-4.1" if app == "tacticalrmm"
                else "django-extensions-3.2.3"}.get(source["id"], "unavailable")))
            source_root = candidates[0] if candidates else None
        if source_root:
            for license_file in ["LICENSE", "LICENSE.md", "LICENSE.txt", "LICENSE.mit"]:
                candidate = source_root / license_file
                if candidate.is_file():
                    source["license_evidence"] = {
                        "path": license_file,
                        "sha256": hashlib.sha256(candidate.read_bytes()).hexdigest()}
                    break
    inventory["migration_reconciliation"] = {
        "operations": len(operations), "field_name_differences": differences,
        "storage_options_checked": checked_options, "storage_option_differences": option_differences,
        "limitation": "No migration execution; application defaults/validators retain their runtime "
                      "declaration locus; migration data callbacks and provider lowering are not executed"}
    path.write_text(json.dumps(inventory, indent=2) + "\n")
    print(app, "migration operations", len(operations), "field-set differences", len(differences))
    for difference in differences:
        print(difference)


if __name__ == "__main__":
    main(sys.argv[1])
