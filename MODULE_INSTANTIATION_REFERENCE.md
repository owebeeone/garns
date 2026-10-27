# GARNS module instantiation reference

Instantiating a module selects its definition, binds its template arguments and gives the
selection a compile-time instance identity. Its record declarations remain record definitions;
its predicates remain callable definitions. No record values, database tables, provider objects
or running computations are created by the frontend.

This reference covers every member form currently admitted by `module_member`, including the
difference between a nested instance and a nested module definition. It records implementation
behavior separately from the user's required shared-inheritance behavior and undecided design
choices. Scope is documentation and synthetic investigation only; grammar, compiler, tests,
application examples and dependencies are reference-only.

## Immediate answers

| Question | Answer |
| --- | --- |
| Does `instance app = Module` create values of every record inside? | No. It selects and binds their definitions. Values are a separate runtime concern. |
| Can `instance item = Module.Record` instantiate a record? | No. The frontend rejects it with `E_TEMPLATE_KIND`; `instance` selects a module or assembly. |
| Are records from two module instances automatically different nominal types? | No. Their selected references differ, but current record compatibility is structural. |
| Are resources from two ordinary instances distinct? | Yes. Their selected resource identities differ, even with the same definition and arguments. |
| What happens to `instance child = Leaf<T>` inside a module? | Each outer instance selects its own child path, with the outer `T` substituted. |
| Can a module contain a nested `module Inner { ... }` definition? | Not in the current grammar. It is rejected at parsing. |
| Does supplying an existing instance as a module parameter recreate it? | No. The argument retains its selected identity. |
| Does `instance second = first` alias an existing instance? | Currently no: it is accepted but creates a fresh selected instance path. Import/re-export aliases preserve the original. |
| Does shared inheritance preserve the original instance? | Yes through its named member. Current unqualified member lookup is incomplete relative to the user's requirement. |

For the shorter lookup reference, see [GARNS grammar quick reference](GRAMMAR_QUICK_REFERENCE.md).

## What is selected and what is preserved

The frontend has three separate concepts:

- A `Symbol` is the authored declaration and its source origin. Selecting two instances does
  not duplicate that declaration object.
- A `Ref` adds template bindings, actual arguments, selected instance path and provenance to
  that declaration. Member lookup carries that environment into the selected member.
- Type compatibility is a separate check. Two unequal `Ref.identity()` values do not, by
  themselves, establish two incompatible value types.

`Resolver.dereference` resolves an instance's right-hand side and appends the instance
declaration to the enclosing instance path. `templates.apply` binds arguments and selects any
applicable full or partial specialization. `check_symbol` then checks members using those
bindings and that path. This is contextual selection of existing declarations, not a general
lowered IR or an allocation pass.

An outer instantiation does not invent arguments for a member's own template parameters.
For example, selecting `Contract<Text, Integer>` fixes its nested signature's `Native` and
`Stored`, but a member `Pair<type Other>` still requires its own `Other` argument when used.
Unused generic definitions can retain dependent obligations in the validation report.

Diagnostic identities include source paths and positions. They are not stable migration keys,
database identifiers or wire identifiers.

## Every declaration kind allowed in a module

All rows inherit the selected outer environment. “Bound” below means that names and type
references resolve with that environment; it never means that a runtime value is allocated.
Members with their own parameters retain those parameters until separately applied.

### Types and data contracts

| Declaration | Effect of selecting the enclosing module | Identity and validation behavior |
| --- | --- | --- |
| `primitive` | Retains the scalar contract; a referenced base is resolved in context. | Same declaration across ordinary instances remains compatible. No storage representation is allocated. |
| `type` | Resolves the alias and any requirement with captured bindings. | Canonical compatibility follows the underlying type. An alias to `identity<Resource>` preserves the selected resource. |
| `intent` | Binds the underlying type, requirements, subset and existence contract; its own parameters remain separate. | Intent constraints track declaration identity and explicit arguments. Module instance paths alone do not make repeated uses incompatible. |
| `enum` | Exposes the same declared alternatives through the selected module. | Variants are declaration members. Repeated instances do not allocate new runtime enum values or establish different enum types. |
| `value` | Binds the union/type expression or record-shaped value definition. | Alias-shaped values canonicalize to their underlying type; record-shaped values use structural compatibility. No value is constructed. |
| `format` | Binds the underlying value and named canonical-format contract. | Compatibility canonicalizes the underlying type. Limits and codec facts remain declarations; no codec executes. |
| `record` | Binds field types, conformances, rules and handlers. | Current compatibility is structural, including captured field types. A selected record is a shape, not a persistent row identity. |
| `trait` | Binds reusable fields, rules and other record-body contracts. | Conformance can expose its members. Selecting the containing module does not create a trait value or resource. |
| `context` | Binds the context's field contract and any referenced base. | Context compatibility is structural. Selecting it does not supply a caller/provider value. Host-only evidence remains host-supplied. |
| `signature` | Binds method parameters, results, errors, fields and associated targets. | Structural interface checking uses captured types. A provider implementation is not constructed. |
| `resource` | Selects a resource family with bound shape, identity clause, uniqueness, relationships and catalogues. | Exact selected identity matters: two ordinary module instances have distinct resource families. Physical storage is a later concern. |
| `source` | Selects a keyed, application-supplied relation and bound row shape. | Relation dependency identity includes the instance. Its key is not a resource identity; `identity<Source>` is rejected. No provider is run. |
| `view` / `contextual view` | Binds the row shape, key, selection, authority and inferred/asserted dependencies. | Selected relation identity and caller dependence enter collection checking. No view cache, rows or subscription are created. |

The resource distinction is stronger than general value-type compatibility. In synthetic
probes, `a.Row` and `b.Row` with identical captured field types were compatible; `a.Rows`
and `b.Rows` were not. Two separately declared records with identical fields were also
compatible. Changing a captured field from `Text` to `Integer` made those record shapes
incompatible. These results describe the current compatibility routine, not a promise that
all expression sites enforce the same checks.

### Behavior and reusable declarations

| Declaration | Effect of selecting the enclosing module | What remains a definition |
| --- | --- | --- |
| `predicate` | Binds parameter types and expression references. | A Boolean computation; it is not evaluated during instantiation. |
| `policy` | Binds parameters, resource references and policy expression. | An authorization condition; no caller is authorized by instantiation alone. |
| `contextual` | Binds helper parameters, captured names and expression. | A callable helper; it is not invoked. |
| `derived` | Binds the declared/inferred type and defining expression. | A derived member/computation; no eager evaluation or cache is established. |
| `member` | Binds the declared member type. | A typed member declaration; no runtime initializer or allocation is supplied here. |
| `recipe read` / `recipe mutate` | Captures the outer environment while retaining the recipe's own parameters. | A reusable operation specification, not a performed query or mutation. |
| `profile` | Captures outer names while retaining profile parameters and its rules, derivations and handlers. | A reusable adoption contract. Runtime installation/generation is not performed. |
| `operation` | Binds inputs, authority, requirements, effects and results. | A callable mutation contract. No transaction begins and no effects run. |
| `query` | Binds inputs, selection, authority and selected relation dependencies. | A read definition. No query executes and no live subscription registers. |
| `question` | Binds the read definition and checks its admitted bounded-read requirements. | A read definition with the question contract, not a running request. |
| `workflow` | Binds inputs, step calls/results and recovery references. | A workflow specification; protocol checks do not execute steps or prove recovery behavior. |
| `coordination` | Binds the selected target and referenced fields/contracts. | A coordination protocol specification, not a worker, lock, queue or scheduler. |

Visibility and modifiers apply to these declarations as usual. Selecting a module does not
make its private members public, remove `final`, or authorize overriding shared state.
Fields, relationship roles, catalogues, enum alternatives and signature methods are members
of their owning declarations, rather than additional top-level `module_member` alternatives.
Their lookup carries the owner's captured environment and selected path.

## The other module member forms

| Form | Current behavior when the enclosing module is selected |
| --- | --- |
| `instance child = Definition<...>` | Resolves the target with outer bindings and selects a child instance path under that outer instance. Targets may be modules or assemblies. |
| `shared inherit Definition as name using selected` | Checks the expected definition/bindings against the selected target and exposes it through `name`, preserving that target's identity. Unqualified inherited-member lookup is currently missing. |
| `use context path as name` | Resolves an existing context reference and exposes that reference under `name`; it does not create its runtime value. |
| `requires context name: Type` | Binds a typed host-supplied dependency. A nested signature captures the enclosing arguments. Host provision/lifetime is not implemented by instantiation. |
| `requires value name: Type` | Binds a host value contract; it does not manufacture a value. |
| `requires pure function ...` | Binds the required callable's parameter/result types; no implementation is generated or invoked. |
| `requires pure grammar ...` | Records the grammar/type/version dependency; no grammar implementation is supplied. |
| `requires task ...` | Binds task inputs and any active-key references; no task is submitted or worker created. |
| `require module Left == Right` | Checks exact selected module reference equality after substitution, or records a dependent obligation when still abstract. It is not shape equality. |
| `adopt Resource using Profile<...> { ... }` | Checks the profile selection, role arguments, context contract/identity and listed mutable/exported members. It neither selects a new module instance nor executes profile behavior. |

An enclosing module's ordinary `inherits` clause is outside its body-member list. It resolves
bases with the selected arguments and carries the receiving instance path into their members.
It is not equivalent to importing or sharing an already selected resource family.

## Nested instances and nested definitions

This supported form selects two distinct child resource families:

```garns
module Leaf<type T> {
    public record Row { id: T }
    public resource Rows of Row { identity(id) supplied }
}
module Outer<type T> {
    instance child = Leaf<T>
}
instance first = Outer<Text>
instance second = Outer<Text>
```

Both child row keys resolve to `Text`. `first.child.Rows` and `second.child.Rows` have
different selected resource identities. This was verified by inspecting the resolver's
references, not merely by successful parsing.

The following is currently rejected:

```garns
module Outer {
    module Inner { }
}
```

Consequently, there is no implemented rule saying that an inner module definition is
automatically instantiated with its outer module. If nested definitions are introduced,
the recommended starting rule is: nested definitions remain definitions, capture outer
bindings where permitted, and require an explicit nested `instance` for a distinct selected
family. Visibility, qualified names, shadowing and independent inner parameters would need
an explicit language decision. This recommendation is not current syntax or an approved change.

## Shared inheritance requirement and current mismatch

The user requires shared inheritance to make inherited members available directly in the
receiving module's scope while preserving their original selected identity. A named route
alone does not satisfy that requirement.

Current behavior was reproduced with this synthetic case:

```garns
module Leaf {
    public record Row { id: Text }
    public resource Rows of Row { identity(id) supplied }
}
instance original = Leaf
module Bundle {
    public shared inherit Leaf as Selected using original
}
instance first = Bundle
instance second = Bundle
```

`first.Selected.Rows`, `second.Selected.Rows` and `original.Rows` resolve to the same
resource identity. `first.Rows` fails with `E_MEMBER`; bare inherited-member lookup inside
the receiver likewise does not acquire the shared member. This is a confirmed semantic
mismatch with the required behavior, not a reason to change the user's requirement.

Correcting lookup must settle the following related cases without silently changing identity:

- Two inheritance routes to the same original selected member can be recognized by exact
  selected reference identity. Structural record compatibility alone is insufficient to
  establish that the routes name the same resource or declaration selection.
- Distinct original instances can expose the same member spelling. They must remain
  distinguishable; whether collision requires rejection, qualification or explicit selection
  is still a language decision. No precedence order should be inferred from file order.
- A mixed ordinary/shared diamond can reach different selected identities from one authored
  definition. Declaration identity alone cannot safely deduplicate it.
- Override semantics for shared members remain undecided. A local replacement must not be
  assumed to mutate the original instance. Rejection, explicitly derived replacement, and
  receiver-local dispatch are different policies requiring a separate decision.

The current checker also accepts `using Leaf` without a declared instance. Whether shared
inheritance must require an existing selected instance is an additional admission decision.
No grammar or resolver changes were made for this reference.

## Evidence and limits

Read these functions first when a question falls outside the tables:

| Source | Relevant responsibility |
| --- | --- |
| [grammar.lark](garns/grammar.lark) | `module_member`, `definition`, `instance_decl`, `host_requirement`; no nested `module_decl` production. |
| [model.py](garns/frontend/model.py) | `Symbol`, `Ref.identity`, `DEFINITIONS`, `TYPE_KINDS`. |
| [resolver.py](garns/frontend/resolver.py) | `_collect`, `lookup`, `dereference`, `members`, `bases`, `value_type`, `declaration_type`. |
| [templates.py](garns/frontend/templates.py) | `resolve_type`, `apply`, `canonical`, `compatible`, `structural`. |
| [semantics.py](garns/frontend/semantics.py) | `check_symbol`, `callable_scope`, shared selection check, module equality and adoption checks. |
| [collections.py](garns/frontend/collections.py) | Selected relation/dependency contracts; source/view checks. |
| [protocols.py](garns/frontend/protocols.py) | Workflow, coordination and catalogue reference checks; no execution or guard proof. |
| [specialization.py](garns/frontend/specialization.py) | Family matching and full/partial specialization selection. |

Eight existing focused tests passed on 26 October 2026: resource instance identity; repeated
nested instances; alias identity; alias-carried resource identity; nominal intent arguments;
specialized collection/import alias identity; inherited read dependency instance identity;
and generic obligations versus concrete relation records. They are in
[test_frontend.py](tests/test_frontend.py) and [test_collections.py](tests/test_collections.py).

Additional in-memory synthetic probes confirmed nested-definition rejection, nested argument
capture, shared alias identity preservation and missing unqualified lookup, record structural
compatibility, captured signature parameter/result types, remaining member template parameters,
fresh selection from an instance right-hand side, and module-argument identity preservation.
For a signature capturing `Native` and `Stored`, selected `Text, Integer` and `Integer, Text`
instances produced the corresponding different method contracts. A nested value member's
outer `Text` and explicit inner `Boolean` argument both resolved correctly.

This establishes current frontend selection behavior. It does not prove runtime allocation,
provider lifetimes, backend layouts, generated API naming, transaction execution, or all
expression type compatibility. The general expression pass has weaker checks than the typed
collection pass; exact reference comparison and direct compatibility probes are identified
above rather than presented as proof of every call-site rejection. Record nominality and
shared override rules must not be inferred from a successful check.

### Staleness check

Evidence uses the working tree at revision
`9380ec8ce3373acb41107076b78cd8941861336a`, including uncommitted frontend changes.
The following SHA-256 digests identify the inspected source contents; revision alone is
insufficient. A changed digest means the affected claims need a focused recheck.

```text
garns/grammar.lark
fc883b7084f71b2cc8b642b7e9ec12c51ef677a8a9f29b0f6ccd4e8e060bbeb9
garns/frontend/model.py
4be734c02f9849b1cfb6a8b7089291af4913afd3cf2c3cf752cd3b13d273a535
garns/frontend/resolver.py
9bb768968e293992c83992d827cf55e6ce2e9324a528ee5b4e785e36b1a3636f
garns/frontend/templates.py
e32c813d06aa93ebf1ab72d45b1b56afc6a0af4cebe00364f28c3496eb6a8102
garns/frontend/semantics.py
e30b2511d7688d0ed21ed96024021dca3a7915c417a6f7c76f519908b76e731b
garns/frontend/protocols.py
4e7ef93d93c65894146d24bc4454814e4a55618eb7ec322efa62133204deade5
garns/frontend/collections.py
5e9d739e25fb06af437a9368844c9c59590e5829138cfed860ff95adcfb6a2f5
garns/frontend/specialization.py
f2c4fe9430d535439ead547a31b74fd5d28c13e8bf5898a050dc88c67b9140c2
```
