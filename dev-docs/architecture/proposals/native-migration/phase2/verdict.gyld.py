"""Phase 2 checkpoint. Read result.gyld.py with both verbatim review reports."""
from gyld import Component, model, use


class Acceptance(Component):
    status = 'Accepted at GWZ 54b125e1d38f5a27c3545889f5ee7bd4f04fcbc2 and GARNS 5114e25d145ad3d0317f672a05166be631a8153f after Phase2-ReviewCode.md and Phase2-ReviewState.md reported GO. Only the selected synthetic schema milestone, result proposal and workload label correction. No Phase 3 or production switch authorization.'
    review = '19 December 2026. One peer-blind Code and State round, zero remediation rounds. No P0 through P2. One State P3 during review. No shared defect or known escape. Both reviewers exercised the isolated consumer and verified benchmark labels.'
    checks = 'Phase 1 labeling P3 resolved. Concatenated fresh runs verified 28 samples and four medians. Rust release tests passed 12 application and 18 graph cases. The initial forced-native unit run had eight NativeUnavailable failures when children replaced PYTHONPATH. Linked the binary into the temporary venv. Default selection passed all 1037 tests. Six focused methods including the affected subcases reran with forced native selection. The final strengthened minimum-capacity fixture passed the isolated test again including under -S and both reviews. Temporary instrumentation rejected the positive control and counted exactly 19 parses with zero loaded reparse. Gyld structural capture passed.'


class NativeReadCoverage(Component):
    finding = 'State P3-1 remains a regression coverage follow-up for the Phase 5 loaded-CST gate. Existing Python open traps and native parse instrumentation cannot detect all native filesystem calls. No source reopen observed. Keep the reviewed candidate unchanged.'
    evidence = 'Additional macOS experiment after review. In a fresh temporary working directory placed named pipes at main.garns and schema.garns. Supplied fixture contents from elsewhere under those logical names. A parent polled each pipe with nonblocking writer opens every 2 ms, closing immediately on connection, with a 15 second deadline. The child used the reviewed extension and resolved each frozen success, missing reference, duplicate option and capacity failure twice, checking expected outcomes. Successful graphs also round-tripped.'
    control = 'A native read_graph_json call on alternating logical paths before each resolution produced eight detected reader connections, four per path. Without those control reads the same cases exited zero with no connections. This detects ordinary blocking opens even if data is discarded. It is supplemental evidence, not a portable automated trap for metadata probes or nonblocking opens. Add durable file access monitoring alongside the later public loaded-document tests.'


@model
class SliceVerdict(Component):
    decision = use(Acceptance)
    followup = use(NativeReadCoverage)
