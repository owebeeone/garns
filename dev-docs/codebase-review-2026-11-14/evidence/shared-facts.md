# GARNS code base review — shared facts (established by the lead, 2026-11-14)

## Trees (ALL READ-ONLY for you)
- LANE = /Volumes/projects/limbo/garns-wz-resolver-unification/garns
  Branch codex/resolver-unification, HEAD c9255ad (2026-11-03) PLUS a large uncommitted working tree
  (62 modified + 71 untracked paths, ~38k untracked lines). This working tree is the LATEST state of the
  code and is the PRIMARY REVIEW TARGET unless your brief says otherwise.
- ROOT = /Volumes/projects/limbo/garns-wz/garns
  Branch main, HEAD e6f7502 (2026-11-02). It is a strict ANCESTOR of the lane (lane = e6f7502 + 42 commits
  + the uncommitted work). The two trees have not forked; the lane is simply far ahead. e6f7502 is in the
  lane's history, so `git -C LANE diff e6f7502 -- <path>` and `git -C LANE show <rev>:<path>` work.
  ROOT's old dev-docs were moved (uncommitted) to dev-docs/history/2026-11-03-pre-gyld/; the LANE still has
  them in dev-docs/ (474 files, mostly review/prompt records).

## Size (lines, .rs/.py, excluding target/ and generated/)
| Component | ROOT e6f7502 | LANE working tree |
|---|---|---|
| native/resolver/src | 39,969 | 71,574 (+6,218 generated) |
| native/resolver/tests | 16,439 (48 files) | 30,874 (79 files) |
| native/parser (PyO3) | 530 | 1,905 |
| native/syntax | 450 | 450 |
| native/values | 2,601 | 2,601 |
| garns/ (Python) | 14,526 | 15,762 |
| tools/ | 8,516 | 8,997 |
| tests/ (Python) | 13,952 | 16,536 |
Lane resolver src by area: templates/*.rs 18,128; templates/retained_selection/** ~15,800;
resolved_graph/** ~14,100 (+6,218 generated); application_report/** ~12,700; declarations 3,158; top-level 3,537.
The committed diff e6f7502..c9255ad for native/resolver is +34,349 / -10,761 lines in about one and a half days.

## History landmarks in the lane (after e6f7502)
- b836420..6d820a6 (Nov 2): resolved graph, Taut JSON, graph goldens.
- 674441f (Nov 3): "Complete scheduler-only Rust resolution and retire legacy evaluators" (503 native tests passed then).
- 18d714c (Nov 3): phase-two review NO-GO, architectural stop (canonical zip-failure representation).
- 440f704..079e9a1 (Nov 3): zip-failure redesign, implemented, "phase-two review closure".
- 8f9fb34..c9255ad (Nov 3): phase three: native library roots, component identities, application world/graph
  publication, graph transport design documents.
- Uncommitted: application_report/** (checker), resolved_graph v2 build/import/text, components, references, etc.
- A design reset was then started (Gyld capture under ROOT dev-docs/architecture; "Draft Architecture One" greenfield,
  unapproved). The owner now considers Gyld in its current form unsuitable and is open to a from-scratch restart.

## Test evidence (run by the lead on 2026-11-14; see the log files in this directory if present)
- LANE working tree: `cargo test -p garns_resolver` does NOT build as a whole: test target
  `resolved_graph_direct_rules_probe` fails to compile (non-exhaustive match on DeclarationView::Relation and
  NodeTag::ComponentView/ComponentEdge/Lookup; missing FieldDetails fields). Results excluding that target, and
  results for ROOT e6f7502, lane 079e9a1 and lane c9255ad, are appended below when available.

## The owner's concern (verbatim intent)
"I don't want this to be a bulky, sloppy code base. It has to be pretty precise." The owner believes the Rust
variadic work was mostly working but the design looked broken, suspects the work has diverged, and is willing
to restart from scratch, salvaging what is worth keeping (possibly only the spec).

## Yardstick — judge everything against these
Y1 Boundaries: each module has one stated responsibility; dependencies point one way; no back-channels.
Y2 One mechanism per concept: no parallel routes, v1+v2 pairs, duplicated evaluators or re-derivations.
Y3 No transitional debt in production code: oracle switches, legacy/parity/audit scaffolding, migration-lane
   names (g6au, retained, m5d, v2), counters that exist only for tests.
Y4 Size proportional to essential complexity: would a careful engineer with the finished spec need this much?
Y5 Precise data model: types carry the invariants; no stringly-typed outcomes, JSON blobs as facts,
   diagnostics used as control flow, side tables scanned to recover what a result should have returned.
Y6 Evidence: behaviour-level tests tied to language rules; known-red or ignored tests; untested paths.
Y7 Cost model: bounded/linear work, no hidden quadratic resync or replays.
Y8 Readability: names say what things are, files of reasonable size (project rule: under ~1,000 lines),
   comments explain why. A new engineer can find where a language rule is implemented.
Y9 Traceability: code maps to a requirement/spec rule; spec rules map to tests.

## Rules for you
- READ-ONLY. Do not edit, create or delete any file in either tree. Do not commit. Do not run cargo, pytest, pip,
  or any build (the lead runs tests; concurrent builds would collide). You MAY read files, use rg/grep/wc/find,
  and read-only git (log, show, diff, blame).
- Cite evidence as path:line (relative to the tree root; say which tree if not LANE). Quote sparingly.
- Be concrete and calibrated. Say what you did not read. Do not pad. A clean component should be reported clean.

## Test results appended 2026-11-14
- ROOT e6f7502 (`cargo test -p garns_resolver -p garns_values -p garns_syntax`): 54 targets, 464 passed, 0 failed,
  1 ignored. Log: testA-full.log. Note this tree still contains the legacy routes beside the scheduler route.
- LANE working tree, lane 079e9a1 and lane c9255ad: runs in progress; see testB-full.log, test-079e9a1.log,
  test-c9255ad.log in this directory (read the "test result" lines and any "FAILED"/"error" lines).
- LANE 079e9a1 (phase-two closure, exported snapshot): 64 targets, 532 passed, 1 failed, 1 ignored. The one failure
  (python_generated_records_write_a_fixture_that_rust_loads) needs the Python package/environment, which the snapshot lacks.
- LANE c9255ad (committed head, exported snapshot): 67 targets, 575 passed, 1 failed (same environmental test), 1 ignored.
- LANE working tree (uncommitted state): two test targets do not compile (resolved_graph_direct_rules_probe,
  resolved_graph_rules_probe). Excluding them: see totals in testB-full.log; 18 targets have failures, including
  scheduler_variadics (8 passed, 20 failed), resolved_graph (8/10), application_graph (6/6),
  application_components_v2 (1/7). So the uncommitted working tree REGRESSED tests that are green at c9255ad.
- No usable Python environment exists (lane .venv lacks lark; no built native extension on disk): Python tests were not run.
