# Template values, concepts, specializations and aliases

GARNS resolves template arguments before a backend visits the resolved graph.
Value arguments use immutable GARNS values. Source expressions and validation
predicates remain authored ASTs; this evaluation does not select database types,
flatten records or generate physical names.

Formal parameter headers and explicit applications use square brackets:
`module Box[type T] {}` and `Box[Integer]`. Indexing uses the same bracket
suffix; resolution checks whether the receiver denotes a template family or
an indexable value. There is no double-colon application marker. Comparisons
inside argument lists, such as `Enabled[N > 0]`, need no extra parentheses.
Optional types support `optional Text` and `optional[Text]`.

The existing `identity[identity.Rows]` idiom remains valid when the inner
`identity` names a selected component: a component is not a template definition,
so the outer constructor still denotes the builtin identity type. A local
indexable value named `identity` instead uses ordinary value indexing.

## Declaration families

The same binding, deduction, substitution and full/partial ordering services
serve modules, worlds, builds, deployments, types, intents, records, traits,
values, recipes, profiles, general aliases and concepts. Declaration bodies keep their
existing syntax. Kind-specific validity and ownership rules still apply.
Functions, predicates and field `use` declarations do not acquire template
parameter clauses from this change. A field can refer to an applied template.

```garns
module Storage[type T] {
    public record Row {item:T}
}
specialize module Storage[Text] {
    public record Row {item:Text length:Integer}
}
specialize[type T] module Storage[list[T]] {
    public record Row {item:T}
}
create Storage[list[Integer]] as integers
```

A full specialization has no free parameter clause. A partial specialization
declares its deduced parameters after `specialize`. Its argument pattern names
every family parameter. A unique most-specific viable candidate is selected;
otherwise ambiguity is an error. A primary body is the fallback. A bodyless
module/world family needs a viable specialization. Candidates belong to the
family's owning source package; imported aliases do not transfer ownership.

Use the same header shape for each declaration kind:

```garns
module Types {
    public type Item[type T] = T
    specialize type Item[Text] = Integer
    specialize[type T] type Item[list[T]] = T

    public intent Bounded[value N:Integer]:Integer requires $ >= N
    public record Box[type T] {item:T}
    specialize record Box[Text] {item:Text length:Integer}
}
```

Specialization changes the selected definition. It does not erase nominal
intent/record identity or merge separate created components.

## Value arguments

Ordinary expression syntax is admitted at argument sites. Resolution requires
supported compile-time values of the declared type; parsing alone does not
establish that an expression is evaluable.

```garns
module Named[value Label:Text,value Count:Integer,
             value Indices:list[Integer] =[],value Enabled:Boolean=true] {}
create Named["crm"+"_sales",1+2*3,[1,2]] as sales
```

Value kinds are exact integers, strings, Booleans and recursively typed homogeneous
lists. Boolean values have distinct identity from integer 0/1; logical operations
require Booleans rather than integer or string truthiness. Integer operations are unary negation, addition, subtraction and
multiplication. String addition concatenates. Comparisons `==`, `!=`, `<`, `<=`,
`>` and `>=` accept matching integers or strings and produce Booleans. `not`,
`and` and `or` consume Booleans, with left-to-right short-circuiting. Boolean
comparisons are not currently admitted. Division, floating-point constants,
list arithmetic, string slicing and host calls are not compile-time operations.
The delimiter change does not add compile-time indexing to that whitelist;
runtime list/catalogue indexing retains its expression-resolution rules.
Unsupported syntax is diagnosed at resolution; no Python evaluation is used.

Strings contain Unicode scalar text, normalized to NFC on construction and again
after concatenation. Unpaired surrogates, U+FEFF and U+FFFE are rejected. External
text encoding is UTF-8; the library does not expose byte indexing or promise a
grapheme slicing policy. There is no separately pinned Unicode data version.

Value equality and canonical identity include the kind and normalized payload.
Lists preserve order and duplicates. Empty lists need their formal's element
type, including in specialization patterns. List-pattern matching is exact
value matching; this does not introduce variable-length list pattern deduction.
A literal and a supported expression producing the same value match the same
specialization. In-process hashes are not persistent migration identities.

An expression pattern that cannot itself deduce parameters is evaluated after
those parameters are captured elsewhere. Its verified canonical value then
participates in the same ordering as a literal value. It does not become an
additional deduction mechanism. Incomparable viable patterns remain ambiguous.

## Concepts and eligibility

A concept is a named resolution-time condition. Each atomic check selects a mode:
`supports(operand)` resolves and type-checks without executing the operand;
`evaluate(expression)` computes a supported constant and requires a Boolean result.
Combine checks with `and`, `or`, `not` and parentheses. A constant false member
passes `supports`, but its value fails an evaluated truth check. Well-typed runtime
members and calls can pass `supports`; they cannot be evaluated as constants.

```garns
module ConceptFlags {public alias enabled=false;}
concept HasEnabled[module M] = supports(M.enabled)

module GuardedCount[module M,value N:Integer]
    requires all evaluate(N >= 0)
    requires evaluate(HasEnabled[M]) and evaluate(N > 0)
{}
specialize module GuardedCount[ConceptFlags,0] {}
create GuardedCount[ConceptFlags,0] as guardedEmpty
```

Ordinary `requires` is local to its declaration, including the primary. The zero
specialization above therefore survives the primary's false local check.
`requires all` belongs only on the primary and applies to every specialization;
a negative count fails that family check. Both clauses precede the existing
definition tail, can occur in either order, and may each occur at most once.
Existing value predicates remain separate: in
`intent Limit[value N:Integer] requires evaluate(N > 0) : Integer requires $ <= N`,
the header guards template admission and the final predicate validates `$`.

Concepts use the same defaults, captures, argument kinds, aliases and
primary/full/partial specialization services as other declaration families:

```garns
concept AdmitsType[type T=Integer] = evaluate(true)
specialize concept AdmitsType[Text] = evaluate(false)
specialize[type U] concept AdmitsType[list[U]] = evaluate(AdmitsType[U])
alias AdmitsAlias[type T] = AdmitsType[T];
module ConceptConsumer[type T] requires evaluate(AdmitsAlias[T]) {}
create ConceptConsumer[list[Integer]] as guardedTypes
```

A selected false concept result remains false; it does not retry its primary.
Guards filter candidates before pattern ordering. Identical patterns with different
local guards are allowed; overlapping eligible patterns of equal specificity
remain ambiguous. Conditions do not rank candidates by apparent strength or source
order. Genuine duplicate definitions remain errors.

Validity probes check complete callable signatures, including named arguments and
required parameter/return types, before a dependent mismatch can reject a candidate.
They do not execute predicate bodies or host functions. The standalone adapter
supports predicates/policies and host/signature functions with declared return
types; arbitrary runtime body inference remains outside its supported scope.
For example,
`supports(1 / 0)` can succeed as a well-typed operation while `evaluate(1 / 0)`
reports unsupported constant division. A bare type entity can be supported but
cannot supply an integer, string or Boolean value operand.

## General aliases

```garns
alias Items[type T] = list[T];
specialize alias Items[Text] = Text;
specialize[type T] alias Items[list[T]] = T;

alias NamedStorage = Storage[Integer];
create NamedStorage as selected
alias Existing = selected;
```

Aliases can name types, module definitions, values, concept results, callables
and existing components. They preserve the target's kind, bindings and identity. Aliasing a
module does not allocate it; aliasing a component does not create a second one.
The earlier `alias target as name` spelling remains supported for simple paths.
Declaration-first aliases use the same full/partial specialization rules as
other template families. Alias cycles and unbounded expansion are diagnosed.

## Failure boundaries

During immediate candidate substitution, an error caused by that candidate's
substituted arguments can make it nonviable. Transparent alias expansion retains
that rule. It does not hide malformed independent expressions: all relevant
independent siblings are checked before a dependent failure is returned.

Invalid explicit caller arguments, independent malformed definitions,
unsupported compiler operations, ambiguity, alias cycles and errors inside a
selected non-alias body remain hard diagnostics. A failed candidate does not
publish speculative references. Unbound generic values remain pending rather
than becoming fabricated constants. Rejection evidence is retained when no
candidate is viable. Concept expansion remains transparent at these boundaries.
Recursive concepts use the same cycle/depth checks; exhaustion remains a hard
diagnostic. A pending condition must be checked again after binding, and concrete
acceptance requires its discharge.

## Resolved graph access

`garns.resolved_graph` exposes direct views, without an exported IR or JSON
boundary. A declaration's `bindings` pairs formal declarations with actual
declaration views; `arguments` gives ordered applied arguments. A constant actual
exposes its immutable GARNS value through `constant_value`, otherwise None.

`world.declarations()` includes authored alias declarations. `alias_target`
returns a resolved target for a bound alias; it is None for non-aliases and open
alias templates. `world.find(("data", "Name"))` follows aliases as before.
Names remain structured, case-preserving paths, and identities include selected
creation/binding context. Backends must not treat these as durable migration IDs.

`Concept.condition` exposes the authored condition expression. Its
`constant_value` is an immutable BooleanValue when its own and captured formals
are fully bound, otherwise None. `Declaration.template_requirements` returns
`Requirement` views in family-then-local checking order. Each has a `role`
(`"family"` or `"local"`), the original `expression` in its binding environment,
and the clause's read-only `origin`.

A `ConceptApplicationExpression` exposes its selected bound `concept` and ordered
`arguments`, including defaults. It remains distinct from a runtime
`CallExpression`; `ExpressionVisitor.visit_concept_application` defaults to
structural `visit_expression` traversal. Uses do not inline concept bodies.

Validation expressions still expose syntax, visitor dispatch and resolved name
references. A name referring to a constant exposes its evaluated value without
replacing that name's AST node. Call visitors do not implicitly inline bodies.

## Entry points and limits

`python -m garns parse` checks syntax only. `check` performs semantic resolution;
`analyze` and the graph API inspect selected worlds through that same resolver.
The standalone candidate collector/creation API is a second representation using
the shared template services, not a second language implementation.

That standalone API still does not load imports or implement general inheritance,
arbitrary expression bodies, resource constraints or all runtime declaration
semantics. An accepted binding/selection is not certification that such a body
can execute. Unsupported constructs fail explicitly. The frontend's ordinary
`passed` and `complete` distinction for open generic obligations remains intact.

Run the final family/visitor checks with
`python -m unittest discover -s tests -p test_template_acceptance.py`.
The complete database-free suite is `python tools/run_tests.py`; actual database
and corpus groups are separate selections.

## Target naming attachments

A creation may attach an ordinary module definition with `target_scope`:

```garns
module prefix {}
module Tag[public value Name:Text,public module Position=prefix] {}
module Accounts {}
create Accounts as personal target_scope Tag["crm"]
```

A resource header may supply a base-name module with `target_name`:

```garns
module Name[public value Name:Text] {}
module AccountStore[value TableName:Text] {
    public record Row {Id:Integer}
    public resource Accounts of Row target_name Name[TableName] {identity(Id) supplied}
}
```

These examples use the illustrative modules in
[examples/target-naming/naming.garns](examples/target-naming/naming.garns).
Import the modules as usual; `Tag` and `Schema` default Position to `prefix`.
Attachments bind in the author's environment without allocating components or
changing logical names. The graph explorer exposes `target_scopes` in creation
ownership order and `target_name` on resources. Both carry bound module views,
structured owner paths and clause origins. Omission means no naming attachment.
Only one clause of each kind is permitted at its attachment site.

GARNS validates module binding, not database naming policy. Backend support,
prefix/postfix/schema composition, final names and collision rejection are
separate work; the retained PostgreSQL probe does not yet interpret these clauses.

For library-defined variadic option packs, see the
[target metadata examples](dev-docs/examples/target-metadata/README.md). They
compare string-key normalization with concept-based member extraction, including
defaults, duplicate rejection and compact use sites. These examples illustrate
ordinary module contracts; they do not add attachment syntax or backend behavior.
