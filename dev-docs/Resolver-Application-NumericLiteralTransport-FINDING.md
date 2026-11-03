# Numeric and null literal transport finding

Status: confirmed coverage limitation, 2026-11-03. This records evidence and a follow-up design requirement; it does not authorize a payload/schema, runtime semantic, grammar, dependency or upstream change.

The existing `LiteralExpression.value` consumer API in `garns/resolved_graph/adapter.py` (`_Literal.value`) returns `decimal.Decimal` for a NUMBER spelling, raw `str` for a string, `bool` for Boolean, and `None` for null. Root alias `constant_value`/`alias_target` APIs separately use typed `garns.values` constants; those contracts must not be conflated.

`garns/grammar.lark` defines NUMBER as `(?:0|[1-9][0-9]*)(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?` and includes `KW_NULL -> null`. Thus both decimal-point and exponent spellings are authored numeric literals, and null is an authored literal. Preserving their spelling only in syntax is insufficient to supply the existing literal-value API.

The current GARNS Taut source `native/resolver/src/resolved_graph/resolved_graph.taut.py` declares ValueKind integer/boolean/text/list_value. It has no exact decimal or null value payload. The current native constant route supports exact integers, and runtime expression checking has no null case. On the parent-built second graph wheel in `/tmp/garns-graph-bindings-venv`, these synthetic programs were exercised through `resolve_application_sources`, using `world App {derived n = EXPRESSION} create App as app build mainBuild {world app}`:

| EXPRESSION | Actual native result |
| --- | --- |
| `1.5` | `ValueError`, code `E_CONSTANT_UNSUPPORTED`: only exact integer constants are supported. |
| `1e2` | `ValueError`, code `E_CONSTANT_UNSUPPORTED`: only exact integer constants are supported. |
| `null` | `ValueError`, code `E_UNSUPPORTED_REFERENCE_CONTEXT`: runtime reference semantics not implemented for null. |

These are explicit failures, not silent success. They block full graph API parity for programs using these authored literals; they do not block approval of the separate component ownership/lookup design. Classifying a numeric literal as text, returning a generic structural expression, rounding it, or inventing an integer/null representation would change the contract and is not a repair.

Suggested next work is a separately scoped GARNS literal-value design: establish exact numeric/null source semantics and consumer values; choose a canonical lossless decimal representation and null payload in the GARNS-owned Taut contract; define version/compatibility and value-category validation; then add checker/publication/import/binding tests for decimal points, positive/negative exponents, arbitrary precision, trailing zeros, null, and invalid/mismatched payloads. Preserve original spelling in syntax independently of canonical numeric identity/value. Before implementation, verify the existing Taut DSL/generator supports the selected ordinary enum/message/string/null shapes; no upstream or dependency change is currently demonstrated necessary.
