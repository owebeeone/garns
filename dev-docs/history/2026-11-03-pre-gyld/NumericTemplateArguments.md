# Numeric template arguments and reusable bounded predicates

Status: follow-up design note, 28 October 2026. The user requested recording this
example and the work needed; this note does not implement numeric arguments or
applied-template aliases. Scope is this development note. Compiler, backends,
migrations and external dependencies are reference-only for this note.

## Motivation

The public application examples repeat text-length intents and predicates for
different limits. A module parameterized by a numeric bound could supply one
reusable predicate definition instead of separately naming every length variant.

GARNS already admits `value` template parameter declarations. The missing feature
is supplying numeric literals as template arguments, preserving their concrete
values during binding, and making them available to the instantiated predicate
and eventual IR. This is an extension to existing templates, not a new template
system.

## Worked example

The module contains only a pure predicate:

```garns
module TextLengthLimit<value N: Integer> {
    public predicate accepts(text: Text) =
        length(text) <= N
}
```

`value` is the parameter-kind keyword, `N` is the parameter name, and `Integer`
is its type. These form one parameter declaration. The predicate has its own
explicit argument, `text`; it does not use an implicit validation input.

Desired use, with **proposed syntax that is not yet supported**:

```garns
module Example {
    alias TextLengthLimit<256>.accepts as accepts256

    public intent ShortText: Text
        requires accepts256($)
}
```

The template argument fixes `N` at 256. The alias names the predicate from that
applied definition. It must not create a component or allocate storage: the
predicate needs only its bound argument, not a selected resource owner. The user
specifically distinguished this from `create`. Extending `alias ... as ...` is the
proposed spelling; `using ... as ...` was discussed as another way to express the
idea, not selected as an implemented grammar feature.

`$` denotes the text being validated by the intent constraint. It is a bound
expression marker, not textual substitution. Its implementation is a separate
change from numeric template arguments. Ordinary explicitly declared parameters
named `value` remain legitimate names.

The corresponding direct parameterized-intent form is:

```garns
module Types {
    public intent BoundedText<value N: Integer>: Text
        requires length($) <= N
}
```

Its intended application is `Types.BoundedText<256>`. Supporting numeric arguments
should work through the shared template machinery for the admitted declaration
kinds, rather than special-casing text lengths or modules alone. Changing the
built-in spelling to `Text<256>` is a separate decision.

## Current evidence

A focused parser probe accepted the parameterized intent declaration and a
type-parameterized record. It rejected the numeric argument in
`BoundedText<256>` at `256`. This is syntax evidence, not proof of complete
value binding or predicate enforcement.

The current `type_arguments` production admits type expressions, which include
named references but not numeric literals. Existing value-parameter admission
handles selected value-like references. The implementation needs a representation
for concrete numeric arguments; simply accepting a number in the grammar is not
sufficient.

The current alias production accepts a path, not an applied template followed by
a member selection. Therefore the module/predicate example has two separable
follow-ups: numeric argument binding and aliasing a member of an applied definition.

## Implementation work

1. Admit integer literal template arguments without confusing template delimiters
   with comparison expressions. Start with exact integers; arbitrary constant
   expressions, floating-point arguments and runtime-dependent arguments are not
   implied by this note.
2. Bind each argument according to its formal kind and declared type. Preserve
   its exact integer value and source location. Reject a numeric argument where a
   type or component is required; do not represent all numbers merely as the
   shared `Integer` type.
3. Carry concrete values through forwarding, substitution and applied-definition
   identity. Different bounds must remain distinguishable; equivalent integer
   values should not become different bindings merely because of source spelling.
   Preserve ordinary nominal type and selected-component distinctions.
4. Resolve the predicate body in its bound environment. The eventual typed IR must
   retain the concrete bound so a lowerer can inspect the actual length predicate
   without reparsing source or receiving an unresolved parameter name.
5. Add applied-definition member aliasing for the worked example, preserving
   visibility and bindings without component creation. This does not authorize
   definition-only access to storage that requires a selected owner.
6. Add focused positive and negative tests: different bounds, forwarding, concrete
   substitution, wrong argument kind/type, missing arguments, alias resolution and
   no accidental component allocation. Check the predicate boundary at the limit
   and above it when executable validation/lowering is available.

The numeric bound is fixed for a concrete application of the definition. The text
being checked may arrive at runtime. A limit read from mutable customer settings
would require runtime validation rather than becoming a fixed schema parameter.
The valid domain for a particular bound (for example whether zero is allowed and
negative lengths are rejected) belongs to that definition's contract, not to a
blanket prohibition on negative integer template arguments.

## Lowering boundary

The IR retains the logical predicate and bound; the backend decides how to enforce
them. Recognizing a length restriction may support a physical character limit or
a check constraint only when character counting, null handling and rejection
behavior agree. Numeric argument support alone does not certify database lowering.

This follow-up does not implement general migrations, numeric template defaults,
value-based specialization or unrestricted compile-time evaluation. Those can be
scoped separately as concrete requirements arise.
