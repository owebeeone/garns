"""Reproduction notes for the first candidate. See the gate subject for later retests."""
from execution_concepts import Source

class Environment(Source):
    """Local macOS 26.6.2, Apple M3 Pro, Rust 1.96.0, Python 3.11.16. Shared machine."""
    context = 'Run from the pinned GARNS member native directory. Use private, empty build targets, separate for oracle and main. CARGO_PROFILE_TEST_DEBUG=0 and CARGO_PROFILE_DEV_DEBUG=0. Cargo commands below use --offline and --locked.'
    model = 'cargo test -p garns_kernel -p garns_engine -- --nocapture in debug and with --release. cargo fmt -p garns_kernel -p garns_engine --check. cargo clippy -p garns_kernel -p garns_engine --no-deps --all-targets -- -D warnings.'
    checks = 'Under conformance/phase1 use python3 -B decisions/check.py --list, exits/check.py --oracle <replay>, coverage/check.py --architecture <root member>/dev-docs/architecture and --step 4.N for individual assignments.'
    oracle = 'Set GARNS_REQUIRE_ORACLE=1 throughout. From oracle run cargo build --bin garns_oracle_replay and GARNS_CAPTURE_DIR=<empty scratch> cargo test --no-fail-fast. For serial repeat append -- --test-threads=1.'
    comparison = 'From native set GARNS_ORACLE_REPLAY to that binary, GARNS_CASE_DIR to the absolute conformance/cases/captured, GARNS_GROWTH_CAPTURE to the completed capture directory. Run cargo test -p garns_cases -p garns_conformance -- --nocapture.'
    size = 'cargo run -q -p garns_conformance --bin size_report -- "$PWD" reports physical crate lines. Count per-step Rust additions from the member commit pairs separately. Phase 0 tool lists only Phase 0 steps.'
    checks_limit = 'A temporary syn 2.0.119 AST checker outside the workspace parsed the 13 new Rust files including disabled branches and checked conditional attributes, macro tokens and else bodies. Rust syntax requires the other block bodies. No new dependency or expansion audit.'

class FirstModel(Source):
    """Tests on the model and catalogue as integrated in CandidateOne."""
    tests = 'Debug and release each passed 11 laws, 34 chain fixtures, seven growth tests and nine catalogue tests. Formatting, strict scoped Clippy and ten structural checks passed.'
    chains = 'D-9 rows 1–20, E1–5, follow-up calls, W3, OW-17 through OW-19 and seven length triples by eight ownership masks, reused in both directions. Synthetic producer atoms, paths and owners are supplied. Derivation by an engine remains untested.'
    independent = 'Temporary witnesses additionally checked 55,608 mask assignments and detected 11 of 11 seeded errors. These scratch observations supplement the committed tests. No portable artifact is claimed.'
    catalogue = '17 typed query families map 14 Operation, 12 Source and 11 Output variants, 12 nested uses and six evaluation owners. The proposal distinguishes description, scope, registration mode and read-only operands. It carries the chosen issue separately from full reasons.'
    rationale = 'Source::Pattern in the sketch is a reference mode. Registration reads a shared traversal. Preserve lexical access and environment identity. Keep pending guards out of the winner set. Section 2.8 distinguishes stable module-only cycles from projected cycles with concepts. These are contracts to test in any later runtime.'
    cost = 'Each of six positive generators checked answers and all five measured fields from n to 4n. Peak 4.0385 times on inherited flag classification, 6656 to 26880. The deliberately quadratic scan preserved answers but missed projections 62504 to 897162, 14.354 times. Passing this set missed a nested chain found in review.'
    pre_review = 'Pre-integration experiments exposed repeated joins of interleaved sets, rescans of shared failures and rewalking ambient inputs. The integrated model memoised subtree unions, shared condition groups and skipped unaffected root prefixes. The growth tests retain those examples.'
    limit = 'Handles belong to a single Db. Supply each bound path explicitly. Work counters exclude observation, general hash implementation, allocation and wall time. Timing on the production resolver cannot be inferred from the model.'

class CaseCoverage(Source):
    """Step 1.1 and steps 1.4–1.5 at the first candidate."""
    mapping = 'All 13 decisions have selectors or a structural qualification. 104 rules, 31 gap rows and 15 rules without a direct script. Each of the 42 source files has one Phase 4 assignment. Authoritative families can be required at several steps.'
    totals = '986 captured, 166 authoritative, zero reviewed. Of 166, 165 have independent expectations and one limit case has oracle basis. The authoritative scripts include 140 written queries and 26 probe functions across 30 probe scripts.'
    exits = '15 unsupported engine sites. Two read-only restrictions, seven compatibility gaps, three rule conflicts and three apparently unreachable guards. Two application diagnostics excluded. Static enumeration cannot prove reachability.'
    witnesses = '31 matching steps in 11 captures reach four sites. Sixteen synthetic failures reach eight more. Two controls succeed. Cold and warm checks compare anchors and control kinds. Separate compiler coverage attributed branches using a private instrumented build of the unchanged oracle.'
    comparison = 'Independent replay means three orders, cold and warm. For order-dependent cases the driver compares recorded cold plus all agreeing passes. Preserve 16 restricted captures, including ten environment-limited sessions. Three authoritative scripts are also order-dependent.'
