# Identifier aliases exploratory review brief

Status: **withdrawn, 30 October 2026.** The operator superseded alias ID and
requested that it not be implemented. No independent review was dispatched.
This brief is retained as history only; its former review instructions and next
steps are inactive. See IdentifierAliases-DRAFT.md for the supersession notice.

## Historical review package

## Requested outcome and authority

The operator proposed a lexical identifier alias that computes a logical name
from enclosing module/template arguments and is used in ordinary identifier
positions. The operator requested that it remain a draft, then authorized
updating examples and assembling a review package with its open choices called
out. No compiler changes, new template algorithm, recursive record extension or
physical database naming feature is requested here.

Editable scope: IdentifierAliases-DRAFT.md and this brief. Compiler, tests,
canonical grammar, native runtime, shared template/value services, graph and
external projects are reference-only. Synthetic examples only. No review verdict
is claimed, and no independent reviewers have been dispatched by this package.

## Baseline and terminology

Concepts and native LALR integration passed Gate C at member
`00aeb355f2d0428795a28c1b8979fa8d1394fcd5`, workspace
`47afa19121d5a2fa4b244a5c4f7f824b112b8513`; see Concepts-GateC-Verdict.md.
Current public syntax and contracts: TEMPLATES.md, LALR-CST-Contract.md,
garns/grammar.lark, and the accepted value/template documents. Older design
examples without `::<...>` are historical, not the current application syntax.

An identifier alias supplies one logical identifier segment. An entity alias
refers to an existing entity. Target naming/scoping affects backend naming.
Migration addresses refer to a saved baseline. These are different contracts.
The proposed `decimal` conversion and `aliasid` declaration are not implemented;
examples containing them are future-feature illustrations, not parser fixtures.

## Decisions to examine

The draft's Review decisions table enumerates five choices: keyword/terminator,
shadowing, export/import, supported positions, and integer conversion. Proposed
starting points are recommendations, not operator selections. Review should make
the tradeoffs concrete and identify any additional decision needed for a coherent
binding model. It should not manufacture implementation acceptance by assuming
all proposed defaults were chosen.

In particular, test whether a lexical generator can unambiguously name a
field while retaining ordinary entity lookup, how a qualified member's segment
is selected, and whether a full name-position inventory can be implemented through
one shared effective-name service across both frontend routes. Reserved words,
ASCII identifier validation, pending dependencies, static-only roles and source
provenance require explicit treatment.

## Suggested independent review axes

If a review loop is subsequently requested, use the review-loop skill and its
canonical prompt template against an exact committed draft revision. At most two
peer-blind reviewers; maximum two remediation rounds. Do not launch a third axis.

- Consistency plus Surface: read examples cold; distinguish settled semantics
  from proposed choices; check syntax, lexical visibility, shadowing, captures,
  qualified path segments, entity aliases and full name-position inventory.
- Safety: trace pending names, collisions, forward references/cycles, rejected
  candidates, selected-body errors, shared-AST immutability, cache identity,
  receiver-specific lookup and graph provenance. Challenge broad exception
  suppression or textual substitution as implementations of this design.

Both axes should trace requested outcome and scope to the operator instructions,
identify a localized supported route, and separate optional future work from
necessary prerequisites. Use the draft's minimum traces as a floor, not a ceiling.
A finding should state the concrete conflicting outcome or missing semantic
choice, its consequence, and the smallest clarification needed.

## Readiness and next step

The package is ready for exploratory review of the model and open decisions.
It is not a language freeze or an implementation plan. First choose or resolve
the explicit policy questions; a later settled review can assess whether the
completed specification is precise enough to implement. No source changes,
builds, dependency additions or benchmark runs were needed to prepare it.
