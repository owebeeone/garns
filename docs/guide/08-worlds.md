[Guide](README.md) / B · Database configuration / 8 of 10

# Share a catalogue between two desks

The north and south desks must use the same books. How can you tell whether someone accidentally gave each desk its own catalogue?

Open [database/main.garns](../../examples/guide/database/main.garns) after [chapter 7](07-reads.md). This independent example keeps just the books and the `allBooks` read so you can focus on ownership.

```garns
module Desk[public component Stock] {}

world Library {
    public create Catalogue as SharedBooks
    public create Desk[SharedBooks] as North
    public create Desk[SharedBooks] as South
}

create Library as Branch
```

A **world** groups the components of an application. `Branch` is one instance of the `Library` world. It creates one catalogue and passes it to both desks as the component argument `Stock`. In the rest of the file, the build `mainBuild` and the deployment `mainDeployment` each select `world Branch`.

```text
mainBuild ────────┐           ┌─ North.Stock ─┐
                  ├─ Branch ──┤               ├─ SharedBooks
mainDeployment ───┘           └─ South.Stock ─┘
```

## Verify both kinds of sharing

```sh
python -m garns check examples/guide/database/main.garns --require-complete
python -m garns analyze examples/guide/database/main.garns
python -m garns analyze examples/guide/database/main.garns --json
```

Expect two targets, zero errors, complete analysis and complete coverage. Look for two pairs of matching values in the JSON.

1. In `analysis_targets`, compare the first `worlds` entry’s `instance` for each target. Both select the same branch.
2. In `template_applications`, find the two `bindings` with `name` equal to `Stock`. Their `selection.instance` arrays match. Both desks receive the same catalogue.

Compare whole arrays **within a report**. Paths and source offsets can change when you edit a file. The `selection.declaration` alone names the definition, which both catalogues could share even if their instances differ.

**Separate the desks.** Replace the line creating `South` with these two lines inside the world.

```text
    public create Catalogue as OtherBooks
    public create Desk[OtherBooks] as South
```

Run the JSON command again. The two targets still share a branch, but the two stock instances differ. Restore the original line. Both designs pass analysis. Only the first matches the library’s intention.

## Three useful checks

- **Inheritance.** Replace the empty body of `Desk` with `{ public shared inherit Stock }`. This exposes inherited members through the desk while reusing the supplied component. Run analysis again, then undo. Use a parameter alone when callers can follow `North.Stock` directly.
- **Coverage.** Remove the `allBooks` line. `check` still succeeds, but `analyze` reports `E_REFERENCE_RELATION` because nothing reads or writes `Books`. Restore the query.
- **Entry point.** Try `python -m garns analyze examples/guide/database/books.garns`. The standalone schema has neither default target, so expect `E_ANALYZE_NO_TARGET`. Use `check` for that file.

Analysis follows the selected application. It does not generate code, run a migration or deploy anything.

## Check a collection without a row identity

In [tags.garns](../../examples/guide/database/tags.garns), a book has an ID. Each tag points to a book, but the same label can appear twice for one book. The query only asks whether **at least one** tag exists.

```garns
    record Tag { book: identity[Books] label: Text }
    keyless resource Tags of Tag {}

    query tagged() {
        from Books as b
        where exists Tags t where t.book == b
    }
```

Run `python -m garns analyze examples/guide/database/tags.garns`. Expect one target and complete coverage. Remove only `keyless` and repeat. Analysis reports `E_TYPE` because an ordinary resource needs one identity. Restore `keyless` to preserve duplicate links.

You can insert a row without identifying an existing one. An update or delete requires a Boolean filter. Every matching row is in scope, including duplicates. An explicit `true` selects all rows.

## Read the selected application from Python

Run this from the repository root with the guide environment active.

```python
from pathlib import Path
from garns.resolved_graph import from_graph_json, resolve_garns

graph = resolve_garns(Path("examples/guide/database/main.garns"))
saved = graph.to_json()
restored = from_graph_json(saved)
print(restored.state, [world.name for world in restored.worlds()])
```

Expect `complete ['Library']`. The importer checks the saved references, including the providers used by nested queries. Use [the settings reader](10-automation.md) when you only need a few library values.

[Next · Extend a configuration library →](09-options.md) · [Automate analysis](10-automation.md)
