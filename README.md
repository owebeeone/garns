# GARNS parser

Fresh implementation repository. No parser code or legacy implementation has been copied. [The starting brief](../docs/ParserStartingBrief.md) defines the next implementation boundary; [the document index](../docs/README.md) lists the current architecture.

Start with an explicit admitted syntax profile, source spans, syntax diagnostics and synthetic positive/negative fixtures. Keep parsing separate from name/type resolution, lowering, execution and storage. Do not infer broad language support from runtime design sketches.
