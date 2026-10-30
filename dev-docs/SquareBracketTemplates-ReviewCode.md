# Square-bracket template switch — CODE-AXIS REVIEW

**Review object:** Member diff `c257a84bac1b29d9447047b3758bb52b983d3545..45a74c1e107a85ecc2ff3912ee19808ae5171afe`, controlled by `dev-docs/SquareBracketTemplates-Implementation.md` at the latter commit; implementation checkpoint awaiting acceptance.

**Baseline:** Workspace `D:/projects/limbo/garns-wz` HEAD `1ba4c8834245bd67b56d4ca0cbceef74e1fd7549`; member `garns` HEAD `45a74c1e107a85ecc2ff3912ee19808ae5171afe`. Both verified at review start and end. Current sources were read from the pinned checkout; baseline implementation and grammar were inspected using `git show`.

**Date:** 2026-10-30

**Axis:** Code — architecture, interfaces, call graphs and compatibility reality, including the syntax Surface mandate. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings block. I pre-commit to GO on a revision that resolves P2-1 and P2-2 as specified, with their regression tests and relevant focused gates passing.

---

## 0. Evidence base

Read:

- The complete filled `dev-docs/SquareBracketTemplates-PromptCode.md`.
- `TEMPLATES.md` and `README.md` before implementation inspection, including declaration families, applications/indexing, optional types, aliases, supported entry points, defaults and failure boundaries.
- Workspace `AGENTS.md`, `AGENTS_GWZ.md`, member `AGENTS.md`, the review-loop skill and its canonical prompt template.
- Complete controlling implementation document and `dev-docs/LALR-CST-Contract.md`.
- Historical square-bracket feasibility probe and the current corpus semantic evidence.
- Implementation diff across `garns/`, native schema publication, and public-inventory adaptation.
- In particular: `garns/cst.py:116–150`, `garns/frontend/semantics.py:110–160`, `garns/frontend/templates.py:109–175`, template binding beginning at line 219, resolver dereferencing beginning at line 439, and element-type resolution beginning at `semantics.py:558`.
- Complete offline migrator and its three regression methods.
- Bracket tests and representative generic declaration tests.
- Baseline `semantics.py` reference dispatch and the baseline canonical grammar.

Commands used the authorized interpreter, `../.venv/Scripts/python.exe`, with `-B`, from the member root:

| Focused command | Result |
|---|---|
| `tools/run_tests.py unit --pattern test_square_brackets.py` | 6 passed |
| `tools/run_tests.py unit --pattern test_square_bracket_migration.py` | 3 passed |
| `tools/run_tests.py unit --pattern test_generic_declarations.py` | 30 passed |
| `tools/run_tests.py unit --pattern test_concepts*.py` | 142 passed |
| `tools/run_tests.py unit --pattern test_native*.py` | 31 passed |
| `tools/generate_native_parser.py --check` | Passed: 1,370 rules, 2,927 states; table matches |

Ran bounded inline synthetic probes for local receiver shadowing, repeated indexing, literal indexing, invalid index operands, list aliases, migration comments and comparison defaults. Findings below distinguish proven defects from exploratory results.

The legacy grammar was loaded in memory from `git show c257a84:garns/grammar.lark` to establish that the migration counterexample was valid input before the switch. An initial direct `Lark(..., strict=True)` construction stopped because optional `interegular` is absent; repeating without lexical strict mode successfully parsed the counterexample. No installation was attempted. The project's own native-table check passed independently.

The owner supplied verification status on the unchanged tuple: exact Python/native document parity for all 201 public files; 12 of 13 public semantic and inventory/selection checks pass; TenantMind retains `E_CONSTANT_RUNTIME`. TacticalRMM passes the current inventory run. Those supplied results are distinguished from checks run independently here. The final full unit run was still active when this report was completed.

No files were modified, no builds or installations were run, and no Git mutations were performed. The observed untracked inventory and review prompts are explicitly authorized filing outputs. No current State prompt or report was read.

## Problem, requirement provenance, and scope

The requested outcome is a coordinated switch from explicit double-colon applications and angle formal headers to square brackets, while preserving supported specialization, concepts, semantic lookup, indexing and shared Python/Rust grammar behavior. The controlling document records the operator's rejection of the former spelling, selection of square brackets after a feasibility probe, request to update documentation and public examples, and subsequent propagation into other lanes.

The observed grammar problem is concrete: a mechanical delimiter replacement creates overlapping application/index productions and optional-expression conflicts. The historical probe provides a small feasibility experiment supporting a shared bracket production. Removing the angle-specific expression grammar and adding a lexical role for `optional[...]` are localized implementation choices addressing that problem. Generated native tables and CST schema publication are necessary consequences of the authorized grammar/CST change; no dependency or infrastructure expansion was introduced as a prerequisite.

Authorized components are parser/CST, existing semantic consumers, generated native tables/schema, migration tooling, fixtures/examples/evidence and current syntax documentation. Other clones remain outside this review's editable boundary. Database operations, new variadic/elaboration features and compile-time indexing remain deferred. Those deferrals do not excuse incorrect runtime indexing or an incomplete offline syntax conversion.

The chosen remedy substantially addresses the requested syntax switch. Two localized defects remain: an intrinsic-name shortcut defeats receiver-based lexical dispatch, and the offline migrator counts preserved comments as significant tokens when recognizing formal headers. Neither requires broader architecture or changes to other lanes.

## 1. Findings

### [P2-1] Bracket dispatch bypasses a local receiver named `identity`

**Location:** `garns/frontend/semantics.py:126–131`; the same intrinsic shortcut exists in `garns/frontend/templates.py:116–117`.

**Violated invariant:** A neutral bracket suffix must be classified from the resolved receiver, preserving lexical shadowing. The controlling document explicitly promises that local values shadowing family names retain lexical lookup behavior.

**Reproduction:**

```python
from pathlib import Path
from garns import parse_document
from garns.frontend.resolver import Resolver

source = (
    "module M {public predicate p(identity:list[Integer]) = identity[0]>0} "
    "export create M as x"
)
for engine in ("python", "native"):
    document = parse_document(source, "probe.garns", engine=engine)
    report = Resolver({Path("probe.garns").resolve(): document}).run()
    print(engine, [(d["code"], d["message"])
                   for d in report["diagnostics"]])
```

Both engines report:

```text
E_ARGUMENT_KIND: T0 expects target; got value (<constant>)
```

The parser accepts the local parameter, but semantic resolution substitutes the builtin `identity` solely because the authored name is `identity` and its first suffix is `bracket`. It never looks up the local list receiver. Renaming that parameter and its reference to `xs` makes the corresponding indexing case pass.

This is newly exposed by the switch: the baseline shortcut applied only to an explicit `application` suffix. Baseline `identity[0]` produced an `index` suffix and followed lexical lookup. The new shared suffix makes ordinary indexing satisfy the intrinsic shortcut.

**Impact:** Previously supported runtime indexing fails for valid local bindings named `identity`, with a misleading template-argument diagnostic. The advertised receiver-based dispatch contract is false for this name.

**Required correction:** Resolve the lexical receiver before selecting application or indexing. Preserve builtin identity application without overriding a valid local receiver. Correct both intrinsic shortcut sites consistently.

**Closure/regression test:** Add the exact source above to both Python/native semantic tests and require no diagnostics. Cover the same local receiver inside `supports(identity[0]+1)`, and retain a positive test proving the intended builtin identity application still works.

### [P2-2] Offline migration fails to convert formal headers separated by line comments

**Location:** `tools/migrate_square_brackets.py:19–31`, particularly comment handling at line 23 and positional declaration recognition at lines 25–30.

**Violated invariant:** The offline tool must convert supported legacy formal headers while preserving comments. Comments are grammar trivia, not declaration tokens.

**Reproduction:**

```python
from tools.migrate_square_brackets import migrate_source

source = "module F// comment\n<type T> {}"
assert migrate_source(source) == source
```

The pinned baseline grammar successfully parses this source. The migrator returns it unchanged. Parsing that returned source with the new parser raises:

```text
ValidationError: invalid syntax at '<type T> {}'
```

The control source `module F<type T> {}` converts to `module F[type T] {}` and parses successfully.

The migrator skips processing comment tokens during iteration but leaves them in the `tokens` sequence. Its `tokens[index - 2]` declaration check therefore sees the name instead of the declaration keyword when a comment intervenes.

**Impact:** A valid old source file can be reported as needing no changes while remaining invalid under the new parser. This breaks the migration tool's formal-header conversion contract and leaves an ordinary, legal formatting case unsupported without a diagnostic.

**Required correction:** Recognize headers using significant tokens with comments excluded from lookbehind, while retaining original offsets and preserving the comment bytes. Apply equivalent handling across all supported declaration headers, including specialization and recipe forms where applicable.

**Closure/regression test:** Require:

```python
migrate_source("module F// comment\n<type T> {}")
```

to return:

```text
module F// comment
[type T] {}
```

Parse the result with both engines. Add comment-trivia cases between relevant header tokens and retain preservation checks for comments containing misleading legacy delimiter text.

## 2. Invariant analysis

- **Surface walkthrough:** The documentation clearly distinguishes syntax-only parsing from semantic checking and presents square formal headers, applications, indexing and both optional spellings. There is no new command lifecycle requiring a paired removal operation. The migrator defaults to inspection and requires explicit `--write`; its ordinary documented conversion works, but the trivia case in P2-2 breaks the migration walkthrough.
- **Neutral CST:** `ReferenceStep(kind="bracket")` preserves authored arguments. The focused CST test confirms a bracket followed by a call remains two distinct steps. Static reference handling is not based on a parser-selected application category.
- **Runtime indexing:** Ordinary local lists, literal lists and repeated nested list indexing passed synthetic checks. Invalid arity and string list indexes produce semantic diagnostics. `supports(xs[1/0])` succeeds without evaluating division. The `identity` exception is P2-1.
- **Optional and union syntax:** Both optional spellings and union combinations passed Python/native tests. The generated table agrees with the canonical grammar.
- **Template compatibility:** Thirty generic declaration and 142 concepts methods passed, covering shared family binding, aliases, specialization and failure boundaries. No independent defect was established in those services.
- **Native boundary:** Thirty-one native-focused methods passed. Schema publication is consistently changed to v3 in the inspected Python/native producers and collector. No new runtime fallback mechanism was introduced by the diff.
- **Migration preservation:** Listed comparison, string, nested application and dynamic-fragment tests pass. A parenthesized comparison default migrated successfully in an additional synthetic control. The comment-separated header defect is independent of those passing cases.
- **Scope:** Inspection found changes directed at the authorized syntax switch and its consumers. No live database operations or new variadic/elaboration implementation were introduced.

## 3. Risks and next action

The final full settled unit run remains outstanding evidence; focused success does not substitute for it. Public corpus parity and current semantic/inventory results were supplied by the owner, not rerun here. TenantMind's disclosed constant-evaluation failure remains baseline debt, and the current TacticalRMM result is passing.

The next action is one bounded remediation patch for P2-1 and P2-2, followed by their regression tests, relevant focused checks and Code-axis verification on a newly pinned tuple.
