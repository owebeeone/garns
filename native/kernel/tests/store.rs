//! Store identity, lexical projection, resource and spelling controls.
use garns_decl::declarations::model::{Id, SymbolId};
use garns_kernel::*;

fn sym(index: usize) -> SymbolId {
    SymbolId::from_index(index)
}
fn nominal(s: &mut Store, index: usize) -> TermId {
    s.intern(Term::Nominal {
        symbol: sym(index),
        category: Category::Type,
    })
}

#[test]
fn comparison_roots_keep_authored_declarations_and_member_names_distinct() {
    let mut s = Store::new(64).unwrap();
    let a = nominal(&mut s, 0);
    let b = nominal(&mut s, 1);
    let alias = s.intern(Term::Alias {
        reference: b,
        target: a,
    });
    let direct = s.intern(Term::Declared {
        reference: b,
        target: a,
        transparent: true,
    });
    let opaque = s.intern(Term::Declared {
        reference: b,
        target: a,
        transparent: false,
    });
    assert_eq!(s.unalias(alias), a);
    assert_eq!(s.unalias(direct), direct);
    assert!(s.equivalent(alias, direct));
    assert!(s.equivalent(opaque, b));
    assert!(!s.equivalent(opaque, a));
    let key = s.name("Key");
    assert_eq!(s.name("Key"), key);
    assert_eq!(s.name_text(key), "Key");
    let other = s.name("Other");
    let x = s.intern(Term::Member {
        receiver: alias,
        name: key,
    });
    let y = s.intern(Term::Member {
        receiver: a,
        name: key,
    });
    let z = s.intern(Term::Member {
        receiver: a,
        name: other,
    });
    assert!(s.equivalent(x, y) && !s.equivalent(x, z));
    let px = s.pack([x, alias]);
    let py = s.pack([y, a]);
    assert_ne!(px, py);
    let left = s.intern(Term::Pack(px));
    let right = s.intern(Term::Pack(py));
    assert!(s.equivalent(left, right));
    assert_eq!(s.metrics().work.pack_elements, 4);
    assert!(s.metrics().semantic_packs.hashed_elements > 0);
}

#[test]
fn component_projection_preserves_owner_instance_and_nearest_binding() {
    let mut s = Store::new(64).unwrap();
    let a = nominal(&mut s, 0);
    let b = nominal(&mut s, 1);
    let outer = s.owned_environment(s.empty_environment(), sym(3), vec![(sym(1), a)]);
    let creation = s.creation(s.root_creation(), sym(4));
    let instance = s.instance(InstanceKey {
        declaration: sym(3),
        environment: outer,
        creation,
        surface: false,
        role_owner: None,
    });
    let component = s.component_environment(outer, sym(5), instance);
    let inner = s.extend_environment(component, vec![(sym(1), b)]);
    assert_eq!(s.environment_instance(inner), Some(instance));
    assert_eq!(s.binding(inner, sym(1)), Some(b));
    assert_eq!(s.binding(component, sym(1)), Some(a));
    assert_eq!(s.environment_owner(component), Some(sym(5)));
    assert_eq!(s.parent_environment(inner), Some(component));
    assert_eq!(
        s.creation_sites(s.instance_key(instance).creation)
            .collect::<Vec<_>>(),
        [sym(4)]
    );
    assert_eq!(s.instance_count(), 1);
}

fn pair(s: &mut Store, child: SignatureId) -> SignatureId {
    s.signature(Signature {
        formals: (0..2)
            .map(|index| Formal {
                symbol: sym(index),
                constraint_spelling: None,
                slot: Slot::Fixed {
                    domain: Domain::ANY,
                    constraint: None,
                    default: None,
                    family: Some(child),
                },
            })
            .collect(),
    })
}

#[test]
fn shared_nested_signatures_observe_depth_without_reexpanding_subtrees() {
    let mut s = Store::new(4097).unwrap();
    let mut id = s.signature(Signature { formals: vec![] });
    for _ in 0..4096 {
        id = pair(&mut s, id);
    }
    s.satisfies(id, id).unwrap();
    assert_eq!(s.metrics().work.frames, 8193);
    s.max_depth = 4096;
    assert_eq!(s.satisfies(id, id).unwrap_err().kind, FaultKind::Limit);
}

#[test]
fn identical_semantics_do_not_override_constraint_tokens() {
    let mut s = Store::new(64).unwrap();
    let a = nominal(&mut s, 0);
    let mut signature = |token: &str| {
        let spelling = s.constraint_spelling(vec![(2, token.into())]);
        s.signature(Signature {
            formals: vec![Formal {
                symbol: sym(1),
                constraint_spelling: Some(spelling),
                slot: Slot::Fixed {
                    domain: Domain::ANY,
                    constraint: Some(a),
                    default: None,
                    family: None,
                },
            }],
        })
    };
    let x = signature("T");
    let y = signature("Alias");
    assert_eq!(
        s.satisfies(x, y).unwrap_err().kind,
        FaultKind::FamilySignature
    );
    s.satisfies(x, x).unwrap();
}

#[test]
fn deep_surfaces_keep_constant_time_category_access() {
    let mut s = Store::new(64).unwrap();
    let mut id = nominal(&mut s, 0);
    for _ in 0..16384 {
        id = s.intern(Term::Surface(id));
    }
    assert_eq!(s.category(id), Some(Category::Type));
    assert!(matches!(
        Store::new(0),
        Err(Failure {
            kind: FaultKind::Usage,
            ..
        })
    ));
}
