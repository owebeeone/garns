[Guide](README.md) / B · Database configuration / 9 of 10

# Extend a configuration library with variadic templates

A database adapter needs two settings for a table, a schema name and a prefix. Most tables use the defaults. Some override just one option. Asking every caller to remember two positions makes that common case awkward.

Use the [native setup](native.md) and open [options.garns](../../examples/guide/database/options.garns). This standalone library defines its own options. It does not need a running database. **Use the graph reader for this lesson.** Strict library checking reports pending obligations on open templates. The reader resolves the selected examples with concrete arguments.

```sh
python -m garns parse examples/guide/database/options.garns
python examples/guide/read_settings.py options
```

The first command verifies syntax. The second asks for seven results. Expect `complete` and an empty `issues` list. Start at the bottom of the file, where a caller uses the library.

| Request | Result to look for | Value |
|---|---|---|
| `Table[]` | `DefaultSchema` | `public` |
| `Table[Prefix["lib_"]]` | `SinglePrefix` | `lib_` |
| `Table[Schema["reading"], Prefix["lib_"]]` | `BookSchema` and `BookPrefix` | `reading` and `lib_` |
| `Table[Prefix["lib_"], Schema["reading"]]` | `Reordered` | `reading` |

A consumer could combine those settings with the base name `books` to form `reading.lib_books`. That naming convention belongs to the consumer.

## How the library reads the options

```garns
module Schema[value S: Text] {}
module Prefix[value P: Text] {}

module Table[...Options];

specialize module Table[] {
    public alias Namespace = "public"
    public alias Stem = ""
    public alias HasSchema = false
    public alias HasPrefix = false
}
```

`Schema` and `Prefix` give different meanings to text. `...Options` collects any number of arguments into a **pack**. A **specialization** describes how to handle a particular pattern. The empty case sets the defaults and stops the recursion.

```garns
specialize[value S: Text, ...Tail] module Table[Schema[S], Tail...]
requires not evaluate(Table[Tail...].HasSchema) {
    public alias Namespace = S
    public alias Stem = Table[Tail...].Stem
    public alias HasSchema = true
    public alias HasPrefix = Table[Tail...].HasPrefix
}
```

Trace the combined request from the table above.

1. The first option matches `Schema[S]`. It binds `S` to `"reading"`. The remaining pack contains `Prefix["lib_"]`.
2. `Tail...` expands those remaining arguments into another `Table` request. The prefix specialization finds its own defaults by asking for `Table[]`.
3. The prefix result has `Stem` equal to `"lib_"` and `HasSchema` equal to `false`. The outer rule accepts the schema, keeps the stem and sets `HasSchema` to `true`.

**Try adding an option.** Change only `Table[].Namespace` in `View` to `Table[Schema["archive"]].Namespace`. The result labelled `DefaultSchema` now reads `archive`. Undo the edit.

**Try a conflict.** On the `Books` line only, replace `Prefix["lib_"]` with `Schema["other"]`. The tail already has a schema. The requirement rules out the outer match and no other specialization fits. The reader reports `E_NO_SPECIALIZATION` for `BookSchema` and `BookPrefix`. The other five selections still work. Replacing the entire argument list with `Choices["x"]` also fails because the library defines no rule for that option. Restore the original pair.

## Three details worth knowing

- **Kinds of argument.** `value S: Text` accepts a value such as `"reading"`. `type Id` would accept a type such as `Integer`. `module M` accepts a module. The separate `component Stock` in [chapter 8](08-worlds.md) passes an existing instance.
- **Pack access.** `Choices` uses `pack_length[Names...]` to count two names and `pack_element[0, Names...]` to select `reading`. Indexing starts at zero. Change the index to `2` to get `E_PACK_INDEX` for `FirstName` alone. Restore `0`.
- **Requirements.** A concept names a reusable test. In the [member-based library](../../dev-docs/examples/target-metadata/TargetMembers.garns), `concept HasSchema[module M] = supports(M.Schema)` asks whether a member can be resolved. In our library, `evaluate(Table[Tail...].HasSchema)` reads a Boolean. A member can exist and hold `false`. The two tests answer different questions.

The same pattern could give a client optional `Timeout` and `Logging` modules. For a few fixed positions, [ordinary defaults](03-startup.md) are simpler.

[Next · Read results from a program →](10-automation.md)
