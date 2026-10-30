# Findings outside corpus implementation

## Ordinary expression call checking is weaker than collection checking

A synthetic follow-up probe declares a generic module with a nested signature whose
method maps its Native parameter to its Stored result. Instantiating it as Text/Integer
and Integer/Text preserves the correct argument and result types in the resolver.
There is no demonstrated loss of the enclosing template arguments.

However, an ordinary predicate calling the method with a Boolean instead of Text
was accepted, as was applying length to its Integer result. Ordinary expression
resolution does not establish the same argument/operator compatibility guarantees
as the typed collection-expression pass. A successful ordinary check must not be
reported as proof of those call-site type guarantees.

Impact: this does not block the field contract's lexical template capture, but it
limits what compiler acceptance proves about consumers outside collections.
Suggested follow-up: define and implement consistent ordinary call-site argument,
arity and operator checking, with synthetic positive and negative tests. This is
a separate frontend change; this follow-up only clarifies the contract and verifies
its actual substituted types. No compiler or grammar implementation was changed.

## Scope/identifier validation baseline mismatch — resolved by separate promotion

Historical observation at initial corpus delivery: the reset implementation exposed
`make_parser`, `parse_text`,
and `tree_document`; `tests/test_parser.py::test_positive_syntax_independent_of_meaning`
explicitly accepts unresolved/illegal semantic references. The quantifier-scope
test checks CST grouping. The implementation package then contained no name resolver.
The archived validator's owner confirmed that it had not yet been
promoted into that reset implementation. This reconciled the initial expectation
that a current parser route also validates scoping and identifiers. The archived
implementation was not imported, run, or used as a corpus dependency.

Resolution: a separate task has since promoted the supported semantic frontend,
documented in `../../FRONTEND_PROMOTION.md`. The corpus now uses `python -m garns
check` per application. The earlier missing-validator finding is superseded;
the corpus task neither imported archived implementation nor modified the new
frontend. Current admitted validation and dependent obligations are recorded in
coverage.json and REVIEW.md. Runtime execution remains outside this check.

The syntax-only commands still deliberately admit unresolved names. They are
retained for syntax regression and are no longer presented as the compiler gate.

## Selected-family aliases in a joined generic query

Independent review reproduced a frontend limitation while repairing Plane.
`Bundle.S` and `Bundle.Work.S` refer to the same injected scalar module, but
comparing an assignment's assignee with an actor typed through `D.S.UserId`
produces `E_COLLECTION_TYPE` in the joined query below. Removing the join and
projecting `assignment.issue.id` instead passes with `complete=true`.

```garns
module Scalars {
    public intent UserId: Text
    public intent IssueId: Text
}
module RowsModule[module S: Scalars.Surface] {
    public record Issue { id: S.IssueId }
    public resource Issues of Issue { identity(id) supplied }
    public record Assignment { issue: identity<Issues> assignee: S.UserId }
    public resource Assignments of Assignment { identity(issue, assignee) natural }
}
module Bundle {
    instance S = Scalars
    instance Work = RowsModule<S>
}
module Actions[module D: Bundle.Surface] {
    requires context actor: D.S.UserId
    query Assigned() {
        from D.Work.Assignments as assignment
        join D.Work.Issues as issue on issue.id == assignment.issue.id
        where assignment.assignee == actor
        show selectedIssue = issue.id
    }
}
assembly App {
    instance Data = Bundle
    instance Action = Actions<Data>
}
```

Impact: equivalent selected-family paths can be rejected when a generic read
joins another resource. The Plane schema now anchors its actor and project
types through the resource-owning `D.Work` module. It retains the query, nominal
UserId intent, actual dependency instance, and source cardinality; no new unique
constraint or Text conversion was introduced.

Suggested follow-up: independently inspect nominal selected-family preservation
in joined expression analysis and add a minimal regression. This does not block
the repaired corpus check. The compiler is reference-only in this task, and no
frontend implementation change was made.

## Unverified report claims

The supplied candidate report asserts common PostgreSQL/MongoDB/Redis/Celery
architectures and precise table/collection ranges. Those statements are hypotheses,
not acceptance criteria. Per-app READMEs record source-backed corrections and
distinguish optional integrations from jointly required stores. No tables or
collections were added solely to match the report.

Impact: the report cannot support claims of full source fidelity or common runtime
requirements. This does not block independently inspected, declared source-profile
schemas. Suggested follow-up is to revise the report from the pinned inventories;
the report outside this repository is not modified by this task.

## Source reuse uncertainty

Some candidates do not contain a verifiable license grant. Their assessments
identify the exact evidence, retain factual source inventories, and independently
express source-informed persistence schemas without copying source expression.
Missing license evidence is a limit on assuming permission to copy upstream
expression, not a verified defect in the application or a prohibition on observing
public model facts. This does not block public-source assessment or an original
model of independently stated relationships. Close translation or upstream code
reuse would need a separately established permission basis.

## Comprehensive native storage policy expression

Observation: the expanded inventories expose source guarantees with no equivalent
native GARNS production, including physical index definitions, alternate unique-key
reference endpoints, SQL ON UPDATE actions and referential timing. Exact owning
facts and current declarations are identified by each mapping; see
[SEMANTIC_LIMITS.md](SEMANTIC_LIMITS.md) for the per-application matrix. Provider
contracts and source behavior are classified separately from native limitations.

Impact: this blocks a claim that `.garns` alone captures every backend guarantee.
It does not block comprehensive field-level source accounting or static admission
of the current logical schemas. Inventory JSON remains audit evidence, rather than
an undeclared second schema input for future lowering.

Suggested follow-up: separately authorize native storage/index and relationship
policy amendments, with source-independent feature tests and explicit lowering
boundaries. Discovery of these needs does not authorize compiler, grammar or runtime
changes within the public-corpus task. The corpus preserves the facts and exact
limits instead of weakening source semantics to obtain a passing check.

## Corpus validation cost (optimization opportunity, 27 October 2026)

The revised five-method corpus campaign took 631 seconds. It independently parses
all authored files, parses declarations again for inventory accounting, and loads
selected families through the supported content-addressed frontend cache. Reusing
valid cache entries reduces duplicate frontend parsing; it does not replace syntax
or declaration-target checks. A future shared parsed-document interface could reduce
repetition. This is a test/tooling optimization opportunity, not a correctness defect
or a blocker to the rewrite; no dependency or parser infrastructure change is made.
