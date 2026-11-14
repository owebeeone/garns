# Typed View enum context and helper reference lowering

Status: confirmed reference inconsistency; bounded native policy authorized by the lane owner on 2026-11-03. The reference implementation remains read-only.

The ordinary checker accepts `predicate P(value:Color)=value==Red` when `Color` declares `Red`. `semantics.expression` checks comparison operands using the left operand as the expected context, and `enum_expected` obtains its enum type. These are ordinary defining-context references.

The collection lowerer first checks an expression through `typed_expression`, then `typed_node` resolves a reference spine again with `r.lookup`. That second lookup does not reuse the resolved reference or the expected enum context. The same issue occurs when a previously checked helper body is lowered again for a View.

Live synthetic reference probes using the supplied reference interpreter confirmed:

| Case | Reference report |
| --- | --- |
| Standalone `P(value:Color)=value==Red` | Accepted |
| View filter `item.color==Red`, without a lexical alias | `E_NAME`, unresolved `Red` |
| View filter `P(item.color)` with that helper, without a lexical alias | `E_NAME`, unresolved `Red` while lowering the helper |
| Add `alias Red=Color.Blue`, then use the helper from the View | Accepted; the lowered helper operand selects the lexical `name_alias`, instead of retaining its defining-context enum reference |

The surrounding fixture declares `enum Color {Red,Blue}`, `record R {id:Text; color:Color}`, and `source S of R {key(id)}`. The View declares the same row and key and selects from `S`. No execution or predicate evaluation is involved.

The authorized native policy disables only implicit comparison-generated enum hints while checking direct typed View expressions. Explicit argument/default hints and ordinary Query checking keep their existing behavior. Helpers retain the actual references checked in their defining context; a caller's View profile does not rebind their bodies. Consequently the helper inconsistency is a deliberate contract-based correction, not a claim of byte-for-byte reference report parity.

A separate reference maintenance change could make `typed_node` lower the reference already selected by checking, rather than performing a new lookup. That Python change is outside this implementation scope. The defect does not block the native route because shared native expression facts already retain the selected references. Focused direct/helper/alias-shadow tests establish the chosen boundary; it does not authorize broader query admission, grammar changes, evaluation or new wire payloads.
