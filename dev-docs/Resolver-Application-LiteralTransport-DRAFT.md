# Authored numeric and null literal transport — design draft

Status: proposed GARNS-owned design, 2026-11-03. No production schema, generated source, parser, evaluator, dependency or upstream Taut change is authorized or implemented by this document. This investigation changes only this draft. It follows [the confirmed finding](Resolver-Application-NumericLiteralTransport-FINDING.md). Component ownership/lookup work and its transport review remain independently assessable.

## Boundary and established contracts

Deliverable: document current consumer/native behavior and propose a lossless, validated graph representation. GARNS graph publication, graph import and language bindings are potential components of a separately approved implementation. Taut, grammar and external dependencies are reference-only. Source syntax remains the spelling/provenance authority. Transport is not permission to broaden constant evaluation, change admitted source types or implement decimal arithmetic.

The two existing value APIs have different contracts:

| Route | NUMBER | null |
| --- | --- | --- |
| Python runtime type checking, `frontend/semantics.py::expression` | Existing static reference is builtin `Integer`, including decimal-point/exponent spellings. | Synthetic semantic reference with kind/name `null`; assignment to an `optional[T]` is supported by `collection_types.assignable`. |
| Python `LiteralExpression.value`, `resolved_graph/adapter.py::_Literal.value` | `decimal.Decimal` constructed directly from the NUMBER token. This includes `1`, not just fractional spellings. Trailing zeros and exponent/quantum survive in `as_tuple()`. | Python `None`. |
| Python root alias/template constants, `values/evaluator.py` and `values/__init__.py` | Exact digit-only `IntegerValue`; decimal-point and exponent tokens are explicitly `E_CONSTANT_UNSUPPORTED`. | Explicitly unsupported constant expression. |
| Native retained constants, `native/values/src/evaluate.rs` and `resolver/src/templates/constants.rs` | Exact `BigInt`, digit-only tokens. Scalar constant identities are Integer/Boolean/Text, with homogeneous typed lists. | No null constant variant. |
| Native runtime checking/publication at investigation time | Runtime checker uses the existing Integer type for number syntax. Graph literal publication currently routes through scheduled constant evaluation and therefore rejects decimal/exponent spellings. | Runtime null has no native semantic term/builtin, and is explicitly unsupported. Absence of a result type on a structural no-value operation body is a different fact. |

The public graph API says literal values are exact and spelling remains available in syntax (`resolved_graph/api.py::LiteralExpression.value`). Declaration `constant_value` returns an immutable GARNS Value; `alias_target` returns a declaration view. Neither should be repurposed to return runtime literal primitives.

Source-only reference probes used `/tmp/garns-graph-bindings-venv/bin/python`, the local Python frontend and synthetic `world App {derived n=EXPRESSION}` applications. Observed values/types:

| Expression | Static type | Literal value representation |
| --- | --- | --- |
| `1` | `builtin_type:Integer` | `DecimalTuple(sign=0,digits=(1,),exponent=0)` |
| `1.50` | `builtin_type:Integer` | `(0,(1,5,0),-2)` |
| `1e2` | `builtin_type:Integer` | `(0,(1,),2)` |
| `0.00` | `builtin_type:Integer` | `(0,(0,),-2)` |
| `1e-1000000` | `builtin_type:Integer` | `(0,(1,),-1000000)` |
| `null` | `null:null` | `None` |

Root aliases `1.5`, `1e2` and `null` independently produced `E_CONSTANT_UNSUPPORTED`; alias `1` succeeded. These are existing route differences. Preserving the established runtime Integer type is not permission to serialize a fractional literal as an integer constant. Changing runtime NUMBER to `ExactNumber` would be a separate language decision.

An extreme exponent exposed a pre-existing consumer limitation: source-only graph construction for `1e9999999999999999999` succeeded, but reading `.value` raised `decimal.InvalidOperation`. The grammar does not declare that exponent bound. This draft adds no magnitude/digit limits and does not propose changing the admitted language to repair that accessor limit.

## Proposed exact payload and type boundary

Add runtime literal payload variants to the GARNS graph contract, separate from evaluated constant variants. Illustrative names are `decimal_literal` and `null_literal`; final field tags and enum numbers must be allocated against the coordinated v2 schema, without reusing existing numbers. Keep existing integer/boolean/text/list constant payloads and their meaning.

`DecimalLiteralDetails` contains three ordinary fields:

- `sign`: enum `positive` or `negative`;
- `coefficient`: nonempty ASCII decimal digits, no leading zero unless exactly `"0"`; trailing zeros are preserved;
- `exponent`: arbitrary signed decimal integer encoded as a canonical string (`"0"`, positive digits without `+`, or `-` followed by a nonzero-leading magnitude). `-0` is invalid.

Its exact value is sign × coefficient × 10^exponent. Its representational value additionally preserves scale: `1.50` is positive/`"150"`/`"-2"`, while `1.5` is positive/`"15"`/`"-1"`. All-zero coefficients normalize to `"0"` while retaining sign and exponent, matching observable Decimal tuples. `0.00` therefore remains positive/`"0"`/`"-2"`. A token `1.2300e4` is positive/`"12300"`/`"0"`. Original case, exponent plus sign and other spelling distinctions remain only in syntax.

NUMBER tokens are unsigned in the current grammar. Unary minus is its own expression; do not fold `-1.50` into the child literal or erase its authored expression node. Supporting a negative sign in a general exact payload does not authorize accepting a signed NUMBER token or evaluating arbitrary unary expressions as constants.

`NullLiteralDetails` is an empty message selected by a real `null_literal` discriminator. The JSON `null` used for absent optional fields does not stand in for a present null value. A literal expression always has a value edge, including a null literal. Reject missing/null payload arms rather than interpreting their absence as the value.

Do not attach decimal/null to `ScalarValueKind` as newly admitted template constants, do not silently allow them into typed constant lists, and do not route their construction through the integer constant evaluator. Shared storage is possible only with an explicit distinction that validators enforce. For example, a runtime `decimal_literal` value may be referenced by `LiteralExpressionDetails.value`; an alias `constant_value`, binding constant or typed constant-list item must retain its existing allowed constant category.

Runtime NUMBER result types remain the existing Integer semantic references. Preserve that established migration behavior. Null needs a genuine native runtime-null semantic identity matching existing Python semantics; it cannot be Integer, Text, an arbitrary schema declaration, or a missing result type.

The recommended minimal route reuses `DeclarationRecord` with base `view=declaration`, `kind="null"`, `name="null"`, `path=["null"]`, no authored origin or component owner/view, no alias target or constant value, and ordinary empty-sequence references for bindings, arguments, requirements and target attachments. Base declaration details are empty. It is a synthetic runtime-null type descriptor analogous to an intrinsic, not an authored schema declaration. No new node tag, declaration-view enum or dedicated type-payload message is necessary. Existing Taut fields already permit this record shape: kind/name are ordinary strings, path is a string list, base declaration selects no view payload, and empty sequences are established graph values.

Current native import still rejects `kind="null"` through `Kind::parse`; the semantic vocabulary has no Null kind/intrinsic. This is a demonstrated GARNS admission gap, not a transport-schema or upstream limitation. The concrete native route is an internal `Kind::Null` synthetic intrinsic with a corresponding `Term::Nominal` native reference and explicit null assignability/type handling matching Python `templates.resolve_type`, `semantics.expression` and `collection_types.assignable`. A new Term variant is unnecessary if that genuine intrinsic identity is used; it must never alias an existing schema type. Native transport publication/import must admit only the exact synthetic null descriptor shape above, expose `.kind == .name == 'null'`, reject authored members/bindings/ownership on it, and permit it as the result type of null literals and other semantically null expressions. A null literal must have this result type. A missing result type continues to describe no-value structural bodies, not null. Constant APIs keep rejecting null, and other expression/type-reference uses must pass existing source null-type rules rather than gaining admission from record shape alone.

## Identity, equality and canonicalization

Keep expression identity tied to its occurrence, selected owner/bindings and syntax as required by the graph contract. Equal numeric values do not merge authored expression occurrences or their source notes.

For interning literal payloads, use a tagged representational key `(decimal_literal,sign,coefficient,exponent)`. It preserves Decimal scale and signed zero. `1`, `1.0` and `1e0` can share only where their tuples agree; `1.0` must retain its distinct exponent/coefficient. A runtime decimal literal and an evaluated Integer constant never share the same tagged value identity even if mathematically equal.

Mathematical comparison is a separate operation: strip trailing coefficient zeros while increasing exponent; normalize mathematical zero without changing stored representational data. This yields equal mathematical keys for `1`, `1.0`, `10e-1`, and signed zeros as appropriate. It is not an authorization to add evaluation/comparison rules to GARNS. Existing graph IDs remain graph-local opaque identities, not cross-version migration keys.

Parse coefficient/exponent by exact string/integer operations, never float conversion, host Decimal-context arithmetic or expansion into an exponent-sized string. Syntax-to-tuple conversion must retain all digits and compute exponent adjustment exactly. Python `.value` should construct `Decimal` from the tuple without rounding when representable. Preserve the existing lazy accessor behavior for exponents outside Python Decimal's representable range: graph transport retains the exact tuple, and reading `.value` raises the same Decimal failure as the old adapter. Do not eagerly reject source accepted by the old checker, alter admission, or introduce a rounded Decimal, Integer/string return or replacement object as a fallback. The existing accessor error is a compatibility behavior, not a new language policy decision.

## Version coordination and validation

Coordinate with the pending component ownership/lookup v2 work as one graph format version transition. Use one final v2 field allocation and generated schema identity across Rust/Python/JSON/CBOR; do not publish two incompatible schemas both called v2. If component v2 is frozen or released first, numeric/null transport requires the next explicitly supported version instead of reinterpreting that v2. Current JSON validators explicitly require version 1, so consumers need coordinated dispatch or explicit version rejection before linking.

A v1 producer continues emitting v1 payloads with existing meanings and explicit unsupported diagnostics for unavailable literals. A v2 consumer may support v1 through a distinct validated reader; v1 integer constant records retain their integer-constant identity. Conversion of v1 number-expression values to Decimal must be an explicit binding policy based on expression category/syntax and must not change root constant APIs. A v1 reader rejects v2 documents, and a v2 decimal/null arm inside a document labeled v1 is invalid. Version relabeling and field-presence guessing are not migration.

Validation must be layered:

1. Generated oneof validation checks the declared discriminator, exact selected arm and ordinary required fields.
2. GARNS payload validation checks canonical coefficient/exponent/sign, finite value representation and allowed literal/constant categories. It rejects whitespace, Unicode digits, leading zeros, empty strings, exponent `+1`/`-0`, unknown arms, float/JSON-number payloads, NaN/Infinity and duplicate/wrong payloads.
3. Linking verifies every literal value edge targets a value of an allowed runtime category; result-type edges target the right semantic type category; a null literal has a null runtime result type; numeric syntax has the established numeric result type. Constants, list element descriptors and alias roots keep their existing stricter category rules.
4. Native publication, JSON/CBOR import and Python value materialization apply the same rules. Complete roots cannot hide a rejected/missing literal in a generic structural node. No-value bodies cannot be materialized as null literals.

## Feasibility and acceptance evidence

A scratch-only probe used the existing `tools/generate_resolved_graph.py::compiler` route against the sibling Taut source checkout, with schema validation and `emit(..., langs=['rust','python'], runtime=True, validation=True)`. It successfully emitted both languages for an enum-discriminated decimal tuple using enum/string fields and an empty `NullLiteral` message. The scratch directory was temporary; no production schema/generated file or Taut file changed. No upstream/dependency prerequisite was demonstrated. This establishes generator shape feasibility, not semantic validation or runtime integration completeness.

Before implementation acceptance, tests should cover all existing literal classes and both value APIs; plain integers, decimal points, positive/negative exponents, scale/trailing zeros, zero quantum, exponent-case spelling, arbitrary coefficient length and values beyond binary floating precision; unary minus syntax without folding; null/optional assignment and null-vs-no-value bodies; constant-route rejection of decimal/null; category-confused aliases/lists/bindings; every malformed payload rule; v1/v2 cross-reader behavior; Rust/Python JSON and CBOR round trips; value identity/representational identity/source occurrence separation; parser-free imported graph access; and unchanged coverage/reference ownership.

The migration choices above are concrete: keep legacy runtime NUMBER→Integer typing; preserve Decimal tuple scale, exact value and lazy out-of-range accessor failure; represent the null type through the existing base declaration record and a genuine native null intrinsic; and retain stricter root constant admission. V1 compatibility reads reconstruct Decimal for numeric literal expression access while preserving IntegerValue wrappers for root/alias constants, using the expression/value edge rather than relabeling the shared constant node. Final numeric/null field tag allocation is routine coordination against the single v2 schema, not a language decision. Implementation still needs the cross-language/category tests above and review of precise native null assignability against all existing source null-type cases. Until that scoped implementation exists, retain explicit unsupported native errors for unavailable literal values; this draft itself changes no admission or consumer behavior.
