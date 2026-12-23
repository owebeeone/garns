"""Formatter implementation | Independent review and isolated checks"""
from gyld import Component, model


@model
class FormatterCheckpoint(Component):
    outcome = """NativeFmt-ReviewCode-2.md and NativeFmt-ReviewState-2.md both
returned GO for GARNS 81bec4aa5a4000f27c1487eca9d3593e6ab3d5d6 and GWZ
51c811b869e16b4d85fc7d98ee11079ec7e1240b under implementation.gyld.py.
Two rounds. Both word splitting defects and the interruption reporting gap
closed in one correction. State withdrew the empty path finding after a
sentinel test and source inspection. No outstanding reviewer findings.
Approval covers opt-in implementation only. No release, bulk rewrite,
compiler change, Phase 6 verdict or mandatory CI gate."""
    build = """macOS arm64, CPython 3.13.12, rustc 1.96.0, maturin 1.13.3
build --locked --offline --release. Wheel SHA256
2d8a426d2c5017896cbafdbb6ed9a375af46e0acf4d7f951e7ed4ef003561c88.
Unchanged grammar SHA256 dac1d23bcb54e6c41226d22d58f10cd940a006dd8492d43c7fee2e2fd1a9e423.
Isolated candidate from 4b8de11 with corrected formatter files at 81bec4a.
Cargo test --release --offline --locked -p garns_syntax passed 8 tests.
Nine formatter tests and docs/examples/formatter/verify.py passed outside
the checkout with the installed wheel. Initial unit environment lacked the
optional dataclass package, Git grammar history and extension access under -S.
After installing requirements-module-model.txt in a disposable unit environment,
exposing only the native package via PYTHONPATH and supplying repository
history for git show, python tools/run_tests.py passed all 1443 unit tests."""
    corpus = """Format the 250 entries from git ls-files '*.garns' at d3617a3,
excluding the two new documentation files tested separately. All reparsed and
stabilized on the second invocation. 234 changed in isolated copies. Five
operator replacements and eight lines with unbreakable names over target.
For all 22 programs from tests/test_switch_goldens.py compare live graph JSON
before and after formatting. Observed only coordinate changes and nine
diagnostic ID changes with corresponding root references. No fixture refresh.
Approximate first and repeat process CPU for all 250 inputs, 1.28 and 1.25 s.
Peak process RSS about 136 MiB including inputs and retained formatted results.
Median of seven formatting calls with 1000 and 4000 integer call arguments
took 4.29 and 18.70 ms. Informational measurements on one machine."""
    compatibility = """Replayed both per-application checks from
corpus_tests/test_public_applications.py. Originals 26/26, formatted copies
24/26. Open edX check and analyze both fail. Restoring just the ++ in the
sourceSqlEndsWith rule in openedx/schema-openedx-core-1.garns on a formatted
copy restored 26/26. The original compiler accepts Text ++ Text there but
the sum path rejects Text with E_COLLECTION_TYPE. Unconditional conversion is
owner-directed. Warn users on replacement. Separately investigate aligning
runtime Text addition before general rollout. No relaxation of the input
grammar, no operator removal, no application edits. A file rename race with
an uncooperative concurrent editor remains documented in docs/formatter.md."""
