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
