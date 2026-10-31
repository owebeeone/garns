//! Production Phase 3 algorithms, independently of the Phase 1 prototype.
use garns_resolver::declarations::model::{Id, SymbolId};
use garns_resolver::intern::map;
use garns_resolver::templates::*;

fn symbol(i: usize) -> SymbolId {
    SymbolId::from_index(i)
}
fn store() -> Store {
    Store::new(4096).unwrap()
}
fn nominal(s: &mut Store, i: usize, category: Category) -> TermId {
    s.intern(Term::Nominal {
        symbol: symbol(i),
        category,
    })
}
fn variable(s: &mut Store, i: usize, category: Category) -> TermId {
    s.intern(Term::Variable {
        symbol: symbol(i),
        domain: Domain::only(category),
    })
}
fn pack_variable(s: &mut Store, i: usize) -> TermId {
    s.intern(Term::DependentPack(symbol(i)))
}
fn fixed(i: usize, category: Category, default: Option<TermId>) -> Formal {
    Formal {
        symbol: symbol(i),
        constraint_spelling: None,
        slot: Slot::Fixed {
            domain: Domain::only(category),
            default,
            constraint: None,
            family: None,
        },
    }
}
fn pack(i: usize) -> Formal {
    Formal {
        symbol: symbol(i),
        constraint_spelling: None,
        slot: Slot::Pack,
    }
}
fn signature(s: &mut Store, formals: Vec<Formal>) -> SignatureId {
    s.signature(Signature { formals })
}
fn sequence(s: &mut Store, fixed: Vec<TermId>, tail: Option<TermId>) -> TermId {
    let fixed = s.pack(fixed);
    s.intern(Term::Sequence { fixed, tail })
}
fn concrete(s: &mut Store, elements: Vec<TermId>) -> TermId {
    let p = s.pack(elements);
    s.intern(Term::Pack(p))
}
fn application(s: &mut Store, family: TermId, elements: Vec<TermId>) -> TermId {
    let arguments = s.pack(elements);
    s.intern(Term::Application {
        family,
        arguments,
        category: Category::Module,
    })
}
fn bind(s: &mut Store, sig: SignatureId, elements: Vec<TermId>) -> (PackId, EnvironmentId) {
    let elements = s.pack(elements);
    match s.bind(sig, ArgumentList::Concrete(elements)).unwrap() {
        Binding::Bound {
            arguments,
            environment,
        } => (arguments, environment),
        other => panic!("unexpected binding: {other:?}"),
    }
}
fn captured(s: &Store, env: EnvironmentId, i: usize) -> TermId {
    s.binding(env, symbol(i)).unwrap()
}

#[test]
fn fixed_defaults_use_prior_bindings_and_the_pack_keeps_one_slot() {
    let mut s = store();
    let integer = nominal(&mut s, 100, Category::Type);
    let boolean = nominal(&mut s, 101, Category::Type);
    let text = nominal(&mut s, 102, Category::Type);
    let first = variable(&mut s, 0, Category::Type);
    let sig = signature(
        &mut s,
        vec![
            fixed(0, Category::Type, Some(integer)),
            fixed(1, Category::Type, Some(first)),
            pack(2),
        ],
    );
    let (arguments, env) = bind(&mut s, sig, vec![]);
    assert_eq!(s.len(arguments), 3);
    assert_eq!(captured(&s, env, 0), integer);
    assert_eq!(captured(&s, env, 1), integer);
    let Term::Pack(empty) = *s.term(captured(&s, env, 2)) else {
        panic!()
    };
    assert_eq!(s.len(empty), 0);
    let (_, env) = bind(&mut s, sig, vec![boolean]);
    assert_eq!(captured(&s, env, 1), boolean);
    let (_, env) = bind(&mut s, sig, vec![boolean, integer, text, boolean]);
    let Term::Pack(tail) = *s.term(captured(&s, env, 2)) else {
        panic!()
    };
    assert_eq!(s.elements(tail).collect::<Vec<_>>(), vec![text, boolean]);
    let (_, repeated) = bind(&mut s, sig, vec![boolean, integer, text, boolean]);
    assert_eq!(env, repeated);
}

#[test]
fn unknown_expansions_remain_pending_but_obvious_excess_arity_is_hard() {
    let mut s = store();
    let integer = nominal(&mut s, 100, Category::Type);
    let unknown = pack_variable(&mut s, 9);
    let single = s.pack([integer]);
    let double = s.pack([integer, integer]);
    let sig = signature(&mut s, vec![fixed(0, Category::Type, None)]);
    let pending = ArgumentList::Pending(vec![Segment::Known(single), Segment::Pending(unknown)]);
    assert_eq!(
        s.bind(sig, pending.clone()).unwrap(),
        Binding::Pending(pending)
    );
    let excess = ArgumentList::Pending(vec![Segment::Pending(unknown), Segment::Known(double)]);
    assert_eq!(s.bind(sig, excess).unwrap_err().code, "E_ARITY");
    let sig = signature(&mut s, vec![fixed(0, Category::Type, None), pack(1)]);
    assert!(matches!(
        s.bind(sig, ArgumentList::Pending(vec![Segment::Pending(unknown)]))
            .unwrap(),
        Binding::Pending(_)
    ));
}

#[test]
fn captured_families_are_never_reformed_or_auto_applied() {
    let mut s = store();
    let default = nominal(&mut s, 100, Category::Type);
    let family_sig = signature(&mut s, vec![fixed(0, Category::Type, Some(default))]);
    let family = s.intern(Term::Family {
        symbol: symbol(101),
        environment: s.empty_environment(),
        signature: family_sig,
    });
    let module_sig = signature(&mut s, vec![fixed(1, Category::Module, None)]);
    let args = s.pack([family]);
    let failure = s
        .bind(module_sig, ArgumentList::Concrete(args))
        .unwrap_err();
    assert_eq!(failure.code, "E_ARGUMENT_KIND");
    assert!(failure.message.contains("F[]"));
    let empty = s.pack([]);
    let Binding::Bound { arguments, .. } =
        s.bind(family_sig, ArgumentList::Concrete(empty)).unwrap()
    else {
        panic!()
    };
    let applied = s.intern(Term::Application {
        family,
        arguments,
        category: Category::Module,
    });
    let (_, env) = bind(&mut s, module_sig, vec![applied]);
    assert_eq!(captured(&s, env, 1), applied);
    assert_ne!(family, applied);
}

#[test]
fn consumption_uses_one_admission_service_for_defaults_and_elements() {
    let mut s = store();
    let integer = nominal(&mut s, 100, Category::Type);
    let sig = signature(
        &mut s,
        vec![
            fixed(0, Category::Type, Some(integer)),
            fixed(1, Category::Type, Some(integer)),
            pack(2),
        ],
    );
    let mut admitted = Vec::new();
    let actuals = s.pack([integer]);
    s.bind_with(sig, ArgumentList::Concrete(actuals), |_, _, actual| {
        admitted.push(actual);
        Ok(())
    })
    .unwrap();
    assert_eq!(admitted, vec![integer, integer]);
    let value = nominal(&mut s, 101, Category::Value);
    let bad = s.pack([value]);
    assert_eq!(
        s.bind(sig, ArgumentList::Concrete(bad)).unwrap_err().code,
        "E_ARGUMENT_KIND"
    );
}

#[test]
fn family_matching_handles_pack_positions_defaults_and_reversed_nested_signatures() {
    let mut s = store();
    let integer = nominal(&mut s, 100, Category::Type);
    let scalar = signature(&mut s, vec![fixed(0, Category::Type, None)]);
    let extra_default = signature(
        &mut s,
        vec![
            fixed(1, Category::Type, None),
            fixed(2, Category::Type, Some(integer)),
        ],
    );
    let extra_required = signature(
        &mut s,
        vec![
            fixed(1, Category::Type, None),
            fixed(2, Category::Type, None),
        ],
    );
    let any = signature(&mut s, vec![pack(0)]);
    let prefix_pack = signature(&mut s, vec![fixed(0, Category::Type, None), pack(1)]);
    let two = signature(
        &mut s,
        vec![
            fixed(0, Category::Type, None),
            fixed(1, Category::Type, None),
        ],
    );
    assert!(s.satisfies(extra_default, scalar).is_ok());
    assert_eq!(
        s.satisfies(extra_required, scalar).unwrap_err().code,
        "E_FAMILY_SIGNATURE"
    );
    assert!(s.satisfies(any, two).is_ok());
    assert!(s.satisfies(any, prefix_pack).is_ok());
    assert!(s.satisfies(prefix_pack, any).is_err());
    assert!(s.satisfies(scalar, prefix_pack).is_err());
    let nested = |i, sig| Formal {
        symbol: symbol(i),
        constraint_spelling: None,
        slot: Slot::Fixed {
            domain: Domain::only(Category::Family),
            constraint: None,
            default: None,
            family: Some(sig),
        },
    };
    let accepts_scalar = signature(&mut s, vec![nested(4, scalar)]);
    let accepts_any = signature(&mut s, vec![nested(5, any)]);
    // The supplied outer family may demand less of its family argument, not more.
    assert!(s.satisfies(accepts_scalar, accepts_any).is_ok());
    assert!(s.satisfies(accepts_any, accepts_scalar).is_err());
}

#[test]
fn forwarding_zip_elementwise_and_indexing_preserve_element_identity() {
    let mut s = store();
    let integer = nominal(&mut s, 100, Category::Type);
    let text = nominal(&mut s, 101, Category::Type);
    let pair = nominal(&mut s, 102, Category::Family);
    let keys = s.pack([integer, text]);
    let values = s.pack([text, integer]);
    let k = pack_variable(&mut s, 0);
    let v = pack_variable(&mut s, 1);
    let key_term = s.intern(Term::Pack(keys));
    let value_term = s.intern(Term::Pack(values));
    let mut bindings = map();
    bindings.insert(symbol(0), key_term);
    bindings.insert(symbol(1), value_term);
    assert_eq!(s.expand(k, &bindings).unwrap(), Expansion::Concrete(keys));
    let pattern = application(&mut s, pair, vec![k, v]);
    let Expansion::Concrete(expanded) = s.expand(pattern, &bindings).unwrap() else {
        panic!()
    };
    let first = application(&mut s, pair, vec![integer, text]);
    let second = application(&mut s, pair, vec![text, integer]);
    assert_eq!(
        s.elements(expanded).collect::<Vec<_>>(),
        vec![first, second]
    );
    for i in 0..2 {
        assert_eq!(
            s.index_expansion(pattern, &bindings, PackIndex::Known(i))
                .unwrap(),
            s.pack_element(expanded, PackIndex::Known(i)).unwrap()
        );
    }
    assert_eq!(
        s.index_expansion(k, &bindings, PackIndex::Invalid)
            .unwrap_err()
            .code,
        "E_PACK_INDEX"
    );
    assert_eq!(
        s.index_expansion(k, &bindings, PackIndex::Known(2))
            .unwrap_err()
            .code,
        "E_PACK_INDEX"
    );
    assert_eq!(
        s.index_expansion(k, &bindings, PackIndex::Pending).unwrap(),
        None
    );
    assert_eq!(
        s.expand(integer, &bindings).unwrap_err().code,
        "E_EXPANSION_NOT_PACK"
    );
    let short = s.pack([integer]);
    let short = s.intern(Term::Pack(short));
    bindings.insert(symbol(1), short);
    assert_eq!(
        s.expand(pattern, &bindings).unwrap_err().code,
        "E_PACK_LENGTH_MISMATCH"
    );
    assert_eq!(
        s.index_expansion(pattern, &bindings, PackIndex::Known(0))
            .unwrap_err()
            .code,
        "E_PACK_LENGTH_MISMATCH"
    );
    bindings.insert(symbol(1), v);
    assert_eq!(s.expand(pattern, &bindings).unwrap(), Expansion::Pending);
}

#[test]
fn several_sequences_and_repeated_tails_deduce_without_leaked_captures() {
    let mut s = store();
    let integer = nominal(&mut s, 100, Category::Type);
    let text = nominal(&mut s, 101, Category::Type);
    let tuple = nominal(&mut s, 102, Category::Family);
    let a = pack_variable(&mut s, 0);
    let b = pack_variable(&mut s, 1);
    let sa = sequence(&mut s, vec![], Some(a));
    let sb = sequence(&mut s, vec![integer], Some(b));
    let left = application(&mut s, tuple, vec![sa]);
    let right = application(&mut s, tuple, vec![sb]);
    let pattern = concrete(&mut s, vec![left, right]);
    let aa = concrete(&mut s, vec![text]);
    let bb = concrete(&mut s, vec![integer, text]);
    let left = application(&mut s, tuple, vec![aa]);
    let right = application(&mut s, tuple, vec![bb]);
    let actual = concrete(&mut s, vec![left, right]);
    let captures = s.match_pattern(pattern, actual).unwrap().unwrap();
    assert_eq!(captures[&symbol(0)], aa);
    assert_eq!(captures[&symbol(1)], aa);
    let repeated = concrete(&mut s, vec![sa, sa]);
    let bad = concrete(&mut s, vec![aa, bb]);
    assert!(s.match_pattern(repeated, bad).unwrap().is_none());
    let good = concrete(&mut s, vec![bb, bb]);
    assert_eq!(
        s.match_pattern(repeated, good).unwrap().unwrap()[&symbol(0)],
        bb
    );
}

fn winner(s: &mut Store, patterns: &[TermId], actual: TermId) -> Option<u32> {
    let candidates: Vec<_> = patterns
        .iter()
        .enumerate()
        .map(|(i, &pattern)| Candidate {
            id: i as u32,
            pattern,
        })
        .collect();
    match s.select(&candidates, actual).unwrap() {
        Selection::Unique { candidate, .. } => Some(candidate),
        Selection::Ambiguous(_) | Selection::None => None,
    }
}

#[test]
fn d4_ordering_has_no_fixed_count_or_declaration_order_tiebreak() {
    let mut s = store();
    let integer = nominal(&mut s, 100, Category::Type);
    let text = nominal(&mut s, 101, Category::Type);
    let t = variable(&mut s, 0, Category::Type);
    let u = variable(&mut s, 1, Category::Type);
    let rest = pack_variable(&mut s, 2);
    let general = sequence(&mut s, vec![t], Some(rest));
    let two = sequence(&mut s, vec![t, u], None);
    let integer_first = sequence(&mut s, vec![integer], Some(rest));
    let empty = sequence(&mut s, vec![], None);
    let actual = concrete(&mut s, vec![integer, text]);
    assert_eq!(winner(&mut s, &[general, two], actual), Some(1));
    assert_eq!(winner(&mut s, &[two, general], actual), Some(0));
    assert_eq!(winner(&mut s, &[general, integer_first], actual), Some(1));
    assert_eq!(winner(&mut s, &[integer_first, two], actual), None);
    let no_args = concrete(&mut s, vec![]);
    assert_eq!(winner(&mut s, &[empty, general], no_args), Some(0));
}

#[test]
fn dependent_member_terms_unify_under_renaming_for_ordering() {
    let mut s = store();
    let x = variable(&mut s, 0, Category::Module);
    let y = variable(&mut s, 1, Category::Module);
    let v = variable(&mut s, 2, Category::Type);
    let integer = nominal(&mut s, 100, Category::Type);
    let xm = s.intern(Term::Member {
        receiver: x,
        name: "Item".into(),
    });
    let ym = s.intern(Term::Member {
        receiver: y,
        name: "Item".into(),
    });
    let general = concrete(&mut s, vec![x, xm, v]);
    let specific = concrete(&mut s, vec![y, ym, integer]);
    assert!(s.subsumes(general, specific).unwrap());
    assert!(!s.subsumes(specific, general).unwrap());
}

#[test]
fn duplicate_patterns_are_alpha_normalized_with_capture_equality_preserved() {
    let mut s = store();
    let x = variable(&mut s, 0, Category::Type);
    let y = variable(&mut s, 1, Category::Type);
    let a = variable(&mut s, 2, Category::Type);
    let b = variable(&mut s, 3, Category::Type);
    let p = concrete(&mut s, vec![x, y, x]);
    let q = concrete(&mut s, vec![a, b, a]);
    let r = concrete(&mut s, vec![a, b, b]);
    assert_eq!(s.pattern_key(p).unwrap(), s.pattern_key(q).unwrap());
    assert_ne!(s.pattern_key(p).unwrap(), s.pattern_key(r).unwrap());
    let mut registry = Registry::default();
    assert_eq!(
        registry
            .register(&mut s, Candidate { id: 12, pattern: p })
            .unwrap(),
        None
    );
    assert_eq!(
        registry
            .register(&mut s, Candidate { id: 14, pattern: q })
            .unwrap(),
        Some(12)
    );
    assert_eq!(
        registry
            .register(&mut s, Candidate { id: 16, pattern: r })
            .unwrap(),
        None
    );
    assert_eq!(registry.candidates().len(), 2);
}

#[test]
fn instance_identity_includes_creation_surface_and_role_owner() {
    let mut s = store();
    let key = InstanceKey {
        declaration: symbol(0),
        environment: s.empty_environment(),
        creation: s.root_creation(),
        surface: false,
        role_owner: None,
    };
    let a = s.instance(key);
    assert_eq!(a, s.instance(key));
    let creation = s.creation(s.root_creation(), symbol(1));
    assert_eq!(creation, s.creation(s.root_creation(), symbol(1)));
    let b = s.instance(InstanceKey { creation, ..key });
    let c = s.instance(InstanceKey {
        surface: true,
        ..key
    });
    let d = s.instance(InstanceKey {
        role_owner: Some(a),
        ..key
    });
    assert_ne!(a, b);
    assert_ne!(a, c);
    assert_ne!(a, d);
    assert_eq!(s.counters.instances, 4);
}

#[test]
fn resource_failure_is_an_error_rather_than_candidate_rejection() {
    let mut s = Store::new(2).unwrap();
    let t = variable(&mut s, 0, Category::Type);
    let integer = nominal(&mut s, 100, Category::Type);
    let family = nominal(&mut s, 101, Category::Family);
    let nested = application(&mut s, family, vec![integer]);
    let actual = application(&mut s, family, vec![nested]);
    let nested = application(&mut s, family, vec![t]);
    let pattern = application(&mut s, family, vec![nested]);
    assert_eq!(
        s.match_pattern(pattern, actual).unwrap_err().code,
        "E_ALIAS_LIMIT"
    );
}

#[test]
fn matching_a_shared_term_dag_does_not_expand_it_into_an_exponential_tree() {
    let mut s = store();
    let family = nominal(&mut s, 100, Category::Family);
    let mut pattern = variable(&mut s, 0, Category::Module);
    let mut actual = nominal(&mut s, 101, Category::Module);
    for _ in 0..100 {
        pattern = application(&mut s, family, vec![pattern, pattern]);
        actual = application(&mut s, family, vec![actual, actual]);
    }
    assert!(s.match_pattern(pattern, actual).unwrap().is_some());
    assert!(s.counters.pattern_steps < 500, "{:?}", s.counters);
}

#[test]
fn nested_argument_terms_scale_linearly_on_the_sized_thread() {
    fn work(n: usize) -> u64 {
        garns_resolver::stack::run(4096, || {
            let mut s = store();
            let family = nominal(&mut s, 100, Category::Family);
            let mut pattern = variable(&mut s, 0, Category::Module);
            let mut actual = nominal(&mut s, 101, Category::Module);
            for _ in 0..n {
                pattern = application(&mut s, family, vec![pattern]);
                actual = application(&mut s, family, vec![actual]);
            }
            assert!(s.match_pattern(pattern, actual).unwrap().is_some());
            s.counters.pattern_steps
        })
        .unwrap()
    }
    let a = work(256);
    let b = work(1024);
    assert!(b <= 4 * a);
}

#[test]
fn binding_expansion_registration_and_instances_have_linear_work_counts() {
    fn work(n: usize) -> (u64, u64, u64, u64) {
        let mut s = store();
        let ty = nominal(&mut s, 100_000, Category::Type);
        let formals = (0..n).map(|i| fixed(i, Category::Type, None)).collect();
        let sig = signature(&mut s, formals);
        bind(&mut s, sig, vec![ty; n]);
        let family = nominal(&mut s, 100_001, Category::Family);
        let v = pack_variable(&mut s, n + 1);
        let pattern = application(&mut s, family, vec![v]);
        let elements = s.pack((0..n).map(|_| ty));
        let elements = s.intern(Term::Pack(elements));
        let mut bindings = map();
        bindings.insert(symbol(n + 1), elements);
        s.expand(pattern, &bindings).unwrap();
        let mut registry = Registry::default();
        for i in 0..n {
            let item = nominal(&mut s, 200_000 + i, Category::Type);
            let pattern = sequence(&mut s, vec![item], None);
            registry
                .register(
                    &mut s,
                    Candidate {
                        id: i as u32,
                        pattern,
                    },
                )
                .unwrap();
            s.instance(InstanceKey {
                declaration: symbol(i),
                environment: s.empty_environment(),
                creation: s.root_creation(),
                surface: false,
                role_owner: None,
            });
        }
        (
            s.counters.bindings,
            s.counters.expansion_elements,
            s.counters.normalization_steps,
            s.counters.instances,
        )
    }
    let a = work(256);
    let b = work(1024);
    assert_eq!(b, (4 * a.0, 4 * a.1, 4 * a.2, 4 * a.3));
}

#[test]
fn peeling_shared_packs_and_indexing_do_not_scan_or_copy_their_prefixes() {
    let mut s = store();
    let elements: Vec<_> = (0..10_000)
        .map(|i| nominal(&mut s, i + 100, Category::Type))
        .collect();
    let mut actual = s.pack(elements);
    let h = variable(&mut s, 0, Category::Type);
    let rest = pack_variable(&mut s, 1);
    let pattern = sequence(&mut s, vec![h], Some(rest));
    for _ in 0..10_000 {
        let term = s.intern(Term::Pack(actual));
        let captures = s.match_pattern(pattern, term).unwrap().unwrap();
        let Term::Pack(tail) = *s.term(captures[&symbol(1)]) else {
            panic!()
        };
        actual = tail;
    }
    assert_eq!(s.len(actual), 0);
    assert_eq!(s.pack_comparisons(), 0);
    assert_eq!(s.counters.pattern_steps, 30_000);
}

#[test]
fn ordering_counts_the_documented_quadratic_matching_candidate_exception() {
    fn work(n: usize) -> u64 {
        let mut s = store();
        let integer = nominal(&mut s, 1000, Category::Type);
        let mut candidates = Vec::new();
        for i in 0..n {
            let t = variable(&mut s, i, Category::Type);
            let pattern = sequence(&mut s, vec![t], None);
            candidates.push(Candidate {
                id: i as u32,
                pattern,
            });
        }
        let actual = concrete(&mut s, vec![integer]);
        assert!(matches!(
            s.select(&candidates, actual).unwrap(),
            Selection::Ambiguous(_)
        ));
        s.counters.ordering_pairs
    }
    assert_eq!(work(16), 16 * 15 / 2);
    assert_eq!(work(64), 64 * 63 / 2);
}
