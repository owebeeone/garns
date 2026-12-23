"""GARNS formatter | Implementation sequence and acceptance cases

Read verdict.gyld.py, plan.gyld.py and text-addition.gyld.py first.
Paths below start at the GARNS member. All new names are proposals.
"""
from gyld import Component, model, use


class Contract(Component):
    authority = """Owner amendment after the design review. Retire ++ directly
and convert parsed ++ operators to + without operand proofs or runtime gates.
This supersedes the compatibility window and activation conditions in
text-addition.gyld.py and plan.gyld.py Design.eligibility, the proof conditions
in Design.concatenation and Delivery.rewrite_tests, and the corresponding
restrictions in verdict.gyld.py. Keep the reviewed revisions as history.
The earlier GO does not cover this amended design. No compiler compatibility
period or runtime equivalence promise. In particular 1 ++ 2 becomes 1 + 2.
The owner accepts the risk of changing invalid or previously accepted code."""
    scope = """Owner requests implementation after independent plan approval. Preserve one style, spaces and a maximum
line length. Carry forward proposed four spaces and 100 columns. Scope future
work to formatter, native syntax and text addition, Python binding and CLI,
affected generators, maintained examples, tests and documentation. Keep
historical evidence, upstream applications and dependencies reference-only.
No site deployment, mandatory CI or bulk formatting. Coordinate the compiler
cutover after Phase 6 acceptance. In parallel build and exercise the
formatter and its migration on isolated copies. Do not remove grammar or
change production generators and examples during Phase 6. Tell users that
the migration changes syntax even for ill-typed operands and can change
runtime acceptance. Keep formatter commands opt-in."""
    baseline = """At implementation entry record the commit, native grammar
fingerprint, Python and wheel versions, and tracked .garns files with hashes.
At 0ea6e1f native/syntax/src/lib.rs has Parser::parse, Value, Token and Span.
Parser::scan skips ignored terminals. Public CST v3 cannot reconstruct gaps
alone. The tests in tests/test_expression_rules.py and test_constant_concat.py
are starting probes. Recheck both spellings on the actual target build."""
    ordering = """Build M1 then M2 then M3 as individually tested changes.
Build M4 conversion with M2, before removing the legacy grammar.
M5 requires M3, conversion tests and WordWrap tests. M6 covers the coordinated cutover.
No runtime or type evidence is required for formatting."""


class SourceAndLayout(Component):
    m1 = """M1. Add a native formatting module in native/syntax/src with a
source buffer, lexical token ranges and gaps indexed by adjacent token IDs.
Use Parser::parse and leaf order. Convert character offsets to byte ranges
with one monotone UTF-8 scan. Reject overlapping or non-boundary spans and
token text mismatches. Classify uncovered bytes as whitespace or ordinary
line comments only. Preserve CRLF boundaries. If punctuation is absent,
capture scan ranges during the same parser state transitions, without changing
the CST schema or adding a second grammar. Do not guess how to tokenize gaps."""
    acceptance = """Before changing any layout, reproduce every parseable input
byte for byte including leading and trailing gaps. Cover empty, whitespace-only
and comment-only files, escaped strings, URLs, Unicode, DOC tokens, adjacent
punctuation and contextual lookahead. Test a damaged range and a missing
token. Reject both. Keep parser errors and resource limits intact and measure
the normal parse path for accidental extra allocations."""
    m2 = """M2. Build a deterministic printer over ordered tokens. Store text,
spaces, nesting, mandatory breaks and breakable groups. Index node boundaries
once. Choose flat or broken layout from cached widths to avoid repeated subtree
scans. Use four spaces per depth and count Unicode scalar values including
indentation for the proposed 100-column rule. Keep comments intact. Follow WordWrap for long literals. Report unavoidable overflow with a location. Normalize line endings
as in plan.gyld.py. Keep empty input empty and test the final newline."""
    coverage = """Start with declarations, blocks, imports and fields, then
bracket arguments and templates, expressions and paths, records, queries,
operations, builds, deployment and catalogue syntax. Inventory grammar rules
against explicit layouts or safe token-preserving handling. Block unsupported
constructs with a located reason. Bound depth and output allocation. A comment
on a token line stays with that token. Standalone comments retain their gap,
including before a closer or at EOF. Give comment boundaries priority over
compact blocks. Preserve documentation ownership, spelling and order."""
    oracle = """Reparse each candidate in memory. Compare node kinds, child
order, token kinds and exact text, plus comment anchors and documentation
attachment. Ignore positions and source digests only for layout. Require a
byte-identical second pass in tests. Include width boundaries 99, 100 and 101,
nested templates, authored multiline lists, comments between contextual
keywords and long unbreakable strings. Allow only M4 operator edits, WordWrap splits
and their required grouping beyond layout. Never rewrite comment text."""


class WordWrap(Component):
    rule = """Owner amendment to plan.gyld.py Style.breaks and Design.comments.
After ordinary layout breaks, split an overlong expression string into quoted
pieces joined with + at word boundaries. Do this only in positions supporting
text addition. Start with directly declared plain Text stored defaults
verified with positive and negative compiler fixtures. Only extend to contexts
demonstrated to accept the resulting sum with equal value. Syntax alone
cannot establish that for constrained destinations. Keep import paths, grammar-required single literals and other
literal-only positions intact. Keep a fitting string unchanged. This is a
separate layout step after operator migration, with no legacy ++ output."""
    minimum = """Owner rule. Each newly created string fragment must contain
at least 60 source characters, including the final fragment. Count Unicode
scalar values inside the quotes, including preserved spaces. Exclude indentation,
quotes, operators, grouping and other surrounding syntax. Never pad a string.
Do not merge or resplit existing short literals merely to satisfy this rule.
The 60-character minimum takes priority over the 100-column target."""
    layout = """Try moving the literal to a continuation line before splitting.
Reserve columns for indentation, quotes, grouping, trailing + and any suffix.
Choose the last fitting boundary after a complete run of spaces between words
that leaves at least 60 characters on each side. Keep the entire run inside
the preceding quotes. Continue one indentation level deeper without increasing
indentation again for each fragment. Reapply the rule to the remaining text.
If no legal split fits, keep the remaining literal intact and report overflow.
This covers deep indentation and avoids short final fragments. Never trim,
insert a separator, split a word, break an escape or divide a Unicode character.
Preserve leading, trailing and escaped whitespace and original operand grouping."""
    unicode = """Every candidate word break must also be a UTF-8 code point
boundary in source and an extended grapheme cluster boundary in decoded text
under Unicode UAX #29. Map decoded boundaries back to complete source spans
without normalizing or rewriting the spelling. Never separate a base from
combining marks, emoji modifiers, variation selectors, joined emoji or flag
pairs, including characters represented by escapes. A space followed by a
combining mark can make an apparent word break unsafe. Skip that boundary
and try an earlier eligible one. A conservative
initial proof accepts boundaries between an ASCII space and an ASCII graphic
character in the decoded text. Decline uncertain boundaries, including escape
starts, without introducing a Unicode database. If none is provably safe, retain the longer
line. Apply this independently of the 60-character and 100-column counts."""
    verify = """Track source slices for each split. Rejoining their raw interiors
must recover the original interior exactly. Compare decoded text and evaluated
GARNS values before and after, including normalization, in regression tests.
Reparse and compare the expected concatenation tree, allowing no other changes.
Test single and repeated spaces, edge spaces, tabs, escaped quotes, Unicode,
long URLs, import paths, adjacent operators and comments. Include 99, 100 and
101 columns, a multi-line chain and a second pass with byte-identical output.
Exercise 59, 60 and 61 characters on both
sides. A 119-character interior stays whole. A 120-character interior may split
only at 60 and only at a legal boundary. With 90 columns of indentation never
emit ten-character pieces. Check that an earlier legal break avoids a short tail.
Test a decomposed accent, a space with a combining mark, a flag, a skin-tone
modifier and a family emoji at candidate breaks, including escaped equivalents
where supported. Assert every split maps to a complete decoded grapheme and
that concatenation preserves the original spelling and value.
Test that a dropped or doubled separator fails verification. Keep the original
literal and report overflow for contexts where splitting changes acceptance."""


class Interfaces(Component):
    m3 = """M3. Bind one Rust formatting entry through native/parser/src/lib.rs.
Keep resolution above the syntax layer. Expose a proposed Python
garns.formatter.format_source(source, filename) with formatted
text and located notices, or a typed failure. Use garns/native_parser.py
load_native and detect missing formatter support in stale wheels. Never use
Python for semantic validation. Keep path handling and presentation in Python.
No project context or import resolution is required."""
    cli = """Register fmt in garns/__main__.py before legacy path dispatch.
Document python -m garns fmt in root and subcommand help. With no path read
stdin. With one file print formatted source. Use binary streams with strict
UTF-8 and no implicit newline translation. Accept multiple paths only with one
of --check, --diff or --write. Reject directories, conflicting modes and stdin
writes. Support the existing human and JSONL diagnostic conventions on stderr.
Return 0 for success, 1 for check or diff differences, 2 for errors. Buffer
results until all inputs validate. Never mix diagnostics into formatted stdout."""
    tests = """Test stdin, explicit path, path named fmt via parse, check-only,
stable unified diffs, two files with one invalid, stale native library, missing
extension and invalid UTF-8. Compare API and CLI bytes in a fresh installed
wheel outside the checkout. Failure takes precedence over differences.
Keep --write unavailable until M5."""


class OperatorMigration(Component):
    m4 = """M4. Convert every parsed ++ operator to +, even with unresolved,
numeric, generic or mixed operands. This is a syntax migration. Do not run
the resolver, inspect types, load imports or suppress conversions based on
diagnostics. Use the original precedence tree to render a ++ b + c as
a + (b + c). Preserve explicit grouping and comment anchors. Leave + alone.
Compare reparsed output with the expected transformed tree. In this step only the operator and required grouping may change beyond whitespace."""
    cutover = """Use the current grammar to run the conversion once on maintained
sources before removing ++ from garns/grammar.lark and regenerating the native
table through tools/generate_native_parser.py. Update generators to emit +.
After cutover the compiler rejects ++. Run the formatter migration
on the original parsed tree before cutover. Do not ship a second parser,
permanent compatibility mode or alternate grammar to retain ++. After the
cutover both normal parsing and formatting use the new grammar exclusively.
Keep malformed input untouched and give a located diagnostic."""
    cases = """Before cutover require conversion for text chains, 1 ++ 2, integer aliases,
unknown names, generics, mixed operands and stdin without a project. Cover
right-hand sums, parentheses, escaped quotes, Unicode strings, literal ++,
line comments, documentation and separated + tokens. Require unchanged
nonoperator contents, expected grouping, and byte-identical second output.
The formatter may change program validity. Only the compiler checks operand
types. Do not retain ++ as an alternate spelling in normal GARNS."""
    compiler = """Track runtime text addition separately. Exercise the existing
record rule in tests/test_expression_rules.py using x + "a" and align the
record sum checker with Text + Text. Keep numeric addition and reject mixed
operands. Update tests/test_constant_concat.py for + and add a compiler
rejection example for ++. At planning time the affected examples include
Open edX schema-edx-platform-4.garns and schema-openedx-core-1.garns.
Check source generators and evidence hashes when migrating the examples.
These compiler tasks do not gate formatter conversion."""


class Release(Component):
    m5 = """M5. Add --write after preview and preservation tests. Validate all
files and syntax first. Reject symlinks, nonregular files and duplicate targets.
Skip byte-identical outputs. Stage replacements in the same directories,
preserve permissions, flush and close, then recheck file identity and contents
immediately before each atomic replacement. Clean up temporary files on error.
Test permission errors, symlink substitution, concurrent edits, interruption
and failure after the first rename. Report changed and untouched paths.
Atomicity is per file. A pre-rename check cannot exclude an uncooperative
writer racing the rename. Document that limitation and require an exclusive
editing window where necessary. Recommend reviewing --diff and retaining a
recoverable copy before writing."""
    m6 = """M6. Run on isolated copies of the complete inventory. Report totals
for parse failures, eligible successes, syntax refusals and unexpected
failures. Reconcile every input and investigate all unexpected differences.
Record both modes on all thirteen application trees before and after cutover.
Compare diagnostics by logical source site, completion, pending obligations,
selections, graph contents and generated artifacts. Document permitted changes
to source coordinates and digests. Never refresh historical fixtures to mask
a difference. Report intentional operator effects separately. Record cold and warm timings, scaling and peak memory."""
    exit = """Prepare reviewed style examples with downloads and reproducible
commands per the documentation plan. Record commands, revisions, hashes,
coverage, timing, refusals and open limitations. Require independent Code and
State review including CLI surface and write recovery before release. If a
release candidate fails, retain the last verified build and disable the
affected mode. Keep failed syntax checks visible. Repository
formatting, generator rollout, publication and mandatory CI remain separate
decisions."""


@model
class FormatterImplementation(Component):
    contract = use(Contract)
    source_and_layout = use(SourceAndLayout)
    word_wrap = use(WordWrap)
    interfaces = use(Interfaces)
    operator_migration = use(OperatorMigration)
    release = use(Release)
