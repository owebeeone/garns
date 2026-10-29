# Optional native parser

This component executes the LALR table generated from `garns/grammar.lark`.
There is no second grammar. Generate after every grammar change:

```
python tools/generate_native_parser.py
maturin build --release --locked --manifest-path native/parser/Cargo.toml --interpreter <python> --out native/parser/dist
uv pip install --python <python> ./native/parser/dist/<wheel-file>
```

The isolated wheel builds with maturin and Rust (Cargo); GARNS itself retains its
Python dependency installation. `Cargo.lock` pins native dependencies. The
extension is `_garns_native`, while `garns.native_parser` owns compatibility and
syntax error translation. No Rust toolchain is needed to use a prebuilt wheel.

The generated table stores its SHA256 of normalized UTF-8 grammar text, table
format version, and Lark generator version. The runtime API version is separate.
Loading checks API, table format and exact grammar fingerprint before parsing.
An unavailable/incompatible binary raises `NativeUnavailable`; callers may use
Python for that case only. A syntax failure or internal native runtime failure
propagates and must never trigger Python fallback.

The extension returns ordinary Python dict/list/token/span CST data, releases the
GIL during parsing, and does not execute semantic or runtime code. Table regex
matching errors remain hard runtime errors. Regenerate with pinned Lark 1.3.1.

Standard PEP 517 tooling may also build `./native/parser` using its isolated
`pyproject.toml` (maturin >=1.9,<2). Generated wheels are specific to the target
Python ABI and platform; build one on each supported target. No universal ABI
or cross-platform binary compatibility is claimed.
