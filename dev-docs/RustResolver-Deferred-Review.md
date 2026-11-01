# Deferred resolver review — 2 November 2026

## Disposition

**Coverage closeout: NOT ACCEPTED pending three confirmed fixes (two P1, one
P2).** No P0 was found. The bounded X-14/X-15/X-17 proof repairs have no additional
actionable finding in this review; their 14 focused checks pass. This does not
close global findings, ARCH rows or arbitrary-program complexity obligations.

Reviewed GARNS `029d8c0..e6f7502`: the deferred proof repair `f37cd7d` and coverage
closeout/test alignment `e6f7502`. Root checkpoint at review start: `6b06761`.
The operator explicitly requested a separate agent for these deferred reviews.
Scope was read-only resolver/test/documentation analysis, temporary synthetic
scheduler-only probes, and this report. No implementation, grammar/parser,
syntax/values, dependency, commit or push changes were made. A different future
migration lane is outside this review.

## R1 — P1: preserve Surface visibility before caching structural compatibility

**Location:** `native/resolver/src/templates/retained_selection/source_task.rs`,
lines 745–748 and 826–843. Related cache: `source_contract.rs`, lines 18–27.

`member_identity` unwraps `Term::Surface` and loses the fact that this lookup is
restricted to public members. It subsequently permits private access when the
requesting scope is inside the actual module. A Surface contract can therefore
succeed using a private member. The newly shared compatibility cache publishes
that scope-dependent success under only `(actual, expected)`, allowing an
outside caller to inherit it. Do not solve this by adding scope to a public
surface contract's key: the Surface projection must exclude private members in
every requesting scope, while ordinary lexical private access remains valid.

Minimal scheduler-only reproduction:

```garns
module Shape[type T] { public type Item=T }
module Outer[type X] {
    private type Item=X
    public module Check[module M[type V]:Shape[V].Surface] {
        public alias Result=M[Integer]
    }
    public alias Checked=Check[Outer].Result
}
module Global[module M[type V]:Shape[V].Surface] {
    public alias Result=M[Integer]
}
module Test {
    public alias Inside=Outer[Integer].Checked
    public alias Outside=Global[Outer].Result
}
```

Both checks must reject the private required member (`E_VISIBILITY`, as the
existing Surface policy requires). Observed in fresh sessions:

- Inside then Outside: **both succeed**.
- Outside then Inside: Outside reports **E_VISIBILITY**, Inside succeeds.

Root and nested legacy-route audits are empty. This is a confirmed invalid
configuration acceptance and query-order-dependent diagnostic, not an old-route
comparison. Preserve the Surface restriction in lookup, then test inside/outside
orders and warm reuse of the existing semantic compatibility memo.

## R2 — P1: rebind formal-family pattern arguments to the supplied signature

**Location:** `native/resolver/src/templates/retained_selection/source_patterns.rs`,
lines 35–45.

The new default handling unwraps a `FamilyView` to its supplied family but
keeps arguments shaped for the **formal** signature. Family admission deliberately
allows a supplied signature with a variadic pack or additional defaulted fixed
parameters (`Store::satisfies`). Its canonical application therefore has a
different argument shape. Ordinary forwarding already rebinds those arguments;
pattern forwarding now constructs a different term and silently selects the
wrong specialization.

Reproduction:

```garns
module Base {}
module V[...Xs] {}
alias Build[module F[module X=Base]]=F[]
module Pick[module M] { public alias Result=Integer }
specialize module Pick[Build[V]] { public alias Result=Text }
module Test {
    public alias Actual=V[Base]
    public alias Normal=Build[V]
    public alias A=Pick[V[Base]].Result
}
```

The strict scheduler proves `Actual == Normal`, but `A` is **Integer** rather
than **Text**. A second probe replaces `V` with
`module V[module X,module Y=Other] {}` and queries `Pick[V[Base,Other]].Result`;
it has the same wrong result, while normal `Build[V] == V[Base,Other]` succeeds.
Both probes have empty root/nested legacy audits. Reuse supplied-family argument
completion/rebinding in pattern construction, preserving formal defaults and
non-deduced recipes; merely changing the family ID is insufficient.

## R3 — P2: admit a known fixed prefix before deferring an unknown tail

**Location:** `native/resolver/src/templates/retained_selection/source_uses/application.rs`,
lines 669–697 (especially 675 and 689–697).

The new pending-expansion branch forms every written scalar with no expected
slot and then calls `Store::bind(ArgumentList::Pending(...))`. That pending store
policy checks arity but does not admit known fixed actuals. Thus an independent
fixed-prefix error becomes a pending result even though no later pack binding
can repair it.

```garns
module Need[value X:Integer,...Ys] {}
module Open[...Xs] {
    public alias Bad=Need["bad",Xs...]
    public alias Good=Need[1,Xs...]
}
module Test {
    public alias Bad=Open.Bad
    public alias Good=Open.Good
    public alias BoundBad=Open[].Bad
}
```

Observed: `Good` correctly remains pending; `BoundBad` correctly fails with
**E_CONSTANT_OPERAND_TYPE**; `Bad` incorrectly returns a pending application.
The first actual occupies the first fixed slot independently of the unknown
expansion. Route audits are empty. Drive the existing binder/admission for the
known, positionally determined prefix and preserve its causal error before
retaining symbolic later segments. This is within the new pending branch's
failure-preservation obligation, not a request to port unrelated operations.

## Focused proof review and evidence

The X repairs use the existing scheduler, member producer, source probe and
canonical proof composition. Value/support mode is carried through operation,
evaluation-owner and completed-result cache keys. Caller-specific failures and
rejection permissions are projected rather than stored as shared permissions.
The exact mapper's direct-element cache preserves fixed/root-specific work
outside reusable ancestors and validates required input length on cache hits.
Production certificates remain required. No new fallback was introduced by the
reviewed changes. The new contract continuation uses existing source graph
requests and shared compatibility policy; R1/R2/R3 are concrete completion bugs,
not evidence that another resolver mechanism is needed.

Independent focused verification, normal performance mode:

| Check | Result |
| --- | --- |
| Library `exact_element_cache` (includes fixed roots, exact comparison and shortened inputs) | 1 passed |
| `scheduler_growth` (including captured-module fanout, fixed-prefix reporting, exact histories and recursive family forwarding) | 10 passed |
| `scheduler_variadics` filter `member_support` | 2 passed |
| `scheduler_variadics` filter `shared_missing_member` | 1 passed |

No full-suite rerun was performed. Existing broad/golden/closeout evidence was
read rather than duplicated. Only `composition_map_entries` and
`composition_map_hits` use the operator-approved 6x bound at 64→256; other named
growth checks retain 4.5x. The old storage-primitive 8x allowance is separate and
was not promoted into a general approval.

Temporary strict scheduler probes confirmed the three findings above (two
independent R2 forms); an additional named-type constraint identity control
passed. Probe sources and detailed output are retained under `/tmp` on this
machine; the temporary repository test file was removed. All examples are
synthetic. Implementation and fixture files were not changed by this review.

## Remaining limits

The passing named proof cases do not establish arbitrary-proof linearity; mixed
unsupported transforms can still use exact eager work. Production switchover,
old-evaluator retirement, other unmigrated source forms, graph/application
integration and formal acceptance remain separate work. The broader baseline's
primitive 8x allowance remains explicitly distinct. Fix and verify R1–R3 before
claiming the coverage closeout accepted; review only the affected corrections
rather than restarting the whole review.

## Affected correction review — new resolver-unification lane, 2 November 2026

**Latest disposition: R1–R3 corrections ACCEPTED for this bounded review.** This
supersedes the initial NOT ACCEPTED disposition above for these three findings.
No additional actionable P0, P1 or P2 finding was identified in the corrections.
The original frozen root/report is unchanged. This affected review covers the
uncommitted correction on `codex/resolver-unification`, based on GARNS `e6f7502`,
in `/Volumes/projects/limbo/garns-wz-resolver-unification/garns`.

The operator explicitly authorized correcting R1–R3 while outcome-two setup
continued. Scope remained the demonstrated resolver/test repairs and review
notes; grammar/parser, syntax/values and dependencies remained reference-only.
No full production migration, global complexity claim or formal acceptance row
was added to the correction's scope.

### Reviewed changes

- **R1:** `member_identity` retains the Surface restriction through lookup and
  rejects nonpublic members even from an otherwise privileged lexical scope.
  Ordinary non-Surface private access remains valid. The semantic compatibility
  cache key is unchanged; scope-dependent access is no longer admitted as a
  public-surface success. Both request orders, warm reads, legitimate private
  lexical access and a matching public surface are covered.
- **R2:** The existing pattern argument completer now accepts written or already
  formed inputs. Formal-family slots are reshaped to the supplied signature
  through that same completer, with persistent pack concatenation/slicing and
  symbolic tails preserved. Family-view layers are processed iteratively with
  budget checks, rather than adding recursive native-stack continuations.
  Actual signature slots are resolved by the existing source graph in the
  earlier-binding environment. Non-reference scalar/default syntax uses the
  existing contextual scalar evaluator; formed values are not re-evaluated.
  Controls include variadic actuals, extra fixed defaults, `Y=X`, computed value
  defaults, `list[Integer]=[]`, `list[T]=[]`, a fixed formal followed by an empty
  pack, and retained deduced variables.
- **R3:** The existing source binder's driver/finalizer are shared by normal
  binding and definite-prefix validation. The pending adapter stops that binder
  before unknown argument positions, preserves preformed typed/auto-applied
  prefix inputs, and retains the remaining symbolic segments. It does not
  demand defaults beyond an unknown boundary or assign guessed slots to suffix
  expressions. Soft-prefix recovery still checks later independent expressions.
  Controls cover fixed type errors, earlier-formal constraints, a concrete
  expansion before an unknown pack, empty-list context, module auto-application,
  unknown-first positions and an undemanded failing default.
- The dependent empty-list control exposed an additional request-payload issue:
  `source_binding_request` and `source_binding_default` were handing scalar
  formation the signature's unresolved slot despite having prepared the correct
  slot for the current prefix. Both now consume the already prepared slot,
  falling back to the original only when no prepared slot exists. This changes
  neither slot ownership nor the positional/default schedule; it reuses the
  existing graph result and binder. The dependent-default control passes.

This is repair within the existing selection, graph, pattern completion and
binder mechanisms. No alternate resolver/binder was added. Shared policy and
request-payload changes are necessary to preserve these demonstrated semantics,
not unrelated refactoring. The implementation review was read-only; this
reviewer appended this section only.

### Evidence and limits

The first working corrections passed the original five review probes. The final
expanded affected run passed **69 tests, 0 failed, 0 ignored**:

| Target | Passed |
| --- | ---: |
| `g6au_decisions` | 13 |
| `review_closeout` | 9 |
| `scheduler_growth` | 10 |
| `scheduler_variadics` | 28 |
| `variadic_closeout` | 9 |

Evidence: `/tmp/garns-review-final-affected.log`; the initial before/after probe
results are `/tmp/garns-review-repairs-before.log` and
`/tmp/garns-review-repairs-after.log`. The reviewer inspected the final affected
source changes and strengthened assertions, including both orders, repeats and
strict root/nested route checks. The original proof-review checks above passed
14 tests independently. The full regression is being run by the implementer
because pattern completion and binder request payloads are shared; it is not
repeated by this reviewer and its result is not presumed here.

The bounded proof-repair and R1–R3 review TODOs are discharged by this report.
Formal acceptance, ARCH rows, global X finding closure, production migration,
legacy retirement and previously recorded non-global complexity limits remain
separate. Any material change after this reviewed correction requires checking
its affected behavior; this report does not authorize another implementation
batch.
