# GARNS native compiler and Python bindings

Build the `garns` distribution from the **GARNS repository root**. It includes
the Python package and its required `_garns_native` extension. Follow the
[installation steps](../../docs/guide/native.md) for the matching wheel.
A prebuilt wheel requires no local Rust toolchain.

Run these checks with the same interpreter that installed the wheel.

```sh
python -c "import _garns_native as n; print(n.API_VERSION, n.RESOLVED_GRAPH_API_VERSION)"
python -c "from garns import parse_document; print(parse_document('world App {}')['schema'])"
```

Expect `2 6` and `garns.cst.v3`. Parser API, graph API and syntax tree schema
versions are independent. If loading fails, rebuild and reinstall the package
and restart the Python process. There is no Python parser fallback.
Use `uv pip uninstall garns` to remove the package and extension together.

## Building from source

Use Rust 1.96 or newer and the workspace lockfile at `native/Cargo.lock`.
The [package metadata](../../pyproject.toml) specifies Python 3.10 or newer.
The extension uses PyO3’s `abi3-py310` feature. Select a wheel built for your
operating system and architecture. The reader guide uses CPython 3.13.

- [Syntax](../syntax/) runs the LALR table generated from [the grammar](../../garns/grammar.lark).
- [Resolver](../resolver/) checks declarations and publishes resolved graphs.
- [Python bindings](src/) expose the native implementation to the Python package.

For Rust tests, run `cargo test --locked --release --workspace --exclude garns-native-parser`
from `native/`. Exercise the Python extension through the installed wheel.

## Maintaining the parser table

After changing the grammar, install the pinned generator dependencies with
`uv pip install -r requirements.txt`, run `python tools/generate_native_parser.py`
from the member root and rebuild the package. Lark is used for generation.

The generated table stores its SHA256 of normalized UTF-8 grammar text, table
format version, and Lark generator version. The runtime API version is separate.
Loading checks API, table format and exact grammar fingerprint before parsing.
An absent or incompatible binary raises `NativeUnavailable`. Syntax, limit and
internal failures propagate to the caller. The native parser releases the GIL
during parsing and returns the positioned syntax tree to Python.

`python tools/generate_native_parser.py --check` validates the complete committed
artifact without writing it; use this in CI. `--output <path>` writes an isolated
artifact (or checks it with `--check`). State IDs are assigned by breadth-first
traversal from the start state with symbol-sorted edges; rules and terminal IDs
are sorted separately. The ordered terminal candidates inside every contextual
lexer retain Lark's exact priority. Output bytes are independent of Python hash
randomization. Export rejects LR conflicts and unsupported lexer callbacks.
Importing the generator performs no compilation, writing, or global patching.

Generator regressions: `python -m unittest discover -s native/parser/tests -v`.

Document parsing enforces a maximum of **128 retained CST node levels** in the native
parser. Genuinely nested expressions beyond this budget receive `E_PARSE_LIMIT`
(`ParserLimitError`) at offset 0, line 1, column 1, with the message
`syntax tree exceeds 128-node depth limit`. Boolean chains use a flat retained
CST, so long conjunctions/disjunctions do not consume nesting depth. This is a document/serialization
budget separate from grammar recognition. Syntax errors take precedence, even in over-budget input.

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

For a selected application, use `resolve_garns` on the entry file. See the
[application example](../../docs/guide/08-worlds.md) for a JSON round trip.
The importer checks that a nested query still refers to the provider selected
by the declaring module, including when nested parameters share a name.

For individual library values, use [explicit roots](../../docs/guide/10-automation.md).
Check each root’s state before reading its declaration. Selecting a whole
guarded module can still raise `E_GRAPH_UNSUPPORTED` even when its individual
values resolve. See [troubleshooting](../../docs/guide/errors.md).

Run `python tools/check_guide.py --native` and
`python -m unittest discover -s tests -p test_resolved_graph_native.py -v`
from the member root to verify the installation. Generated transport sources
are checked in. A normal wheel build does not need Taut.
