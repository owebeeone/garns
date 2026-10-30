# Plain-angle token lookahead investigation

Status: exploratory only. Production grammar, parser engines, generated tables,
and source fixtures are unchanged. Lowering remains paused. This does not adopt
a new ambiguity-resolution rule.

## Experiment

`tools/probes/template_angle_lookahead.py` uses the existing strict LALR tables
with an experimental contextual token scanner. At a plain `<`, it tries the
existing APPLY_OPEN and LESSTHAN token categories when admitted by the parser
state. It copies parser state, follows nested choices, and counts complete
syntactic parses. It does not resolve names, evaluate arguments, or modify an
AST after reduction. The scanner changes APPLY_OPEN's matching spelling only
inside this probe; headers retain their existing token category.

This is a bounded speculative-parser feasibility probe, not an optimized
lookahead algorithm. It reports budget exhaustion rather than claiming rejection
when its investigation budgets are exhausted. Those budgets are not new product
limits. Rust integration and full-corpus compatibility were not tested.

## Observed results

- Simple and nested `Box<Integer>` applications parsed uniquely.
- Ordinary less-than and chained comparisons parsed uniquely in the fixtures.
- A parenthesized greater-than Boolean argument parsed uniquely.
- Angle characters inside a string and trailing comment did not create decisions.
- A missing closing angle in the malformed fixture was rejected.
- Nested application fixtures at depths 8, 32, and 64 parsed uniquely; these are
  raw-parser observations, not claims about semantic or CST-depth admission.
- `F<Integer>(a) < b` admitted two complete syntactic interpretations.
- `a < b > (c)` also admitted two complete syntactic interpretations: an
  application followed by a call, or a chain of comparisons.

Thus even looking through the complete enclosing declaration does not always
identify one interpretation. This is demonstrated ambiguity of the proposed
combined syntax, not a proof that every possible plain-angle language is non-LR.

## Branching measurement

With independent occurrences of `F<T>(x)` joined by `and`:

| Ambiguous sites | Complete parses | Parser steps | Approximate local time |
| --- | --- | --- | --- |
| 2 | 4 | 68 | 8 ms |
| 4 | 16 | 284 | 36 ms |
| 8 | 256 | 4,604 | 459 ms |

These are one-run Python probe measurements, not production comparisons. They
show why retaining every interpretation is unsuitable as the default fix.
Shared states or cached summaries could reduce repeated work; they would not
by themselves settle which syntactically valid interpretation is intended.

## Consequence

Token-level lookahead can support plain angles in many cases without changing
the LR tables. A production design still needs an explicit ambiguity policy:
declaration-aware classification, a syntax marker, or a documented precedence
rule selecting template application over comparisons in defined contexts.
Computed/dependent names need their own admission rule if declaration knowledge
is used. Parenthesized comparison arguments remain a separate closing-delimiter
issue.

After choosing that policy, an optimized shared classification algorithm would
need position-preserving Python/Rust implementations, invalid-input diagnostics,
corpus equivalence checks, and performance measurements before adoption.
