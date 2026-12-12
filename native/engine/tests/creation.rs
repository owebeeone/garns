use garns_decl::{cst::after_token, declarations::Core};
use garns_engine::{catalogue::Site, db::Db};
use garns_kernel::{FaultKind, InstanceId, Term, TermId};
use garns_syntax::Parser;

fn linked(source: &str, run: impl FnOnce(&Db<'_>)) {
    let parser = Parser::embedded().unwrap();
    let docs = vec![("/p/main.garns".into(), parser.parse(source).unwrap_or_else(|_| panic!("syntax")).0)];
    let mut core = Core::new(&parser, &docs).unwrap();
    core.link_all();
    run(&Db::new(core, 4096).unwrap());
}

fn site(db: &Db<'_>, name: &str) -> Site {
    let (_, file) = db.core.file_scopes().next().unwrap();
    let test = db.symbol(db.core.lookup("Test", file).unwrap()).members().unwrap();
    let alias = db.symbol(db.core.names(test).get(name).unwrap());
    let rhs = after_token(alias.origin.node().unwrap(), "=").unwrap();
    db.site(rhs, alias.members().unwrap())
}

fn query(db: &Db<'_>, name: &str) -> Result<TermId, FaultKind> {
    let site = site(db, name);
    let cold = db.resolve(site);
    let instances = db.store().instance_count();
    assert_eq!(db.resolve(site), cold);
    assert_eq!(db.store().instance_count(), instances);
    cold.map_err(|e| e.0)
}

fn component(db: &Db<'_>, name: &str) -> InstanceId {
    let term = query(db, name).unwrap();
    let Term::Component { instance, .. } = db.node(term) else { panic!("expected a component") };
    instance
}

#[test]
fn identical_bindings_retain_distinct_creation_paths_and_owners() {
    linked(
        "module Leaf[type T] {}
         module Box[type T] {public create Leaf[T] as child}
         create Box[Text] as east create Box[Text] as west
         module Test {alias A=east.child;alias B=west.child;alias C=east.child;alias D=east;alias E=west}",
        |db| {
            let a = component(db, "A");
            let b = component(db, "B");
            assert_ne!(a, b);
            assert_eq!(a, component(db, "C"));
            let east = component(db, "D");
            let west = component(db, "E");
            let store = db.store();
            let child = store.instance_key(a);
            let other = store.instance_key(b);
            assert_eq!(child.environment, other.environment);
            assert_ne!(child.creation, other.creation);
            assert_eq!(child.role_owner, Some(east));
            assert_eq!(other.role_owner, Some(west));
            assert_eq!(store.instance_count(), 4);
        },
    );
}

#[test]
fn speculative_reads_cannot_create_or_reuse_an_ordinary_instance() {
    for warm in [false, true] {
        linked(
            "module Provider {} create Provider as provider
             module Factory[component C=provider] {}
             module Test {alias ReadOnly=Factory[];alias A=ReadOnly;alias B=provider;alias C=Factory[]}",
            |db| {
                if warm {
                    component(db, "B");
                }
                assert_eq!(query(db, "A"), Err(FaultKind::SchedulerUnsupported));
                assert_eq!(db.store().instance_count(), usize::from(warm));
                query(db, "C").unwrap();
                component(db, "B");
                assert_eq!(db.store().instance_count(), 1);
                assert_eq!(query(db, "A"), Err(FaultKind::SchedulerUnsupported));
            },
        );
    }
}

#[test]
fn open_captures_and_owned_cycles_cannot_publish_instances() {
    linked(
        "module Outer[type T] {public module Inner {}}
         module Use[module M] {} create Use[Outer.Inner] as bad
         module Parent {public create Parent as nested} create Parent as root
         module Test {alias A=bad;alias B=root.nested;alias C=root}",
        |db| {
            assert_eq!(query(db, "A"), Err(FaultKind::SchedulerUnsupported));
            assert_eq!(db.store().instance_count(), 0);
            assert_eq!(query(db, "B"), Err(FaultKind::InstanceCycle));
            assert_eq!(db.store().instance_count(), 1);
            component(db, "C");
            assert_eq!(db.store().instance_count(), 1);
        },
    );
}

#[test]
fn rejected_world_dependency_leaves_the_parent_available() {
    linked(
        "world App {} module Box {public create App as child}
         create Box as box module Test {alias A=box.child;alias B=box}",
        |db| {
            assert_eq!(query(db, "A"), Err(FaultKind::WorldDependency));
            component(db, "B");
            assert_eq!(db.store().instance_count(), 1);
        },
    );
}

#[test]
fn read_only_member_failures_retain_each_written_access() {
    linked(
        "module Service {}
         module M {public create Service as child}
         module Test {
             alias First=M.child
             alias Second=M.child
             alias A=First
             alias B=Second
         }",
        |db| {
            for (name, line) in [("A", 4), ("B", 5)] {
                let (kind, at) = db.resolve(site(db, name)).unwrap_err();
                assert_eq!(kind, FaultKind::SchedulerUnsupported);
                assert_eq!(garns_decl::cst::position(db.loc(at).at).0, line);
            }
            assert_eq!(db.store().instance_count(), 0);
        },
    );
}

#[test]
fn dependent_actuals_defer_member_lookup_without_creating_a_child() {
    linked(
        "module Leaf[type T] {}
         module Box[type T] {public create Leaf[T] as child}
         module Forward[type U] {public alias Child=Box[U].child}
         module Test {alias A=Forward.Child;alias B=Box[Text].child}",
        |db| {
            let deferred = db.unalias(query(db, "A").unwrap());
            let Term::Member { receiver, .. } = db.node(deferred) else {
                panic!("expected a pending member")
            };
            let Term::PendingApplication { segments, .. } = db.node(receiver) else {
                panic!("expected an application awaiting substitution")
            };
            assert!(matches!(segments.as_slice(), [garns_kernel::Segment::Known(_)]));
            assert_eq!(db.store().instance_count(), 0);
            component(db, "B");
            assert_eq!(db.store().instance_count(), 1);
        },
    );
}

#[test]
fn deep_paths_share_ancestors_but_siblings_are_independent() {
    let mut source = String::new();
    for index in 0..64 {
        let target = (index + 1) % 64;
        source.push_str(&format!("module M{index} {{public create M{target} as child}}\n"));
    }
    let suffix = ".child".repeat(63);
    source.push_str(&format!(
        "create M0 as left create M0 as right
    module Test {{alias L=left{suffix}; alias R=right{suffix}; alias Cycle=left{suffix}.child}}"
    ));
    linked(&source, |db| {
        let left = component(db, "L");
        let right = component(db, "R");
        assert_ne!(left, right);
        assert_eq!(query(db, "Cycle"), Err(FaultKind::InstanceCycle));
        assert_eq!(component(db, "L"), left);
        assert_eq!(db.store().instance_count(), 128);
    });
}

#[test]
fn unselected_intrinsics_fail_at_the_create_or_written_access() {
    for (source, column) in [
        ("create list[Integer] as bad module Test {alias A=bad}", 1),
        ("module Test {alias A=list[Text].Missing}", 32),
    ] {
        linked(source, |db| {
            for _ in 0..2 {
                let (kind, at) = db.resolve(site(db, "A")).unwrap_err();
                assert_eq!(kind, FaultKind::SchedulerUnsupported);
                assert_eq!(garns_decl::cst::position(db.loc(at).at), (1, column));
                assert_eq!(db.store().instance_count(), 0);
            }
        });
    }
}

#[test]
fn intrinsic_values_and_declared_member_errors_remain_distinct() {
    linked(
        "module Box[type T] {}
         create Integer as bad
         module Test {alias A=list[Text];alias B=Box[Text].Missing;alias C=bad;alias D=A.Missing}",
        |db| {
            let list = query(db, "A").unwrap();
            assert_eq!(query(db, "B"), Err(FaultKind::Member));
            assert_eq!(query(db, "C"), Err(FaultKind::CreateDefinition));
            assert_eq!(query(db, "D"), Err(FaultKind::SchedulerUnsupported));
            assert_eq!(query(db, "A"), Ok(list));
            assert_eq!(db.store().instance_count(), 0);
        },
    );
}

#[test]
fn imported_instances_have_the_same_lineage_as_local_creations() {
    let source = "module Child {} module Parent { public create Child as child public alias A=child }
        create Parent as root module Test {alias B=root}";
    for warm in [false, true] {
        linked(source, |db| {
            let names = ["Parent", "root"].map(|name| {
                let (id, _) = db.core.symbols().find(|(_, s)| s.name == name).unwrap();
                (name.to_owned(), id)
            });
            let empty = "Context(owner=none,instance=none,bindings={},parent=none)";
            let parent = format!("Context(owner=Parent,instance=none,bindings={{}},parent={empty})");
            let instance = format!(
                "Instance(declaration=Parent,environment={parent},creation=[root],surface=false,role_owner=none)"
            );
            let owner = format!("Context(owner=Parent,instance={instance},bindings={{}},parent={parent})");
            if warm {
                component(db, "B");
            }
            let env = db.context_from(&owner, &names).unwrap();
            let (_, alias) = db.core.symbols().find(|(_, s)| s.name == "A").unwrap();
            let rhs = after_token(alias.origin.node().unwrap(), "=").unwrap();
            let read = db.site(rhs, alias.members().unwrap());
            let child = db.resolve_in(read, env).unwrap();
            let Term::Component { instance, .. } = db.node(db.unalias(child)) else {
                panic!("expected child")
            };
            let root = component(db, "B");
            assert_eq!(db.store().instance_key(instance).role_owner, Some(root));
            assert_eq!(db.store().instance_count(), 2);
        });
    }
}
