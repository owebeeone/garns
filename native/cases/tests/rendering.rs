//! One reference rendering per term variant (`RENDERING.md`). The expected strings are
//! written from the specification's grammar, not printed by the code under test.

use garns_cases::render::{Doc, LIMIT};

fn node(tag: &'static str, fields: Vec<(&'static str, Doc)>) -> Doc {
    Doc::Node(tag, fields)
}

fn text(value: &str) -> Doc {
    Doc::Text(value.to_owned())
}

fn pos(line: u32, column: u32) -> Doc {
    let fields = vec![("file", text("/p/main.garns")), ("line", Doc::atom(line)), ("column", Doc::atom(column))];
    node("Pos", fields)
}

fn sym(path: &str, kind: &str, at: Option<(u32, u32)>) -> Doc {
    let at = at.map_or(Doc::atom("builtin"), |(line, column)| pos(line, column));
    node("Sym", vec![("path", text(path)), ("kind", Doc::atom(kind)), ("at", at)])
}

fn int() -> Doc {
    node("Nominal", vec![("symbol", sym("Integer", "builtin_type", None)), ("category", Doc::atom("type"))])
}

fn box_sym() -> Doc {
    sym("Box", "module", Some((1, 8)))
}

fn formal() -> Doc {
    sym("Box.T", "parameter", Some((1, 12)))
}

fn pack_formal() -> Doc {
    sym("Box.Ts", "parameter", Some((1, 15)))
}

/// One environment layer (`E`): owner, instance, the layer's own bindings, parent.
fn layer(owner: Doc, instance: Doc, bindings: Vec<Doc>, parent: Doc) -> Doc {
    node("Context", vec![("owner", owner), ("instance", instance), ("bindings", Doc::Set(bindings)), ("parent", parent)])
}

fn empty_env() -> Doc {
    layer(Doc::opt(None), Doc::opt(None), vec![], Doc::opt(None))
}

fn env() -> Doc {
    let bind = node("Bind", vec![("formal", formal()), ("value", int())]);
    layer(Doc::opt(None), Doc::opt(None), vec![bind.clone(), bind], Doc::opt(None))
}

fn signature() -> Doc {
    let fixed = node("Fixed", vec![
        ("symbol", formal()),
        ("domain", Doc::Set(vec![Doc::atom("type")])),
        ("constraint", Doc::opt(None)),
        ("default", Doc::opt(None)),
        ("family", Doc::opt(None)),
    ]);
    node("Signature", vec![("formals", Doc::List(vec![fixed]))])
}

fn family() -> Doc {
    node("Family", vec![("symbol", box_sym()), ("environment", empty_env()), ("signature", signature())])
}

fn bound() -> Doc {
    node("Bound", vec![("symbol", box_sym()), ("environment", env()), ("category", Doc::atom("module"))])
}

fn dependent_pack() -> Doc {
    node("DependentPack", vec![("formal", pack_formal())])
}

fn named() -> Doc {
    node("Nominal", vec![("symbol", sym("Named", "name_alias", Some((3, 7)))), ("category", Doc::atom("type"))])
}

fn sited(tag: &'static str) -> Doc {
    node(tag, vec![("at", pos(4, 3)), ("environment", env())])
}

fn variants() -> Vec<Doc> {
    let instance = node("Instance", vec![
        ("declaration", box_sym()),
        ("environment", env()),
        ("creation", Doc::List(vec![sym("main.east", "instance", Some((5, 1)))])),
        ("surface", Doc::atom(false)),
        ("role_owner", Doc::opt(None)),
    ]);
    let rich = node("Signature", vec![("formals", Doc::List(vec![
        node("Fixed", vec![
            ("symbol", formal()),
            ("domain", Doc::Set(vec![Doc::atom("value"), Doc::atom("type")])),
            ("constraint", node("Spelling", vec![("tokens", Doc::List(vec![text("Shape"), text("[")]))])),
            ("default", int()),
            ("family", Doc::opt(None)),
        ]),
        node("PackFormal", vec![("symbol", pack_formal())]),
    ]))]);
    let segments = vec![
        node("Known", vec![("elements", Doc::List(vec![int()]))]),
        node("Pending", vec![("term", dependent_pack())]),
    ];
    let zero = node("Constant", vec![("value", Doc::atom(0)), ("type", int())]);
    vec![
        node("Component", vec![("instance", instance), ("definition", bound())]),
        node("Alias", vec![("reference", named()), ("target", int())]),
        node("Declared", vec![("reference", named()), ("target", int()), ("transparent", Doc::atom(true))]),
        node("Surface", vec![("term", int())]),
        node("PackBuiltin", vec![("builtin", Doc::atom("length"))]),
        int(),
        bound(),
        node("Constant", vec![("value", Doc::List(vec![Doc::atom("12345678901234567890"), Doc::atom(-2)])), ("type", int())]),
        node("Variable", vec![("symbol", formal()), ("domain", Doc::Set(vec![Doc::atom("value"), Doc::atom("type")]))]),
        node("FamilyVariable", vec![("symbol", sym("Box.F", "parameter", Some((1, 20)))), ("signature", rich)]),
        family(),
        node("FamilyView", vec![("family", family()), ("formal", formal()), ("signature", signature()), ("environment", env())]),
        node("Application", vec![
            ("family", family()),
            ("arguments", Doc::List(vec![int()])),
            ("category", Doc::atom("module")),
            ("selected", sym("Box", "module", Some((2, 8)))),
        ]),
        node("Member", vec![("receiver", int()), ("name", text("a\"b\n"))]),
        node("Pack", vec![("elements", Doc::List(vec![int(), int()]))]),
        node("Sequence", vec![("fixed", Doc::List(vec![int()])), ("tail", dependent_pack())]),
        dependent_pack(),
        node("PendingApplication", vec![("family", family()), ("segments", Doc::List(segments))]),
        node("PendingReference", vec![("at", pos(4, 3)), ("steps", Doc::atom(2)), ("template", int())]),
        sited("PendingExpansion"),
        sited("PendingValue"),
        node("PendingIndex", vec![("receiver", node("Pack", vec![("elements", Doc::List(vec![int()]))])), ("index", zero)]),
        sited("PendingPackIndex"),
    ]
}

const EXPECTED: [&str; 23] = [
    r#"Component(instance=Instance(declaration=Sym(path="Box",kind=module,at=Pos(file="/p/main.garns",line=1,column=8)),environment=Context(owner=none,instance=none,bindings={Bind(formal=Sym(path="Box.T",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=12)),value=Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type))},parent=none),creation=[Sym(path="main.east",kind=instance,at=Pos(file="/p/main.garns",line=5,column=1))],surface=false,role_owner=none),definition=Bound(symbol=Sym(path="Box",kind=module,at=Pos(file="/p/main.garns",line=1,column=8)),environment=Context(owner=none,instance=none,bindings={Bind(formal=Sym(path="Box.T",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=12)),value=Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type))},parent=none),category=module))"#,
    r#"Alias(reference=Nominal(symbol=Sym(path="Named",kind=name_alias,at=Pos(file="/p/main.garns",line=3,column=7)),category=type),target=Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type))"#,
    r#"Declared(reference=Nominal(symbol=Sym(path="Named",kind=name_alias,at=Pos(file="/p/main.garns",line=3,column=7)),category=type),target=Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type),transparent=true)"#,
    r#"Surface(term=Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type))"#,
    r#"PackBuiltin(builtin=length)"#,
    r#"Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type)"#,
    r#"Bound(symbol=Sym(path="Box",kind=module,at=Pos(file="/p/main.garns",line=1,column=8)),environment=Context(owner=none,instance=none,bindings={Bind(formal=Sym(path="Box.T",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=12)),value=Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type))},parent=none),category=module)"#,
    r#"Constant(value=[12345678901234567890,-2],type=Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type))"#,
    r#"Variable(symbol=Sym(path="Box.T",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=12)),domain={type,value})"#,
    r#"FamilyVariable(symbol=Sym(path="Box.F",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=20)),signature=Signature(formals=[Fixed(symbol=Sym(path="Box.T",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=12)),domain={type,value},constraint=Spelling(tokens=["Shape","["]),default=Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type),family=none),PackFormal(symbol=Sym(path="Box.Ts",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=15)))]))"#,
    r#"Family(symbol=Sym(path="Box",kind=module,at=Pos(file="/p/main.garns",line=1,column=8)),environment=Context(owner=none,instance=none,bindings={},parent=none),signature=Signature(formals=[Fixed(symbol=Sym(path="Box.T",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=12)),domain={type},constraint=none,default=none,family=none)]))"#,
    r#"FamilyView(family=Family(symbol=Sym(path="Box",kind=module,at=Pos(file="/p/main.garns",line=1,column=8)),environment=Context(owner=none,instance=none,bindings={},parent=none),signature=Signature(formals=[Fixed(symbol=Sym(path="Box.T",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=12)),domain={type},constraint=none,default=none,family=none)])),formal=Sym(path="Box.T",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=12)),signature=Signature(formals=[Fixed(symbol=Sym(path="Box.T",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=12)),domain={type},constraint=none,default=none,family=none)]),environment=Context(owner=none,instance=none,bindings={Bind(formal=Sym(path="Box.T",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=12)),value=Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type))},parent=none))"#,
    r#"Application(family=Family(symbol=Sym(path="Box",kind=module,at=Pos(file="/p/main.garns",line=1,column=8)),environment=Context(owner=none,instance=none,bindings={},parent=none),signature=Signature(formals=[Fixed(symbol=Sym(path="Box.T",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=12)),domain={type},constraint=none,default=none,family=none)])),arguments=[Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type)],category=module,selected=Sym(path="Box",kind=module,at=Pos(file="/p/main.garns",line=2,column=8)))"#,
    r#"Member(receiver=Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type),name="a\"b\n")"#,
    r#"Pack(elements=[Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type),Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type)])"#,
    r#"Sequence(fixed=[Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type)],tail=DependentPack(formal=Sym(path="Box.Ts",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=15))))"#,
    r#"DependentPack(formal=Sym(path="Box.Ts",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=15)))"#,
    r#"PendingApplication(family=Family(symbol=Sym(path="Box",kind=module,at=Pos(file="/p/main.garns",line=1,column=8)),environment=Context(owner=none,instance=none,bindings={},parent=none),signature=Signature(formals=[Fixed(symbol=Sym(path="Box.T",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=12)),domain={type},constraint=none,default=none,family=none)])),segments=[Known(elements=[Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type)]),Pending(term=DependentPack(formal=Sym(path="Box.Ts",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=15))))])"#,
    r#"PendingReference(at=Pos(file="/p/main.garns",line=4,column=3),steps=2,template=Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type))"#,
    r#"PendingExpansion(at=Pos(file="/p/main.garns",line=4,column=3),environment=Context(owner=none,instance=none,bindings={Bind(formal=Sym(path="Box.T",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=12)),value=Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type))},parent=none))"#,
    r#"PendingValue(at=Pos(file="/p/main.garns",line=4,column=3),environment=Context(owner=none,instance=none,bindings={Bind(formal=Sym(path="Box.T",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=12)),value=Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type))},parent=none))"#,
    r#"PendingIndex(receiver=Pack(elements=[Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type)]),index=Constant(value=0,type=Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type)))"#,
    r#"PendingPackIndex(at=Pos(file="/p/main.garns",line=4,column=3),environment=Context(owner=none,instance=none,bindings={Bind(formal=Sym(path="Box.T",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=12)),value=Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type))},parent=none))"#,
];

#[test]
fn every_variant_has_its_reference_rendering() {
    let docs = variants();
    assert_eq!(docs.len(), 23);
    for (n, (doc, expected)) in docs.iter().zip(EXPECTED).enumerate() {
        assert_eq!(doc.render(), expected, "variant {}", n + 1);
    }
}

/// Code P2-1: two `Bound` terms whose environments differ only in owner, or only in
/// instance, render differently.
#[test]
fn environments_render_their_owner_and_instance() {
    let bind = || vec![node("Bind", vec![("formal", formal()), ("value", int())])];
    let instance = |site: &str| {
        node("Instance", vec![
            ("declaration", box_sym()),
            ("environment", empty_env()),
            ("creation", Doc::List(vec![sym(site, "instance", Some((5, 1)))])),
            ("surface", Doc::atom(false)),
            ("role_owner", Doc::opt(None)),
        ])
    };
    let bound = |owner: &str, instance: Doc| {
        let environment = layer(sym(owner, "instance", Some((5, 1))), instance, bind(), empty_env());
        node("Bound", vec![("symbol", box_sym()), ("environment", environment), ("category", Doc::atom("module"))]).render()
    };
    let left = bound("App.left", instance("App.left"));
    let right = bound("App.right", instance("App.left"));
    let other = bound("App.left", instance("App.right"));
    let expected = [
        r#"Bound(symbol=Sym(path="Box",kind=module,at=Pos(file="/p/main.garns",line=1,column=8)),environment=Context(owner=Sym(path="App.left",kind=instance,at=Pos(file="/p/main.garns",line=5,column=1)),instance=Instance(declaration=Sym(path="Box",kind=module,at=Pos(file="/p/main.garns",line=1,column=8)),environment=Context(owner=none,instance=none,bindings={},parent=none),creation=[Sym(path="App.left",kind=instance,at=Pos(file="/p/main.garns",line=5,column=1))],surface=false,role_owner=none),bindings={Bind(formal=Sym(path="Box.T",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=12)),value=Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type))},parent=Context(owner=none,instance=none,bindings={},parent=none)),category=module)"#,
        r#"Bound(symbol=Sym(path="Box",kind=module,at=Pos(file="/p/main.garns",line=1,column=8)),environment=Context(owner=Sym(path="App.right",kind=instance,at=Pos(file="/p/main.garns",line=5,column=1)),instance=Instance(declaration=Sym(path="Box",kind=module,at=Pos(file="/p/main.garns",line=1,column=8)),environment=Context(owner=none,instance=none,bindings={},parent=none),creation=[Sym(path="App.left",kind=instance,at=Pos(file="/p/main.garns",line=5,column=1))],surface=false,role_owner=none),bindings={Bind(formal=Sym(path="Box.T",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=12)),value=Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type))},parent=Context(owner=none,instance=none,bindings={},parent=none)),category=module)"#,
        r#"Bound(symbol=Sym(path="Box",kind=module,at=Pos(file="/p/main.garns",line=1,column=8)),environment=Context(owner=Sym(path="App.left",kind=instance,at=Pos(file="/p/main.garns",line=5,column=1)),instance=Instance(declaration=Sym(path="Box",kind=module,at=Pos(file="/p/main.garns",line=1,column=8)),environment=Context(owner=none,instance=none,bindings={},parent=none),creation=[Sym(path="App.right",kind=instance,at=Pos(file="/p/main.garns",line=5,column=1))],surface=false,role_owner=none),bindings={Bind(formal=Sym(path="Box.T",kind=parameter,at=Pos(file="/p/main.garns",line=1,column=12)),value=Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type))},parent=Context(owner=none,instance=none,bindings={},parent=none)),category=module)"#,
    ];
    assert_eq!([left.as_str(), right.as_str(), other.as_str()], expected);
    assert!(left != right && left != other && right != other, "owner and instance are part of the rendering");
}

#[test]
fn an_oversize_rendering_is_replaced() {
    let doc = Doc::Text("x".repeat(LIMIT));
    assert_eq!(doc.render(), "Oversize(limit=1048576)");
}
