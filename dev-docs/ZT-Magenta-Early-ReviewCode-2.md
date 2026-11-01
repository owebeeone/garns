Focused recheck: **NO-GO pending the remaining P2-2/P2-3 cases.**

- **P2-1 closed.** Symbolic member interning now releases the immutable borrow. The new `T.Member` regression passes.
- **P2-2 original signature counterexample closed; strictness incomplete.** `Source::Signature` now requests constraints, non-value defaults and family contracts through graph dependencies. However, `source_scalar::literal` → `intern_constant` still calls unrestricted `symbol_term` → `signature_for` for list types. Reproduction: `module Test { public alias A = [1] }`. Explicitly use bounded builtin construction, migrate that dependency, or decline the unsupported case before old evaluation.
- **P2-3 closed for peeling/module applications; open for concepts.** The cache branch excludes `Kind::Concept`, so a warm concept still creates a job and requests `Selection` before its reusable concept value is consulted. Reuse the completed concept outcome or skip completed selection producers.

The `(pointer, scope)` source-site map resolves the previously noted identity issue.

Ran `cargo test -p garns_resolver --test scheduler_variadics -- --nocapture`: **3 passed, 0 failed**. This verifies peeling, forwarding/zip and the added early regressions. It does not yet verify list strictness or warm concept reuse. No files were modified.
