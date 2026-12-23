"""Read named scalar settings from a guide example using the native graph API."""
import argparse
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
from garns.resolved_graph import NativeGraphUnavailable, resolve_sources

# Each entry names the root file, any imports and the public aliases to read.
EXAMPLES = {
    "clients": ("clients.garns", [], ["LocalRetries", "LiveRetries"]),
    "startup": ("startup.garns", [], [
        "LocalRetries", "LocalTimeout", "LocalLog", "LiveRetries", "LiveTimeout", "LiveLog",
    ]),
    "fleet": ("fleet/main.garns", ["roles.garns"], [
        "FirstHost", "FirstPort", "SecondHost", "SecondPort", "WorkerSlots",
    ]),
    "wifi": ("wifi.garns", [], [
        "LobbyName", "LobbyRoom", "StudyName", "StudyRoom", "CafeName", "CafeRoom",
    ]),
    "options": ("database/options.garns", [], [
        "DefaultSchema", "SinglePrefix", "BookSchema", "BookPrefix", "Reordered",
        "ChoiceCount", "FirstName",
    ]),
}


def read_settings(example, directory=HERE):
    filename, imports, fields = EXAMPLES[example]
    entry = directory / filename
    files = {name: (entry.parent / name).read_text(encoding="utf-8")
             for name in [entry.name, *imports]}
    roots = [(entry.name, ("View", field)) for field in fields]
    graph = resolve_sources(files, roots)
    values, issues = {}, []
    for field, root in zip(fields, graph.roots(), strict=True):
        if root.state != "complete":
            for diagnostic in root.diagnostics:
                issues.append({"setting": field, "code": diagnostic["code"],
                               "origin": dict(diagnostic["origin"])})
            if not root.diagnostics:
                issues.append({"setting": field, "state": root.state})
            continue
        constant = root.declaration.constant_value
        if constant is None:
            raise ValueError(f"Expected a scalar setting for View.{field}")
        values[field] = constant.value
    return {"state": graph.state, "values": values, "issues": issues}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("example", choices=EXAMPLES)
    try:
        result = read_settings(parser.parse_args().example)
    except (NativeGraphUnavailable, OSError, ValueError) as exc:
        print(exc, file=sys.stderr)
        return 2
    print(json.dumps(result, indent=2))
    return 0 if result["state"] == "complete" and not result["issues"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
