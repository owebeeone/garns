[Guide](README.md) / Reference

# Choose a tool and look up syntax

The [installation](01-first.md) covers both the command line and the [native graph reader](native.md).

## Commands and results

| Task | Example from the repository root | What you get |
|---|---|---|
| Preview formatting | `python -m garns fmt examples/guide/first.garns` | Formatted source on stdout. The file stays unchanged. See [formatter modes and operator changes](../formatter.md). |
| Parse one file | `python -m garns parse examples/guide/first.garns --dump-tree` | A syntax tree on stdout. A misspelled identifier can parse. |
| Check names and argument types | `python -m garns check examples/guide/fleet/main.garns --require-complete --json` | A frontend report covering the file and its imports. |
| Check an application | `python -m garns analyze examples/guide/database/main.garns --json` | Selected worlds, bindings, diagnostics and coverage for the default targets. |
| Resolve selected names | `python examples/guide/read_settings.py wifi` | The [reader](10-automation.md) calls `resolve_sources` with source text and roots. It prints values and per-setting issues. |

For `fmt --check` and `fmt --diff`, status 1 means formatting would change. Preview before using `--write`, especially for files containing `++`.

For CLI diagnostics add `--diagnostic-format jsonl`. Read one JSON object per line from stderr. `--json` gives `check` and `analyze` a separate report on stdout. For `parse` use `--dump-tree` instead.

| Status | `parse` | `check` | `analyze` |
|---|---|---|---|
| 0 | Valid syntax | Passed. Require `--require-complete` to reject outstanding obligations. | Completed without coverage errors |
| 1 | Invalid syntax | Semantic errors | Analysis or coverage errors |
| 2 | Input, worker or budget failure | Input or parser failure | Input or internal failure |
| 3 | — | Strict check has pending obligations | Pending obligations |

For a graph request, check `graph.state` and each `root.state`. `complete` means the selected result is available. A `failed` request may have successful siblings. Setup and unsupported requests can raise exceptions before a graph is returned.

## Which features work where?

| Example | `parse` | `check` | `analyze` | Native graph reader |
|---|---|---|---|---|
| [Ordinary template defaults](03-startup.md) | Syntax | Checks arguments | Needs an application target | Selects values |
| [Imports and components](04-fleet.md) | Syntax of named file | Follows imports | Needs an application target | Supply both files |
| [Database application](08-worlds.md) | Syntax | Checks declarations | Checks world selection and coverage | Use `analyze` for this exercise |
| [Variadic options](09-options.md) | Syntax | Strict checking reports pending template obligations | Needs an application target | Selects scalar results, including pack length and element |

The checker and graph reader share the native extension. A successful graph selection establishes the requested result only.

## Declaration index and glossary

| Form | Meaning | First use |
|---|---|---|
| `module Client[value Retries: Integer]` | A reusable definition. Brackets declare parameters here. A parameterized definition is a template. | [1](01-first.md) |
| `create Client[3] as Production` | Supply an argument and give the resulting instance a name. | [1](01-first.md) |
| `public alias LiveRetries = Production.RetryLimit` | Expose a name for a selected member. An alias alone allocates no new instance. | [2](02-settings.md) |
| `value TimeoutMs: Integer = 1500` | Use a default if that argument is omitted. | [3](03-startup.md) |
| `export module Worker`, `import "roles.garns" as Roles select {Worker}` | Export across a file boundary and select a name into the importing scope. | [4](04-fleet.md) |
| `public component Profile` | Accept an existing component and let callers follow the parameter by name. | [5](05-wifi.md) |
| `record Book`, `title: Text`, `subtitle: optional Text` | Describe a value and its required and optional fields. | [6](06-schema.md) |
| `resource Books of Book`, `identity(id) supplied` | Name a collection and its caller-provided identity. | [6](06-schema.md) |
| `keyless resource Tags of Tag {}` | Declare a collection where duplicate links are allowed and a single link has no identity. | [8](08-worlds.md) |
| `enum Condition { New, Worn }`, `identity[Books]` | Declare a choice of names or refer to an identity in a particular collection. | [7](07-reads.md) |
| `source Incoming of Book`, `key(id)`, `query byTitle(wanted: Text)` | Describe external input, its key and a parameterized read. | [7](07-reads.md) |
| `world Library`, `build mainBuild`, `deployment mainDeployment` | Assemble components and declare which world each consumer selects. | [8](08-worlds.md) |
| `...Options`, `Tail...`, `specialize`, `requires` | Collect arguments, expand a pack, match a case and restrict when it applies. | [9](09-options.md) |
| `pack_length[Names...]`, `pack_element[0, Names...]` | Count arguments and select by zero-based index. | [9](09-options.md) |

**Names and scope.** A parameter is in scope inside its definition. Use `public` for members callers should be able to select. Use `export` at a file boundary. With an import alias and an exported definition you can use a qualified name such as `Roles.Worker`. Use forward slashes in import strings on every platform. If inherited branches supply the same name, [qualify the intended one](errors.md).

**Values.** `Integer` accepts integer values such as `3`. `Text` accepts strings such as `"3"`. `Boolean` uses `true` and `false`. A type alone cannot establish the unit of a number, whether a host is reachable or whether a row exists.

**Obligation.** A check waiting for a concrete argument. **Root.** A result you ask the graph to resolve. **Coverage.** Whether the selected application uses the declarations tracked by analysis. See [automation](10-automation.md) to inspect each.

[Fix an error →](errors.md)
