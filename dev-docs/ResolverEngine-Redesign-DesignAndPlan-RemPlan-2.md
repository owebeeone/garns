# Resolver engine redesign: remediation plan, round 2

Object: `ResolverEngine-Redesign-DesignAndPlan-DRAFT.md`.

| | Content hash | Kept as |
|---|---|---|
| Revision 2 (reviewed) | sha256 `97da2678bd70ae982acac87d6184f3ee327cb0f11b6e4c51209a3f462b66dfb6` | `ResolverEngine-Redesign-evidence/DRAFT-revision-2.md` |
| Revision 3 (this remediation) | recorded when the re-verdict is dispatched | the object itself |

**Reviews**
- `ResolverEngine-Redesign-DesignAndPlan-ReviewConsistency-2.md`: NO-GO. 2 P2 and 8 P3. No new architectural root cause.
- `ResolverEngine-Redesign-DesignAndPlan-ReviewSafety-2.md`: NO-GO. 4 P2 and 9 P3. No new architectural root cause.

Both reviewers pre-committed to GO on a revision that resolves their P2 findings as specified.

**Process.** This is the second and last remediation round. All findings from both axes are resolved in one patch, revision 3. The re-verdict goes to the same two reviewers, with their context intact: no reviewer labelled a finding architectural, and revision 3 changes no shared interface beyond the specified corrections.

**Blind convergence in round 2**

| Consistency | Safety | Shared defect |
|---|---|---|
| P3-3 | P3-11 | Lint residue in carried files |
| P3-13 | P2-12 and P3-12 | Step 5.2 pre-commit compile, and the `scheduler["symbol"]` read |

## Dispositions

Every finding is accepted. None is disputed.

### Consistency, round 2

| Id | Disposition in revision 3 | Closure test |
|---|---|---|
| P2-6 | §2.8: the shared-versus-projected split is decided by edge labels (a `Source` label versus selection-phase labels). §2.3 adds the label to every request. §2.8 states how written applications in guards, requirements and concept bodies are requested, and how member-probe keys are labelled. `Symbol` is dropped from the cycle list. The departure from the adjudication sketch is stated. §2.8 has a derivation table for `:46-86`, both parts of `:91-150`, `:156-195` and `:580-625`. | §2.8 derives the four tests with code, line and column. |
| P2-7 | §2.6:<br>• the owned sets hold only the classifying candidate's own actual inputs;<br>• the worked example is re-derived through R20 and R21 at `Use`'s probe, with no producer-frame boundary;<br>• the member-probe section states that member-alias failures are projected to the probing boundary;<br>• the member-node barrier row is restricted to consumers that are not probes.<br>DR-12 is restated with the controlling sentences, and its default is now "not owned" for both condition kinds. §2.7 adds both programs as authoritative cases. | §2.6 and §2.7 derive `Closed[Good].Result` and `Holder[Missing].Result` from the owned-set table alone. `scheduler_aliases.rs:144-182` still gives `Outer` hard and `Use` `Text`. `scheduler_variadics.rs:621-633` keeps its three pinned roots. |
| P3-3 | §2.10 adds the lint-residue edits: `model.rs` `unreachable!` and banned words, `binding.rs:482`, the `matching.rs:1090` test name, and the comment at `execution/tests.rs:736`. | Every carried file passes the stated lint with its stated edits. |
| P3-11 | §2.5 defines mandatory operands, amends R15 to the caller-independent test, and cites contract line 7. The changed program is an authoritative case in §2.7. §6 is corrected. | §2.7 derives the program. |
| P3-12 | §2.5 states how pending interacts with formation, Boolean operators, selection and guards. §2.7 derives the `outer = Holder` half. | Both halves are derived. |
| P3-13 | Step 5.2 now includes every compile-level test edit, including `verify_deferred_composition` and `resolved_graph.rs:61`. Its pre-commit check builds every target. | Every target that step 5.4 relies on compiles on the 5.2 candidate. |
| P3-14 | §2.6 adds the failed formal slot to the outcomes that are closed. | Stated. |
| P3-15 | §2.3 and §2.8: completed outcomes are free and unchecked. §2.4: an outcome is `Run` if any condition is `Limit`. §2.8 derives the `Shallow` then `Deeper` script. §2.4 corrects the role of `failure_at_callsite`. | Derived. |
| P3-16 | §2.8 and §2.9 add `effects` to the `Creation` key. | Stated. |
| P3-17 | §2.11 marks DR-2 and DR-8 as changed, and step 1.1 obtains their re-confirmation. | Stated. |

The label correction for `intern.rs` and `stack.rs` is applied in §2.2 and §2.10: 5,710 lines are copied to the kernel, 163 move to `garns_decl`, and the product crate shrinks by 31,485 at step 5.2.

### Safety, round 2

| Id | Disposition in revision 3 | Closure test |
|---|---|---|
| P2-3 | §3.1: a permitted edit registers documents at `resolve_document_selection`. §3.2 adds an `Apply` step whose receiver is an earlier script position. §3.4 captures the graph and application sessions and the 2 graph-entry probes. §2.9 maps `Source::Apply` to a new `Apply` family. Step 4.20 runs them against the new engine before cutover. | The coverage table shows replayable cases for `application_graph.rs` and the 19 golden tests. `Source::Apply` appears in §2.9. |
| P2-7 | The Phase 3 slice set names five growth generators. A bound failure on any one of them fails the gate. Step 0.7 ports the generators. | The gate row names its generators. A quadratic per-site projection fails the bound. |
| P2-11 | §3.3 defines the comparison: `result` and `dependent` per position, identity as an order-invariant partition of positions, and one-session mode on `result` only. §3.2 defines `Independent` on that basis. | `[A, B]` with distinct results is `Independent`. East ≠ west is checked in reverse order. `:220-240` remains `OracleOrderDependent`. |
| P2-12 | Same root cause as Consistency P3-13. | Same. |
| P3-8 | §3.1: the oracle is its own Cargo workspace, excluded from the main one, keeping the library name `garns_resolver`. Its tests compile unchanged and nothing collides. A permitted edit adds the constraint-spelling accessor. The replay binary lives inside the oracle workspace. | The four edit kinds are enough to produce a building oracle and the specified rendering. |
| P3-9 | §3.4 contract: the writer is gated by `GARNS_CAPTURE_DIR`; the test name is taken before `stack::run`; rendering saves and restores counters; incomplete sessions are marked. The Phase 0 exit requires the suite to pass with capture enabled, zero incomplete sessions, and unchanged goldens. | Stated, and checked at the Phase 0 exit. |
| P3-10 | §3.10: the raw-text rules run before blanking. The DR-8 comparison in `compare.rs` is exempt by path. | Stated. |
| P3-11 | Same root cause as Consistency P3-3. | Same. |
| P3-12 | `instance_count()` is added in step 2.4. `resolved_graph.rs:61` is edited in step 5.2. | Stated. |
| P3-13 | Step 5.4 installs the wheel into a fresh environment and asserts where the loaded extension comes from. | Stated. |
| P3-14 | DR-13 covers the W1 and W2 expectations. §3.5 counts contract sentences as decided rules. The Phase 0 exit requires DR-12 and DR-13. | The 16 probe entries can close at the Phase 0 exit. |
| P3-15 | §3.5 states which cases count at each phase and Phase 4 step, using step 1.5's file assignment. §3.2 records provenance, with a rule id required only for `Authoritative` and `Reviewed` cases. §3.11 is restated to match. | Stated. |
| P3-16 | Steps 2.5 and 2.6 follow step 2.4. Phase 2 has a named shared-file owner. Step 1.2 is split into 1.2a–c and step 0.1 into 0.1a–b. | Stated. |

The bound exceptions from the Safety residual risks (pack `node_visits` at 8×, and `ordering_pairs`) are written into §3.7.

## Changed range

Revision 3 changes:
- §§2.2–2.11: the oracle workspace, edge labels, lifetimes, pending, mandatory operands, ownership, the member probe, cycles, limits, effects, the `Apply` family, the edit lists and the DR rows;
- §§3.1–3.11: the oracle, `Step`, comparison, the capture contract, case scope, generators, the lint and the rule index;
- §4: steps 0.1a–b, 0.7, 1.2a–c, 4.20, 5.2 and 5.4, the ordering, and the exits;
- §§1.1, 1.3 and 6.

The query contract's shape is unchanged except that each request now carries an `EdgeLabel`. The condition algebra and the runtime are unchanged except for these specified items:
- free memo hits;
- `Run` if any condition is a limit;
- labelled stall edges.
