# Target naming — implementation acceptance

Status: **accepted at GARNS 1bce298083425992356af06d6d47d9bb5ba8ff25 and
workspace 09a5e21d42f48d15760c7c9360c2b5e43af67a26 after the independent Code
and State closure reports both returned GO. This accepts frontend attachment
binding and explorer exposure only.** Date: 29 October 2026.

## Accepted outcome

Optional `target_scope` on create and `target_name` on resource bind ordinary
module definitions using existing argument/constant/alias/specialization services.
The graph exposes bound modules, evaluated arguments, structured owner paths and
clause origins without changing logical names or allocating metadata components.
Creation scopes follow actual outer-to-inner ownership, including shared providers.
Illustrative Tag/Schema/Name modules are in examples/target-naming/naming.garns.

Backend interpretation, composition/separators, physical collision checking,
migration hints/artifacts and replacing the retained PostgreSQL probe are deferred.
Standalone creation retains its explicit resource-semantics/import limitations.

## Evidence

- Initial source checkpoint: 1719cf7c1269cf03e3df1539dc347a88f603fb05,
  workspace 101c9d26d5cd074037f6c53aaa7ed8b9bee3b04c.
- Nine focused target naming tests passed (owner and both reviewers).
- Twelve PostgreSQL probe compatibility tests passed in 16.264 seconds.
- Example module file: supported `python -m garns check` reports one file,
  zero errors, zero dependent obligations.
- Initial full regression: 521 tests, one failure and one skip in 389.841 seconds.
  OC-1 was a documentation-context defect, not a binding defect. Initial reviews
  had reported GO; they did not detect this owner-regression finding.
- Correction: four ordinary module definitions make public examples self-contained.
  No grammar, implementation, API or test expectation changed. RemPlan-1 records
  the disposition; both closure reviewers independently reran the original failing
  documentation test unchanged and confirmed closure.
- All twelve template acceptance tests passed in 24.231 seconds.
- Final `../.venv/Scripts/python.exe -B tools/run_tests.py`: **526 tests,
  zero failures/errors, one skip, 393.997 seconds**, exit 0. The final run includes
  all nine new tests and reads the corrected documentation. Implementation/tests
  were unchanged throughout that run; the documentation correction was committed
  before its documentation test executed.
- `git diff --check` passed. Source checkpoint remained unchanged through closure.

## Review merge and audit ledger

[Code report](TargetNaming-ReviewCode.md) and [State report](TargetNaming-ReviewState.md)
returned GO at the initial checkpoint. [Code closure](TargetNaming-ReviewCode-1.md)
and [State closure](TargetNaming-ReviewState-1.md) returned GO at the corrected tuple.
Original reports are filed verbatim. Canonical generated prompts are filed as
TargetNaming-PromptCode.md and TargetNaming-PromptState.md. The correction is
recorded in [RemPlan-1](TargetNaming-RemPlan-1.md).

One implementation gate, two peer-blind axes, one bounded documentation correction
round, zero architectural roots, zero open findings. Defects by discovery phase:
focused tests caught one fixture expectation issue before checkpoint; full regression
caught OC-1 after initial GO; final full regression and closure found no escaped
implementation defects. This is not a claim of exhaustive correctness.

Work is committed locally on main; this acceptance does not authorize a push.
Unrelated IdentifierAliases-DRAFT.md and MigrationHints-DRAFT.md remain untouched.
