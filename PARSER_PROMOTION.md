# Parser promotion

Date: 26 October 2026. The experimental grammar, syntax validator and generic behavioral tests were reviewed and promoted as the supported parser development baseline. Archived application fixtures, baselines, reports, resolver/compiler/runtime code and Git history were not copied. Checked-in examples are invented.

## Changes

The implementation lives in the `garns` Python package. `python -m garns` is the supported CLI, and library exports expose parser construction, complete-source parsing, structured CST encoding and syntax errors. The grammar retains the experimental language productions. The CST schema is now `garns.cst.v1`; downstream consumers must opt into that schema rather than assuming the old experimental schema identifier.

Existing synthetic tests retain operator precedence, quantifier scope, grammar-only admission, templates/specialization, sources/views, host requirements, effects, invalid syntax, ambiguity refusal, spans, documentation comments, CRLF/Unicode and CLI failure/budget behavior. Three new invented fixture files replace the archived corpus dependency. A separate test exercises the supported module entry point.

## Validation

- 15 behavioral test methods pass, including synthetic fixture parsing/delimiter mutants and CLI error/timeout/byte-limit checks.
- All 61 files in the archived experimental compatibility corpus parse with the promoted implementation. These were read in place as reference-only material and are not included in this repository.
- Two sampled older product-language files were rejected. This promotion preserves experimental syntax compatibility; it does not implement every historical grammar.
- Source and documentation were checked for private example references before staging. No dependency installation, semantic implementation or infrastructure change was required; validation used an existing Python environment with the pinned Lark version.

## Limitations and follow-up

Parsing establishes syntax only. Name/type resolution, nominal identity, authority, effects, target admission, native lowering and runtime execution remain separate. The in-process API is unbounded; the CLI isolates files with byte and wall-clock limits. CST offsets count Unicode characters, not bytes; ordinary comments and whitespace are not retained.

A confirmed compatibility gap exists for the sampled older product syntax. Its practical impact is that those historical files cannot be treated as accepted fixtures. If that older dialect must be supported, specify its intended constructs and add synthetic compatibility cases before extending the grammar. This gap does not block promotion of the experimental development baseline and does not authorize importing a second compiler/runtime.
