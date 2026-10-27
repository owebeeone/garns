# GARNS grammar quick reference

Use this reference to answer composition and template questions directly. It distinguishes accepted
syntax, implemented resolution, and design choices that still need a decision. It describes the
current frontend; compile-time selection does not allocate objects, create tables, or run queries.

Scope: documentation only. Grammar, compiler, tests, examples and external dependencies are
reference-only. For the effect on each declaration inside an instantiated module, see
[Module instantiation reference](MODULE_INSTANTIATION_REFERENCE.md).

## Answer lookup

**Implemented** means supported by resolver behavior and focused tests or a synthetic probe.
**Syntax** means the grammar admits the form; stronger guarantees require separate checks.
**Required** identifies an explicit user requirement, which may differ from implementation.
**Open design** identifies a proposed change or an unresolved intended rule.

| Question | Short answer | Evidence |
| --- | --- | --- |
| What is a module? | A closed, named collection of declarations that can take parameters and inherit other module definitions. | Syntax, [G], [R] |
| What is an instance? | A concrete selection of a module or assembly, carrying its arguments and a distinct logical instance identity. | Implemented, [R], [T] |
| Why instantiate a parameterless module? | Two selections can own distinct resource families despite identical declarations. | Implemented, [F] resource identity test |
| Does instantiation create record values or database tables? | No; it resolves definitions and their identity context. Backend realization is separate. | Implemented frontend boundary, [M], [R] |
| What is an assembly? | A named composition that can contain instances, context bindings and declarations, but has fewer composition forms than a module. | Syntax, [G] |
| Can an assembly inherit or be a module base? | It cannot declare inheritance; a module inheriting an assembly fails the parent-kind check. | Syntax and implemented, [G], [R] |
| Can assemblies contain other assemblies? | They can contain instances of other assemblies; that is composition. | Implemented probe, [T] |
| Can a module contain another module definition? | The current grammar does not admit a nested `module` declaration; it admits nested `instance` declarations. | Syntax, [G] |
| What is a world? | A named selection of an assembly or instance path, with optional durability, writer and publication declarations. | Syntax; target-kind caveat below, [G], [C] |
| Is the module to instance to assembly to world chain always useful? | It preserves distinct roles, but a one-instance assembly can add only a name; no general need for every wrapper is established. | Open design |
| What does `public` mean? | A member is accessible outside its owning definition, subject to the visibility of the path used to reach it. | Implemented, [R], [F] visibility tests |
| What does `export` mean? | The file exposes a name for importing files; it neither generates files nor publishes runtime data. | Implemented, [R], [E] |
| Can an instance be exported at its declaration? | Yes: `export instance selected = Definition` is equivalent to a separate export of that name. | Implemented, [G], [E] |
| What does an import alias name? | The imported file's exported namespace; it is independent of a module or instance selected from that file. | Implemented, [R], [F] alias test |
| Does aliasing create another instance? | No; selected imports and re-exports retain the referenced declaration and instance identity. | Implemented, [E] |
| What does ordinary inheritance do? | It makes inherited members available with the derived selection's parameters and instance context. | Implemented, [R], [F] |
| What must shared inheritance mean? | It inherits accessible members into the current module while preserving the selected shared instance's identity. | Required by the user; implementation mismatch below |
| Does it implement that direct member lookup today? | No: `chosen.Item` resolves, while bare `Item` does not in the minimal example below. | Confirmed mismatch, implemented probe, [R] |
| What does `as` do in shared inheritance? | It declares the local member name for reaching the shared contribution. | Implemented, [R] |
| What does `using` do there? | It selects the path that the local shared member resolves to; the preceding definition is checked against that selection. | Implemented, [R], [C] |
| Why repeat the definition when the instance already identifies it? | The current checker uses it as an explicit match assertion; inference could remove the repetition in this case. | Implemented check; simplified syntax is open design |
| What are `Native` and `Stored` in a template? | They are authored parameter names, whose actual types come from the selected template arguments. | Implemented, [T] |
| Does a nested signature capture those parameters? | Yes; its methods and the context provider requirement resolve using the enclosing selection's arguments. | Implemented synthetic probe, [R], [T] |
| What does `requires context provider: Hooks` declare? | A dependency named `provider` with interface `Hooks`; the application supplies its implementation. | Syntax and implemented type resolution, [G], [R] |
| Is an error-free check necessarily complete? | No; generic definitions may retain dependent obligations. Use the report's `complete` field or `--require-complete`. | Implemented, [T], frontend guide |

## Module assembly and world boundaries

Modules and assemblies both admit these declarations: primitive, type, intent, enum, value, format,
record, resource, source, view, trait, context, policy, predicate, contextual function, derived,
member, signature, recipe, profile, operation, query, question, workflow and coordination.
Both also admit `instance` and `use context` members and can have template parameters.

Modules additionally admit inheritance, shared inheritance, adoption, host requirements and module
identity requirements. Assemblies currently add no body construct that modules lack. They provide
a separate composition category. A world has the much narrower body below:

```garns
assembly Application { instance data = Data }
export world Live {
    assembly Application
    durability durable
    writers governed
    publication strong
}
```

Here `Data` must be declared elsewhere. The alternative selection form is `instances path`.
The alternative publication value is `local_atomic`. Worlds do not admit record, operation or
store declarations. These words record configuration; the frontend does not implement their
runtime guarantees. In particular, its current configuration pass resolves a world's paths
without requiring the `assembly` path to name an assembly.

## Inheritance sharing and names

This complete synthetic example uses the current syntax:

```garns
module Base { public type Item = Text }
instance original = Base

module Derived inherits Base {
    public type Result = Item
}

module Bundle {
    public shared inherit Base as chosen using original
    public type Result = chosen.Item
}
```

`Derived` gets ordinary inherited lookup. `Bundle.chosen` resolves through `original`.
The required meaning of shared inheritance also makes the inherited `Item` available directly
inside `Bundle`. The implementation currently fails that requirement: changing its last line to
`public type Result = Item` produces `E_NAME`. This is a semantic mismatch, not merely a preference
for another keyword. Changing the shared clause's expected definition to an unrelated module
produces `E_SHARED_INSTANCE`.

The selected instance already identifies its module and arguments. Therefore the extra `Base`
is inferable for this example. A future instance-only sharing form could keep its meaning while
removing that repetition. No such syntax change is established by this reference.

There is also a current enforcement gap: `using Base` passes when `Base` is a definition with no
instance identity. The selected-existing-instance rule is stricter than the implemented match
check. Implementing shared inheritance must preserve the selected contribution's identity while
adding inherited lookup; removing `using` is a separate syntax decision.

### Required behavior and remaining decisions

| Area | Required behavior or decision | Current evidence and impact |
| --- | --- | --- |
| Member lookup | Shared inherited members must be available in the current module's scope. | `chosen.Item` works; bare `Item` fails. The shared contribution is absent from ordinary base-member traversal. |
| Identity | Direct and alias-qualified access must reach the same selected shared contribution. | Qualified access dereferences the selected path; adding lookup must not give it the enclosing instance's identity. |
| Visibility | Inherited availability must respect member visibility. | Qualified access already rejects private members. Protected and ordinary inherited access need explicit coverage when shared lookup is implemented. |
| Local collision | Decide whether ordinary mandatory-override rules apply unchanged to shared members. | A local `Item` currently passes, while `override Item` reports no target. Direct shared inheritance must enter collision analysis. |
| Competing bases | Decide how ambiguous inherited names are resolved, including alias qualification. | Ordinary inherited conflicts reject; shared unqualified names currently never reach that conflict check. |
| Diamond paths | Preserve one selected identity when the same shared contribution is reached twice. Decide member deduplication using that identity. | Same-named aliases from two bases currently conflict before dereference, even when both select the same instance; differently named aliases resolve. |
| Overrides | Decide whether a replacement affects only the derived interface and which shared declarations can be replaced. | Current alias-only exposure provides no established shared override semantics. Do not infer that an override mutates the original shared instance. |
| Syntax | Definition inference may remove redundant input; inherited availability is required regardless of spelling. | The existing match assertion is implemented; an instance-only sharing form remains a proposal. |

The minimal semantic fix would affect shared-member traversal and validation, visibility,
collision/override handling and selected-identity preservation, with focused positive and negative
tests. This is a follow-up implementation scope, not a grammar or compiler change made here.

## Public export and package aliases

Visibility and export cross different boundaries. `public` exposes a member of a definition;
`export` exposes a name from a file. Exporting the enclosing name does not expose its private members.

```garns
// library.garns
export module Box<type T> { public type Item = T }
export instance words = Box<Text>
```

```garns
// consumer.garns
import "library.garns" as library select {export words as LocalWords}
export library.Box
module Consumer { public type Item = LocalWords.Item }
```

The package alias is `library`; the selected local name is `LocalWords`. The selection also
re-exports that same instance. `export library.Box` keeps the final name `Box`; `as` is needed
only to change it. Alias collisions and duplicate exports are errors.

Declaration-site export currently covers top-level modules, instances, worlds, builds and
deployments. The separate export statement remains available. A nested `export instance` and
`export assembly` are not grammar forms; an assembly can use a separate top-level export statement.

## Templates and provider interfaces

```garns
module Codec<type Native, type Stored> {
    public signature Hooks {
        method encode(value: Native) returns Stored
        method decode(value: Stored) returns Native
    }
    requires context provider: Hooks
}
instance textCodec = Codec<Text, Integer>
module Consumer { public type Contract = textCodec.Hooks }
```

In this selection, encoding takes `Text` and returns `Integer`; decoding reverses them.
`Hooks` captures the enclosing arguments. It does not require a second template parameter list.
`provider` names the required implementation, while `Hooks` names its interface. The declaration
does not supply or execute that implementation. `optional<Native>` would permit an absent value
in addition to the selected native type.

The first angle-bracket list in a module declaration declares parameters; arguments after a
base name select that base. The `inherits` clause follows the parameter list. A module parameter
can carry a selected module and its members together. A template-family parameter has its own
formal list, such as `module Maker<type T>`, and lets the consumer apply the family later.
Those inner formal names belong to the family contract, not the consumer's ordinary scope.
Full and partial specializations choose a matching definition during application; ambiguity
and missing required matches are checked by [S].

## Fast lookup and freshness

For a known question, use its answer row and evidence status immediately. Follow the source link
only for requested detail or a changed source fingerprint. A changed grammar affects allowed
forms; a changed resolver or semantic pass affects meaning. Recheck the affected rows with a
small example or named test, rather than auditing the entire corpus again.

For an unanswered question, distinguish an intended rule from observed behavior, mark the point
unknown, and run a minimal in-memory probe through `FrontendTests.resolve`. Record both accepted
and rejected cases when that distinction matters. A successful parse only establishes syntax.
An error-free semantic check still does not establish runtime behavior or full expression typing.

From this member root, the supported checks are:

```sh
python -m garns check path/to/example.garns --json --require-complete
python -m garns parse path/to/example.garns --dump-tree
PYTHONPATH=tests python -m unittest test_export_instances -q
```

Use the project's existing Python environment with Lark. Relevant existing test methods in [F]
cover import aliases, visibility, template arguments, resource identity, repeated nested instances
and override contracts; [S] covers family parameters and specialization. The documented provider
example was checked with a synthetic resolver probe; its resolved method results were inspected.

The reference was verified on 26 October 2026 with 12 focused tests plus small synthetic probes.
The probes confirmed qualified shared access, rejected unqualified shared access and mismatched
definitions, accepted assembly composition, and rejected an assembly used as a module base.
Additional probes checked local collisions, overrides, shared diamond aliases and private access.
They exposed the shared-inheritance mismatch above, a definition accepted by `using`, and a module
accepted as a world's `assembly` target. Ordinary expression call/operator compatibility remains
incompletely checked; resolving a provider signature does not prove every call to it is well typed.

### Source map

- [G]: [Canonical grammar](garns/grammar.lark), especially `module_member`, `shared_inherit`,
  `assembly_member`, `world_property`, `template_parameter` and `exported_decl`.
- [M]: [Reference model](garns/frontend/model.py), `Symbol`, `Ref` and `Ref.identity`.
- [R]: [Resolver](garns/frontend/resolver.py), `link_file`, `dereference`, `member`, `bases`,
  `members`, `declaration_type` and `value_type`.
- [T]: [Template resolution](garns/frontend/templates.py), `resolve_type`, `apply`,
  `matches_kind`, `canonical` and `compatible`.
- [C]: [Semantic checks](garns/frontend/semantics.py), `check_symbol`, `validate_inheritance`
  and the configuration pass.
- [S]: [Specialization implementation](garns/frontend/specialization.py) and
  [specialization tests](tests/test_specialization.py).
- [F]: [Frontend tests](tests/test_frontend.py).
- [E]: [Export instance tests](tests/test_export_instances.py).
- [Frontend guide](FRONTEND_STRUCTURE.md) describes supported stages and dependent obligations.

### Source fingerprints

These SHA-256 values describe the actual source snapshot, including uncommitted changes.
Compare only the files relevant to the question, using `shasum -a 256` and the path below.
If a value changes, treat the affected answer as needing revalidation; an unchanged file hash
does not excuse ignoring a changed dependency used by that answer.

```text
fc883b7084f71b2cc8b642b7e9ec12c51ef677a8a9f29b0f6ccd4e8e060bbeb9  garns/grammar.lark
4be734c02f9849b1cfb6a8b7089291af4913afd3cf2c3cf752cd3b13d273a535  garns/frontend/model.py
9bb768968e293992c83992d827cf55e6ce2e9324a528ee5b4e785e36b1a3636f  garns/frontend/resolver.py
e32c813d06aa93ebf1ab72d45b1b56afc6a0af4cebe00364f28c3496eb6a8102  garns/frontend/templates.py
e30b2511d7688d0ed21ed96024021dca3a7915c417a6f7c76f519908b76e731b  garns/frontend/semantics.py
f2c4fe9430d535439ead547a31b74fd5d28c13e8bf5898a050dc88c67b9140c2  garns/frontend/specialization.py
be4b4e42b25a8ebdd17bc7971fa0880ab62edd61e5e0b536ee005ee46886e36f  tests/test_frontend.py
585fb48aff1f83a79c77a2ede50b3d33f9ffaf68c7cd79059a3749116e70be14  tests/test_export_instances.py
bc356115571e8b063588d8337a3e4d41b5f107840e483ab39d36a566e5ca9809  tests/test_specialization.py
```

[G]: garns/grammar.lark
[M]: garns/frontend/model.py
[R]: garns/frontend/resolver.py
[T]: garns/frontend/templates.py
[C]: garns/frontend/semantics.py
[S]: tests/test_specialization.py
[F]: tests/test_frontend.py
[E]: tests/test_export_instances.py
