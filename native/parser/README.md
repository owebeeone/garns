# Optional native parser

This component executes the LALR table generated from `garns/grammar.lark`.
There is no second grammar. Generate after every grammar change:

```
python tools/generate_native_parser.py
maturin build --release --locked --manifest-path native/parser/Cargo.toml --interpreter <python> --out native/parser/dist
uv pip install --python <python> ./native/parser/dist/<wheel-file>
```

Replace `<python>` with the selected Python interpreter. The installed
distribution is **garns-native-parser**; `_garns_native` is its import name.
Use it from that interpreter through `garns.parse_document(source)`; automatic
engine selection prefers the compatible installed extension. Set
`GARNS_PARSER_ENGINE=python` to explicitly use Python/Lark instead.

To remove the optional extension from the same interpreter:

```
uv pip uninstall --python <python> garns-native-parser
```

Automatic parsing then uses Python/Lark. If `GARNS_PARSER_ENGINE` was explicitly
set to `native`, clear that setting (or change it to `auto` or `python`) first;
forced-native mode deliberately reports an unavailable extension rather than
falling back. GARNS's Python parser and semantic frontend remain installed.
Start a fresh Python process after changing the optional installation; already
imported native modules remain loaded in an existing process.

The isolated wheel builds with maturin and Rust (Cargo); GARNS itself retains its
Python dependency installation. This crate is a member of the Cargo workspace in
`native/` (`native/Cargo.toml`, with the lock file `native/Cargo.lock` pinning native
dependencies):

- `native/syntax` (`garns_syntax`): the table-driven LALR runtime and its CST types,
  shared by the bindings and the Rust resolver;
- `native/resolver` (`garns_resolver`): the Rust resolver (pure Rust; see
  `dev-docs/RustResolver-ImplementationPlan-DRAFT.md`);
- `native/parser` (this crate): the PyO3 bindings that build `_garns_native`.

Rust-only checks run from `native/`: `cargo test --release`. The crates require
Rust 1.96 or newer (`rust-version` in their manifests). The
extension is `_garns_native`, while `garns.native_parser` owns compatibility and
syntax error translation. No Rust toolchain is needed to use a prebuilt wheel.

The generated table stores its SHA256 of normalized UTF-8 grammar text, table
format version, and Lark generator version. The runtime API version is separate.
Loading checks API, table format and exact grammar fingerprint before parsing.
An unavailable/incompatible binary raises `NativeUnavailable`; callers may use
Python for that case only. A syntax failure or internal native runtime failure
propagates and must never trigger Python fallback.

The parser returns ordinary Python dict/list/token/span CST data and releases the
GIL during parsing. Table regex matching errors remain hard runtime errors.
Regenerate with pinned Lark 1.3.1.

The extension also runs Rust resolver code, not only the parser: the Gate 0
prototype resolver (`prototype_resolve` and its lazy `ResolvedPrototype` handle) and
the Phase 2 parity entry point `core_dump`. Both resolve with the GIL released, on a
thread whose stack is sized for their recursion bound (`garns_resolver::stack`). The
prototype also renders its results on that thread; a panic, an internal parser
failure or a resolution thread that cannot start raises `RuntimeError` with an
`E_INTERNAL` message, never `PanicException`, and invalid input raises `ValueError`.
`core_dump` raises `ValueError` for every error; a panic on its resolution thread
carries an `E_INTERNAL` message.

Standard PEP 517 tooling may also build `./native/parser` using its isolated
`pyproject.toml` (maturin >=1.9,<2). The extension uses PyO3's `abi3-py310` feature: the
CPython stable ABI with Python 3.10 as its minimum, retaining the extension's
existing Python requirement. One wheel can run on supported standard CPython
minor versions from that minimum on the same OS and architecture. GARNS itself
requires Python 3.11 or later. Separate wheels are still required for each target
platform/architecture; this does not promise compatibility with free-threaded
Python or other Python implementations.

Maturin records the stable ABI in the wheel and extension filenames. Install the
wheel with normal packaging tools; never expose a version-specific build under
an untagged `_garns_native.so` filename. For compatibility checks, build once and
install that exact wheel into separate interpreter environments, then run the
native graph tests in each. The build interpreter is explicitly selected by
`--interpreter`; the stable ABI minimum is selected by the Cargo feature.

`python tools/generate_native_parser.py --check` validates the complete committed
artifact without writing it; use this in CI. `--output <path>` writes an isolated
artifact (or checks it with `--check`). State IDs are assigned by breadth-first
traversal from the start state with symbol-sorted edges; rules and terminal IDs
are sorted separately. The ordered terminal candidates inside every contextual
lexer retain Lark's exact priority. Output bytes are independent of Python hash
randomization. Export rejects LR conflicts and unsupported lexer callbacks.
Importing the generator performs no compilation, writing, or global patching.

Generator regressions: `python -m unittest discover -s native/parser/tests -v`.

Document parsing enforces a maximum of **128 retained CST node levels** in both
engines. Genuinely nested expressions beyond this budget receive `E_PARSE_LIMIT`
(`ParserLimitError`) at offset 0, line 1, column 1, with the message
`syntax tree exceeds 128-node depth limit`. Boolean chains use a flat retained
CST, so long conjunctions/disjunctions do not consume nesting depth. This is a document/serialization
budget, separate from grammar recognition; raw Python `parse_text` still exposes
its Tree API. Syntax errors take precedence, even in over-budget input.

Native reductions track retained depth (inlined helpers add no level), discard
bounded over-budget payloads and continue LR recognition. This prevents recursive
conversion/destruction stack overflow while preserving syntax-error priority.
API version 2 requires the dedicated `NativeLimitError` export and depth metadata;
unsafe older binaries are unavailable and cannot be selected. Limit and internal
failures never cause fallback. Crash regression probes run in isolated children
with deadlines: `python -m unittest discover -s native/parser/tests -p test_safety.py -v`.


## Native resolved graph views

The same extension exposes the bounded Rust graph through
`garns.resolved_graph.resolve_sources`, `from_graph_json` and `read_graph_json`.
The first accepts logical source pairs and explicit library root selectors;
the latter two use the Rust JSON importer. Returned graph/root/type/field
handles are frozen views retaining the Rust arena, not Python graph copies.
`graph.roots()` enumerates these library roots. Compare `.identity` values to
check shared nodes; Python wrapper object identity is not significant.

The admitted graph slice includes plain records with scalar builtin field types,
scalar-valued aliases, closed module applications, captured family contexts and
mixed complete/failed root outcomes. Arguments, bindings, exact values, identities
and diagnostics survive import. Worlds/resources, expressions, pending results,
guarded/inherited modules and parameterized builtin type views are not yet
published; unsupported coverage raises without invoking the older resolver.

Graph binding contract version **2** exposes nullable root declarations and
owned diagnostics plus argument/binding views. Rebuild older graph binaries;
the Python facade rejects contract version 1. Parser API version 2 and parser
behavior are unchanged. The same stable-ABI wheel is tested on Python 3.11 and
3.14; no release or other platform/free-threaded compatibility is claimed.

Build/install by the commands above. Normal builds do not require Taut because
the generated Rust/Python transport sources are checked in. Run the real-wheel
checks with `python -m unittest discover -s tests -p test_resolved_graph_native.py -v`
from the member repository. See `dev-docs/ResolvedGraph-PythonViews.md` for scope.
