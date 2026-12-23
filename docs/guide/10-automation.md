[Guide](README.md) / Both paths / 10 of 10

# Read results from a program

A build job needs to know whether a configuration is ready. An application needs its particular settings. Start with a strict check for ordinary configurations. For selected values, including [variadic options](09-options.md), use the graph API.

## Give a script or language model a precise error

After [basic setup](01-first.md), run this from the repository root. It sends the report and diagnostics to two separate files in the current directory. Choose unused filenames because redirection replaces existing contents.

```sh
python -m garns check examples/guide/first.garns --require-complete --json --diagnostic-format jsonl > report.json 2> issues.jsonl
```

On success, `report.json` contains a `garns.frontend.v2` object and `issues.jsonl` is empty. Repeat the [line 2 typo](01-first.md). Now the command exits with `1`. The diagnostic includes `code` equal to `E_NAME`, `location.line` equal to `2` and `location.column` equal to `31`.

For automation, skip the temporary files. Run this Python example from the repository root, once with the typo and once after repairing it.

```python
import json
import subprocess
import sys

run = subprocess.run(
    [sys.executable, "-m", "garns", "check", "examples/guide/first.garns",
     "--require-complete", "--json", "--diagnostic-format", "jsonl"],
    capture_output=True, text=True, timeout=60,
)
for line in run.stderr.splitlines():
    issue = json.loads(line)
    at = issue.get("location") or {}
    print(issue["code"], at.get("file"), at.get("line"), at.get("column"))
if run.returncode:
    raise SystemExit(run.returncode)
report = json.loads(run.stdout)
print(report["passed"], report["complete"])
```

A repaired file prints `True True`. Use the exit status first. Input failures can leave no report to parse. A diagnostic may lack a location or column. Preserve `related` locations and `candidates` when handing the issue to a person or an LLM. Use the code and position to locate a repair, then rerun the same check.

For a [world](08-worlds.md), use `analyze` with both output flags and omit `--require-complete`. Inspect `coverage_complete` as well as `complete`. A valid collection declaration can still have no reads or writes.

## Read just the worker setting

Complete the [native setup](native.md). Run this Python example from the same directory.

```python
from pathlib import Path
from garns.resolved_graph import resolve_sources

fleet = Path("examples/guide/fleet")
files = {name: (fleet / name).read_text(encoding="utf-8")
         for name in ("main.garns", "roles.garns")}
graph = resolve_sources(files, [("main.garns", ("View", "WorkerSlots"))])
root, = graph.roots()
if root.state != "complete":
    for issue in root.diagnostics:
        print(issue["code"], dict(issue["origin"]))
    raise SystemExit(1)
print(root.declaration.constant_value.value)
```

Expect `4`. The keys in `files` are the filenames the resolver sees. Supply imports explicitly. A **root** is one requested result, identified here by the entry file and a tuple of names. Start from a plain module such as `View`. To inspect an instance, expose the setting through an alias in that module as in [chapter 2](02-settings.md). The selected alias is a scalar, so its declaration has a constant value. Other kinds of declaration can have different data. Change `WorkerSlots` to `FirstHost` to read `web-a.example`.

## Handle a partial result

The [example reader](../../examples/guide/read_settings.py) requests several roots at once. Its small JSON format belongs to the example. The graph itself returns Python objects.

```sh
python examples/guide/read_settings.py options
```

Try changing `pack_element[0, Names...]` to `pack_element[2, Names...]` in [options.garns](../../examples/guide/database/options.garns). The reader exits with `1`. Its overall `state` is `failed`. In `issues`, `FirstName` has code `E_PACK_INDEX` and an `origin` at line 31, column 38. In `values`, `ChoiceCount` is still `2` and the table settings remain available. Undo the change and rerun for a complete result.

Check each root before reading its declaration. Keep successful siblings for diagnosis. Withhold a configuration from its consumer if a required setting failed. The reader returns `2` for setup or input exceptions, including a missing extension.

## Repeat the exercises

The first command checks the core exercises. The second also tests the graph examples. The checks work in temporary copies so they can make and undo mistakes. Start from unmodified example files.

```sh
python tools/check_guide.py
python tools/check_guide.py --native
```

[Return to the guide](README.md) · [Commands and syntax](reference.md) · [Troubleshooting](errors.md)
