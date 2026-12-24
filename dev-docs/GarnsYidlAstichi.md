# What GARNS can say about itself

**GARNS described how to translate its own projection rules. The resulting translator rebuilt itself and still generated the original equipment adapter.** A separate GARNS interpreter ran two counter programs written in a subset of GARNS. The interpreter has yet to run its own source.

These experiments answer different questions. The first asks whether a tool can reproduce the way it reads a description. The second asks whether GARNS can express the meaning of a GARNS program. A self-hosted compiler would connect those results by rebuilding a working implementation of the language from its own source.

This report explains the [Gyld findings and evidence identities](architecture/probes/self-representation/findings.gyld.py). The design ideas below are open questions. The experiments used synthetic inputs, simulated equipment and unmodified compilers.

## After the two formatter fixes

**All 46 files formatted, reparsed and stabilized.** Every order from 1 through 61 returned `7` on both sides of formatting. The parser budget stayed unchanged. The [layout loop](../native/syntax/src/format/mod.rs) previously allowed six passes. A line break can shift the next wrap point deeper into a nested signature, so the loop now allows up to six passes plus the parsed tree height. It still stops as soon as the text stabilizes and checks the parsed output on each change.

On Windows the [file checks](../garns/_fmt.py) now use explicit creation time when available, alongside device, file ID, size, mode and modification time. POSIX retains change time. The original machine example gave matching path and standard input results. A batch of all 46 disposable copies passed write, check and repeat write, with output identical to the formatter API.

Both [Rust](../native/syntax/tests/formatter.rs) and [Python](../tests/test_formatter.py) regressions reproduced the original failures before the fixes. Nine Rust syntax tests and eight Python formatter tests passed. Windows skipped two Python cases involving symlinks and an invalid filename.

The projector and evolution proofs agreed across runs. All 16 adapter pairs matched each other and the baseline digests. The 59 bridge checks, 72 counter checks and eight interpreter comparisons passed in each run. The external bundle `garns-roundtrip-b068ed6-fixed.zip` includes the local patch and replay scripts. The baseline below records the original failures for comparison.

## Baseline replay with the Rust compiler and formatter

At GARNS `b068ed6`, the projector still rebuilt itself after formatting its GARNS inputs. **All 16 pairs of generated equipment adapters matched byte for byte**, including the evolved conversions. Eleven had the original adapter digest. The other five covered three legacy builds, the suffix and the cyclic shift.

The replay ran the saved programs unchanged first. A second pass used the [native formatter](../docs/formatter.md), parsed the result again and checked whether formatting it a second time changed any bytes. For tests that edit declarations, the formatter saw the complete edited program. This separated three questions.

| What should stay stable? | What happened? |
|---|---|
| GARNS source after the first format | 45 of 46 saved files changed layout, reparsed and stabilized on the next pass. The files include fragments and repeated copies of 32 distinct inputs. One deep signature failed to format. |
| Generated artifacts | Both readers reproduced themselves from A through D. The two runs produced identical reader files and bootstrap and evolution proof records. Swapping columns still changed only the column reader. |
| Program behavior | Each pass ran 59 bridge checks across overlapping suites, 72 counter grid checks and eight direct versus interpreted comparisons. Expected rejections and deliberately false results survived formatting. |

For the interpreter, the formatter ran on **both sides of quotation**. Python quoted the guest parsed by Rust, then assembled the quoted data with the GARNS evaluator. Formatting the guest first gave the same quoted data. Formatting the assembled source gave identical text by either route for the doubling, transfer and list reversal programs. All three formatted programs passed `fmt --check` on standard input. The eight comparisons used graph depths of 512 for direct execution and 8,192 for interpretation. The ordinary checker at 128 still reported `E_ALIAS_LIMIT` and 22 open obligations on the interpreted doubling program in both runs.

### Where the round trip stopped

Each order adds one level to the required signature of a module parameter. The first three levels show how the value travels through the chain.

```garns
module F1[value N: Integer] { public alias Result = N }
module F2[module P1[value N: Integer]] { public alias Result = P1[7].Result }
module F3[module P2[module P1[value N: Integer]]] { public alias Result = P2[F1].Result }
```

| Order in this family | Original source | After formatting |
|---|---|---|
| 1–56 | Returned `7` | Returned `7` |
| 57–61 | Returned `7` | Formatter reported “layout did not stabilize” |
| 62 | Parser reported `E_PARSE_LIMIT` at graph depths 128 and 512 | No parsed input to format |

Even a single order-57 declaration with an empty body reproduced the layout failure. The corresponding order-56 declaration formatted successfully.

### Why order 62 exceeds the parser budget

The [Rust parser](../native/syntax/src/lib.rs) measures the longest root-to-leaf path of retained concrete syntax tree nodes during reductions. Private grammar helpers that disappear from the tree add no level. The parser can continue LALR recognition after the tree exceeds its budget so that syntax errors take precedence. The limit governs the tree it can return. It counts neither parser stack entries nor recursive calls at evaluation time.

For this family the path starts with `start → module_decl`, repeats `template_parameters → template_parameter` once per order, then ends in `boolean_sequence → path → name` for `Integer`. That gives **2 × order + 5**. Order 61 measured 127 levels. Order 62 would require 129, one above the [128-level budget](../native/parser/README.md). A control with 1,000 sibling modules, each with one integer parameter and an empty body, measured only seven levels. A different expression or parameter shape can reach the same budget at a different order.

The separate variadic stack test depended on the evaluation budget. At depth 128, 124 entries succeeded and 125 hit `E_ALIAS_LIMIT`. At depth 256 the boundary moved to 252 and 253. Formatting preserved both boundaries.

### Windows file checks

On Windows, `fmt --check` also rejected the unchanged saved `machine.garns` by path with `E_FORMAT` (“file changed before reading”). Only `st_ctime_ns` differed between the [path and open-file checks](../garns/_fmt.py). The same bytes on standard input returned 1 (formatting needed), then 0 after formatting. The order-57 failure also reproduced on standard input, independently of file metadata.

### Constant expressions

`Suffix` needs only compile-time `+`. None of the saved inputs needed an operator rewrite. In a separate control, `"rack-" + "a"` yielded `rack-a` directly. The formatter migrated the legacy `++` spelling to `+` with the same result. For invalid input this migration can change acceptance. `1 ++ 2` gave `E_CONSTANT_OPERAND_TYPE`, while the formatted `1 + 2` yielded `3`. A stable second format alone cannot establish semantic preservation.

## One setting through two generators

Consider a store with a target temperature of 5°C. Its controller accepts tenths of a degree Fahrenheit. The application supplies `5`. The device must receive `410`.

| Stage | What it contributes |
|---|---|
| GARNS equipment model | The store refers to the south controller on channel 7. The controller selects the tenths-of-Fahrenheit specialization. |
| GARNS mapping | The selected rule supplies the operation, endpoint, channel, setting key, multiplier 18 and offset 320. |
| Generated projector | Reads the resolved properties, checks the operation against the declared API and constructs an ordered YIDL binding record. |
| YIDL and Astichi | YIDL selects and orders validation and call fragments. Astichi composes the executable Python syntax tree. |
| Generated adapter | Reads the runtime setting and calls `api.set_deci_f("rack-b", 7, settings["store"] * 18 + 320)`. |

Moving the store to channel 9 of the north controller selected Celsius, changed the endpoint and eliminated the need for a unit conversion. The same generator now sent `5`. The test exercised a recorder. It says nothing about the availability or behavior of physical equipment.

The important distinction is **when a decision becomes known**. The model fixes the controller and conversion at generation time. The operator can change the target temperature later without regenerating the adapter. A library can introduce another controller using the same calling convention. A device requiring a different protocol would also need an implementation of that protocol.

## How the projector became its own input

The first bridge contained handwritten Python that knew which GARNS fields belonged in a YIDL record. The next version expressed those correspondences as GARNS data. For example, `Field["Channel", "channel", "integer", -1]` reads a one-based channel and supplies a zero-based integer to the destination. Changing that declaration alone changed channels 1, 2 and 7 to 0, 1 and 6.

The same vocabulary could describe the bridge itself. A projection has one header and a sequence of columns. Each column describes a source property, destination property, conversion and adjustment. Two declarations illustrate the self-reference.

```garns
Field["Source", "source", "text"]
Field["Target", "target", "text"]
```

The first line tells the generated reader how to read the source name of a field mapping, including its own. The second does the same for the destination. Applying both generated readers to their descriptions supplied exactly the records that YIDL needed to generate the readers again.

| Experiment | Observation | What remained external |
|---|---|---|
| Bootstrap | The handwritten seed produced A. A produced B, B produced C and C produced D in fresh directories. Both reader files matched byte for byte at every transition. | GARNS resolver, scalar graph reader, YIDL productions, Astichi and build driver |
| Application control | A, B and C each generated the original adapter bytes and calls. Swapping two column descriptions changed only the column reader. | Equipment calling convention and simulated driver |
| Evolution | An authored transition changed the accessor from `At` to `Selected`. The successor used `Choose` in its own description. Native and legacy readers stabilized separately. | Old documents needed the new vocabulary. The original reader could not consume `Choose` directly. |
| Derived conversions | `Suffix` used existing constant text concatenation. `CyclicShift` used recursive subtraction to reduce seven steps modulo four, then added three to each channel. | The backend still rejected the raw conversion kind. The channel itself was never reduced modulo four. |

These are fixed points **for particular descriptions and tools**. Changing the description can lead to another fixed point. A useful control is to remove the translation of a new operation into existing ones. The resulting rejection identifies the boundary of the generator's vocabulary.

## Can GARNS interpret GARNS?

The two-counter experiment represented zero as `Z` and a successor as `S[N]`. A specialization matching `Z` takes the empty branch. One matching `S[N]` passes `N` to the next instruction. Increment wraps a counter in another `S`. A table of alias specializations supplies instructions at named labels.

The general argument rests on the instruction correspondence. For each CM2 instruction, choose the fall-through label for a zero counter and the jump label for a successful decrement. Each GARNS transition then preserves the other counter and produces the correct successor configuration. Induction gives the same result for each finite halting run, assuming unbounded construction and evaluation. The precise branch convention matters for [the universal CM2 model](https://doi.org/10.4230/LIPIcs.FSCD.2022.16). Running a few examples alone could never establish universality.

The second experiment treated those very alias definitions as data. The native parser read the source. Python encoded the parse tree as constructors, variables, calls and rules. The GARNS evaluator looked up names, matched patterns, bound variables, evaluated bodies and represented suspended work as explicit continuations. No evaluator rule mentioned either counter.

Eight comparisons agreed between direct execution and interpretation. The guest program checked both counters. Doubling three produced the expected pair `(6, 0)`. Removing an increment made that check fail and the check for `(3, 0)` succeed. Renaming symbols preserved the result. The same evaluator reversed a list of colours and rejected an incorrect ordering.

The evaluator assumed well-formed, first-order programs with disjoint specializations, a primary fallback and linear patterns. It tried rules in order. Its host supports more. For instance, the interpreter's own lookup uses this specialization.

```garns
specialize[value N: Text, module X, module R, module K]
alias Seek[N, Entry[N, X, R], K] = Ret[X, K]
```

The two occurrences of `N` must agree. The guest quotation step permits each pattern variable only once. It also accepts only module formals. Even with text and equality added, the more general lookup rule overlaps this one. A first-match evaluator could select the wrong rule. **This is a concrete reason the interpreter cannot yet interpret itself.**

## How Eval and Seek execute a guest program

Asking for `View.Answer` makes the Rust resolver evaluate a chain of GARNS aliases at compile time. The guest machine is data in that chain. Python quotes the guest and requests the root. The interpreter supplies the meaning of each guest operation.

```garns
module View {
    public alias Answer = Truth[Eval[Call["Answer", Nil], Nil, Done]]
}
```

The three inputs to `Eval` are the expression, the environment of local bindings and a continuation `K` describing what to do with the result. These are the interpreter's five cases.

```garns
alias Eval[module Expr, module Env, module K] = Miss
specialize[module E, module K]
alias Eval[Nil, E, K] = Ret[Nil, K]
specialize[value N: Text, module E, module K]
alias Eval[Var[N], E, K] = Seek[N, E, K]
specialize[module H, module T, module E, module K]
alias Eval[Cons[H, T], E, K] = Eval[H, E, Head[T, E, K]]
specialize[value N: Text, module A, module E, module K]
alias Eval[Data[N, A], E, K] = Eval[A, E, Construct[N, K]]
specialize[value N: Text, module A, module E, module K]
alias Eval[Call[N, A], E, K] = Eval[A, E, Invoke[N, K]]
```

For a call, `Eval` first evaluates the arguments. `Ret` resumes the saved `Invoke` action, which searches the fixed rule book for the callee. A variable uses the same search on the current local environment.

```garns
alias Seek[value Name: Text, module Env, module K] = Miss
specialize[value N: Text, value M: Text, module X, module R, module K]
alias Seek[N, Entry[M, X, R], K] = Seek[N, R, K]
specialize[value N: Text, module X, module R, module K]
alias Seek[N, Entry[N, X, R], K] = Ret[X, K]
```

For example, looking up `b` skips the first binding. The repeated `N` in the more specific rule then matches the second binding. An exhausted search falls back to `Miss`.

```text
Eval[Var["b"], Entry["a", X, Entry["b", Y, Nil]], Done]
→ Seek["b", Entry["a", X, Entry["b", Y, Nil]], Done]
→ Seek["b", Entry["b", Y, Nil], Done]
→ Ret[Y, Done]
→ Y
```

### Keeping quoted data shallow

The direct program doubling six parsed at 61 syntax levels. Quoting its expected pair `(12, 0)` inline pushed the program past 128 because each successor encloses both a data constructor and an argument list. Naming intermediate values brought the assembled source down to 64 levels.

```garns
alias Step[module X] = Data["S", Cons[X, Nil]]
alias ThreeMore[module X] = Step[Step[Step[X]]]
alias Six = ThreeMore[ThreeMore[Data["Z", Nil]]]
alias Twelve = ThreeMore[ThreeMore[Six]]
```

The quoted `Output` rule supplies `Six` as the first counter. The `Check` pattern uses `Twelve` in the first position of the halted pair. The interpreter itself is unchanged. At a resolution budget of 8,192 it still hit `E_ALIAS_LIMIT` at the variable lookup in `Eval`. That location identifies where the accumulated dependency chain ran out of budget. A single lookup can take only a few transitions, as in the example above.

### Moving lookup work into quotation

**Direct dispatch** generates one `Dispatch` specialization per guest alias. The interpreter replaces `Seek[N, Book, RulesFor[A, K]]` with `Dispatch[N, A, K]`. Each specialization passes the corresponding rule chain to `Apply`. Guest pattern selection still happens in GARNS.

**Local slots** use the binding order of a linear pattern. Matching `Run[IncA[Q], A, B]` pushes values from left to right, leaving `B, A, Q` in that order. The quotation step replaces uses of `Q` with `Slot[2]`, `A` with `Slot[1]` and `B` with `Slot[0]`. The generator emits a reader for each used position.

```garns
specialize[module X0, module R, module K]
alias Eval[Slot[0], Cons[X0, R], K] = Ret[X0, K]
specialize[module X0, module X1, module R, module K]
alias Eval[Slot[1], Cons[X0, Cons[X1, R]], K] = Ret[X1, K]
```

Slots remove recursive name comparisons. The pattern still grows with the slot index. All four variants passed the eight differential cases. For doubling three, the two depth savings added exactly, with 274 levels saved by slots and 168 by dispatch.

| Doubling 3 → 6 | Median time | Minimum resolution budget |
|---|---:|---:|
| Original | 4.149 s | 5,102 |
| Direct dispatch | 3.897 s | 4,934 |
| Local slots | 3.736 s | 4,828 |
| Both | 3.568 s | 4,660 |

### Can doubling six fit under 8,192?

The two changes together saved 820 levels but still needed 509 more than the target. Four additional `Match` specializations shortened the chain. One binds a variable immediately and continues with the tail, bypassing intermediate `More` and `Accept` operations.

```garns
specialize[value N: Text, module T, module X, module Y, module E, module K]
alias Match[Cons[Var[N], T], Cons[X, Y], E, K] = Match[T, Y, Cons[X, E], K]
```

The other three reject unequal constructor names, descend into equal constructors, and skip matching two empty argument lists. These shortcuts rely on the linear guest subset.

| Doubling 6 → 12 | Syntax height | Median time | Minimum resolution budget | At 8,192 |
|---|---:|---:|---:|---|
| Original shallow quotation | 64 | 9.326 s | 9,521 | Limit |
| Slots and dispatch | 60 | 8.100 s | 8,701 | Limit |
| Both plus four matching rules | 60 | 17.811 s | 6,671 | Passed |

All three accepted `(12, 0)` and rejected `(9, 0)` with sufficient depth. The extra rules also passed all eight differential cases. **The fastest version and the shallowest version differ.** The extra rules cut required depth by 29.9% relative to the original while increasing elapsed time by 91%. The cost of selecting specializations is one explanation to test with a profiler. These measurements do not isolate that cost.

Each threshold search verified success and `E_ALIAS_LIMIT` immediately below it. Timings cover fresh parsing and resolution through reading the Boolean root, excluding file reads, quotation and formatting. Doubling three used four balanced rounds at 8,192. Doubling six used three rotating rounds at 16,384 so every timed run could finish. The same patched compiler ran all variants. The external [evidence record](architecture/probes/self-representation/findings.gyld.py) identifies the sources, drivers and logs in `lookup-comparison.zip` and `double-six.zip`.

## What would a compiler written in GARNS prove?

The theoretical question is largely settled by the counter-machine translation. Given unbounded resources and suitable encodings, the fragment can express a computable compilation algorithm. A compiler built that way could be unusably expensive. The interesting experiment is whether a readable, maintainable GARNS implementation can compile the language features it actually uses within practical limits.

Suppose the compiler source is `C`. Build it with the existing implementation to obtain `C1`. Use `C1` to compile the same source into `C2`, then use `C2` to produce `C3`. Pin the target, dependencies and build inputs. Remove the original compiler from the later stages and record every external service still invoked.

| Observation | Defensible conclusion |
|---|---|
| A GARNS program translates an already resolved graph into Python | A backend can be written in GARNS. The operation still relies on whoever resolved the graph. |
| The new compiler accepts its own source and produces a working successor | Its implemented subset covers the constructs needed to build that compiler under the stated host contract. Other GARNS programs may still be unsupported. |
| The second and third compiler artifacts match | The build stabilized under those conditions. A consistently incorrect specialization rule could reproduce just as reliably. |
| Independent tests agree on results, failures and diagnostics | Evidence of semantic agreement for those cases. A general correctness claim needs an argument connecting source and target behavior, as illustrated by [CompCert's semantic preservation theorems](https://compcert.org/doc/html/compcert.driver.Compiler.html). |

### What if only one small feature is missing?

Count the semantic work delegated to the host. A compiler can receive source bytes and return an artifact while a small driver handles files. It can use an external assembler, Python runtime or Astichi backend and still rebuild its own frontend. Report the boundary explicitly.

A single host function that chooses the winning specialization is a different concession. That function decides which program executes. If every generation calls the old resolver for that answer, the experiment leaves the central language question open. A useful test is to change a specialization rule in the GARNS source and see whether the rebuilt compiler alone implements the change, including a case that must become ambiguous.

A feature can also be missing from the seed alone. Suppose the new compiler supports repeated pattern variables but the seed accepts only linear ones. Write the first implementation using an explicit equality test, build it, then use repeated variables in its successor. If that successor rebuilds itself after the seed is removed, the original omission no longer constrains the compiler. This is the compiler analogue of using `At` to introduce `Selected`. It depends on the seed having some way to express equality.

There is also a smaller experiment. Rewrite the evaluator to use only its guest subset, or extend the guest just enough to cover the evaluator. Then run the evaluator on its own quoted representation interpreting the counter program. This tests self-application without first building a parser, code emitter or complete compiler. The quotation boundary would still be explicit.

## What would make self-representation more natural?

The most useful change would let a program **carry a piece of syntax as a typed value and inspect it without evaluating it**. In the experiment, a reader has to reconstruct the difference between a variable, a constructor and a call from nested modules. The following is illustrative notation for the data, with no proposed grammar.

```text
Expr    = Var(Symbol) | Construct(Symbol, List<Expr>) | Call(Symbol, List<Expr>)
Pattern = Bind(Symbol) | Constructor(Symbol, List<Pattern>)
Rule    = { parameters, patterns, body, sourceSpan }
Outcome = Value(Term) | NoMatch | Ambiguous(Candidates) | Error(Diagnostic)
```

| Friction in the experiment | Candidate improvement | A test that would show its value |
|---|---|---|
| Python translated parser nodes into a quoted program. | Expose a read-only, typed syntax view with source spans and explicit quotation. Keep syntax separate from resolved declaration identities. | Represent a recursive alias without expanding it, and point a failure back to its source. |
| The guest could not express the host's equality and rule-selection logic. | Support recursive tagged values, exhaustive pattern matching, explicit equality guards and local bindings in compile-time expressions. | Express lookup in the guest and test equal names, unequal names, shadowing and competing matches. |
| `Cons`, `Nil` and `Entry` encoded every argument list and environment. | Make immutable sequences, records and scoped maps easy to construct, destructure and return as graph results. Preserve sharing where possible. | Return all binding records in one graph request and extend an environment without changing the caller's bindings. |
| The projector constructed query text by concatenating field names and expression fragments. | Use typed member references and expression constructors with explicit binding and substitution. | Rename a source field and diagnose the broken reference before generation. Keep literal strings distinct from executable syntax. |
| A missing rule, an ambiguous rule and a failed computation need different handling. | Return structured outcomes and keep the location and candidate set through evaluation. | Reject ambiguous specializations even when reordering them would make a first-match interpreter succeed. |

Some of this is an API or evaluation question. The [grammar](../garns/grammar.lark) already includes tuples, lists, objects, conditional expressions and remainder syntax. Before and after formatting, the [graph builder](../native/resolver/src/resolved_graph/build.rs) rejected publication of the alias value `[1, 2]` with `E_GRAPH_UNSUPPORTED`. The constant `7 % 4` parsed but gave `E_CONSTANT_UNSUPPORTED`. These are concrete reasons to test evaluation and graph publication separately from syntax.

Resource use deserves a separate measurement. In the original interpreter experiment the direct evaluator expanded into gigabytes. Explicit continuations brought one interpreted doubling run to roughly 600 MiB. The Rust replay checked [graph API](../garns/resolved_graph/native.py) depth limits only. It did not remeasure peak memory. Compare peak memory, work per guest step and diagnostic quality on the same examples before attributing an improvement to a new data type.

## Evidence and limits

The original projector and counter probes used GARNS `d4c0172` and the interpreter used `2f491f2`. The [Gyld record](architecture/probes/self-representation/findings.gyld.py) identifies the five original archives and the external replay bundle `garns-roundtrip-b068ed6.zip` by SHA-256.

The replay used a locked release build of the Rust extension on Windows with graph API 6, CPython 3.13.5, YIDL 0.1.0 and Astichi 1.1.3. The bundle README gives the run order. Compare `raw` and `round` for the two passes. The drivers verified the original equipment model digest before substituting the formatted input digest in disposable copies. The adapter comparison excludes the auxiliary zero-based example, which the channel tests exercised separately.

The [fleet guide](../docs/guide/04-fleet.md), [graph reader](../docs/guide/10-automation.md) and [public graph interfaces](../garns/resolved_graph/api.py) document related capabilities available in the repository.
