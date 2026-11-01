# ZT-Magenta — focused early finding closure

**Verdict: GO to continue the implementation. All three original early P2 findings are closed.** This does not approve final-batch acceptance, performance completion or older-evaluator retirement.

| Finding | Closure evidence |
|---|---|
| P2-1: symbolic member borrow panic | Immutable borrow ends before symbolic member interning; scheduler-only `T.Member` regression passes. |
| P2-2: strict source entry executes old dependencies | Signature constraints/defaults/family contracts are graph dependencies. Recursive entries now decline under `source_active`; rejection occurs before in-flight state mutation at the checked boundaries. List literals explicitly decline before the old list-type construction path. `closed_list` asserts `E_SCHEDULER_UNSUPPORTED` and empty legacy audit. Nested scheduler restarts are rejected. |
| P2-3: warm selection reexecution | Completed module selections and reusable concept outcomes are consulted before producer creation. Warm peeling and concept regressions assert unchanged relevant matching, admission, guard, body and publication work. |

The bounded causal-reference leaf is restricted to bare builtin types or bound atomic formals. Other recursive causal references decline explicitly.

Verification:

```text
cargo test -p garns_resolver --test scheduler_variadics -- --nocapture
7 passed; 0 failed
```

The suite also covers forwarding/zip, defaults, builtins, indexing—including rejection of index `2^32`—cycles and session reuse after a depth failure. These support the representative mechanism; they do not replace outstanding scheduler-only cases, growth measurements or final review.

Reviewed uncommitted tree over GARNS `eb38b3fed1be357dd6d41d8b67e8fd8117d23f5e`. No files were modified. Source hashes at closure inspection:

- `source_task.rs`: `0A149E222844FD4ABD81F90D4445B3D19669E605D9B043EBAF8FC75DE906EF20`
- `source_binding_task.rs`: `F19C4E1C01F87D5ED1CAE71A0BA2D10D55928E3DA517B24A9F6800BB0E2030EC`
- `source_signature.rs`: `F63DB9D561561CB8E23CDC088D4D6CEB4375C5E4179D2B72C703A0AA15D25DB6`
- `source_scalar.rs`: `D500097EC28BD2130C9DC81B18D2F185ADAC67807FD44A7FF3832AA1608262D5`
