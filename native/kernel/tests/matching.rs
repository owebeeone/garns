//! The five recorder checks from the original matcher and targeted
//! controls for its paths, registration and ranking interfaces.
use garns_kernel::declarations::model::{Id, SymbolId};
use garns_kernel::dependence::{Dep, Facets};
use garns_kernel::{
    Candidate, Captures, Category, Domain, Facet, FaultKind, Formal, InputPath, MatchReason,
    Registry, Selection, Signature, Slot, Store, Term, TermId,
};

#[test]
fn recorded_failure_keeps_only_the_decisive_input_property() {
    let mut store = Store::new(128).unwrap();
    let root_a = SymbolId::from_index(10);
    let root_b = SymbolId::from_index(11);
    let a = store.intern(Term::Variable {
        symbol: SymbolId::from_index(0),
        domain: Domain::only(Category::Type),
    });
    let b = store.intern(Term::Variable {
        symbol: SymbolId::from_index(1),
        domain: Domain::only(Category::Module),
    });
    let integer = store.intern(Term::Nominal {
        symbol: SymbolId::from_index(100),
        category: Category::Type,
    });
    let pattern_pack = store.pack([a, b]);
    let actual_pack = store.pack([integer, integer]);
    let pattern = store.intern(Term::Pack(pattern_pack));
    let actual = store.intern(Term::Pack(actual_pack));
    let before = store.db.metrics().matcher_steps;
    assert!(store.deduce(pattern, actual).unwrap().is_none());
    let ordinary_steps = store.db.metrics().matcher_steps - before;
    let before = store.db.metrics().matcher_steps;
    let (deduction, record) = store
        .deduce_recorded(pattern, actual, &[root_a, root_b])
        .unwrap();
    assert!(deduction.is_none());
    assert!(!record.matched);
    assert!(record.captures.is_empty());
    assert_eq!(record.reason, Some(MatchReason::Kind));
    assert_eq!(record.first_walk_causes.len(), 1);
    let (path, facet) = record.first_walk_causes[0];
    assert_eq!(facet, Facet::Kind);
    assert_eq!(store.db.input(path), InputPath::Root(11));
    assert_eq!(store.db.metrics().matcher_steps - before, ordinary_steps);
}

#[test]
fn recorded_repeated_capture_failure_retains_both_occurrence_sites() {
    let mut store = Store::new(128).unwrap();
    let roots = [SymbolId::from_index(10), SymbolId::from_index(11)];
    let variable = store.intern(Term::Variable {
        symbol: SymbolId::from_index(0),
        domain: Domain::ANY,
    });
    let integer = store.intern(Term::Nominal {
        symbol: SymbolId::from_index(100),
        category: Category::Type,
    });
    let text = store.intern(Term::Nominal {
        symbol: SymbolId::from_index(101),
        category: Category::Type,
    });
    let pattern_pack = store.pack([variable, variable]);
    let actual_pack = store.pack([integer, text]);
    let pattern = store.intern(Term::Pack(pattern_pack));
    let actual = store.intern(Term::Pack(actual_pack));
    let (deduction, record) = store.deduce_recorded(pattern, actual, &roots).unwrap();
    assert!(deduction.is_none());
    assert_eq!(record.reason, Some(MatchReason::RepeatedCapture));
    assert_eq!(record.first_walk_causes.len(), 2);
    for (index, &(path, facet)) in record.first_walk_causes.iter().enumerate() {
        assert_eq!(facet, Facet::Value);
        assert_eq!(store.db.input(path), InputPath::Root(10 + index as u32));
    }
}

#[test]
fn recorded_sequence_tail_is_shared_and_deferred_checks_keep_their_site() {
    let mut store = Store::new(128).unwrap();
    let root = SymbolId::from_index(10);
    let head_symbol = SymbolId::from_index(0);
    let tail_symbol = SymbolId::from_index(1);
    let head = store.intern(Term::Variable {
        symbol: head_symbol,
        domain: Domain::ANY,
    });
    let tail = store.intern(Term::DependentPack(tail_symbol));
    let integer = store.intern(Term::Nominal {
        symbol: SymbolId::from_index(100),
        category: Category::Type,
    });
    let fixed = store.pack([head]);
    let sequence = store.intern(Term::Sequence {
        fixed,
        tail: Some(tail),
    });
    let values = store.pack([integer, integer, integer]);
    let value_pack = store.intern(Term::Pack(values));
    let pattern_pack = store.pack([sequence]);
    let actual_pack = store.pack([value_pack]);
    let pattern = store.intern(Term::Pack(pattern_pack));
    let actual = store.intern(Term::Pack(actual_pack));
    let (deduction, record) = store.deduce_recorded(pattern, actual, &[root]).unwrap();
    let deduction = deduction.unwrap();
    let expected_tail = store.slice(values, 1, 3);
    assert!(
        matches!(store.term(deduction.captures[&tail_symbol]), Term::Pack(pack) if *pack == expected_tail)
    );
    let tail_path = record
        .captures
        .iter()
        .find(|(symbol, _)| *symbol == tail_symbol)
        .unwrap()
        .1;
    let parent = store.db.path(InputPath::Root(10));
    assert_eq!(store.db.input(tail_path), InputPath::Slice(parent, 1, 3));
    let name = store.name("Item");
    let member = store.intern(Term::Member {
        receiver: head,
        name,
    });
    let deferred_pack = store.pack([member]);
    let deferred = store.intern(Term::Pack(deferred_pack));
    let (deduction, record) = store.deduce_recorded(deferred, actual, &[root]).unwrap();
    assert_eq!(deduction.unwrap().checks, [(member, value_pack)]);
    assert!(record.replay);
    assert_eq!(record.first_walk_deferred.len(), 1);
    assert_eq!(record.first_walk_deferred[0], (member, value_pack, parent));
}

#[test]
fn recorded_shared_pairs_keep_one_semantic_walk_and_linear_record_growth() {
    fn measured(n: usize) -> (u64, usize, usize) {
        let mut store = Store::new(128).unwrap();
        let variable = store.intern(Term::Variable {
            symbol: SymbolId::from_index(0),
            domain: Domain::ANY,
        });
        let integer = store.intern(Term::Nominal {
            symbol: SymbolId::from_index(1),
            category: Category::Type,
        });
        let patterns = store.pack(vec![variable; n]);
        let actuals = store.pack(vec![integer; n]);
        let pattern = store.intern(Term::Pack(patterns));
        let actual = store.intern(Term::Pack(actuals));
        let roots = (0..n)
            .map(|i| SymbolId::from_index(100 + i))
            .collect::<Vec<_>>();
        let before = store.db.metrics().matcher_steps;
        let plain = store.deduce(pattern, actual).unwrap().unwrap();
        let plain_steps = store.db.metrics().matcher_steps - before;
        let before = store.db.metrics().matcher_steps;
        let (deduction, record) = store.deduce_recorded(pattern, actual, &roots).unwrap();
        assert_eq!(deduction.unwrap().captures, plain.captures);
        let steps = store.db.metrics().matcher_steps - before;
        assert_eq!(
            steps, plain_steps,
            "recording must not repeat semantic matching"
        );
        assert_eq!(record.captures.len(), 1);
        assert_eq!(store.db.path_count(), n);
        assert_eq!(record.first_walk_causes.len(), 2 * (n - 1));
        (steps, store.db.path_count(), record.first_walk_causes.len())
    }
    let small = measured(64);
    let large = measured(256);
    assert!(large.0 as f64 <= 4.5 * small.0 as f64);
    assert!(large.1 as f64 <= 4.5 * small.1 as f64);
    assert!(large.2 as f64 <= 4.5 * small.2 as f64);
}

#[test]
fn recorded_depth_limit_has_no_rejection_cause() {
    let mut store = Store::new(1).unwrap();
    let value = store.intern(Term::Nominal {
        symbol: SymbolId::from_index(0),
        category: Category::Type,
    });
    let elements = store.pack([value]);
    let packed = store.intern(Term::Pack(elements));
    let Err((failure, record)) = store.deduce_recorded(packed, packed, &[SymbolId::from_index(1)])
    else {
        panic!("depth limit must remain a hard failure");
    };
    assert_eq!(failure.kind, FaultKind::Limit);
    assert!(!record.matched);
    assert!(record.first_walk_causes.is_empty());
    assert!(record.captures.is_empty());
    assert_eq!(record.reason, None);
}

fn packed(store: &mut Store, terms: impl IntoIterator<Item = TermId>) -> TermId {
    let pack = store.pack(terms);
    store.intern(Term::Pack(pack))
}

fn nominal(store: &mut Store, symbol: usize, category: Category) -> TermId {
    store.intern(Term::Nominal {
        symbol: SymbolId::from_index(symbol),
        category,
    })
}

#[test]
fn recorded_application_projects_family_and_argument_independently() {
    // R19. Descend through a declared type, then through an application.
    // Supplying a variable payload with closed Kind keeps the decision closed.
    let mut store = Store::new(128).unwrap();
    let captured = SymbolId::from_index(1);
    let family = nominal(&mut store, 2, Category::Family);
    let variable = store.intern(Term::Variable {
        symbol: captured,
        domain: Domain::only(Category::Type),
    });
    let integer = nominal(&mut store, 3, Category::Type);
    let [pattern, supplied] = [variable, integer].map(|arg| {
        let arguments = store.pack([arg]);
        store.intern(Term::Application {
            family,
            arguments,
            category: Category::Type,
        })
    });
    let pattern = packed(&mut store, [pattern]);
    for transparent in [true, false] {
        let (reference, target) = if transparent {
            (integer, supplied)
        } else {
            (supplied, integer)
        };
        let declared = store.intern(Term::Declared {
            reference,
            target,
            transparent,
        });
        let actual = packed(&mut store, [declared]);
        let (deduction, record) = store
            .deduce_recorded(pattern, actual, &[SymbolId::from_index(10)])
            .unwrap();
        assert_eq!(deduction.unwrap().captures[&captured], integer);
        let db = &mut store.db;
        let root = db.path(InputPath::Root(10));
        let inner = db.path(if transparent {
            InputPath::Target(root)
        } else {
            InputPath::Reference(root)
        });
        let head = db.path(InputPath::Family(inner));
        let arg = db.path(InputPath::Argument(inner, 0));
        assert_eq!(record.captures, [(captured, arg)]);
        assert_eq!(
            record.first_walk_causes,
            [(head, Facet::Value), (arg, Facet::Kind)]
        );
        let mut choice = Dep::default();
        for (path, facet) in record.first_walk_causes {
            let fact = db.atom(path, facet);
            choice = db.union(choice, fact);
        }
        let caller = db.path(InputPath::Root(99));
        let mut child = Facets::default();
        child[Facet::Value] = db.atom(caller, Facet::Value);
        let written = db.site([(head, Facets::default()), (arg, child)]);
        assert_eq!(db.project(written, &choice), Dep::default());
        child[Facet::Kind] = db.atom(caller, Facet::Kind);
        let forwarded = db.site([(head, Facets::default()), (arg, child)]);
        assert_eq!(db.project(forwarded, &choice), child[Facet::Kind]);
    }
}

#[test]
fn signature_mismatch_rejects_but_malformed_signatures_stay_hard() {
    let mut store = Store::new(128).unwrap();
    let root = SymbolId::from_index(9);
    let path = store.db.path(InputPath::Root(9));
    let pack = Formal {
        symbol: SymbolId::from_index(2),
        slot: Slot::Pack,
        constraint_spelling: None,
    };
    let required = store.signature(Signature {
        formals: vec![pack.clone()],
    });
    let fixed = store.signature(Signature { formals: vec![] });
    let malformed = store.signature(Signature {
        formals: vec![pack.clone(), pack],
    });
    let candidate = store.intern(Term::FamilyVariable {
        symbol: SymbolId::from_index(1),
        signature: required,
    });
    let pattern = packed(&mut store, [candidate]);
    let [good, short, invalid] = [required, fixed, malformed].map(|signature| {
        let term = store.intern(Term::Family {
            symbol: SymbolId::from_index(3),
            signature,
            environment: store.empty_environment(),
        });
        packed(&mut store, [term])
    });
    let (deduction, record) = store.deduce_recorded(pattern, good, &[root]).unwrap();
    assert!(deduction.is_some());
    assert_eq!(
        record.first_walk_causes,
        [(path, Facet::Kind), (path, Facet::Type)]
    );
    let (deduction, record) = store.deduce_recorded(pattern, short, &[root]).unwrap();
    assert!(deduction.is_none());
    assert_eq!(record.reason, Some(MatchReason::FamilySignature));
    assert_eq!(record.first_walk_causes, [(path, Facet::Type)]);
    let (failure, record) = store
        .deduce_recorded(pattern, invalid, &[root])
        .unwrap_err();
    assert_eq!(failure.kind, FaultKind::Duplicate);
    assert_eq!(record.reason, None);
    assert!(record.captures.is_empty() && record.first_walk_causes.is_empty());
}

#[test]
fn rank_preserves_supplied_captures_and_counts_each_pair_once() {
    let mut store = Store::new(128).unwrap();
    let ty = Domain::only(Category::Type);
    let [general, first, second] = [(0, Domain::ANY), (1, ty), (2, ty)].map(|(id, domain)| {
        let pattern = store.intern(Term::Variable {
            symbol: SymbolId::from_index(id as usize),
            domain,
        });
        Candidate { id, pattern }
    });
    let mut frame = Captures::default();
    frame.insert(
        SymbolId::from_index(1),
        nominal(&mut store, 5, Category::Type),
    );
    for order in [[general, first], [first, general]] {
        let matched = order
            .into_iter()
            .map(|candidate| {
                let captures = if candidate.id == first.id {
                    frame.clone()
                } else {
                    Captures::default()
                };
                (candidate, captures)
            })
            .collect();
        let Selection::Unique {
            candidate,
            captures,
        } = store.rank(matched).unwrap()
        else {
            panic!("a type pattern strictly dominates an unrestricted variable")
        };
        assert_eq!(candidate, first.id);
        assert_eq!(captures, frame);
    }
    let matched = [second, general, first].map(|c| (c, Captures::default()));
    let Selection::Ambiguous(ids) = store.rank(matched.into()).unwrap() else {
        panic!("equally specific candidates stay ambiguous")
    };
    assert_eq!(ids, [second.id, first.id]);
    assert_eq!(store.db.metrics().ordering_pairs, 5);
}

#[test]
fn normalized_member_keys_preserve_guard_spelling_and_original_id() {
    let mut store = Store::new(128).unwrap();
    let [first, renamed, other] =
        [(10, "Item"), (11, "Item"), (12, "Other")].map(|(id, spelling)| {
            let receiver = store.intern(Term::Variable {
                symbol: SymbolId::from_index(id as usize),
                domain: Domain::only(Category::Module),
            });
            let name = store.name(spelling);
            let pattern = store.intern(Term::Member { receiver, name });
            Candidate { id, pattern }
        });
    let mut registry = Registry::default();
    let guard = vec![(0, "allowed".to_owned())];
    let (key, variables) = store.pattern_key_with_variables(first.pattern).unwrap();
    assert_eq!(variables[&SymbolId::from_index(10)], 0);
    assert_eq!(
        registry.register_normalized(first, key, guard.clone()),
        None
    );
    assert_eq!(
        registry
            .register_guarded(&mut store, renamed, guard.clone())
            .unwrap(),
        Some(10)
    );
    assert_eq!(
        registry.register_guarded(&mut store, other, guard).unwrap(),
        None
    );
    let distinct = vec![(0, "other".to_owned())];
    assert_eq!(
        registry
            .register_guarded(&mut store, renamed, distinct)
            .unwrap(),
        None
    );
    let registered: Vec<_> = registry
        .candidates()
        .iter()
        .map(|candidate| candidate.id)
        .collect();
    assert_eq!(registered, [10, 12, 11]);
}

fn alias(store: &mut Store, symbol: usize, category: Category, target: TermId) -> TermId {
    let reference = nominal(store, symbol, category);
    store.intern(Term::Alias { reference, target })
}

#[test]
fn d9_repeated_typed_capture_keeps_each_kind_and_both_values() {
    // D9-16 & D9-18. Selected[A, A, Ignore] reads both type domains,
    // the equality of the first two terms and the module domain of Ignore.
    let store = &mut Store::new(128).unwrap();
    let [a, ignore] = [0, 1].map(SymbolId::from_index);
    let [ty, module] = [(a, Category::Type), (ignore, Category::Module)].map(|(symbol, kind)| {
        store.intern(Term::Variable {
            symbol,
            domain: Domain::only(kind),
        })
    });
    let pattern = packed(store, [ty, ty, module]);
    let integer = nominal(store, 2, Category::Type);
    let named = alias(store, 3, Category::Type, integer);
    let outer = nominal(store, 4, Category::Module);
    let roots = [10, 11, 12].map(SymbolId::from_index);
    let [x, y, m] = [10, 11, 12].map(|id| store.db.path(InputPath::Root(id)));
    for (first, second) in [
        (integer, integer),
        (integer, named),
        (named, integer),
        (named, named),
    ] {
        let actual = packed(store, [first, second, outer]);
        let (deduction, record) = store.deduce_recorded(pattern, actual, &roots).unwrap();
        let captures = deduction.unwrap().captures;
        assert_eq!(captures[&a], first);
        assert_eq!(captures[&ignore], outer);
        assert_eq!(record.captures, [(a, x), (ignore, m)]);
        assert_eq!(
            record.first_walk_causes,
            [
                (x, Facet::Kind),
                (y, Facet::Kind),
                (x, Facet::Value),
                (y, Facet::Value),
                (m, Facet::Kind),
            ]
        );
    }
    let text = nominal(store, 5, Category::Type);
    let mismatch = packed(store, [named, text, outer]);
    let (deduction, record) = store.deduce_recorded(pattern, mismatch, &roots).unwrap();
    assert!(deduction.is_none());
    assert!(record.captures.is_empty());
    assert_eq!(record.reason, Some(MatchReason::RepeatedCapture));
    assert_eq!(
        record.first_walk_causes,
        [(x, Facet::Value), (y, Facet::Value)]
    );
}

#[test]
fn family_in_a_pack_reads_the_target_signature_and_captures_the_supplied_term() {
    let store = &mut Store::new(128).unwrap();
    let symbol = SymbolId::from_index(1);
    let required = store.signature(Signature {
        formals: vec![Formal {
            symbol: SymbolId::from_index(2),
            slot: Slot::Pack,
            constraint_spelling: None,
        }],
    });
    let variable = store.intern(Term::FamilyVariable {
        symbol,
        signature: required,
    });
    let fixed = store.pack([variable]);
    let sequence = store.intern(Term::Sequence { fixed, tail: None });
    let pattern = packed(store, [sequence]);
    let root = SymbolId::from_index(10);
    let parent = store.db.path(InputPath::Root(10));
    let site = store.db.path(InputPath::Element(parent, 0));
    let empty = store.signature(Signature { formals: vec![] });
    let [family, wrong] = [required, empty].map(|signature| {
        store.intern(Term::Family {
            symbol: SymbolId::from_index(3),
            environment: store.empty_environment(),
            signature,
        })
    });
    let named = alias(store, 4, Category::Family, family);
    let nested = alias(store, 5, Category::Family, named);
    for supplied in [family, named, nested] {
        assert!(store.equivalent(family, supplied));
        assert_eq!(
            store.pattern_key(family).unwrap(),
            store.pattern_key(supplied).unwrap()
        );
        assert!(store.subsumes(variable, supplied).unwrap());
        assert_eq!(
            store.match_pattern(variable, supplied).unwrap().unwrap()[&symbol],
            supplied
        );
        let elements = packed(store, [supplied]);
        let actual = packed(store, [elements]);
        let (deduction, record) = store.deduce_recorded(pattern, actual, &[root]).unwrap();
        assert_eq!(deduction.unwrap().captures[&symbol], supplied);
        assert_eq!(record.captures, [(symbol, site)]);
        assert_eq!(
            record.first_walk_causes,
            [
                (parent, Facet::Shape),
                (site, Facet::Kind),
                (site, Facet::Type),
            ]
        );
    }
    let bad_signature = alias(store, 6, Category::Family, wrong);
    let integer = nominal(store, 7, Category::Type);
    let bad_kind = alias(store, 8, Category::Type, integer);
    for (value, reason, facet) in [
        (bad_signature, MatchReason::FamilySignature, Facet::Type),
        (bad_kind, MatchReason::Kind, Facet::Kind),
    ] {
        let elements = packed(store, [value]);
        let actual = packed(store, [elements]);
        let (deduction, record) = store.deduce_recorded(pattern, actual, &[root]).unwrap();
        assert!(deduction.is_none());
        assert!(record.captures.is_empty());
        assert_eq!(record.reason, Some(reason));
        assert_eq!(record.first_walk_causes, [(site, facet)]);
    }
}

#[test]
fn repeated_family_aliases_share_the_signature_check_and_keep_all_sites() {
    for n in [64, 256] {
        let store = &mut Store::new(128).unwrap();
        let symbol = SymbolId::from_index(0);
        let signature = store.signature(Signature { formals: vec![] });
        let variable = store.intern(Term::FamilyVariable { symbol, signature });
        let family = store.intern(Term::Family {
            symbol: SymbolId::from_index(1),
            environment: store.empty_environment(),
            signature,
        });
        let roots: Vec<_> = (0..n).map(|i| SymbolId::from_index(i + 1000)).collect();
        let values: Vec<_> = (0..n)
            .map(|i| alias(store, i + 10, Category::Family, family))
            .collect();
        let pattern = packed(store, vec![variable; n]);
        let actual = packed(store, values.iter().copied());
        let before = store.db.metrics();
        let (deduction, record) = store.deduce_recorded(pattern, actual, &roots).unwrap();
        let work = store.db.metrics();
        assert_eq!(work.matcher_steps - before.matcher_steps, n as u64 + 1);
        // One frame per pair plus one shared signature check.
        assert_eq!(work.frames - before.frames, n as u64 + 2);
        assert_eq!(deduction.unwrap().captures[&symbol], values[0]);
        let first = store.db.path(InputPath::Root(1000));
        assert_eq!(record.captures, [(symbol, first)]);
        let mut causes = vec![];
        for i in 0..n {
            let site = store.db.path(InputPath::Root(1000 + i as u32));
            causes.extend([(site, Facet::Kind), (site, Facet::Type)]);
            if i != 0 {
                causes.extend([(first, Facet::Value), (site, Facet::Value)]);
            }
        }
        assert_eq!(record.first_walk_causes, causes);
        assert_eq!(store.db.path_count(), n);
    }
}

#[test]
fn ordering_recognizes_variable_domains_and_members_through_aliases() {
    let store = &mut Store::new(128).unwrap();
    let symbol = SymbolId::from_index(1);
    let general = store.intern(Term::Variable {
        symbol,
        domain: Domain::ANY,
    });
    let typed = store.intern(Term::Variable {
        symbol: SymbolId::from_index(2),
        domain: Domain::only(Category::Type),
    });
    let named = alias(store, 3, Category::Type, typed);
    let integer = nominal(store, 4, Category::Type);
    for pattern in [typed, named] {
        assert!(store.subsumes(general, pattern).unwrap());
        assert!(!store.subsumes(pattern, general).unwrap());
        assert_eq!(
            store.match_pattern(general, pattern).unwrap().unwrap()[&symbol],
            pattern
        );
        let candidates = [
            Candidate {
                id: 1,
                pattern: general,
            },
            Candidate { id: 2, pattern },
        ];
        assert!(matches!(
            store.select(&candidates, integer).unwrap(),
            Selection::Unique { candidate: 2, .. }
        ));
    }
    let name = store.name("Item");
    let member = store.intern(Term::Member {
        receiver: general,
        name,
    });
    let named = alias(store, 5, Category::Type, member);
    for supplied in [member, named] {
        assert!(store.subsumes(general, supplied).unwrap());
        assert!(store.match_pattern(general, supplied).unwrap().is_none());
    }
}

fn holder(store: &mut Store, family: TermId, item: TermId) -> TermId {
    let arguments = store.pack([item]);
    store.intern(Term::Application {
        family,
        arguments,
        category: Category::Module,
    })
}

#[test]
fn shared_constructor_keeps_the_second_argument_kind_and_value() {
    let s = &mut Store::new(128).unwrap();
    let family = nominal(s, 1, Category::Family);
    let integer = nominal(s, 2, Category::Type);
    let alias_int = alias(s, 3, Category::Type, integer);
    let ty = s.intern(Term::Variable {
        symbol: SymbolId::from_index(4),
        domain: Domain::only(Category::Type),
    });
    let alias_ty = alias(s, 5, Category::Type, ty);
    let [plain, named] = [integer, alias_int].map(|t| holder(s, family, t));
    let roots = [10, 11].map(SymbolId::from_index);
    for v in [ty, alias_ty] {
        let repeated = packed(s, [v, v]);
        let pair = packed(s, [integer, integer]);
        let (_, direct) = s.deduce_recorded(repeated, pair, &roots).unwrap();
        assert!(direct.matched);
        assert_eq!(direct.inputs().count(), 2);
        for position in direct.inputs() {
            assert_eq!(position.facets(), [Facet::Kind, Facet::Value]);
        }
        let part = holder(s, family, v);
        let pattern = packed(s, [part, part]);
        for second in [plain, named] {
            let actual = packed(s, [plain, second]);
            let (_, record) = s.deduce_recorded(pattern, actual, &roots).unwrap();
            assert!(record.matched);
            let db = &mut s.db;
            let outer = db.path(InputPath::Root(20));
            let elem = db.path(InputPath::Element(outer, 0));
            let mut use_ = Facets::default();
            use_[Facet::Kind] = db.atom(elem, Facet::Kind);
            use_[Facet::Value] = db.atom(elem, Facet::Value);
            let mut facts = Dep::default();
            let mut bindings = Vec::new();
            assert_eq!(record.inputs().count(), 2);
            for (i, root) in record.inputs().enumerate() {
                assert!(root.facets().is_empty());
                assert_eq!(root.path, db.path(InputPath::Root(10 + i as u32)));
                let head = root.child(db, 0).unwrap();
                let arg = root.child(db, 1).unwrap();
                assert_eq!(db.input(head.path), InputPath::Family(root.path));
                assert_eq!(db.input(arg.path), InputPath::Argument(root.path, 0));
                assert_eq!(head.facets(), [Facet::Value]);
                assert_eq!(arg.facets(), [Facet::Kind, Facet::Value]);
                for child in [head, arg] {
                    for &facet in child.facets() {
                        let atom = db.atom(child.path, facet);
                        facts = db.union(facts, atom);
                    }
                }
                bindings.push((head.path, Facets::default()));
                bindings.push((arg.path, if i == 0 { Facets::default() } else { use_ }));
            }
            let site = db.site(bindings);
            let expected = db.union(use_[Facet::Kind], use_[Facet::Value]);
            assert_eq!(db.project(site, &facts), expected);
        }
    }
}

#[test]
fn replay_visits_each_position_but_uses_a_single_semantic_check() {
    let s = &mut Store::new(128).unwrap();
    let family = nominal(s, 1, Category::Family);
    let integer = nominal(s, 2, Category::Type);
    let held = holder(s, family, integer);
    let actual = packed(s, [integer, integer, held, held]);
    let name = s.name("Item");
    let member = s.intern(Term::Member {
        receiver: family,
        name,
    });
    let pending = s.intern(Term::PendingValue {
        syntax: 7,
        environment: s.empty_environment(),
    });
    let roots = [10, 11, 12, 13].map(SymbolId::from_index);
    for check in [member, pending] {
        let nested = holder(s, family, check);
        let pattern = packed(s, [check, check, nested, nested]);
        let (deduction, record) = s.deduce_recorded(pattern, actual, &roots).unwrap();
        assert_eq!(deduction.unwrap().checks, [(check, integer)]);
        assert_eq!(record.inputs().count(), 4);
        for (i, root) in record.inputs().enumerate() {
            let expected = s.db.path(InputPath::Root(10 + i as u32));
            let (item, path) = if i < 2 {
                (root, expected)
            } else {
                (
                    root.child(&mut s.db, 1).unwrap(),
                    s.db.path(InputPath::Argument(expected, 0)),
                )
            };
            assert_eq!(item.path, path);
            assert_eq!(item.deferred(), Some((check, integer)));
            assert!(item.facets().is_empty());
        }
        let wrong = packed(s, [integer, integer, held, integer]);
        let (deduction, record) = s.deduce_recorded(pattern, wrong, &roots).unwrap();
        assert!(deduction.is_none() && !record.replay);
        let mut inputs = record.inputs();
        let only = inputs.next().unwrap();
        assert_eq!(only.path, s.db.path(InputPath::Root(13)));
        assert_eq!(only.facets(), [Facet::Kind]);
        assert!(only.deferred().is_none() && inputs.next().is_none());
    }
}

#[test]
fn one_path_through_a_shared_binary_dag_takes_linear_space() {
    let s = &mut Store::new(128).unwrap();
    let variable = s.intern(Term::Variable {
        symbol: SymbolId::from_index(0),
        domain: Domain::only(Category::Type),
    });
    let integer = nominal(s, 1, Category::Type);
    let [pattern, actual] = [variable, integer].map(|mut term| {
        for _ in 0..64 {
            term = packed(s, [term, term]);
        }
        packed(s, [term])
    });
    let (_, record) = s
        .deduce_recorded(pattern, actual, &[SymbolId::from_index(10)])
        .unwrap();
    assert!(record.matched);
    assert_eq!(s.db.metrics().matcher_steps, 130);
    assert_eq!(s.db.path_count(), 129);
    let mut cursor = record.inputs().next().unwrap();
    for _ in 0..64 {
        assert_eq!(cursor.child_count(), 2);
        assert_eq!(cursor.facets(), [Facet::Shape]);
        let parent = cursor.path;
        cursor = cursor.child(&mut s.db, 1).unwrap();
        assert_eq!(s.db.input(cursor.path), InputPath::Element(parent, 1));
    }
    assert_eq!(cursor.facets(), [Facet::Kind, Facet::Value]);
    assert_eq!(cursor.child_count(), 0);
    assert_eq!(s.db.path_count(), 192);
    assert_eq!(s.db.metrics().matcher_steps, 130);
}
