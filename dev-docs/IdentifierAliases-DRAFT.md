# Computed identifier aliases

Status: exploratory design draft, 29 October 2026. Documentation only. Keyword
spelling and the detailed binding rules below are proposed for review, not
accepted language features. Compiler, backend and the parallel template/value
implementation are reference-only; no code changes are part of this draft.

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

For `Fields<3>`, the record declares `realname3: Integer`, and the predicate refers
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
in place. Applying `Fields<3>` and `Fields<4>` produces independent effective
names while preserving shared syntax. Two separately created `Fields<3>`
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

Open design points: keyword spelling, nested shadowing, export/import of identifier
aliases, exact supported name positions, and the explicit conversion API. A small
non-recursive module example should prove the binding model before combining it
with any future record-inheritance feature.
