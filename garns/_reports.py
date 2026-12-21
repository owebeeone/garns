"""Format native reports without changing Python's process-wide digit limit."""
from decimal import Decimal
import json


def dump_report(value, *, indent=None):
    try:
        return json.dumps(value, indent=indent)
    except ValueError:
        # A large integer may exceed the interpreter's int-to-string limit.
        # Decimal construction from int is exact even at default precision.
        return _exact_json(value)


def _exact_json(value):
    if type(value) is int:
        return format(Decimal(value), "f")
    if isinstance(value, dict):
        return "{" + ",".join(json.dumps(key) + ":" + _exact_json(item)
                              for key, item in value.items()) + "}"
    if isinstance(value, list):
        return "[" + ",".join(map(_exact_json, value)) + "]"
    return json.dumps(value)


SCHEMA = "garns.frontend.v2"


def validate_report(report, mode):
    """Check the wire boundary before formatting, comparing or writing anything."""
    def require(ok, field):
        if not ok:
            raise RuntimeError(f"Expected {SCHEMA} {mode} report, invalid {field}. "
                               "Install matching GARNS and native extension versions.")

    def fields(row, **types):
        require(type(row) is dict, "object")
        for key, kind in types.items():
            require(type(row.get(key)) is kind, key)

    def rows(row, key, **types):
        fields(row, **{key: list})
        for item in row[key]:
            fields(item, **types)
        return row[key]

    def site(row):
        fields(row, file=str, line=int, column=int)

    def selection(row):
        fields(row, reference_id=str)

    fields(report, schema=str)
    require(report["schema"] == SCHEMA, "schema")
    require(mode in ("library", "analysis") and report.get("mode") == mode, "mode")
    require(not {"resolutions", "selection_trace", "candidate_rejections",
                 "representation_checks"}.intersection(report), "retired fields")
    fields(report, files=int, passed=bool, complete=bool, exit_code=int, relation_references=dict)
    for row in rows(report, "declarations", id=int, name=str, kind=str, applied=bool):
        site(row)
    rows(report, "external_bindings", kind=str, name=str)
    for relation in rows(report, "relation_checks", relation=dict, keys=list):
        selection(relation["relation"])
        if mode == "library":
            selection(relation.get("row_type"))
        else:
            for contract in rows(relation, "data_contracts", fields=list):
                if "row_type" in contract:
                    selection(contract["row_type"])
                for field in rows(contract, "fields", name=str, value_type=dict):
                    selection(field.get("selection"))
    for item in rows(report, "diagnostics", code=str, message=str):
        if "file" in item:
            site(item)
        if "related" in item:
            for note in rows(item, "related", declaration=str):
                site(note)
    for item in rows(report, "dependent_obligations", reason=str, expression=list,
                     role=str, declaration=int, parameters=list):
        site(item)
        require("parameter" in item and "member" in item and
                all(type(word) is str for word in item["expression"]), "obligation")
    for app in rows(report, "template_applications", owner=int, role=str, result=dict):
        site(app)
        selection(app["result"])
        for key in ("family", "selected"):
            fields(app.get(key), id=int, name=str, kind=str)
            site(app[key])
        for key in ("bindings", "primary_bindings"):
            for binding in rows(app, key, formal=int, name=str, value=dict, selection=dict):
                selection(binding["selection"])
    for read in rows(report, "read_dependencies", read=dict, fully_instantiated=bool):
        selection(read["read"])
        for key in ("direct_dependencies", "asserted_dependencies", "dependency_closure"):
            rows(read, key, reference_id=str)
        require(not read["fully_instantiated"] or bool(read["direct_dependencies"]
                                                     and read["dependency_closure"]), "read")
    complete = report["passed"] and not report["dependent_obligations"]
    require(report["complete"] == complete and report["passed"] == (not report["diagnostics"]),
            "completion")
    if mode == "library":
        fields(report.get("coverage"), mode=str, declarations=int, pending=int)
        require(report["coverage"] == dict(mode="library", declarations=len(report["declarations"]),
                                           pending=len(report["dependent_obligations"])), "coverage")
        exits = {1} if not report["passed"] else {0} if complete else {0, 3}
    else:
        fields(report, entry_file=str, input_files=list, coverage_complete=bool, coverage_status=str)
        require(len(report["input_files"]) == report["files"] and
                all(type(f) is str for f in report["input_files"]), "input_files")
        for target in rows(report, "analysis_targets", name=str, kind=str, worlds=list):
            if complete or "selection" in target:
                selection(target.get("selection"))
                rows(target, "components", reference_id=str)
                rows(target, "worlds", reference_id=str)
                for config in rows(target, "configuration", role=str):
                    selection(config.get("owner"))
                    selection(config.get("selection"))
        if complete:
            require(bool(report["analysis_targets"]), "analysis_targets")
        for relationship in rows(report, "relationships", field=dict, target=dict, properties=dict):
            selection(relationship["field"])
            selection(relationship["target"])
        rows(report, "naming_attachments", role=str, module=str, owner_path=list, arguments=list, origin=dict)
        rows(report, "renamer_proposals", destination=str, text=str, writable=bool)
        for entry in rows(report, "reference_inventory", targets=list, accessed=bool, accessed_targets=list):
            selection(entry.get("selection"))
        for edge in rows(report, "reference_edges", origin=dict, target=dict, location=dict):
            site(edge["location"])
            selection(edge["origin"])
            selection(edge["target"])
        blocked = report["coverage_status"] == "blocked_by_incomplete_analysis"
        require(blocked or report["coverage_status"] == "checked", "coverage_status")
        # A post-analysis file error preserves an already checked coverage result.
        checked = complete or (not report["dependent_obligations"] and
                               [d["code"] for d in report["diagnostics"]] == ["E_RENAMER_OUTPUT"])
        require(blocked == (not checked), "coverage_status")
        if blocked:
            require(not complete and not report["coverage_complete"] and not report.get("reference_groups"),
                    "blocked coverage")
        for group in rows(report, "reference_groups", diagnostic=dict, occurrences=list):
            for occurrence in rows(group, "occurrences", targets=list):
                selection(occurrence.get("selection"))
            d = group["diagnostic"]
            fields(d, code=str, message=str, severity=str, related=list, location=dict)
            site(d["location"])
            for note in rows(d, "related", location=dict, message=str):
                site(note["location"])
            require(d["severity"] in ("error", "warning"), "severity")
        require(report["coverage_complete"] == (checked and all(
            group["diagnostic"]["severity"] != "error" for group in report["reference_groups"])),
            "coverage_complete")
        exits = {1} if not report["passed"] else {3} if not complete else (
            {0} if report["coverage_complete"] else {1})
    require(report["exit_code"] in exits, "exit_code")
    table = report["relation_references"]
    for key, row in table.items():
        fields(row, reference_id=str, declaration=str, instance=list, arguments=list,
               bindings=dict, surface=bool, provenance=list, kind=str, name=str)
        require(key == row["reference_id"] and "role_owner" in row, "reference_id")
        for ref in [*row["arguments"], *row["bindings"].values()]:
            require(type(ref) is str and ref in table, "reference link")
        owner = row["role_owner"]
        require(owner is None or type(owner) is str and owner in table, "role_owner")
    stack = [report]
    while stack:
        item = stack.pop()
        if type(item) is list:
            stack.extend(item)
        elif type(item) is dict and item is not table:
            if "reference_id" in item:
                ref = item["reference_id"]
                require(type(ref) is str and ref in table and
                        all(k in item and item[k] == v for k, v in table[ref].items()), "reference_id")
            stack.extend(item.values())
    return report
