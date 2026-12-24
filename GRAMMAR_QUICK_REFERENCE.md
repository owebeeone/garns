# GARNS grammar quick reference

See the [user guide](docs/guide/README.md) for runnable examples.
The canonical source is `garns/grammar.lark`; semantic checks use `python -m garns check`.
The linked GYLD specification in `../docs/language/specification/` distinguishes
accepted rules, bounded evidence and remaining work.

| Question | Rule |
| --- | --- |
| Store | `store name = backend("registered-name", "version-text")`. Two literal strings; backend-specific validation is separate. Bare paths/numeric versions are removed. |
| Module | Reusable declarations, parameters, inheritance and composition. Nested module definitions capture enclosing bindings without creating a component. |
| Keyless resource | `public keyless resource Tags of Tag {}` allows duplicate rows. Use a filter for update or delete. See the [tag query](docs/guide/08-worlds.md). |
| Fresh component | `create Definition[arguments] as name`. Inside a module, creation is latent and happens separately for each selected parent. |
| Export a creation | `export create Definition as name` at file scope. Imports preserve the selected identity. |
| Share a component | Pass it to a `component` parameter or use `public shared inherit selected [as local]`. Neither creates another owned collection. |
| Definition parameter | `module D` receives a definition. A supplied component projects to its applied definition, retaining bound arguments and explicit external component dependencies. |
| Component parameter | `component C:Contract` requires a particular selected provider satisfying the contract. It may remain symbolic during generic checking. |
| Public parameter | `public type Id`, `public module D` or `public component C` exposes the bound argument. Unmarked formals remain internal. |
| Ordinary inheritance | `inherits Base[arguments] as name` names a bound base without another allocation. Names are required for storage-contributing bases at instantiation; type-only bases may remain unnamed. Aliases qualify both ordinary members and renamer paths. |
| Shared inheritance | Exposes accessible inherited names directly while preserving the original component's identities. Shared members cannot be overridden. |
| Collisions | Identical bound origins deduplicate. Distinct origins remain ambiguous; `alias L.Items as Items` explicitly selects a local meaning without changing either qualified path. |
| World | A root composition body with module-like declarations and parameters. Modules and other worlds cannot depend on it. Builds and deployments consume selected worlds. |
| Multiple worlds | Ordinary `create WorldDefinition[arguments] as name` names each selection. Separate creations retain distinct logical identities. |
| Callable signature | `function f(value:T):U throws E`. Pure host functions also use a colon. Operation result sections still use `returns`. |
| Assembly | No separate construct. Composition is expressed in modules and world bodies. |

```garns
module Accounts[public type Id] {
    public record Account { id:Id }
    public resource Accounts of Account { identity(id) supplied }
}
module Reporting[component A:Accounts.Surface] {
    public shared inherit A as Source
}
world Application {
    public create Accounts[Integer] as Main
    public create Reporting[Main] as Reports
}
export create Application as Production
```

Names resolving and types matching do not prove complete-world resolution. Current
checks retain some generic-definition obligations and bound recursive expansion.
The full finite mutual-reference resolution algorithm, backend/store admission and
runtime realization remain incomplete or deferred. Physical table/collection names,
connections, credentials and replica configuration belong to later runtime work.
See [revision and limits](FRONTEND_REVISION.md) and
[declaration effects](MODULE_INSTANTIATION_REFERENCE.md).
