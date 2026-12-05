# Resolver engine redesign: remediation plan, round 3

Object: `ResolverEngine-Redesign-DesignAndPlan-DRAFT.md`.

| Revision | sha256 | Note |
|---|---|---|
| Revision 3 (reviewed) | `de7d459eeaa56942ff9f95f20aed1a901b49c892f286335b700014bb356786f6` | Kept as `ResolverEngine-Redesign-evidence/DRAFT-revision-3.md` |
| Revision 4 (this remediation) | `cc294515924ade6a5220fda958e02c8ac949e48c90f2d0c336e8f4bb82dc3e84` | |

## Round-3 verdicts

| Report | Verdict | Findings |
|---|---|---|
| `ResolverEngine-Redesign-DesignAndPlan-ReviewConsistency-3.md` | NO-GO | 1 P2 (P2-8) and 1 P3 (P3-18), both non-architectural. The reviewer pre-committed to GO on a revision that resolves P2-8 as specified. |
| `ResolverEngine-Redesign-DesignAndPlan-ReviewSafety-3.md` | GO | 4 non-blocking P3s (P3-17 to P3-20), all non-architectural |

## Process

Two remediation rounds have been used. The review loop permits a third round only if it is confined to non-architectural corrections; any architectural root cause found in it stops the lane. Both reviewers classified every round-3 finding as non-architectural.

Revision 4 contains only text corrections:
- an added boundary row;
- a narrowed rule;
- one corrected diagnostic code;
- two cycle rules;
- crate, step and lint wording.

It changes no query contract, condition algebra or runtime element.

The re-verdict goes to the same two reviewers. Acceptance needs GO from both axes on revision 4.

## Dispositions

### Consistency axis, round 3

**P2-8 — fixed.**

What changed:
- §2.6 now separates candidate boundaries from instance boundaries.
- A new table row covers a `supports` probe at an instance boundary: in a primary's `requires all` or `requires`, in a concept body, or in any other producer that is not a candidate. Its owned set is every binding of that instance's environment, including inherited bindings and its own defaults.
- The text says what an instance boundary produces.
- The "not owned" column, DR-12 and principle 4 are restricted to candidate boundaries.
- The `Holder[Missing].Result` authoritative case now expects `E_TEMPLATE_REQUIREMENT`.
- D-9 row 13 states its instance-boundary step.
- §2.5 names the fact-sheet rules this design supersedes: R2b, R14 and R15's validation test.

Closure test: from the §2.6 table alone, §2.7 derives:
- D-9 rows 1 and 13 with their pinned codes;
- the trailing program at `probe_sources.rs:312-323`;
- `Holder[Missing].Result` as hard `E_TEMPLATE_REQUIREMENT`;
- `Closed[Good].Result` and `scheduler_aliases.rs:144-182`, unchanged.

**P3-18 — fixed.**

What changed in §2.8:
- the runtime gives each stalled SCC an id;
- an application's projected diagnostic replaces only the outcomes of its own SCC's cut keys, and a failure from another SCC is kept;
- a selection reports its first hard candidate in registration order;
- the literal-first row is re-derived through the two SCCs.

The reviewer's notes are also applied: the shared-cycle anchor includes rank, and the member-probe label takes precedence.

Closure test: the `:580-625` rows derive in both orders from the stated rules.

### Safety axis, round 3

| Id | Disposition | Closure |
|---|---|---|
| P3-17 | §3.1: the oracle edits are made in steps 0.1b to 0.3 and frozen at the Phase 0 exit. The case format and comparison live in a new `garns_cases` crate (§2.2), which depends only on the standard library and `serde_json`. Both the oracle's replay binary and `garns_conformance` use it. The Phase 0 exit checks that the two classify a sample identically. Step 0.2 was split into 0.2 and 0.2b. | Stated |
| P3-18 | Permitted edit 1 adds `native/oracle/.gitignore` with `/target/`, and the `[workspace.package]` table. | Stated |
| P3-19 | Step 5.2 now covers every test edit needed for `cargo test -p garns_resolver` to build and pass: counter, `uses`, `route_selections` and `report_retained_proofs` reads in every file; the four parity files and the one `replay_plain` test deleted. Step 5.3a restores work assertions through `Db::metrics()`. The facade counts executed roots only, so `route_audit.rs:37` holds. | Stated |
| P3-20 | §3.7: each generator keeps its source test's expected outcome. A bound result counts only when both sizes produce that outcome. | Stated |

The reviewers' residual notes are applied too:
- step 5.4 accepts closed oracle-wrong entries for graph goldens;
- case data files are outside the lint's scope.
