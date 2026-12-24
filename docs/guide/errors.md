[Guide](README.md) / Troubleshooting

# Find the first actionable error

Read the code and the first location. Follow related locations to see which declaration was being checked. After a repair, rerun the same command. Line and column numbers below use the supplied files with no earlier edits.

## Setup and inputs

| Symptom | Action |
|---|---|
| `No module named garns` | Activate the environment used in [chapter 1](01-first.md), then run `python -m garns --help`. If it still fails, install the wheel in that environment. |
| `E_INPUT` or `E_NO_INPUT` | Check the working directory and filename. Run `python -m garns check examples/guide/first.garns --require-complete` from the GARNS repository root. |
| `E_IMPORT_LOAD` at line 1 of [fleet/main.garns](../../examples/guide/fleet/main.garns) | If the import says `"missing.garns"`, restore `"roles.garns"` alongside the entry file. Run `python -m garns check examples/guide/fleet/main.garns --require-complete`. |
| `E_IMPORT_PATH` | Use forward slashes inside GARNS import strings, including on Windows. |
| Missing or incompatible native graph bindings | [Build and install the wheel](native.md) in the same environment. Verify with `python examples/guide/read_settings.py clients`. |

## Names and arguments

Use `python -m garns check examples/guide/first.garns --require-complete` for the first two rows. For the third, change the filename to `examples/guide/clients.garns`.

| Code and location | Failing edit | Repair |
|---|---|---|
| `E_NAME` at 2:31 | `RetryLimit = Retris` | Use the declared spelling `RetryLimit = Retries`. |
| `E_ARITY` at 4:14 | `Client[3, 4]` | The first definition has one parameter. Use `Client[3]`. |
| `E_CONSTANT_OPERAND_TYPE` at 6:15 | `Client["3"]` | Remove the quotes to pass an integer. |

For the next three examples, save each independently as `example.garns` in a scratch directory. Use `python -m garns check PATH --require-complete` from the repository root, replacing `PATH` with the file’s path.

**`E_AMBIGUOUS`** at line 3, column 22. Both inherited definitions provide `Id`. Qualify the name to select the intended definition.

```text
module A { public type Id = Integer }
module B { public type Id = Text }
module C inherits A, B { public type Key = Id }
```

Choose `Key = A.Id` for the integer or `Key = B.Id` for text. Rerun the check.

**`E_ALIAS_CYCLE`** at line 1, column 21. In `module A { type X = X }` the name eventually leads back to itself. Give the chain a destination such as `module A { type X = Integer }`. Increasing a depth limit cannot resolve a cycle.

**`E_INCOMPLETE`** at line 1, column 53. In `module Show[component Input] { public alias Label = Input.Name }` the checker needs the actual component to check `Name`. The report can have `passed` true and `complete` false. For a library, inspect `dependent_obligations`. For a concrete configuration, supply the missing information. For instance, replace the file with `module Show { public alias Label = "Lobby" }` and rerun to see the obligation disappear.

## Application analysis

- `E_ANALYZE_NO_TARGET` at the start of [books.garns](../../examples/guide/database/books.garns) means there is no `mainBuild` or `mainDeployment`. Use `check` for a standalone schema. Run `python -m garns analyze examples/guide/database/main.garns` for the assembled application.
- `E_REFERENCE_RELATION` at the `Books` resource on line 3 of [main.garns](../../examples/guide/database/main.garns) after removing `allBooks` means no selected operation accesses that collection. Restore the query in [chapter 8](08-worlds.md) and rerun analysis. A relationship alone does not establish access.

## Packs, graph results and limits

Use [options.garns](../../examples/guide/database/options.garns) and rerun `python examples/guide/read_settings.py options` after each repair.

| Symptom | What to change |
|---|---|
| Strict checking reports `E_INCOMPLETE` on the options library | Open templates have pending obligations. Use the [graph reader](09-options.md) to inspect the concrete selections. |
| `E_NO_SPECIALIZATION` at 39:31 | Check the arguments of `Books`. Two `Schema` arguments or an unrecognized option leave no eligible match. Restore `Table[Schema["reading"], Prefix["lib_"]]`. |
| `E_PACK_INDEX` at 31:38 | With two names, index `2` is out of range. Restore `pack_element[0, Names...]`. |
| `E_GRAPH_UNSUPPORTED` when selecting `View.Books` | Publishing the whole module with requirements is unsupported here. Select `View.BookSchema` and `View.BookPrefix` individually as the reader does. |
| `E_ALIAS_LIMIT` with a very low depth limit | Requesting `View.BookSchema` with `max_depth=1` can exhaust the budget at line 6. Remove that override to use the default of 128. For deeper inputs, check that recursive requests shrink and reach a base case before increasing the limit. |

`E_PARSE_LIMIT` occurs earlier, while constructing the syntax tree. Reduce deeply nested syntax and rerun `python -m garns parse PATH`. The graph depth setting applies only after parsing.

[How to capture diagnostics](10-automation.md) · [Command reference](reference.md)
