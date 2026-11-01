# Rust resolver Phase 4: implementation log

Status: in progress in the existing variadic lane. No acceptance or review verdict.
The approved RustResolver implementation plan and variadic language rules remain
the authorities. The Python frontend is reference-only; no entry point was switched.

## Evaluator and source constraint connection

The preceding Phase 3 log records the exact-value evaluator, H6 indexing, sequential
formation and the measured query replay. Source admission now also checks module
surfaces, public formal requirements (including H2 family signatures), dependent
formal constraints and selected constant identities. Family views retain their
formal declaration, and check result surfaces after completion with that formal's
arguments/defaults, including packs. A mismatch uses `E_FAMILY_RESULT_SURFACE`.

The declaration-time pack walk now scopes a family's nested pack over its own
result-surface contract and keeps it out of the enclosing body. Tests cover both
directions. Structural proofs use interned term pairs, coinductive in-progress
checks and a transactional result cache: nested provisional successes are published
together only if the enclosing proof succeeds. A 256/1,024-member test counts one
member check per member and no second walk for the same completed proof.

Richer callable, collection, target/role and inherited contracts still need their
later services; unsupported contracts remain explicit failures.

## Explicit-mode conditions and concepts

The new condition adapter delegates Boolean/value operations to `garns_values`.
The evaluator validates explicit `supports(...)` / `evaluate(...)` modes before
short-circuiting. `evaluate(...)`, primary local/family guards, candidate local
guards and concept application are connected. Concepts retain in-progress/done
memo states and evaluate selected specialization bodies; defaults and recursive
value arguments use the same binder/evaluator as other applications.

Authored tests pass for positive/negative candidate guards, primary fallback,
`requires all` before specialization, explicit-mode rejection, short circuit,
recursive countdown concepts, defaulted Boolean concept arguments and cycle cleanup.
Specialization clauses now reject duplicate guards and `requires all` on a candidate.

At this checkpoint the resolver's focused source suite has **51 passing tests**;
the combined template/kernel/replay/pack run passes **77 tests**. This extends the
earlier full Rust run in the Phase 3 log; it is not a new full-suite total.

## Required continuation

`supports(...)` still reports `E_CONSTANT_UNSUPPORTED` when reached. It requires
causal use evidence and immediate-context/body boundaries, independent-subtree
validation, and transactional observable effects; catching arbitrary diagnostic
codes would incorrectly conceal independent declaration or selected-body errors.
Source non-deduced replay also still needs these causal rejection rules. Per-use
provenance and capture-site notes remain separate from canonical term identities.

Full evaluator/condition parity, contextual query replay, module composition,
graph/report/CLI integration, depth measurements and the plan's settled review
gates remain unfinished. Continue implementation after this checkpoint.

## Continuation: separate use evidence and bounded reference probes

`templates/uses.rs` now separates argument uses and capture sites from semantic
term IDs. Evidence joins are interned DAG nodes with cached positive/negative
membership; use packs keep shared slices. Immediate-context boundaries retain
their current token in O(1), and a selected-body boundary blocks an outer rejection
context. Three tests cover those semantics, hard resource/unsupported/ambiguity
failures, 10,000-element provenance-tail peeling without element comparisons, and
256/1,024-node evidence membership growth.

The first source bridge handles bare and dotted-reference `supports` operands.
It decorates the same head/member dispatch used by ordinary resolution. A failed
lookup at the authored member step gets that receiver use's evidence; an error
from forming a reached declaration retains its own source identity. Internal CST
node identity is not emitted in reports or included in canonical term identity.
Source tests distinguish `M.Key` failing because the supplied module lacks Key
(false probe) from a reached `type Key = Unknown` (hard `E_NAME`). Another test
uses the same module term through `M` and `Known`: only the former carries the
current probe's evidence, so the latter's independent failure stays hard.

This is deliberately an incomplete source bridge: expression, application, index
and alias probe operands still report unsupported. Their argument/operand uses,
independent-sibling validation and transparent-alias propagation must be connected
before removing those explicit failures. The current source bridge does not yet
provide candidate rollback/report/graph evidence or the full substitution contract.

## Continuation: noncomputing expression validity and alias references

`garns_values::validity` now checks expression types without evaluating operations.
It shares the native CST views and delegates semantic references to the use adapter.
Flat list type identities refine nested unknown element shapes without recursive
shape comparison. Every operand is checked before a dependent failure escapes;
an independent invalid sibling takes precedence. Host diagnostics use the existing
opaque `EvalError.cause` field so their original code and position survive that pass.

Source tests cover `supports(1 / 0)` succeeding without computation, the distinct
unsupported `evaluate(1 / 0)`, type entities failing value operators, nested-list
refinement, dependent list mismatches rejecting a candidate, and independent
operand errors in both source orders. A 256/1,024-element test checks linear
validity-node counts. Application, index and alias *probe* references still need
their causal argument-use adapters; these remain explicit unsupported failures.

Alias query references now retain their authored declaration/application separately
from their resolved target. Binding and constant lookup consume that target through
a cached ID lookup; raw alias-reference identity is still available for the adapter.
The context-free Phase 3 replay improved to **1,662 / 1,701**, with 39 differences
(32 unavailable projections, six diagnostics, one identity/outcome). Setup outcomes
remain separate. Transparent variable/type alias patterns retain deduction; opaque
value-expression aliases keep source-prefix recipes and replay after other captures.
Recipe detection uses cached per-term flags and shared pack-prefix counts.

## Test organization direction

The operator requested goldens where they remove repeated bespoke setup and
assertions, while retaining direct tests for invariants. There is now one small
source/expected-output runner under `native/resolver/tests/template_goldens.rs`:
five reviewed synthetic fixtures have **21 observable query results**. They cover
forwarding, zip/empty packs, family/application distinction, defaults and forwarded
contracts, family-pattern ordering, alias deduction/replay and recursive peeling.
The `.expected` text was written intentionally; there is no bless/update mode or
exported serialized IR. The helper renders only closed argument/value summaries.

Eight repetitive source-test functions were consolidated into these fixtures.
The zip and peeling counter tests load the same source files and retain direct
counter assertions. Identity, capture provenance, exact diagnostics, causal failure
boundaries and complexity tests remain direct. Shared parse/session setup moved to
the small `tests/support` helper. This changes test-method counts without removing
the semantic examples; report fixture cases/query results separately from method
counts and from the 1,701 Python replay queries.

## Continuation: transparent alias probe uses

The reference-use bridge now follows non-template aliases over ordinary reference
paths and closed constant expressions. It shares the ordinary alias-target decoder,
head/member dispatch and values evaluator. Alias-use memoization is keyed separately
by declaration, environment and probe token; each occurrence keeps its own site.
Member dispatch still checks visibility before following the alias. Lookup failures
from a transparent alias retain the evidence of the failing reference, while errors
from reached ordinary type bodies remain hard.

Two direct source tests check causal versus independent paths through an alias,
including identical receiver terms, exact error line and cycle cleanup. A sixth
reviewed golden fixture covers ordinary alias lookup, type-mismatch rejection and
forwarded reference aliases. The fixture set now contains **26 query results**.
Alias templates, dynamic arithmetic in an alias body, applications, calls and indices
still require the broader argument/value-use adapter; they remain unsupported in
probes. Observable-effect rollback and the full immediate-context service are not
claimed complete.

## Continuation: causal value formation inside aliases

Transparent alias expressions now have a value-use host over the same exact
evaluator. It records evidence from references actually evaluated, including a
failed lookup's own evidence. Evidence traversal caches only complete subtrees;
an unvisited reference is not cached as permanently absent before validation can
reach it. Dependent failures also run the noncomputing validity check so a closed
invalid operand cannot hide behind an earlier dependent failure.

Direct tests retain hard errors for independent Boolean operands in either order,
mixed values, unknown names, unsupported arithmetic and closed member paths.
Arithmetic formation counts grow linearly at 256/1,024 operands. The reviewed
alias fixture now includes successful arithmetic, its value and a dependent
type mismatch. Together with a specialization through a family alias, the six
golden fixtures now contain **30 intentionally written query results**.

Calls and indices in causal alias expressions, alias-template probes, generic
argument/default evidence and full observable-effect rollback remain incomplete.
These paths still fail explicitly rather than borrowing unrelated receiver
evidence. The full Phase 4/R3/R4 acceptance claims remain pending.

## Continuation: causal source arguments and defaults

The source binder now optionally decorates the same positional/default schedule
with argument uses. A separate persistent use environment stores use IDs, never
metadata indexed by semantic term or environment alone. Its positive and negative
binding lookups compress shared prefixes. Completed application uses retain their
own bound-use environment, so transparent alias templates can forward arguments
and resolve sequential defaults without treating a newly written literal as a
substituted argument. Category evidence is separate from value evidence: the
declared module-to-type mismatch and fixed authored arity stay hard.

Application construction and body selection are shared with ordinary resolution.
Selected ordinary type/concept bodies enter the explicit body barrier. Transparent
alias evaluation retains operand evidence; unused arguments cannot soften a closed
failure. On a dependent supplied-argument failure, the same scalar former checks
written siblings for independent name, value-type and kind/signature failures.
Prefix-dependent structural constraints and defaults whose prefix could not be
completed are not speculatively replayed. Active alias expansion is keyed by its
semantic declaration/environment as well as the separate memo key, so recursive
applications cannot evade cycle detection by constructing fresh use environments.

Three direct tests cover the same module term supplied through a formal versus
written explicitly, certain kind/arity errors, and independent later arguments.
The direct cycle test also covers an alias-template cycle. A fourth infrastructure
test checks use-environment shadowing and 256/1,024 prefix work. The seventh reviewed
golden fixture adds 11 results for nested forwarding, defaults, identity aliases,
value application and member aliases on applied modules. Including the two closed
constant-index alias results, the fixtures now contain **43 query results**.

Focused checks pass (seven causal source tests, four evidence/environment tests,
one runner over seven fixtures). Fresh replay before this argument extension was
**0 / 1,458 core differences**, **1,662 / 1,701 template matches** and 39 differences
(32 unavailable, six diagnostic, one identity/outcome). Setup diagnostics are kept
separate; the latest replay retained them for 35 programs.

Captured expansion uses, family-view argument completion, specialization capture
uses, operand-specific indices, causal family guards, definition-time validation
and full observable-effect rollback remain incomplete. This is a functional
checkpoint, not a Phase 4, R3 or R4 acceptance claim.

## Continuation: captured packs, type proofs and constant index uses

Captured argument inputs can now carry shared use packs through the source binder.
The lexical expansion planner and element driver are shared with ordinary source
resolution; completed elements enter admission directly. A sole captured rest keeps
both semantic and use-pack tail slices. Per-array/token prefix counts answer tail
evidence queries after visiting each backing-array element once. The direct 10,000
element tail test checks those counts as well as the retained sites and zero tail
comparisons. Pack length evidence is separate from element payload evidence, so a
written two-element pack has a hard arity mismatch even if both elements depend on
a formal. A substituted pack's arity failure can reject the candidate.

Successful value uses also retain type evidence separately from payload evidence.
Declared value constraints supply type identity evidence; constraints depending on
an earlier type formal retain that formal's evidence. Noncomputing validity thus
keeps guaranteed Integer/Text mismatches hard while allowing actual-dependent type
mismatches to reject. The evaluator and validity host share successful reference
uses and failed reference results within one formation, preventing nested alias
operands from being formed again during validation. A 256/1,024 nested-alias counter
test checks that work, alongside separate pack/default counter checks.

Constant index uses call the same formed-operand index policy as ordinary constant
resolution. Fixed index arity and index-type evidence stay separate from receiver
length evidence. Negative indices depend only on the index; positive range failures
use the index and list shape. A list literal retains child uses over already formed
values, so selecting a closed element does not borrow an unrelated element's payload
evidence. Chained constant indices and indices through typed alias arguments work.

The source goldens now contain **61 results across eight fixtures**. Focused checks
pass: 13 causal source tests and the golden runner, with the four direct evidence
tests passing at the preceding captured-pack checkpoint. Full-suite and replay
refreshes follow this index change. The prior completed application checkpoint had
125 passing Rust tests and the same 1,662/1,701 context-free replay result.

Remaining work still includes independent validation beyond a failed receiver,
causal pack indices/zip length errors, family-view completion, specialization capture
uses and family guards, definition-time validation, observable-effect rollback,
remaining graph/CLI services and production depth verification. No gate acceptance
or resolver switchover is implied.

## Continuation: independent suffix operands, zipped lengths and family views

The reference-use bridge now checks independent written suffix arguments after a
dependent receiver or member fails. Known literal-list shapes can still expose a
fixed range/type/arity error when an element failed to form. An unreached template
can still supply an empty literal's expected type. Resource and unsupported-service
failures retain their hard result. Per-query use memoization keys syntax, scope,
semantic environment, probe token and use environment; it retains failures as well
as successes. Both successful and rejected 256/1,024 nested alias chains pass the
work bound without repeating operand formation during the checks.

Expansion planning now exposes its concrete sources separately from the shared
length check. The causal decorator supplies length evidence to that check: unequal
written lengths stay hard; unequal substituted lengths reject. The goldens cover
a zip across outer and inner captured packs, and a direct boundary test keeps a
written 1-versus-2 mismatch hard even when the elements are dependent.

Family-formal application now uses the same decorated source binder to complete
the formal's defaults, then the same formed-input binder to complete the supplied
family. Nested family views preserve their own use environment and forwarded
contracts. Application construction/body selection remains shared. Both causal and
ordinary completion reuse a sole captured pack's semantic tail; the causal path
also reuses its use-pack tail. It does not flatten and copy that tail to forward it.

The ninth source fixture checks a present/missing family member, formal default
precedence over the supplied family's default, defaults through a forwarded
contract, and empty/nonempty family packs. Together the nine fixtures now contain
**70 intentionally written query results**. The focused runner passes. Direct
kind/arity boundary cases now also cover a family formal. The preceding full index
checkpoint passed **131 Rust tests**; a full refresh follows these latest changes.
Fresh replay after the independent-suffix work remained **0 / 1,458 core
differences** and **1,662 / 1,701 template matches**, with the same 39 differences
and 35 separately retained setup-diagnostic programs.

Family-result surface diagnostics currently remain hard in this causal path;
they need proof-specific structural evidence rather than all supplied arguments'
evidence. Causal family guards, specialization capture uses, pack indices, pending
symbolic use packs, independent validation after an expansion-planning failure,
definition-time checking, observable rollback, adapter/CLI completion and production
depth validation remain in progress. No architectural/operator blocker is present.

## Continuation: evaluated primary guards

A false primary/family requirement evaluated in a causal application can now retain
the supplied operands causing its value. Closed false requirements remain hard,
including when another supplied argument is dependent. Family-wide requirements
are considered before fallback-local requirements, matching the shared selector.
This decoration is restricted to a requirement emitted at that application's call
site; reached body failures and nested requirements retain their own cause.

Pure `evaluate(...)` Boolean combinations use the same values evaluator and explicit
condition-mode validation. Its Boolean schedule now optionally reports the operands
sufficient for the computed result. The causal host records those operands without
reforming them. For example, a true dependent operand followed by closed `false`
in an AND does not make that closed failure dependent. AND/OR/IMPLIES precedence and
short circuit remain in the shared evaluator. The existing values tests pass; a
256/1,024 source counter test checks the added Boolean proof work.

Independent written scalar siblings are also checked after a dependent expansion
planning failure. Empty literals whose type would come from the unreached formal
remain deferred to that context. Other failed expansion patterns and prefix-dependent
admission still need broader partial-binding validation.

Focused checks now pass **15 causal source tests** and **76 results in nine golden
fixtures**. New direct boundary cases cover closed versus substituted false guards,
and family-wide versus fallback-local failure. The last completed full suite before
the Boolean proof extension had 131 passing methods; the refresh in progress now
includes two additional methods. Nested `supports(...)` within causal family guards
still needs an inner immediate-context token plus preservation of outer-use evidence.
It is not treated as equivalent to a pure evaluated guard. Structural result proof,
specialization capture uses, pack-index uses, symbolic pending packs, definition-time
validation, observable rollback and the previously listed adapter/depth work remain.

The completed refresh after the Boolean extension passes **133 Rust methods**.
Fresh core replay again has **0 / 1,458 differences**; context-free template replay
again has **1,662 / 1,701 matches**, the same 39 differences and 35 separately
retained setup-diagnostic programs. Clippy completes with warnings (large error
variants, argument/type complexity and inherited values/prototype warnings); it is
not recorded as warning-free. Development continues; there is no acceptance verdict.

### Inner-probe proof requirements

Nested support guards need both the inner probe token and the outer argument's
cause. A single aggregate of all operands is insufficient: an unrelated outer
argument must not soften a failure caused by a closed argument. Similarly, result
type identity and successful formation are different proofs. A comparison always
returns Boolean when valid, while its operand/member validity may still depend on
a supplied module. Noncomputing validity now clears type dependence for Boolean
constructors and fixed-Integer operators; direct boundary cases cover their use as
arithmetic operands and constant indices. This is groundwork for inner probes, not
a claim that their full outer proof projection is implemented.

The intended continuation is an opaque host proof over the existing evidence DAG,
with separate type/validity identity and full failed-reference evidence. It must
preserve outer tokens through successful value formation and reference failures;
flattening all active tokens into growing sets would violate R1. Probe entry must
decorate use environments lazily, preserving newly written closed arguments and
shared captured tails. Nested guard replay also needs reusable per-instance proof
recipes, rather than recursively rebuilding a growing guard chain for every caller.
These are implementation constraints under the approved causal rules, not new
language rules or an operator decision blocker.

## Continuation: first nested support-guard milestone

The values boundary now carries opaque host proof IDs over the existing evidence
DAG, separately for type identity and successful formation. Literal/closed proofs
remain distinct from a missing proof. Source value formation and failure propagation
retain the full proof instead of reducing it to only the current token. A focused
internal test establishes two nested contexts and checks successful arithmetic,
fixed-Boolean result type versus dependent formation, dependent member failure and
an independent operand error. Both contexts survive where relevant; the independent
error remains closed.

Use environments can now add a probe token lazily, with lookup caching across their
shared prefixes. A new binding above a decorated parent stays independent when its
written input is closed. Captured use packs retain a shared slice plus an evidence
decoration; selecting an element applies that decoration without copying the pack.
Evidence membership also prunes tokens outside a DAG node's cached bounds.

Nested single `supports(...)` primary guards now enter their own immediate context
and project the full failing proof back to the outer guard. The bounded milestone
passes: a forwarded missing module rejects the outer candidate; writing the same
module explicitly (or through a closed default) retains hard
`E_TEMPLATE_REQUIREMENT` at the call site. The new tenth fixture covers nested
member/index/value probes, captured-pack arity/kind/member failures and family-formal
member lookup. Focused verification passes **16 causal source tests**, the dual-proof
unit test and **89 query results across ten golden fixtures**. The four direct
evidence/environment tests passed at the immediately preceding decoration step.

The latest completed full test/replay checkpoint remains 133 methods, zero core
differences and 1,662/1,701 template matches; a fresh full run follows this milestone.
Deep guard-chain proof reuse and full multi-context pack aggregates still require
complexity verification before this service is complete. Mixed support/evaluate
Boolean guards, structural result proofs, specialization capture uses, pack-index
uses, symbolic packs and the remaining definition/rollback/adapter/depth work are
not claimed complete. Implementation continues without an operator blocker.

## Continuation: guard proof reuse and depth regression

The first depth check exposed repeated replay: a guard chain increasing from 2 to 8
levels grew measured work from **110 to 7,670**. The bridge now caches normal
condition outcomes only after specialization registration has completed, and stores
eligible failed primary guards as input-facet recipes. A canonical evaluation marks
the instance's value/kind/type/validity/shape inputs, strips probe-local tokens from
the resulting proof, and interns the recipe. Each caller maps that recipe to its
own bound argument uses. It does not reuse the first caller's closed/dependent tag.

The regression now passes at **256/1,024 guard levels**, within the 4.5x measured
work bound and 6x wall-clock backstop. A direct same-session test checks a soft call,
a hard call with the same semantic argument and cached instance, then the soft call
again. The cache currently admits scalar constants, top-level parameterless nominal
modules/types and uncaptured top-level families; composite/captured arguments retain
the direct evidence path until recipes can address their nested bindings/elements.
No full R1/R4 acceptance is claimed for those remaining cases.

Lazy environment decoration now separates a fallback cause for missing metadata
from decoration of known bindings. A closed second argument of `Container[M, Missing]`
does not borrow the first argument's evidence through an inner guard; reversing the
positions preserves the forwarded cause. Those cases pass directly and in the source
fixture. The golden set now has **91 results across ten fixtures**. The completed
full checkpoint before this depth/cache addition passed **135 Rust methods**, with
zero core differences and the same 1,662/1,701 template matches. The refreshed full
suite is running. These are implementation fixes under the approved rules, not a
language-rule change or an operator blocker.

## Continuation: member/type causes and pack-index probes

The completed refresh after scalar guard caching passed **136 Rust methods**, with
zero core differences and the same 1,662/1,701 template matches. Multi-context pack
proofs now cache full evidence unions for backing arrays: whole/prefix/tail queries
are constant-time and interior ranges use a segment tree. The direct 256/1,024 and
10,000-tail checks retain both outer contexts, closed elements, shared slices and
zero pack comparisons. Mixed support/evaluate AND/OR guards now use the shared
Boolean schedule. Support under NOT and mixed IMPLIES remain outside the causal
guard service until successful interface validity proofs are exact.

Argument uses distinguish the declaration supplying members from instance identity.
Known fixed members, runtime-field classification and declared field types no longer
borrow unused generic arguments. Transparent declared types retain target identity
evidence; root, nested-member and applied type forms keep ordinary body errors hard.
The existing causal-boundary tests cover these cases directly.

Explicit pack indices now scalarize only the selected pattern element, using the
ordinary lexical pack planner and index classification. Causal pack builtins consume
formed shared segments and use the same selection policy as ordinary resolution.
Length/range causes use shapes; selected-element causes retain their own payload,
type and member proofs. Handwritten goldens cover first/last selection, transformed
patterns, substituted/negative/far indices and empty/nonempty packs. Closed wrong
index types and unrelated tail operands remain hard. The fixture set now has
**114 results across ten fixtures**.

The refreshed full suite passes **138 Rust methods**, including a 256/1,024 causal
pack-index work test (4.5x operations, 6x clock backstop) that checks exactly one
transformed pattern element is formed. Fresh core replay has **0/1,458 differences**;
context-free template replay has **1,662/1,701 matches**, retaining 32 unavailable,
six diagnostic and one identity/outcome difference, plus 35 separate setup-diagnostic
programs. These are scoped replay results, not graph/report parity or acceptance.

Guard-proof recipes now also address nested instance bindings lazily. Their canonical
evaluation marks only bindings actually read, and each caller projects those paths
through its own use environment. A root module formal without captured metadata uses
its whole-argument cause only as fallback; explicit closed bindings take precedence.
Eligibility and path lookup are memoized, with depth checks on uncached recursive
work. The 256/1,024 guard-chain test now covers both scalar and composite module
arguments; all 18 causal source tests and the 114-result golden runner pass. Pack,
list and captured-owner guard recipe reuse still require work; there is no operator
decision blocker and implementation continues.

## Continuation: virtual pack/list projections and captured owners

Canonical guard inputs now carry virtual pack views over the semantic backing
sequence. Element, tail and nested-binding paths are interned; their facets are
marked only when read. Forwarding a tail does not allocate an array of marker uses.
Pack eligibility caches prefix counts per backing array, so checking every peeled
tail does not rescan the sequence. Opaque caller packs use uniform virtual metadata
as fallback; explicitly captured element uses still take precedence. The forwarding
regression now checks a constant bound on element-proof visits as pack size grows.

List element projections reuse the already computed semantic index result, without
re-evaluating elements. Captured owner bindings use the same lazy environments;
lexical family references retain the applicable caller-use environment. Guard recipe
projection caches include semantic environment and immediate token for missing-use
fallback, so an empty metadata environment cannot reuse another context's token.

The depth regression passes at **256/1,024 levels** for five independent input
shapes: a nominal module, an applied composite module, a pack, a captured owner
binding and a typed list. Its count includes frames, semantic pack elements,
validity/computation and evidence/environment work, with the 4.5x operation and 6x
clock bounds. Closed first elements stay hard through list literals and forwarded
tails. The resulting set had **119 handwritten results across ten fixtures**.

A list-empty case exposed an additional causal gap: an index error inside an
evaluated requirement was treated as a hard error before its input evidence could
be recovered. Reached errors whose original source belongs to the primary guard now
use that guard's replay proof. Guard syntax membership is cached. Errors from a
reached ordinary body keep their own source and hard boundary; resources,
unsupported services and ambiguity remain hard. The full checkpoint after this
change passed **138 Rust methods** and Clippy completed with warnings.

## Continuation: first selected-capture use service

Single unguarded flat candidates now retain scalar captures, repeated-variable
equality causes, fixed prefixes and shared trailing packs. Recipes are cached by
semantic application; each caller projects them through its own use bindings.
Defaults run in header order after deduced captures exist, with hash lookup and a
final bulk environment frame. Definition/body dispatch still uses the ordinary
semantic selection; the use service does not select a different candidate.

For this supported shape, member selection has a proof separate from all instance
payloads. A failed flat candidate retains only its mismatching kind, shape or value
cause, so an unrelated argument cannot soften a fixed member error in the primary
fallback. Direct boundary cases cover closed selected/fallback errors and repeated
type variables. The golden set is now **129 results across ten fixtures**, including
selected scalar/tail members, empty and wrong-kind fallback, and defaults.

The new selected-peeling regression passes at **256/1,024 elements**, within the
4.5x operation and 6x clock bounds, while recursively consuming captured tails.
Focused verification passes all **19 causal source methods** and the golden runner;
the refreshed full suite/replay is running. Nested constructor captures, multiple or
guarded candidate selection, structural admission/result proofs, exact successful
interface proofs for support under NOT/mixed IMPLIES, symbolic pending packs and the
remaining definition/body/rollback/adapter/depth work are still outstanding. No
acceptance or switchover is claimed, and there is no operator decision blocker.

## Continuation: constructor and higher-order capture projections

The completed flat-capture checkpoint passed **139 Rust methods**, with Clippy
completing with warnings, zero core differences and the same 1,662/1,701 template
query matches. Constructor projection now traverses application families and bound
arguments, transparent targets, authored opaque references and pack sequences.
Structural child links receive probe decoration lazily. A named type's own member
classification remains distinct from all arguments in its owning instance.

The projection walk memoizes each structured pattern/actual pair. A repeated pair
retains its representative input and contributes equality causes instead of walking
the shared subtree again. Variables still capture their first raw actual use, and a
failed branch retains only its sufficient mismatch proof. The adversarial regression
defines a deep alias once and repeats it across many pattern/actual arguments;
**256/1,024** sizes pass the 4.5x operation and 6x wall-clock bounds. This complements
the separate pack peeling, selected-element and guard-depth checks.

Applied family-formal source patterns now use the existing signature-aware pattern
argument builder. The semantic matcher already supported family-variable deduction;
registration had previously rejected the applied syntax before reaching it. Native
examples now cover capturing/reapplying a family, a variadic applied family, an
incompatible signature, nested module constructors, and transparent declared-type
targets. A closed argument written inside a reached alias body retains its original
hard `E_MEMBER`; it is not relabeled as a false outer requirement.

Focused verification passes **20 causal source methods** and **140 handwritten
results across ten fixtures**. The full suite/Clippy/replay refresh is running.
Guarded/multiple-candidate selection, non-deduced selected checks, structural
admission/result proofs and the other previously recorded services remain in
progress; this milestone is not an acceptance gate or a switchover.
