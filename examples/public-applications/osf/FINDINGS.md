# OSF source and frontend findings

These findings do not authorize changes to OSF, dependencies or the frontend. The corpus remains
inside the OSF example directory; all referenced implementations are read-only.

## Nested assembly module-argument identity (confirmed frontend IR limitation)

The supported strict checker admits the following synthetic pattern:

```garns
module Core {
    record Row { id: Integer }
    resource Rows of Row { identity(id) supplied }
}
module Dependent<module C: Core> {
    record Link { id: Integer identity owner: identity<C.Rows> }
    resource Links of Link { identity(id) supplied }
}
assembly Program {
    instance core = Core
    instance dependent = Dependent<core>
}
instance outer = Program
world Selected { assembly outer }
```

Resolving `outer.core.Rows` yields the instance path `(outer, core)`. Resolving the identity target
of `outer.dependent.Links.owner` yields `(core)`, with the same resource declaration and empty
resource environment. The module actual was captured relative to the assembly declaration and
did not acquire the enclosing instance prefix. This is observable in `Ref.identity()` and the
stronger source-accounting selected-reference audit; it is not merely a different unused binding
in the environment. The OSF composition initially reproduced 53 such addon reference mismatches.

The canonical corpus uses the admitted finite workaround: select `OsfApplication` directly in the
world, without a redundant `instance app = OsfApplication`. Mapping paths are consequently
`OsfApplication.core...` and `OsfApplication.addon...`. Sibling actuals and selected resources now
refer to the same instance path. Explicit global canonical instances exposed by `public shared
inherit ... using ...` were also probed successfully, but that additional structure is unnecessary
for this single assembly.

A separate frontend follow-up should inspect assembly-instantiation rebasing of module actuals,
while preserving intentionally global shared references. That improvement is outside corpus scope
and does not block this corpus. No compiler or grammar code was changed. This limitation is
separate from physical-index/ORM-layout gaps in `mapping.json`.

## Source validation behavior

`osf/models/validators.py:RegistrationResponsesValidator.FILE_REFERENCE` uses `regex` and `iri`
format annotations, while its Draft7 invocation does not supply an explicit format checker.
`regex` is not the standard `pattern` keyword. Source URL validation cannot be promised merely
from those annotations. The inventory preserves the declared facets and their validation locus;
no stronger unconditional database constraint was invented.

`api/base/schemas/education-schema.json` and `employment-schema.json` repeat the `endYear`
dependency property. Ordinary JSON decoding keeps the last value (`startYear`), shadowing the
prior `ongoing` dependency. The inventory records effective decoded semantics and the authored
helper contracts preserve this distinction. Reviewing intended URL/profile validation would be
separate upstream work; neither finding blocks current persistence-schema discovery.

## Defaults and validation rationalization

The former renderer generated a hashed host method whenever a default was not recognized. This
included the literal `-1`, source enum constants and constant-returning list/document factories.
It also represented abstract uniqueness and multi-field document identity as single-value Boolean
validators. Those were authoring defects: declarations that passed the frontend did not implement
the claimed behavior. The OSF renderer now emits reviewed constants and direct predicates, names
genuine application dependencies, and records unimplemented rules as gaps. No source facts were
deleted to improve the reported coverage.

`CollectionSubmissionAction` in `osf/models/action.py:83-85` uses `IntegerField` with
`char_field_choices()`. `ModerationEnum.char_field_choices` in `osf/utils/workflows.py:12` yields
lowercase member names, not integers. This is a confirmed source declaration mismatch; its effect
on particular application call paths requires upstream runtime investigation. The corpus retains
integer carriers and records three choice gaps. Fixing OSF or silently coercing these choices is
outside this task; the mismatch does not block truthful schema accounting.

Some choice expressions are populated dynamically, and the source inventory's enum list omits
indirectly derived enums. The renderer reads literal moderation members from the pinned workflow
source and records that additional evidence. Remaining dynamic choices stay explicit gaps. A
broader enum-discovery improvement is separate work, not a reason to generate opaque validators.

`now` is a required write-time value in the revised examples. The frontend checks the binding's
name and type but does not implement a clock or validate the binding lifetime. Runtime lowering
must refresh it at each relevant evaluation. The existing modification assignment also does not
express django-extensions' `update_modified=False` bypass. Exact save-path semantics remain a
lowering obligation. This does not block static schema validation.

The known mailing-list default has a spaced JSON key that the present object-literal syntax cannot
express. It remains a named supplied value with its exact constant in the source comment and
README. Runtime lowering must preserve the source's fresh container behavior. The grammar was
not widened as part of this cleanup.

Physical indexes, abstract/shared-owner key bindings and metrics' deterministic ID derivations
are separately counted gaps. Concrete resource keys remain declared. A uniqueness guarantee
needs the owning relation and transaction semantics; a document ID computation needs all its
components. Neither is fulfilled by an invented `validate(value)` method. These limitations
matter to a future executable lowering but do not prevent an honest static representation.
