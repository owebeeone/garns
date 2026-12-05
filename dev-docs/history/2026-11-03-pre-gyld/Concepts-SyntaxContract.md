# Concepts syntax contract

29 October 2026. Positioned CST contract for the concepts implementation slice.
The grammar remains syntax only; no condition evaluation occurs in the parser.

## Nodes and declaration headers

`concept_decl` has direct children `KW_CONCEPT`, `name`, optional
`template_parameters`, zero or more guard nodes, `EQUAL`, and the condition
expression. It is available at top level, exported, and as a module declaration.
An optional semicolon follows top-level concepts; module members already admit it.
Full and partial forms use existing `specialization_decl`, with `KW_CONCEPT`,
`type_ref`, guards, `EQUAL` and expression; partial forms retain the ordinary
leading `template_parameters`.

`template_requires_clause` contains `KW_REQUIRES` and its expression.
`template_requires_all_clause` contains `KW_REQUIRES`, `KW_ALL` and its expression.
Both are direct declaration children, after parameters/application and before the
existing definition tail. The shared header covers module, world, build,
deployment, type, intent, record, trait, value, recipe read/mutate, profile,
general alias and concept, including full/partial specializations. Existing
inheritance, conformance, extends, bodies and type/intent predicates retain their
positions after the header. Existing host requirements remain separate nodes.

The grammar preserves repeated clauses and either clause ordering for resolver
validation. A specialization's family clause also parses: the resolver diagnoses
the primary-only restriction at that positioned clause. Non-template guard
placement is admitted syntactically for semantic validation as appropriate.
Conditions are ordinary expression trees; explicit mode/type admission is a
resolver responsibility, not parser execution or inference.

## Mode operands and normalization

`supports_expr` and `evaluate_expr` each contain their keyword, `LPAR`, the
unevaluated authored expression and `RPAR`. Standard `and`, `or`, `not`, grouping
and comparisons use the existing expression grammar. A bare/member reference
retains `identifier`/`postfix`; an applied reference has existing `type_ref`,
`type_segment` and `type_arguments` structure. Calls retain `postfix_part` and
`argument`, including named arguments. No text reparse or copied AST is used.

The grammar's internal `applied_reference` node requires at least one angle
application, preventing an extra bare-identifier parse. Parser normalization
turns it into `type_ref` and joins following member segments with that reference
before call/index parts. This makes the grammar's two equivalent member-boundary
parses identical. Existing formal-argument reference normalization collapses
only identical type/value-name alternatives. Genuine ambiguities still fail:
`evaluate(A<B>-C)` can mean an application subtraction or chained comparison;
`evaluate((A<B>) - C)` and `evaluate((A < B) > (-C))` provide explicit boundaries.

`tree_document` remains `garns.cst.v1`: all tokens and nodes carry source offsets,
line/column and end positions. Normalization borrows token positions and extends
a joined reference through its final member; mode and guard ranges retain their
complete authored text. No semantic execution is performed.

## Evidence

`tests/test_concepts_parser.py` provides the complete declaration/header matrix,
concept modes, nested applications, call operands, positioned direct guard
children, parseable semantic-invalid clauses, malformed syntax, genuine
ambiguity rejection, and old predicates/host requirements/target naming.
The existing `tests/test_parser.py` supplies the compatibility parser suite.
