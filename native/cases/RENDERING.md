# Term rendering specification

Controlling plan: `dev-docs/ResolverEngine-Redesign-DesignAndPlan-DRAFT.md` §3.3. The
variant list is `test-capture-inventory.md` §3, confirmed against
`native/oracle/src/templates/model.rs` (`Term`, 23 variants, at `c9255ad`).

A rendering is the text in `Rendered::Term`. It is total (every variant, every field),
id-free (no `TermId`, `PackId`, `EnvironmentId`, `InstanceId`, `SignatureId`,
`ConstraintId`, `ConstantId`, syntax index or symbol number appears) and deterministic
(the same term in two sessions renders to the same bytes). Engines produce it; tests
compare it byte for byte. `garns_cases::render::Doc` prints this grammar, and the oracle's
renderer (step 0.2b) must build its output with it.

## Lexical grammar

```
value := node | list | set | text | atom
node  := TAG "(" [field ("," field)*] ")"     fields in the order given below
field := NAME "=" value
list  := "[" [value ("," value)*] "]"         in the term's own order
set   := "{" [value ("," value)*] "}"         rendered members sorted by byte order, duplicates removed
text  := a JSON string literal, as serde_json writes it
atom  := "none" | "true" | "false" | "builtin" | integer | word
```

`integer` is decimal with an optional leading `-`, any size. `word` is a lower-case
spelling from a fixed vocabulary: a declaration kind as `declarations/kinds.rs` spells
it (`module`, `name_alias`, `parameter`, `package`, `enum_variant`, ...), a category, or a
pack builtin. There is no whitespace anywhere.

A rendering longer than 1,048,576 bytes (`render::LIMIT`) is replaced in full by
`Oversize(limit=1048576)`. Shared subterms are rendered in full each time they occur.

## Shared forms

| Form | Rendering |
|---|---|
| `S` symbol | `Sym(path=text,kind=word,at=O)`. `path` is the owner-walk path, names joined by `.` (as `resolved_graph/build.rs:816-827`); `kind` is `Symbol::kind()` spelled. |
| `O` origin | `builtin`, or `P` of the declaring node |
| `P` position | `Pos(file=text,line=integer,column=integer)`, the file path as registered, 1-based line and column |
| `E` environment | `Context(owner=S,instance=I,bindings={Bind(formal=S,value=T),...},parent=E)`, one layer of the environment chain: its owner, its instance, its own bindings only, and its parent layer, with `none` for an absent owner, instance or parent. The session's empty environment is `Context(owner=none,instance=none,bindings={},parent=none)`. Every field the store interns an environment by is rendered, so two environments the store keeps apart render apart (Phase 0 exit remediation 1, Code P2-1; the flattened form `Env(bindings={...})` of steps 0.2 to 0.7 dropped owner and instance). |
| `C` category | `type`, `intent`, `target`, `policy`, `component`, `value`, `record`, `role`, `projection`, `order`, `fields`, `assignments`, `module`, `family`, `concept` |
| `D` domain | a set of `C`, every category the domain accepts |
| `G` signature | `Signature(formals=[F,...])` |
| `F` formal | `Fixed(symbol=S,domain=D,constraint=K,default=T,family=G)`, with `none` for an absent constraint, default or family; or `PackFormal(symbol=S)` |
| `K` constraint | `Spelling(tokens=[text,...])`, the token texts of the constraint's spelling, when the formal has one; otherwise the constraint term `T`, or `none` |
| `I` instance | `Instance(declaration=S,environment=E,creation=[S,...],surface=bool,role_owner=I)`, `role_owner` `none` when absent; `creation` lists the creation sites outermost first |
| `V` constant value | text as `text`, integer as `integer`, boolean as `true`/`false`, list as a `list` of `V` |
| `X` segment | `Known(elements=[T,...])` or `Pending(term=T)` |

## The 23 variants

| # | Variant | Rendering |
|---|---|---|
| 1 | `Component` | `Component(instance=I,definition=T)` |
| 2 | `Alias` | `Alias(reference=T,target=T)` |
| 3 | `Declared` | `Declared(reference=T,target=T,transparent=bool)` |
| 4 | `Surface` | `Surface(term=T)` |
| 5 | `PackBuiltin` | `PackBuiltin(builtin=length)` or `PackBuiltin(builtin=element)` |
| 6 | `Nominal` | `Nominal(symbol=S,category=C)` |
| 7 | `Bound` | `Bound(symbol=S,environment=E,category=C)` |
| 8 | `Constant` | `Constant(value=V,type=T)` |
| 9 | `Variable` | `Variable(symbol=S,domain=D)` |
| 10 | `FamilyVariable` | `FamilyVariable(symbol=S,signature=G)` |
| 11 | `Family` | `Family(symbol=S,environment=E,signature=G)` |
| 12 | `FamilyView` | `FamilyView(family=T,formal=S,signature=G,environment=E)` |
| 13 | `Application` | `Application(family=T,arguments=[T,...],category=C,selected=S)`, where `selected` is the selected specialization's symbol (`Session.selected`), or `none` |
| 14 | `Member` | `Member(receiver=T,name=text)` |
| 15 | `Pack` | `Pack(elements=[T,...])` |
| 16 | `Sequence` | `Sequence(fixed=[T,...],tail=T)`, `tail` `none` when absent |
| 17 | `DependentPack` | `DependentPack(formal=S)` |
| 18 | `PendingApplication` | `PendingApplication(family=T,segments=[X,...])` |
| 19 | `PendingReference` | `PendingReference(at=P,steps=integer,template=T)`, `at` the position of the syntax node |
| 20 | `PendingExpansion` | `PendingExpansion(at=P,environment=E)` |
| 21 | `PendingValue` | `PendingValue(at=P,environment=E)` |
| 22 | `PendingIndex` | `PendingIndex(receiver=T,index=T)` |
| 23 | `PendingPackIndex` | `PendingPackIndex(at=P,environment=E)` |

The result of a query is rendered as the query returned it: an `Alias` is not stripped
unless the capture's own helper strips it. Reference renderings for every variant are the
unit tests in `tests/rendering.rs`.

## Observations and step references (step 0.2b)

- **Result.** The oracle capture records the term `resolve_scheduled` or `apply_scheduled`
  returned, unstripped. `class` labels the identity of the alias-stripped term
  (`Store::unalias`), the identity `support::resolve` hands the tests; `equivalent_to`
  is `Store::equivalent` between alias-stripped terms; `dependent` is
  `Store::contains_dependent` of the alias-stripped term. An error has class 0, no
  equivalents and `dependent` false.
- **Selection.** `selected` in an `Application` is the selection the session held when
  the step's query returned.
- **`EnvRef`.** Empty for the session's empty environment. Otherwise the environment
  in the form `E`, the same form a term's environment takes.
- **`QueryRef`.** With an alias name, the site is the first tree after the `=` of that
  alias declaration (file and position as given), resolved in the alias's own scope.
  Without one, the site is the outermost tree that starts at the position, below the
  innermost declaration around it, resolved in that declaration's members scope when
  the position follows the declaration's first `{` token, and in its declaring scope
  otherwise.

## Stated expectations (step 0.4)

An authoritative case may state only what its rule states. Its expected result is then
`Rendered::Stated(text)` (JSON `{"stated": text}`), which no engine produces; `compare`
matches it against the observation, and leaves `dependent` and identity unchecked.

| Stated text | Holds when the observation is |
|---|---|
| `ok` | any term |
| `dependent` | a term with `dependent` true |
| `error CODE` | an error with that code; `line N` and then `column N` may follow, and must then equal the diagnostic's |
| anything else | a term whose summary view equals the text |

The **summary view** (`summary::summary`) is the text view of the hand-written rows and
probes (`b836420:tests/template_goldens.rs`, `result`), computed from a rendering:
- `Alias` is its `target`, `Declared` its `reference`, `FamilyView` its `family`, at
  every level;
- `Nominal`, `Bound` and `Family` are the last segment of the symbol's `path`;
- `Application` is the family's view, then `[`, the arguments' views joined by `, `, then
  `]`, where an argument that is a `Pack` contributes each of its elements;
- `Constant` is its value: text as its JSON literal, integers and booleans as written,
  and a list as `[`, the elements joined by `, `, `]`;
- any other variant is `<unrenderable Tag>`, which no stated text uses.
