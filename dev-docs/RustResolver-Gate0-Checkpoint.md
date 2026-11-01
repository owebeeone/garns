# Rust resolver Gate 0: round-1 integration checkpoint in G6AU

Status, 1 November 2026: **remediation candidate; independent re-verdict pending**.
The earlier dual NO-GO remains effective. This document replaces the original
implementer's premature “go” conclusion; the original checkpoint is retained in Git
at `8042c21`. Passing measurements below are evidence for review, not gate acceptance.
Integration and the required measurement/capture runs are complete. Both candidate
unit captures pass all 805 tests, but their repeat comparison has 21 exception-string
differences. Both equal-input corpus captures pass and repeat identically, but retain
ten baseline analysis differences. Gate 0 remains unaccepted pending disposition and
independent review of those findings.

## Authority, scope and object

Controlling records are `RustResolver-ImplementationPlan-DRAFT.md`,
`RustResolver-Gate0-RemPlan.md` (including its G6AU clarification),
`RustResolver-Phase0-Log.md`, `RustResolver-DecisionRequests.md` D-7 (a), D-8, D-11 and
D-13 (a), and `VariadicTemplates-ImplementationPlan-DRAFT.md` sections 2, 3, **5**, 7
and 8. D-11 ratified the separate `garns_values` crate. D-13 excludes identical
baseline syntax-tree release cost; it does not remove handoff work relocated into
resolution. The numeric handoff target is unchanged.

Deliverable: the previously authorized Gate 0 repairs, recovered onto G6AU without
replacing the later production resolver work, and a reproducible review package.
Changed components are the prototype resolver/bindings, shared stack and pack helpers,
parser work counter, manifest minimum Rust versions, two named Python chain guards,
fail-closed D1 handling, report harness, handoff probe, focused tests and Gate 0 records.
The grammar, dependencies, CST public model, resolved graph, backends, production
resolver declarations/templates and values evaluator are reference-only. The values
crate manifest changes only `rust-version`. No dependency, wheel or tool was installed;
no commit or push was made.

| Object item | Identity |
|---|---|
| Earlier reviewed code / checkpoint | `ad0cc73..6f7fa8e` / `8042c21` |
| Python report baseline | `2382018` with the corrected harness overlaid |
| Original unfinished remediation base | `521a8b0bb8abc9a852f13893107d083f6ede6d9b` |
| G6AU member base | `8c7585f36ea4dded412a16325a3f238f43dcb2cb` |
| G6AU workspace root | `c58e495b009d7749ad9af78c283790917bba161f` |
| Frozen test object | G6AU member base plus 30-file overlay; full 882-file manifest **M** |
| Git-compatible frozen source tree | `a3c857a1cac51da149c20813b21ee983054f9c19`; computed from exact source bytes/modes using Git object encoding, verified against the baseline tree; no Git objects/index changed |
| Code/test/tool overlay | 28 files; `candidate-code-overlay.json`, SHA-256 `1c1cf56bf902cb042667c99edfceee9c3a3febcdedf028844f9fd2b74bbfdd4d`; unified patch **P** |
| Mac frozen source | `/tmp/garns-g6au-gate0-candidate/tree` |
| Windows frozen source | `D:\projects\limbo\garns-g6au-gate0-native`; clone metadata still names `521a8b0`, while the extracted source is exactly manifest M |
| Windows comparison path | `D:\projects\limbo\garns-g0rem-harness-base2`; original baseline backed up before the exact candidate overlay |
| Windows release extension | SHA-256 `df1d2db09023cc7d88321c49ad13c4d67e88ec3a452d844d2ee6012770c2e51b` |
| D1 grammar and extension fingerprint | both `b4c4ef0066a3db453a762342b2f86f10b17eba9142a5a29f0c56844dccc45b5a`; table format 1, generator Lark 1.3.1 |
| Build/runtime | rustc 1.96.0; Mac arm64; Windows 11 x86_64, Python 3.13.5, Lark 1.3.1; ENV |

Every source file in the Windows candidate was checked against M. The full frozen
snapshot contains the then-current recovered plan/log, which have since received
review-record amendments. Those document edits do not change the tested code. Parallel
Stage 3 production changes are excluded from this Gate 0 object. A later combined
commit must be checked against these manifests and tested for any code delta before
claiming these results for it.

Generated recordings, logs and source snapshots remain untracked. Evidence IDs below
resolve under `target/g6au-gate0/integration/` in the G6AU member; the final harness
package is under `target/g6au-gate0/harness/`. SHA-256 values identify the actual bytes,
including Windows UTF-16 logs. Failed preliminary metadata extraction is retained as
`windows/environment.log`; the successfully verified metadata is ENV.

## Corrected handoff measurement

The binding formerly rendered creations in its Python-thread `summary`. It now renders
on the sized resolver thread for stack safety. The measured `render_ms` still counts
as added handoff work. For each individual call:

```
H = call_ms + read_ms - parse_ms - release_ms - resolve_ms
historical_pct = 100 * H / resolve_ms
historical_release_inclusive_pct = 100 * (H + release_ms) / resolve_ms
incremental_pct = 100 * (H + render_ms) / (resolve_ms - render_ms)
```

The decisive reading is `incremental_pct`. `resolve_ms` includes thread start, run and
join, including rendering; its render-free denominator remains strictly positive.
The excluded tree release is identical baseline work in `prototype::resolve`, before
mode-specific copy/handle construction. Rendering is added once, not charged twice.
`tests/test_gate0_handoff.py` verifies that moving rendering into the timed resolution
region cannot reduce the decisive cost or percentage. The historical readings and raw
release times are retained so reviewers can audit the attribution.

Each mode is warmed up once at each shape/depth, then measured. Python reads every
instance. The previous result is freed and garbage collected outside the timing
window. Three complete runs were made on the frozen Windows release extension; each
row below uses the median of that field's three observations, and percentages are
medians of per-call ratios (not ratios of independently rounded median times). All raw
rows and fixed-cost repetitions are in H1–H3. All 14 lazy-handle points meet 20%; the
largest decisive median is **12.246%**, chain at 1,024. Each of the three raw runs also
meets at every lazy-handle point. This does not itself close G0-1.

Times are milliseconds. “Copy H” and “Handle H” include rendering; parse, resolve,
release and render columns use handle samples. The two H columns therefore correspond
to their own mode's call, not one shared resolution timing.

| Shape | Depth | Parse | Resolve | Release | Render | Copy H | Handle H | Handle historical | Handle + release | Copy decisive | Handle decisive |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| chain | 1 | 0.0657 | 0.2489 | 0.0076 | 0.0006 | 0.0250 | 0.0162 | 6.268% | 9.803% | 6.551% | 6.524% |
| chain | 16 | 0.0671 | 0.2061 | 0.0034 | 0.0005 | 0.0259 | 0.0185 | 6.647% | 8.151% | 8.238% | 6.907% |
| chain | 256 | 0.0656 | 1.1040 | 0.0045 | 0.0007 | 0.0921 | 0.0909 | 7.895% | 8.289% | 8.479% | 7.961% |
| chain | 1,024 | 0.0766 | 2.7059 | 0.0046 | 0.0005 | 0.4824 | 0.3323 | 12.225% | 12.384% | 16.348% | 12.246% |
| chain | 4,096 | 0.1678 | 11.1038 | 0.0062 | 0.0010 | 2.1430 | 1.2168 | 10.891% | 10.969% | 19.143% | 10.903% |
| chain | 16,384 | 0.1752 | 46.8237 | 0.0142 | 0.0014 | 7.1588 | 3.7376 | 7.819% | 7.848% | 15.463% | 7.822% |
| chain | 65,536 | 0.1824 | 215.5005 | 0.0164 | 0.0019 | 35.5046 | 13.9465 | 6.475% | 6.483% | 16.299% | 6.476% |
| peeling | 1 | 0.0785 | 0.2565 | 0.0080 | 0.0007 | 0.0226 | 0.0112 | 4.094% | 7.092% | 12.086% | 4.378% |
| peeling | 16 | 0.1485 | 0.2552 | 0.0066 | 0.0005 | 0.0255 | 0.0214 | 7.800% | 10.000% | 7.671% | 7.980% |
| peeling | 256 | 0.9456 | 0.9498 | 0.0483 | 0.0005 | 0.1291 | 0.0941 | 9.833% | 14.757% | 13.677% | 9.889% |
| peeling | 1,024 | 4.3028 | 3.5948 | 0.4243 | 0.0007 | 0.7172 | 0.3511 | 9.560% | 21.756% | 17.830% | 9.584% |
| peeling | 4,096 | 16.3156 | 15.4713 | 2.1138 | 0.0012 | 1.8864 | 0.9353 | 6.001% | 19.581% | 11.961% | 6.009% |
| peeling | 16,384 | 65.9558 | 68.4151 | 7.9975 | 0.0017 | 8.7994 | 3.5681 | 5.279% | 16.592% | 13.188% | 5.281% |
| peeling | 65,536 | 262.6816 | 307.0605 | 31.3784 | 0.0021 | 44.3398 | 14.4100 | 4.656% | 14.911% | 14.525% | 4.657% |

Depth-1 fixed-cost breakdown below is the median of three per-run medians, each over
200 calls. It uses the full 65,544-level reservation, 4,312,268,800 bytes. “Work” is
`resolve_ms - thread_start_ms - join_ms`, including rendering. Thread start and join
are resolution cost under the approved measurement, not Python handoff cost. The
historical and decisive percentages, alternate 64-level reservation and trivial
`instance_count` call timings are retained in the raw files; they are explanatory
controls, not alternate acceptance criteria.

| Shape | Mode | Python call | Thread start | Work | Join | Summary | Build | Read | Render |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| chain | summary | 0.0024 | 0.0764 | 0.0465 | 0.0561 | 0.0037 | 0.0008 | 0.0007 | 0.0005 |
| chain | copy | 0.0025 | 0.0772 | 0.0479 | 0.0553 | 0.0038 | 0.0031 | 0.0013 | 0.0005 |
| chain | handle | 0.0024 | 0.0810 | 0.0497 | 0.0553 | 0.0041 | 0.0003 | 0.0036 | 0.0005 |
| peeling | summary | 0.0025 | 0.0777 | 0.0506 | 0.0532 | 0.0037 | 0.0007 | 0.0007 | 0.0005 |
| peeling | copy | 0.0024 | 0.0761 | 0.0529 | 0.0604 | 0.0037 | 0.0034 | 0.0012 | 0.0005 |
| peeling | handle | 0.0022 | 0.0738 | 0.0512 | 0.0610 | 0.0036 | 0.0003 | 0.0033 | 0.0005 |

## Stack, depth, work and failure boundaries

Fresh Mac `gate0` runs in debug and release (GD/GR) exercised both shapes to 65,536 and
the deepest parser-supported alias body: **28 nested `Box[...]` applications between
counted alias entries**. The at-limit case used depth 65,535 and reached 65,536 counted
levels without diagnostics. Depth 65,536 stopped at the same counted limit with
`E_ALIAS_LIMIT`, without overflow. The CST depth boundary limits uncounted source
nesting; this test does not claim every 128/129 CST boundary case is covered.

| Profile | Reserved per level | Default-limit reservation | Worst measured B/level | Total stack measured | Reserved/used |
|---|---:|---:|---:|---:|---:|
| Debug, Mac | 196,608 | 12,901,679,104 | 89,038 | 5,835,240,288 | 2.21x |
| Release, Mac | 65,536 | 4,311,744,512 | 26,911 | 1,763,679,552 | 2.44x |
| Debug, Windows | 196,608 | 12,901,679,104 | 89,998 | 5,898,153,936 | 2.18x |
| Release, Windows | 65,536 | 4,311,744,512 | 29,695 | 1,946,129,152 | 2.21x |

The reservation is limit × profile-specific bytes plus 16 MiB, using saturating
arithmetic. The two simple probe shapes used 2,576 B/level in debug and 928 B/level in
release. The original ≤8 KB simple-shape prototype target is distinct from worst-case
source-shaped stack sizing; the old 16 KB/level reservation was inadequate for the
latter and is no longer claimed safe. Fresh release time at 65,536 was 1.66 µs/level
for chain and 2.36 µs/level for peeling on this Mac. Fresh Windows examples also pass in both profiles (WGD/WGR), including the same
at-limit and one-level-past maximal nesting. Their exact simple-shape timing and
work rows are retained in the logs; the time target applies to release builds.

Exact work at depths 1,024 / 4,096 / 16,384 / 65,536 was 8,206 / 32,782 / 131,086 /
524,302 (chain), and 9,230 / 36,878 / 147,470 / 589,838 (peeling). The O(1) tails use
prefix polynomial hashes and shared pack slices. Pack identity now uses both a modulo
2^64 polynomial hash and an independent modulo (2^61−1) hash; collision candidates
still compare contents. The Thue–Morse adversarial family makes zero comparisons for
distinct packs in the corrected implementation. No claim is made that all hashing in
the resolver is fixed-key: the CST `RandomState` question remains outside this patch.

`stack::run` converts spawn failure to `E_INTERNAL` naming bytes, limit and
`--max-template-depth`, and catches a worker panic with its payload. `stack::guard`
catches caller-thread panics. Every prototype PyO3 function/method invokes that guard;
internal errors become `RuntimeError`, invalid input remains `ValueError`. `core_dump`
is outside the reviewed prototype surface. Deep creation rendering is iterative and
runs before leaving the sized thread. A shared-helper panic injection tests the
conversion without adding a test hook to the extension.

The platform assumption is a 64-bit address space with lazily committed stacks. Large
virtual reservations are not a promise of low resident memory for a genuinely deep
call stack. The default-limit worst-case test above commits several GiB of stack.
Production Phase 2–4 paths must re-measure their own stack use before Gate A; the
prototype measurement does not certify those paths.

## Test and comparison record

| Check | Frozen-object result | Evidence |
|---|---|---|
| `cargo check --locked --workspace --all-targets` | Pass | W |
| Debug `cargo test --locked --no-fail-fast -p garns_resolver -p garns_values -p garns_syntax` | 170 passed, 0 failed, 7 ignored | TD |
| Release `cargo test --locked --release --no-fail-fast -p garns_resolver -p garns_syntax` | 158 passed, 0 failed, 7 ignored | TR |
| `cargo run --locked [--release] -p garns_resolver --example gate0` | Both profiles pass; limits and work above | GD, GR |
| Python named remediation overlay, Windows | 794 passed, 0 failed, 0 skipped | U |
| Forced-native D1 suite on that overlay | 5 passed, 0 failed, 0 skipped | D1 |
| Handoff accounting invariant on final release extension | Pass | A |
| Final Windows deep result and profile checks | All pass on the frozen source/extension | WD, WGD, WGR |
| Final full-candidate harness unit/corpus recordings | Both unit runs: 805 tests pass, 2,395 calls each; repeat comparison has 21 raw exception-string differences; both equal-input corpus runs: 13 applications/52 calls pass each, zero repeat differences, 10 baseline differences | Harness package |

The 794-test and 5-test Python runs used the ten-file Python remediation overlay on
`521a8b0` and the existing installed parser, not the newly combined extension. The
final harness captures use the complete frozen object and new extension, with native
parsing forced. The earlier Python result is component evidence, not falsely labelled
final integration evidence. The seven Rust ignores are one existing clock-only
prefix-lookup test and six existing P3-001 Stage 3 behavior holds; none is a new Gate 0
ignore. Their IDs and reasons remain in TD/TR.

A negative-control export restores the old growing-list child rescan only in
`native/syntax/src/lib.rs`. `cargo test --locked -p garns_syntax --test linear` fails
with exit 101: child visits grow from 67,289,150 to 1,074,462,782 (15.968x for 4x input),
exceeding the 4.5x bound. Best-of-five time grows 14.19x. The corrected linear test
passes in TD/TR. Evidence N records the expected failure; its source hash and exact
command are in `linear-negative-control.json`.

Two corrected-harness baseline recordings at `2382018` have been recovered: 2,285 unit
calls and 52 corpus calls, identical within each pair. The same-path strategy preserves
raw error formatting: a truncated exception containing an absolute path can otherwise
differ even after stable path normalization. The original baseline tree, recordings
and extension were backed up before overlaying the exact candidate. Baseline and
candidate extension hashes, grammar fingerprints, route counts and sorted call digests
belong in the Phase 0 log and harness package; the baseline is not silently advanced.

The first final unit comparison contains the two listed cyclic-type call differences
and four additional PostgreSQL-probe calls. The latter are proven CRLF-versus-LF fixture-byte artifacts: candidate code with the
preserved baseline CRLF bytes reproduces all four baseline hashes, while LF control
reproduces the candidate hashes. Both focused controls pass 15 tests/34 calls;
`target/g6au-gate0/harness/newline-control-comparison.json` retains the result. No
span normalization or new semantic allowlist was introduced. Raw path truncation
artifacts disappeared when the same recording path was used.

The two complete unit captures differ in 21 raw `raised` GraphError strings from the
new D1 pack-role test, solely because random `TemporaryDirectory` basenames survive
in exception text. Every result hash and field hash matches. A diagnostic comparison
replacing only that basename removes all 21 differences. The recorder truncates raw
exception text before normalizing paths. This pre-existing harness limitation is now
exercised by the required fail-closed tests and prevents claiming the strict zero-
difference repeat gate. A concrete proposed repair is to normalize exception text
before truncating, with a focused regression test and refreshed error captures; the
frozen harness has not been changed beyond the named G0-3/G0-4 corrections. The finding
and raw comparisons are retained in the harness package for the lane owner's scope
and independent review decisions.

Corpus source bytes also differ only by newline convention. Two equal-input candidate
corpus captures were therefore completed with a read-only source provider returning
preserved baseline bytes for exactly 201 corpus `.garns` files, to both loader and
parser. Paths, candidate code and extension stay fixed. Source manifests and read
counts accompany the captures. An earlier unequal-input LF corpus attempt was
interrupted before its recording completed; it is retained as an incomplete attempt
and is not counted as evidence of a successful capture.

A diagnostic control already demonstrates pre-existing report drift from
`templates.declared_type_cycle` (`239197f`), beyond the two cycle programs currently
listed by the remediation plan. With only that detector bypassed in isolated scratch,
one public-corpus analysis call changes from 176 to 174 unique `template_applications`
while diagnostics stay empty; the detector's validation walk publishes the two extra
applications. The function is explicitly outside Gate 0 scope. The first equal-input corpus run confirms ten changed analysis calls: Documenso
(reference_groups/relation_references), Kobo and Open edX (those two fields plus
reference_inventory), Kuberiva OMS and OMS Jira (template_applications), each at
call indices 1 and 3. All 52 final call hashes and field maps equal the recovered earlier
corrected-harness precheck. That record embeds no commit, command or source manifest;
the retained precheck scratch at `521a8b0` with only harness/test overlays and matching
CRLF inputs corroborates its origin, but cannot prove historical source bytes. This
is evidence against new corpus field-hash drift in the assembled patch, with that
provenance limit explicit. Exact before/after field hashes and input provenance are
in the harness package. The existing baseline differences still require disposition. This is an acceptance
finding, not permission to change production code, relax comparison or extend the
allowlist. The second equal-input corpus run repeats with zero differences, establishing that
these ten baseline differences are stable on the frozen candidate. Post-capture
verification confirms all 882 source hashes and the release extension hash unchanged.

## Prior-finding closure evidence for the independent reviewers

The implementer reports corrections and test outcomes. The final column intentionally
remains blank for independent verification. C = Consistency; S = Safety. “Pending” is
not a closed finding. The paths below are relative to the member root.

| Finding | Correction paths | Test/evidence and current result | Independent verification |
|---|---|---|---|
| C P2-1 | `tools/probes/gate0_handoff.py`, binding timings | H1–H3: all 14 medians meet unchanged 20%; render included, D-13 reading explicit | |
| C P3-1 | `native/resolver/src/prototype.rs`, binding, example | Separate parse/resolve/render/release; arithmetic checked on every H1–H3 row | |
| C P3-2 | `tests/test_pack_syntax.py` | Accepted/rejected table including all 5.1 bullets; forced-native five-test suite passes, D1 | |
| C P3-3 | `RustResolver-Phase0-Log.md` §5 | AST inventory verified: 238 methods/19 files; 202 collector-import methods/15 files; I | |
| C P3-4 | Implementation plan, this checkpoint | Amendments dated and tied to D-8 (1); canonicalization defined once, obligation exception explicit | |
| C P3-5 | `tests/test_representations.py`, `test_specialization.py` | Both depth-2 regressions pass, U; prior `ad0cc73` failures at depths 2/5/30 retained with provenance limits, B | |
| C P3-6 | Phase0 log §7, plan | Frozen paths, D1 grammar/CST exception and fail-closed interim behavior explicit | |
| C P3-7 | `native/syntax/src/lib.rs`, `tests/linear.rs` | Corrected work≤4.5x/time≤6x passes TD/TR; restored-rescan negative control fails at 15.968x work, N | |
| S P2-1 | Python `templates.canonical`, `representations.domain` | Distinct 40-declaration chains and 32/33 boundaries pass; repeated-declaration budget retained, U | |
| S P2-2 | `tools/report_harness.py`, `tests/test_report_harness.py` | Report-wide content identity; all nine harness self-tests including collapse/delete/rebind pass, F; recovered old-harness control has four assertion failures/three missing-API errors, HN | |
| S P2-3 | Harness, `tests/test_diagnostic_output.py`, plan | Ordered obligation list and duplicate detection; baseline/current CLI tests pass, O/F | |
| S P2-4 | Python frontend `resolver`, `analysis`, `semantics`, D1 tests | Role-specific positioned unsupported diagnostics pass D1; final comparison retains the explicitly listed instrument/baseline findings | |
| S P2-5 | `stack.rs`, prototype test and example | Maximal nesting at/beyond default limit, both profiles: TD/TR/GD/GR | |
| S P2-6 | Rust renderer, prototype binding, `stack::guard` | Deep rendering/panic tests pass TD/TR; final Windows 60,000-level Box succeeds in all three modes, WD; RuntimeError/ValueError mappings confirmed | |
| S P2-7 | Probe and current measurement section | Small 1/16/256 and 1,024 rows included; fixed-cost breakdown; H1–H3 all medians meet | |
| S P3-1 | Phase0 log §6, harness captures | Corrected baseline recorded twice deterministically; hashes, route counts, extension identity in Phase0 §6; candidate corpus repeats with zero differences; unit raw exceptions and baseline deltas remain open | |
| S P3-2 | Phase0 log §7 | Explicit frozen-path history through `8c7585f` has only `3e7dbbe` and `239197f`; uncommitted named overlay separately identified | |
| S P3-3 | Implementation plan amendments | D-7/D-8/D-11 ratification recorded; independent requirements review needed | |
| S P3-4 | R3, carryover fixture/test | All 15 routes-disagree cases have decisions; unconditional assertion passes U | |
| S P3-5 | `stack.rs`, four manifests | Spawn failure returns reservation/limit/option diagnostic in debug/release; TD/TR | |
| S P3-6 | `native/resolver/src/packs.rs` | Thue–Morse collision and long-tail controls pass TD/TR; fresh mutant ignoring second hash fails with 12,392,352 comparisons instead of zero, PN | |

## Evidence digests

Paths in this table are relative to `target/g6au-gate0/integration/`. The document is
reviewed separately from the code manifest, since it records results obtained after
the code freeze. A final manifest will include subsequently completed evidence.

| ID | File | SHA-256 |
|---|---|---|
| M | `candidate-source-manifest.json` | `fca25f7e98849959086a0c5a7ee0849ee9862a463ae7e089485fe6d71714c57e` |
| P | `candidate-code.patch` | `b6b47053a800cec3588dca38d14526bd54af9309b50b27190cdad233eb38c476` |
| W | `check-workspace.log` | `a9c172801cfa22528944825bccfd70f93c848e864ef69b4e86e7a50919c21b0a` |
| TD | `test-debug.log` | `28094eb9aa946ab47b5828fe649ba6c3e84e47c8401db864cb856b2cf4df3054` |
| TR | `test-release.log` | `6692d743bf68b0aaa90b7853b1be320275bbf9dfdd6f4ca67dc3ba2e42ea44c5` |
| GD | `gate0-debug.log` | `77ca4d92030073b32db9b3ad34a86b5cc45a822e051636b45256863956f3e0de` |
| GR | `gate0-release.log` | `861a399b50c0e3a380667d87fb1c11003d9b5e32512ccc8ab48596f7465d725a` |
| H1 | `windows/handoff-1.json` | `2a01f0ae4f8cfa143d965ab68b30e6ec31eeafea93adc81249a729e0f3a0efb4` |
| H2 | `windows/handoff-2.json` | `aea040649e1afb3e85af9085c285bf8096f301fb088ab6f9bd453235fbb4d799` |
| H3 | `windows/handoff-3.json` | `d469bdd9525eac70c4a430ab5b6be9227c52e6a9792b1cccda22e26dc7b486bd` |
| ENV | `windows/environment.json` | `2b3728cc951aaeb4b42f55af5aa31deacc2b83a06ab74e768064d799143560a2` |
| U | `python/unit.stderr.txt` | `e192db1f9395edfc80a2de53de806265474289c2869763401a73b47017c74416` |
| D1 | `python/pack-native.stderr.txt` | `b876eab31179589183fbe58b9044ca0d4208ed938dcac38cf10d40beaa3db03f` |
| A | `windows/handoff-accounting.log` | `b5d2de01a419ee25f848270f3331cc3a608684d6e16a2425c22d1d38da761392` |

| PN | `pack-negative-control.log` | `aadc997f03044221440636c8686a79e3da8a6a7dc5a526b66add4171a543c3bf` |
| N | `linear-negative-control.log` | `b4c7fdf0e213ed07e10ff6b1922555c9ccfee6dda835ad2a1424416ff33bd6e8` |
| I | `python/inventory-ast-check.json` | `91435f7b10d76eb7a08855a279eb8c62d8dc21105d837ad006af2679679b74f5` |
| B | `python/p3-5-new-tests-at-ad0cc73.txt` | `67f3f2101d6246692113a002e1e3585506525ff09a020819712fb6df4df2151e` |
| O | `python/cli_order_test_at_2382018_overlay.txt` | `fc7b1e15be2572179595083549a63775fa9a241254ee736e6ad04aa1020fd639` |
| F | `../harness/focused-tests.log` | `ddc6bcf7ccfd3d8cfde1549d4fbdd8bffeb1dc34979e2126210970c1e0f25d53` |

| WD | `windows/deep-result.log` | `f2ed0a136c54be39deccabb6892b04d251bbfd67ccc6a734a4d75c9226188e2a` |
| WGD | `windows/gate0-debug.log` | `a4c1efc62e745a55d92dc6027fcbe627e85bf7d4614fcb0bbbfed2d1abcc467d` |
| WGR | `windows/gate0-release.log` | `a4a3fc095d462a8cc4ab98c8c5833c8f97b33df9bfdcdd99a810e000ba32ba95` |

| HN | `python/selftests_on_unmodified_harness_521a8b0.txt` | `a7ea1660a3a8be692b28da93f094c8dfb6d064246cce5f71638bc85f35019b34` |

Recovered negative controls B/O/HN are prior-run evidence. Their provenance JSON
records identify corroborated commits/files and omitted historical details; no
unrecorded invocation, interpreter or exit status is inferred.

| HM | `../harness/local-evidence-manifest.json` | `3a2b8d1f4f68273e879e7f87d0c27752c40f929b6d6630f81ae3e8d0fa27c68e` |
| HS | `../harness/harness-summary.json` | `c3788753b7226dba50f4eef05a6271be97d169d55601c4fc75ccdd412834117d` |
| HC | `../harness/corpus-difference-classification.json` | `8afc01ae9e3f348d031f9c2f530608eaea2b3280735c86e664c7f41d08737310` |
| HU | `../harness/candidate-repeat-unit-classification.json` | `3bfe5a340eb514498c97f7737016ff280e9143102530bb511a0542c225ebdf4f` |
| HR | `../harness/equal-input-repeat-corpus.log` | `8bfe14b5edb9992ff0a6b244aa9ee1d1d4bb0d22c0753cc2ec06b2e8e7243da8` |
| HB | `../harness/equal-input-baseline-corpus.log` | `2c6e42318eb80985bebab0a800345193b63832059d7f4181be531f0a25b60008` |

The sealed harness package HM contains 67 files/9,454,631 bytes; HS records each raw
file and sorted call-list digest, route counts, input manifests and exact commands.
All four candidate recordings and all four baseline recordings were independently
rehashed after retrieval. HR confirms zero corpus repeat differences; HB/HC retain
the ten baseline deltas, and HU retains the 21 unit exception-string differences.
The code patch P was applied to a fresh base export and reproduced all 28 code/test/
tool file hashes exactly (`patch-reproduction.json`).

## Remaining before Gate 0 closure

1. Resolve the 21 raw exception-string repeat differences through a scoped instrument
   repair and refreshed evidence, or an explicit authorized disposition. This frozen
   object does not include such a repair or infer an acceptance waiver.
2. Disposition the ten stable corpus analysis differences against the authorized
   baseline contract. The recovered precheck supports their earlier origin, with the
   historical provenance limitation stated above; neither origin nor passing tests
   alone authorizes changing the baseline or adding an exception.
3. The lane owner briefs independent Consistency and Safety reviewers using the frozen
   code/document tuple, the original findings and this evidence. The final review
   object and its manifest are identified in
   `target/g6au-gate0/integration/review-object.json`; its code is byte-identical to the
   tested candidate, with only documented authority/evidence updates since that freeze.
   Their re-verdict determines closure. This implementer does not mark prior findings
   closed, issue GO, change the maximum remediation-round policy or commit the patch.
