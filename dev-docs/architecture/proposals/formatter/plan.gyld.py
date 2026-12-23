"""GARNS | Source formatter and canonical style guide

Owner direction and proposed implementation stages. Paths start at the GARNS
member. See ../../README.md and ../user-guide/documentation-site.gyld.py.
"""
from gyld import Component, model, use


class Style(Component):
    decision = """The owner chose one canonical style with zero formatting
settings, following the approach of https://go.dev/src/cmd/gofmt/doc.go
with spaces for both indentation and alignment. Propose four spaces per
indentation level to match the existing guides. Never emit indentation tabs.
Preserve tabs inside literals and comments."""
    scope = """Plan only. Proposed future deliverables are a GARNS style guide,
a Rust formatter over native syntax, thin Python API and CLI, and tests. Keep
the grammar, CST v3 contract, compiler semantics, third-party dependencies,
applications and historical evidence unchanged. No automatic repository rewrite,
site deployment or migration gate. Obtain separate implementation approval."""
    layout = """Proposed GARNS conventions. Open a block on its header line.
Indent members once. Put the closing brace at the header depth. Keep empty
blocks compact unless they contain comments. Separate top-level blocks with
one blank line. Keep related imports together in source order. Use a space
after commas and field colons and around binary operators. Keep unary operators,
qualified paths, call parentheses and template brackets tight."""
    breaks = """Keep short authored single-line argument lists inline. Preserve
intentional multiline lists and normalize them to one item per line with one
extra indentation level and the closing delimiter at the opener's depth.
Do not insert trailing commas or semicolons. Respect comment boundaries.
Keep query clauses and operation bodies readable with structural line breaks.
Use a fixed maximum line length, proposed at 100 columns including indentation.
Break long lists at commas, then use legal clause and expression boundaries.
Report unavoidable overflow when no syntax-preserving break fits, including
indivisible literals, identifiers and comments. Never truncate or split tokens.
Test 99, 100 and 101 columns and repeated formatting of wrapped lines.
Preserve LF or CRLF consistently
for uniform inputs, use LF for mixed input and end nonempty output with one
line ending. Preserve text inside tokens and comments."""


class Design(Component):
    evidence = """At d81e445 the tracked corpus contains 250 GARNS files with
73,129 lines. No nonblank line starts with a tab. Use the prevailing indentation as a baseline. Evaluate diffs on copies before proposing any adoption campaign.
README.md and garns/grammar.lark describe the parser boundary. Documentation
comments are tokens. Ordinary comments and whitespace are absent from CST v3."""
    prototype = """First prove lossless reconstruction. Pair the original source
with ordered native token spans. Convert Unicode character offsets to UTF-8
boundaries in one pass. Recover leading, intervening and trailing gaps including
comment-only files. Verify full byte coverage and exact source reconstruction.
If spans omit punctuation, obtain the original native lexer stream internally.
Stop on unexplained gaps. Never guess token boundaries from string contents."""
    comments = """Preserve comment text, order, blank-line grouping and ownership.
Keep trailing comments on their original token line, leading comments with
their next member and documentation attached to the same declaration.
Test URLs and escaped quotes in strings, standalone comments, comments near
closing delimiters and contextual lookahead around keyless resource, by,
for each and requires. Never reflow prose or rewrite literals."""
    engine = """Walk syntax nodes to choose group boundaries and whitespace
between tokens. Reparse the proposed output before returning it.
Compare node structure, token kinds and spellings, comment placement and
documentation ownership, allowing location and source digest changes
and only the verified operator normalization below.
Fail closed on invalid input, unsupported syntax or mismatch. Ordinary layout needs
only syntax. Never execute an application or fall back to a Python grammar."""
    concatenation = """Owner ruling in text-addition.gyld.py. Successful formatting
always emits + for a proved text concatenation. Apply the activation and
eligibility gates below before substitution. Preserve ++ inside strings, comments and
documentation. Use the original expression tree because ++ binds less tightly
than +. Insert parentheses where needed, for example a ++ b + c becomes
a + (b + c). Never collapse unary or binary token boundaries. Compare reparsed
structure with the expected rewritten tree, preserving operand order, grouping
and comment attachment. Permit only the specified operator substitution and
necessary grouping tokens. Refuse unsafe rewrites without touching the source."""
    eligibility = """Keep canonical operator output disabled until the runtime
parity condition in text-addition.gyld.py passes. Before then refuse formatting
that requires the rewrite. For each ++ require proof that both operands are
Text and the replacement yields the same Text operation in every applicable
binding. Use native checked facts tied to this exact source and environment.
A local proof suffices for literal-only text trees where both forms are
verified in that context. For aliases, generics and runtime names require
resolved type evidence covering every use. A sampled instance cannot prove a
generic declaration. Refuse invalid, ambiguous, stale or unavailable evidence,
including stdin without sufficient context. No type inference from spelling.
On refusal return a located error (CLI 2) with no formatted source or diff and
no files written across the invocation. Keep the compiler accepting ++."""
    command = """Propose garns fmt reading stdin or one file to stdout by default.
Operational modes are --check for CI, --diff for preview and --write for
explicit file replacement. Accept multiple named files in these modes.
Return 0 on success, 1 for differences in check or diff mode, 2 for errors.
Reject conflicting modes and writes to stdin. Validate all inputs before
writing. Refuse symlinks and changed files, skip unchanged files and replace
each changed file atomically while preserving permissions. Report any partial
I/O failure by path. Expose the same Rust engine to Python and test both."""


class Delivery(Component):
    first = """Review a compact style guide with visible whitespace and paired
before and after examples covering configuration, templates, record fields,
keyless resources, queries, operations, deployments and comments. Prove the
source reconstruction step across valid inputs before implementing layout."""
    second = """Build the pure formatter and preview modes first. Use golden
tests and whitespace variations. On disposable copies classify every corpus
input by its initial parse result. Classify each parsed file as
eligible or a justified refusal under Design.eligibility. Record the reason
for each refusal and treat unexpected refusals as failures. Require every
eligible result to reparse with
the expected normalized structure and original comments and a byte-identical
second format. Cover chained and mixed operators, explicit parentheses, embedded
++ text and comments, and negative cases where changing grouping alters validity. Invalid
fixtures must fail without edits. Record every exception and failing path."""
    rewrite_tests = """In preview, check, diff, write and Python API exercise
1 ++ 2, integer aliases, unresolved names and mixed types. Require refusal,
no replacement and unchanged batch files. Test proved text with grouping,
both Open edX uses and the record fixture in text-addition.gyld.py before
activation. Require equivalent results and stable second formatting."""
    third = """Compare check and analyze outcomes on equivalent application
trees, accounting for changed positions and hashes. Compare selected bindings,
diagnostics and generated artifacts. Test Unicode, CRLF, empty files, long
lines, deep nesting and large inputs. Add write mode only after preservation
tests pass. Exercise permissions, failed writes, concurrent edits and clean
installed CLI and Python usage. Record throughput and peak memory."""
    rollout = """Review diffs and publish the tested style examples as downloadable
sources under docs/examples/ with a reproducible verification command. Keep
format checks opt-in until separately approved. Any corpus conversion requires
its own reviewed change with regenerated evidence where appropriate."""


@model
class FormatterPlan(Component):
    style = use(Style)
    design = use(Design)
    delivery = use(Delivery)
