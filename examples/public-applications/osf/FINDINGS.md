# OSF source and frontend findings

These findings do not authorize changes to OSF, dependencies or the frontend. The corpus remains
inside the OSF example directory; all referenced implementations are read-only.

## Historical nested assembly identity limitation

The earlier assembly-based composition exposed a frontend identity-rebasing limitation for
nested module arguments. The rewritten selected world creates the core and its dependents
in one composition body, preserving the same core component for all references. The old
assembly-specific reproducer is historical evidence, not a claim about this new syntax.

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
