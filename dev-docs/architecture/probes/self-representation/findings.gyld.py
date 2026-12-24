"""Synthetic experiments. Observations, interpretations and questions only."""
from gyld import Component, Relation, OneOrMore, role, model, use

class Subject(Component):
    """A bounded claim or question about the self-representation experiments."""

class Cites(Relation):
    """Evidence or rationale for a subject."""
    targets = role(Subject, cardinality=OneOrMore)

class Scope(Subject):
    """The experiment report is a reader view of these findings."""
    report = 'dev-docs/GarnsYidlAstichi.md'
    status = 'External synthetic probes, no implementation decision or conformance finding'
    projection = 'GARNS d4c0172813c5aaf5507baf98c58f9e6f024b2399, YIDL 0.1.0, Astichi 1.1.3'
    interpreter = 'GARNS 2f491f2141a3151a9a048133e04b144514766c24, CPython 3.13.5'
    evidence = 'The archive names and SHA-256 values identify external evidence. No generated outputs are vendored.'

class Projection(Subject):
    """GARNS descriptions drive two successive YIDL and Astichi productions."""
    archive = 'bootstrap-fixed-point.zip'
    sha256 = '23334542228331e1fa5bff5134fcb04c419c27dcb9b0854332639695b5d38c26'
    observation = 'The generated header and column readers reproduced their sources over three transitions without the seed. A, B and C produced the original adapter bytes and simulated calls.'
    control = 'Changing column order changed only the column reader. The YIDL productions, graph access, assembly driver and runtime remained external.'
    cites = Cites[Scope]

class Evolution(Subject):
    """An authored transition can introduce a construct used in the next description."""
    archive = 'projector-evolution.zip'
    sha256 = '9ef021141f1c942c349fba34000210231c48d31613b1bf0dcd2af9d4590141b4'
    finding = 'Native and legacy descriptions produced different stable readers. The original vocabulary lacked Selected and required migration.'
    cites = Cites[Projection]

class Lowering(Subject):
    """An additional mapping operation can reuse existing evaluation primitives."""
    archive = 'derived-conversions.zip'
    sha256 = 'ea5288b7457f38dfde2c0f877f13bd0606bd683aa157f1d43b724c5544afa11e'
    finding = 'Suffix used GARNS text concatenation. CyclicShift reduced the declared step count by recursive subtraction and emitted integer addition. The backend still rejected an unlowered cyclic kind.'
    cites = Cites[Evolution]

class Computation(Subject):
    """The universality argument concerns unbounded rewriting."""
    archive = 'garns-counter-machine.zip'
    sha256 = '7b4ab999ddc23b960e93a7175156d093ac69cd7bb5e56dfa1033fda0c195acd8'
    basis = 'CM2 as defined in DOI 10.4230/LIPIcs.FSCD.2022.16. Unary terms implement the two counters. Disjoint patterns distinguish zero and successor.'
    limit = 'The finite experiments check examples. Depth, cycle and syntax limits remain observable in the implementation.'
    cites = Cites[Scope]

class Interpretation(Subject):
    """The host evaluated a quoted first-order subset."""
    archive = 'garns-interpreter.zip'
    sha256 = '840f0c355f8ecbdb13ad9edd54caa329cccbc26e5ff75bcc9bb4e5d545b2ddf4'
    observed = 'Eight Boolean comparisons agreed at the selected roots, including altered programs, false cases, renamed symbols and list reversal. The interpreted run used a depth budget of 8192.'
    limits = 'The native parser and Python quotation remained external. Linear guest patterns and disjoint first-match rules do not cover the repeated text bindings and overlapping specializations used by the evaluator.'
    cites = Cites[Computation]

class RustReplay(Subject):
    """External paired runs with the native compiler and formatter."""
    archive = 'garns-roundtrip-b068ed6.zip'
    sha256 = '05a3a55873aab454be26d2a6494a7eb019d3fffca5a46c925bdce9927ea92b99'
    revision = 'b068ed61a856001f2e24c3d3604e02f55e64ca33'
    environment = 'Windows, locked release build, native graph API 6, CPython 3.13.5, YIDL 0.1.0, Astichi 1.1.3'
    method = 'Verified the five archived probes. Added the earlier equipment, mapping and depth examples. Ran originals and disposable formatted copies, formatting edited programs after mutation.'
    inventory = '46 saved GARNS files including fragments and duplicates, 32 distinct byte sequences. 45 changed layout, reparsed and stabilized on the second format. Order 61 failed layout. No operator migrations in the corpus.'
    cites = Cites[Scope, Projection, Evolution, Lowering, Computation, Interpretation]

class ProjectorReplay(Subject):
    """Formatting preserved the observed projector fixed points."""
    observed = 'The A through D readers reproduced themselves. The native and legacy evolution paths remained distinct. Reader bytes and bootstrap and evolution proof records agreed across passes. Reordering columns changed only the column reader.'
    adapters = '16 pairs matched byte for byte. Eleven matched the original, three were legacy, one used Suffix and one used CyclicShift. The auxiliary zero-based example was excluded from the byte count.'
    original_sha256 = 'c3362ba387d6646ea507fd0c1b69ee823703971916cea6ca0e9bcf4923a95b7f'
    controls = '59 checks per pass across overlapping suites. Verified the source model digest before substituting the formatted digest in temporary driver copies.'
    cites = Cites[RustReplay, Projection, Evolution, Lowering]

class InterpreterReplay(Subject):
    """The guest, quotation and assembled evaluator were tested separately."""
    observed = 'Both passes agreed on 72 counter grid checks and eight direct versus interpreted comparisons including negative cases. Formatting the guest preserved quotation. Both routes produced identical formatted interpreter inputs for doubling, transfer and reversal. All three passed fmt --check via stdin.'
    budget = 'Direct comparisons used depth 512 and interpreted comparisons 8192. Ordinary checking at 128 still reported E_ALIAS_LIMIT and 22 open obligations for interpreted doubling before and after formatting. Peak memory was not remeasured.'
    cites = Cites[RustReplay, Computation, Interpretation]

class SignatureLimits(Subject):
    """Nested module parameter signatures exposed independent limits."""
    observed = 'Orders 1 through 61 returned 7. Orders 1 through 56 also returned 7 after formatting. Orders 57 through 61 failed layout stabilization. Order 62 reached E_PARSE_LIMIT at graph depths 128 and 512.'
    control = 'One empty declaration retained the layout failure at order 57 and succeeded at 56. The CLI also failed on order 57 via stdin. These boundaries apply to this signature family.'
    variadic = 'Before and after formatting, stack length 124 passed and 125 reached E_ALIAS_LIMIT at depth 128. At depth 256 the corresponding lengths were 252 and 253.'
    cites = Cites[RustReplay]

class FileIdentityObservation(Subject):
    """Windows CLI file checks can precede layout failure."""
    observed = 'On the saved machine.garns, fmt --check by path reported E_FORMAT file changed before reading. Only st_ctime_ns differed in the compared lstat and fstat fields. The original bytes via stdin returned 1 and the formatted bytes returned 0.'
    limit = 'Observed with garns/_fmt.py in this environment. File timestamps may differ on extraction.'
    cites = Cites[RustReplay, SignatureLimits]

class SyntaxHeight(Subject):
    """The retained syntax tree bounds this family of nested signatures."""
    mechanism = 'native/syntax/src/lib.rs counts one level per retained node above the deepest child during reduction. The 128-level budget excludes inlined helpers. Recognition continues for syntax error precedence.'
    observation = 'Two outer nodes, two per parameter list and parameter pair, and three for the Integer path give 2 * order + 5. Orders 60 and 61 measured 125 and 127. Order 62 requires 129 even with an empty body. A thousand sibling integer parameter modules measured seven.'
    scope = 'This measures syntax height independently of LALR stack occupancy and evaluation depth. Other shapes have different boundaries.'
    cites = Cites[SignatureLimits]

class FormatterFixReplay(Subject):
    """Local formatter patch on the Rust replay revision, parser unchanged."""
    archive = 'garns-roundtrip-b068ed6-fixed.zip'
    sha256 = '2ae6138f3423216fdf0bfae2c77cab3685ae9ad606b6096af7b94047816c4047'
    layout = 'Allow six passes plus the retained syntax height for moving wrap points. Require a fixed point and retain the existing preservation checks.'
    identity = 'On Windows prefer explicit creation time where available to avoid comparing incompatible ctime values. Keep the other identity fields and the original POSIX change time.'
    controls = 'Both regressions failed before and passed after. Nine Rust syntax tests and eight Python formatter tests passed. Two Windows skips concerned symlinks and invalid filename characters.'
    results = '46 of 46 saved files stabilized. Check, write, check and repeat write on disposable copies agreed with the API. Orders 1 through 61 returned 7 both ways. Order 62 still exceeded the syntax budget.'
    behavior = 'Both passes retained the projector and evolution proofs, 16 paired adapter digests matching baseline, 59 bridge checks, 72 counter checks and eight interpreter comparisons.'
    cites = Cites[RustReplay, SyntaxHeight, FileIdentityObservation, ProjectorReplay, InterpreterReplay]

class EvaluationLookup(Subject):
    """Compile-time interpretation uses two distinct name searches."""
    mechanism = 'Eval carries an expression, local environment and continuation. Seek scans local bindings for variables and the fixed rule book for calls. Repeated name bindings select the more specific rule. Ret resumes the continuation.'
    archive = 'lookup-comparison.zip'
    sha256 = 'e21b7db829592e60604260c7171c3ed970c6c3c5c3386001b240e38f6e89d2e1'
    variants = 'Quotation generated dispatch per guest alias and positional readers based on reverse traversal order of linear bindings. A reader still matches an environment prefix. All four variants passed eight direct versus interpreted cases.'
    observations = 'Doubling three, median seconds and minimum resolver budget over variants. Original 4.149 and 5102, slots 3.736 and 4828, dispatch 3.897 and 4934, both 3.568 and 4660.'
    method = 'Four balanced rounds at 8192 on the formatter replay build. Measured fresh parsing and resolution through reading View.Answer. Excluded quotation, formatting and file reads. Confirmed E_ALIAS_LIMIT one below each successful threshold.'
    cites = Cites[Interpretation, FormatterFixReplay]

class EvaluationDepth(Subject):
    """Shallow quotation and shorter evaluation chains solve different problems."""
    archive = 'double-six.zip'
    sha256 = '9dfedee83a4a599246d43efc64503bea62f80a011dd93fd4b7e87f926ae60ef8'
    syntax = 'Doubling six parsed directly at height 61. Inline quotation exceeded 128. Naming Six and Twelve reduced the quoted height to 64. The baseline hit the 8192 resolution limit during variable lookup. Both optimized programs had height 60.'
    observation = 'Median seconds and minimum budget. Original 9.326 and 9521, slots plus dispatch 8.100 and 8701, both plus four Match specializations 17.811 and 6671. Only the last passed at 8192.'
    mechanism = 'One rule binds a variable at the list head directly. Three handle differing tags, matching tags and matching nullary constructors. The shortcuts assume linear patterns.'
    method = 'Three rotating rounds at 16384 with the same timing boundary as doubling three. Each minimum passed and one less failed. All accepted (12, 0) and rejected (9, 0). The extra rules passed all eight differential cases.'
    question = 'Why did shorter matching chains run more slowly? Profile specialization selection and other resolution costs before attributing the difference.'
    cites = Cites[EvaluationLookup, SyntaxHeight]

class ExpressionReplay(Subject):
    """Operator migration can change acceptance on invalid inputs."""
    observed = 'Constant text + produced rack-a directly. Migrating text ++ preserved that value. Migrating 1 ++ 2 changed E_CONSTANT_OPERAND_TYPE to the value 3.'
    boundary = 'Both passes returned E_CONSTANT_UNSUPPORTED for 7 % 4 and E_GRAPH_UNSUPPORTED for publication of the list alias [1, 2].'
    cites = Cites[RustReplay, Lowering]

class BootstrapQuestion(Subject):
    """Which features must the next compiler itself implement to rebuild its source?"""
    interpretation = 'A reproducible rebuild would demonstrate closure for the implementation source and declared host services. A persistent external selector would leave specialization semantics outside that claim.'
    test = 'Remove the seed from later builds, compare stage outputs, change a semantic rule, rebuild and test both acceptance and rejection against independent examples.'
    cites = Cites[Projection, Interpretation]

class RepresentationQuestion(Subject):
    """What would remove incidental encoding work without moving semantics to the host?"""
    alternatives = 'Explore recursive variants, pattern matching with equality, structural collection results, typed expression construction, and scoped name identity. Compare a smaller interpreter rewritten into its guest subset.'
    rationale = 'The probes encoded lists, continuations and environments as module terms, queried individual scalar roots and assembled expressions as text.'
    limit = 'Measure resource use independently. More convenient syntax alone gives no performance guarantee.'
    cites = Cites[Lowering, Interpretation, BootstrapQuestion]

@model
class SelfRepresentationProbe(Component):
    scope = use(Scope)
    projection = use(Projection)
    evolution = use(Evolution)
    lowering = use(Lowering)
    computation = use(Computation)
    interpretation = use(Interpretation)
    replay = use(RustReplay)
    projector_replay = use(ProjectorReplay)
    interpreter_replay = use(InterpreterReplay)
    signature_limits = use(SignatureLimits)
    file_identity = use(FileIdentityObservation)
    syntax_height = use(SyntaxHeight)
    formatter_fix = use(FormatterFixReplay)
    evaluation_lookup = use(EvaluationLookup)
    evaluation_depth = use(EvaluationDepth)
    expressions = use(ExpressionReplay)
    bootstrap = use(BootstrapQuestion)
    representation = use(RepresentationQuestion)
