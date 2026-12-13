These synthetic GARNS programs pair with intentionally written `.expected` files.
Every public alias in `Test` produces one line, in declaration order. Results show
closed argument/value constructors; errors show their diagnostic code. This is a
small test view, not an exported IR or graph/report contract.

Use these pairs for readable source examples that otherwise repeat setup and
equality assertions. Keep direct tests for identity, capture provenance, causal
failure boundaries, exact diagnostic locations and work counters. Counter tests
may load the same source fixture. Expected files are reviewed inputs; the runner
has no bless/update mode.

## Graph acceptance snapshots

All ten shared fixtures now use sibling `.resolved.garns.json` snapshots, plus
ten inline-source graph snapshots. The normal Rust scheduler/publication API
produces these files for comparison and import round-trip checks. `.expected`
files are retained historical evidence and are no longer read by acceptance tests.
See `dev-docs/ResolvedGraph-GoldenMigration.md` for the inventory and limits.
