# Computed identifier aliases

Status: **superseded, 30 October 2026, by operator decision. Do not implement
or schedule review of alias ID.** Retained only as historical design discussion.

The selected direction is explicit computed-identifier positions and name
elaboration, now discussed separately in [Elaboration-DRAFT.md](Elaboration-DRAFT.md). Ordinary identifiers should retain
ordinary lookup, rather than acquiring alias-ID substitution semantics.
[Variadic templates](VariadicTemplates-DRAFT.md) are a separate active draft;
they provide argument packs and do not themselves replace identifier naming.
No replacement naming specification or implementation is accepted by this notice.

The former [review brief](IdentifierAliases-ReviewBrief.md) is withdrawn. All
syntax, proposed rules, open decisions and next steps below are historical;
they are not an active implementation or review backlog.

## Historical proposal

## Idea

Declare a scoped identifier alias whose name expression captures the enclosing
template bindings. Use that alias in ordinary identifier positions. Resolution
computes the actual name; source users need no bracket syntax at each declaration.
This is distinct from an entity alias, a runtime string, or a physical naming scope.

Use `aliasid` provisionally. `alias_id` is an alternative spelling; choosing it
does not change the proposed semantics.

```garns
module Fields<value N:Integer> {
    aliasid foo = "realname" + decimal(N)

    public record Row {
        foo: Integer
    }

    public predicate Positive(x:Row) = x.foo > 0
}
```

For `Fields::<3>`, the record declares `realname3: Integer`, and the predicate refers
to that same field through `x.realname3`. The authored AST still retains `foo`
and its identifier-alias binding; the resolved view exposes the computed name
and declaration reference. No source text is regenerated and reparsed.

`N` comes from the enclosing applied module. The identifier alias needs no template
parameter list of its own. `$` retains its existing validation-input meaning;
it is not implicitly an iteration index or name-generation input.

`decimal(N)` illustrates a required explicit, deterministic integer-to-string
operation; it is not a function currently admitted by the constant evaluator.
Reuse the shared evaluator and validated StringValue contract. No implicit
number/string coercion or arbitrary host-function execution is proposed.

## Proposed binding model

1. Collect identifier-alias declarations into a lexical name environment, retaining
   the name-expression AST and declaration scope separately from entity symbols.
   An alias declaration's own binder is not substituted.
2. When enclosing arguments are bound, evaluate the expression in that captured
   environment. Keep a dependent expression pending until its inputs are known.
3. Require a string denoting exactly one valid GARNS identifier. Apply the shared
   NFC/prohibited-character rules, then the language's identifier rules. A string
   containing a dot, whitespace, an invalid initial character or a reserved word
   must not become a path or inject syntax. Do not silently sanitize it.
4. Resolve a use of the visible identifier alias to its computed identifier at
   declaration-name or reference-name positions. Construct the applied scope's
   effective symbol table before ordinary member lookup and collision checking.
5. Bind references to those resulting declarations normally, retaining instance,
   template bindings and source provenance. Consumers never recover identity by
   parsing a generated name.

The template's shared declaration AST and symbol inventory must not be renamed
in place. Applying `Fields::<3>` and `Fields::<4>` produces independent effective
names while preserving shared syntax. Two separately created `Fields::<3>`
components also remain distinct instances.

The source spelling `foo: Integer` intentionally uses the name generator; it is
not a second identifier-alias declaration. Identifier aliases are a separate
compile-time name-binding category, not an ordinary field named `foo`.
After expansion, the actual field occupies the normal field namespace.

Within the alias's lexical scope, using its spelling in a name position means
the computed name. It cannot simultaneously mean an unrelated literal name
with that spelling. Propose rejecting ambiguous alias declarations/shadowing
rather than inventing silent precedence. Settle exact nested-scope shadowing
before implementation.

The name-expression RHS uses ordinary value lookup for captured parameters.
An identifier alias is not implicitly also a string value. Alias-to-alias name
composition or separately templating an identifier alias is not required for
this first proposal; if added, it needs explicit lookup and cycle semantics.

## Scope and references

An alias is usable only where its lexical binding is visible. In the example,
both the field declaration and predicate are inside the module, so both uses
refer to the same name generator. A caller outside that scope can use the final
member name if known; importing/exporting name generators is a separate surface
to decide, not implicit textual macro expansion.

Apply substitution to semantically identified name positions, including member
path segments where an alias is visible. Do not rewrite comments, string
literals, historical migration addresses, keywords or arbitrary source tokens.
A computed identifier supplies one path segment, never an entire qualified path.
Do not reapply identifier-alias expansion to the generated result as if it were
fresh source; otherwise an output matching another alias could expand unexpectedly.

Collisions are checked in the resulting ordinary scope: two aliases producing
the same field name, or a generated field conflicting with a fixed field, are
errors. Report both declarations, their name expressions, bound arguments and
the effective name. Do not add suffixes automatically.

## Relationship to recursive record generation

This proposal solves the naming part of the earlier exploration. It does not
introduce record inheritance, structural field spreading or subtyping.
If record extension is separately designed, each recursive application could
capture its index, compute a distinct name, and select an intent/predicate through
the existing shared specialization mechanism. A base specialization would stop
the recursion; invalid counts/cycles and compiler limits remain diagnostics.

Fields with different computed names can have different specialized value
predicates. Template eligibility guards and runtime value predicates remain
distinct. The backend still decides physical storage, flattening and naming.

## Implementation outline and acceptance evidence

First review the lexical binding/visibility rules and choose the keyword. Then
add one identifier-alias declaration and effective-name binding service reused
by declaration adapters. Integrate it after template binding and before the
affected scope is finalized, without duplicating selection or value evaluation.
Inventory every relevant identifier position; do not claim universal support
from a field-only implementation. Earlier dependent lookups must be deferred
rather than cached as permanent missing-member failures.

Initial evidence should include:

- The example above resolving both declaration and reference to the same field.
- Two applications with different indices and two creations with the same index.
- Captured/defaulted arguments and an expression pending until outer binding.
- Invalid/non-string names, reserved words and generated-name collisions.
- Forward references and dependent member lookup after names become available.
- Lexical visibility and the selected shadowing policy.
- Authored AST/provenance preservation and no mutation of a shared template.
- Consistent observable behavior across supported resolver entry paths.

## Review decisions

These are proposals for discussion, not accepted language decisions. The review
package is [IdentifierAliases-ReviewBrief.md](IdentifierAliases-ReviewBrief.md).
The accepted concepts/template implementation and CST v2 provide the reference
baseline; this feature does not require reviving the old AST.

| Decision | Proposed starting point | What review must resolve |
|---|---|---|
| Keyword | `aliasid foo = expression` | Choose `aliasid` or `alias_id`; specify declaration terminator consistently with existing declarations. |
| Nested shadowing | Reject identifier-alias shadowing and ambiguous uses of its binder; permit the intentional generated declaration such as `foo:Integer`. | Precisely distinguish ordinary literal declarations, references, enclosing aliases and nested aliases. Decide whether unrelated namespaces can reuse a spelling. |
| Export/import | Keep name generators lexical for the first version; public generated entities remain accessible by their computed names. | Whether lexical-only use suffices; if generators can be exported, define qualified access, capture and import rules explicitly. |
| Name positions | Start with declaration binders and member/reference path segments. | Enumerate supported positions, including template formals, named arguments, static labels/keys and target metadata. Decide explicit exclusions and diagnostics; do not promise every identifier from a field-only example. |
| Integer conversion | Explicit `decimal(IntegerValue)` returning StringValue; no implicit coercion. | Select spelling and ownership in the shared constant evaluator. Define base-10 ASCII digits, zero, negative sign, arbitrary precision, wrong-kind errors and non-locale behavior. |

The current grammar's ordinary `NAME` token admits ASCII letters/underscore,
followed by ASCII letters/digits/underscore. Unicode StringValue support does
not itself extend identifier syntax. Review must preserve that distinction and
define reserved-word admission against the intended identifier role.

### Minimum review traces

| Trace | Required result or question |
|---|---|
| Apply `Fields::<3>` and `Fields::<4>` | Independent effective names `realname3` and `realname4`; shared authored syntax unchanged. |
| Create `Fields::<3>` twice | Same computed spelling, separate component identities and per-use provenance. |
| Nested reference `x.foo` in the declaring module | Alias binds lexically, then member lookup uses the generated segment; receiver identity is retained. |
| Outside reference `row.realname3` | Ordinary member lookup; no access to an unexported name generator is required. |
| Output equals another alias's binder | Treat output as the final segment; no recursive textual expansion. |
| Alias captured before its outer argument is known | Pending until bound; no cached permanent missing-name error. |
| Two generated names, or generated and fixed names, collide | Hard collision diagnostic with both origins and effective name; no automatic suffix. |
| Call/index/application used where a static name is required | Existing static-path admission remains enforced after name expansion; aliasing cannot inject syntax or erase suffixes. |
| New static spelling fails during candidate substitution | Decide exactly when a dependent evaluation failure can reject a candidate; independent malformed declarations and selected-body errors retain existing hard-error barriers. |
| Forward reference, recursive declaration or name-expression cycle | Define ordering and cycle behavior without mutating a shared scope or inventing an eligible name. |
| Generated binder equals the alias's own spelling | Decide whether valid nonrecursive final output is permitted; do not accidentally treat it as an expansion cycle. |

A small non-recursive module example should prove the binding model before any
combination with future record inheritance. Expected outcomes that depend on an
open decision must remain labelled as such until selected; review findings do
not silently adopt a language policy.
