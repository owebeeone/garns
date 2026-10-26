# GARNS parser

The supported parser development path is the `garns` Python package in this repository. Its grammar and syntax parser were promoted from the experimental implementation after review. Only parser code and generic behavioral tests were carried across; checked-in examples are invented. The archived resolver, compiler, runtime and application studies are not dependencies.

Requires Python 3.11 or later and the pinned Lark dependency in `requirements.txt`. Run from this repository root:

```sh
python -m pip install -r requirements.txt
python -m garns tests/fixtures
python -m garns tests/fixtures/catalogue.garns --dump-tree
python -m unittest discover -s tests -v
```

The library exports `make_parser`, `parse_text`, `tree_document` and `ValidationError` from `garns`. It parses complete input, refuses ambiguous forests and preserves grammar tokens, documentation comments and source locations in a concrete syntax tree. Ordinary comments and whitespace are ignored by the grammar; the CST is not a lossless formatter representation. `garns/grammar.lark` is the canonical grammar source for this development baseline.

CST JSON uses schema `garns.cst.v1`. Spans are half-open Python Unicode character offsets, with one-based line/column positions; offsets are not UTF-8 byte offsets. Source digests hash the original UTF-8 bytes. CRLF input is preserved by the CLI. Numeric spellings remain tokens rather than being converted through floating point.

The CLI parses each file in a subprocess with a default 256 KiB byte limit and 30-second wall-clock deadline, including grammar loading. `--max-bytes` and `--timeout` override those bounds. Exit status is zero for valid input, one for syntax/ambiguity failure and two for input/worker/budget errors. With `--dump-tree`, stdout contains one JSON document per valid file and status goes to stderr. The in-process library API has no execution deadline or input-size enforcement.

This is syntax parsing, not name/type resolution, authorization, lowering or execution. Syntactically valid unresolved declarations may parse. Promotion preserves the experimental syntax baseline; it does not promise every historical language version. See [promotion evidence](PARSER_PROMOTION.md) for compatibility coverage and [the starting brief](../docs/ParserStartingBrief.md) for the component boundary.
