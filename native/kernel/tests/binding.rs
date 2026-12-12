//! Exercise the same resumable schedule used for source and structural inputs.
use BindInput::{Captured, Pending, Written};
use garns_kernel::declarations::model::{Id, SymbolId};
use garns_kernel::*;

fn symbol(i: usize) -> SymbolId {
    SymbolId::from_index(i)
}

fn nominal(s: &mut Store, i: usize) -> TermId {
    s.intern(Term::Nominal {
        symbol: symbol(i + 100),
        category: Category::Type,
    })
}

fn fixed(default: Option<TermId>) -> Slot {
    Slot::Fixed {
        domain: Domain::only(Category::Type),
        default,
        constraint: None,
        family: None,
    }
}

fn signature(s: &mut Store, slots: impl IntoIterator<Item = Slot>) -> SignatureId {
    let formals = slots
        .into_iter()
        .enumerate()
        .map(|(i, slot)| Formal {
            symbol: symbol(i),
            slot,
            constraint_spelling: None,
        })
        .collect();
    s.signature(Signature { formals })
}

fn accept(s: &mut Store, p: &mut BindProgress, sig: SignatureId) {
    let Some(BindRequest::Admit { formal, actual, .. }) = p.next(s) else {
        panic!("expected admission")
    };
    let slot = s.signature_of(sig).formals[formal].slot.clone();
    s.admit(&slot, actual).unwrap();
    p.accept(s).unwrap();
}

fn bound(s: &mut Store, mut p: BindProgress) -> (PackId, EnvironmentId) {
    assert_eq!(p.next(s), None);
    let Binding::Bound {
        arguments,
        environment,
    } = p.finish(s).unwrap()
    else {
        panic!("expected a concrete binding")
    };
    (arguments, environment)
}

#[test]
fn mixed_segments_follow_flat_source_order_across_every_slot_boundary() {
    // W1. Compare all four-segment shapes (written, empty, singleton, pair)
    // with a flat list, varying where the fixed prefix ends.
    let mut s = Store::new(64).unwrap();
    let values: Vec<_> = (0..8).map(|i| nominal(&mut s, i)).collect();
    let fallback = nominal(&mut s, 9);
    for fixed_count in 0..=4 {
        let slots = std::iter::repeat_n(fixed(Some(fallback)), fixed_count).chain([Slot::Pack]);
        let sig = signature(&mut s, slots);
        for shape in 0..256 {
            let mut inputs = Vec::new();
            let mut flat = Vec::new();
            for segment in 0..4 {
                let start = segment * 2;
                let digit = (shape >> start) & 3;
                if digit == 0 {
                    inputs.push(Written);
                    flat.push((values[start], BindOrigin::Written(segment)));
                } else {
                    let chunk = &values[start..start + digit - 1];
                    inputs.push(Captured(s.pack(chunk.iter().copied())));
                    for (offset, &term) in chunk.iter().enumerate() {
                        flat.push((term, BindOrigin::Captured { segment, offset }));
                    }
                }
            }
            let before = s.db.metrics().bindings;
            let mut p = BindProgress::new(&s, sig, inputs).unwrap();
            let mut admitted = Vec::new();
            let mut written = Vec::new();
            while let Some(request) = p.next(&mut s) {
                assert_eq!(p.next(&mut s), Some(request));
                match request {
                    BindRequest::Written { segment, formal } => {
                        assert_eq!(formal, Some(admitted.len()));
                        written.push(segment);
                        p.supply(&mut s, values[2 * segment]).unwrap();
                    }
                    BindRequest::Default { formal, value } => {
                        assert_eq!(formal, admitted.len());
                        assert_eq!(value, fallback);
                        p.supply(&mut s, value).unwrap();
                    }
                    BindRequest::Admit {
                        formal,
                        actual,
                        origin,
                        ..
                    } => {
                        assert_eq!(formal, admitted.len());
                        admitted.push((actual, origin));
                        accept(&mut s, &mut p, sig);
                    }
                }
            }
            let expected_written: Vec<_> = flat
                .iter()
                .filter_map(|(_, origin)| match origin {
                    BindOrigin::Written(i) => Some(*i),
                    _ => None,
                })
                .collect();
            assert_eq!(written, expected_written);
            let (arguments, env) = bound(&mut s, p);
            assert_eq!(s.len(arguments), fixed_count + 1);
            assert_eq!(s.db.metrics().bindings - before, fixed_count as u64 + 1);
            flat.resize(flat.len().max(fixed_count), (fallback, BindOrigin::Default));
            assert_eq!(admitted, &flat[..fixed_count]);
            for (index, &(term, _)) in admitted.iter().enumerate() {
                assert_eq!(s.element(arguments, index), Some(term));
                assert_eq!(s.binding(env, symbol(index)), Some(term));
            }
            let rest = s.binding(env, symbol(fixed_count)).unwrap();
            assert_eq!(s.element(arguments, fixed_count), Some(rest));
            let Term::Pack(pack) = *s.term(rest) else {
                panic!("expected a pack")
            };
            assert!(
                s.elements(pack)
                    .eq(flat[fixed_count..].iter().map(|pair| pair.0))
            );
        }
    }
}

#[test]
fn aliases_use_the_same_admission_pair_for_every_origin() {
    // W2. Both terms in a compatibility key are canonical before dispatch.
    let mut s = Store::new(32).unwrap();
    let ty = nominal(&mut s, 0);
    let reference = nominal(&mut s, 1);
    let expected = s.intern(Term::Alias {
        reference,
        target: ty,
    });
    let actual = s.intern(Term::Constant {
        value: ConstantId(7),
        ty,
    });
    let alias = s.intern(Term::Alias {
        reference,
        target: actual,
    });
    let slot = Slot::Fixed {
        domain: Domain::only(Category::Value),
        constraint: Some(expected),
        family: None,
        default: Some(alias),
    };
    let sig = signature(&mut s, [slot.clone(), slot.clone(), slot]);
    let one = s.pack([alias]);
    let mut p = BindProgress::new(&s, sig, vec![Written, Captured(one)]).unwrap();
    let origins = [
        BindOrigin::Written(0),
        BindOrigin::Captured {
            segment: 1,
            offset: 0,
        },
        BindOrigin::Default,
    ];
    for (formal, origin) in origins.into_iter().enumerate() {
        assert_eq!(p.bound().len(), formal);
        match origin {
            BindOrigin::Written(_) => {
                assert_eq!(
                    p.next(&mut s),
                    Some(BindRequest::Written {
                        segment: 0,
                        formal: Some(0)
                    })
                );
                p.supply(&mut s, alias).unwrap();
            }
            BindOrigin::Default => {
                assert_eq!(
                    p.next(&mut s),
                    Some(BindRequest::Default {
                        formal,
                        value: alias
                    })
                );
                assert_eq!(p.bound()[&symbol(0)], actual);
                p.supply(&mut s, alias).unwrap();
            }
            BindOrigin::Captured { .. } => {}
        }
        assert_eq!(
            p.next(&mut s),
            Some(BindRequest::Admit {
                formal,
                actual,
                constraint: Some(ty),
                origin
            })
        );
        accept(&mut s, &mut p, sig);
    }
    let (arguments, _) = bound(&mut s, p);
    assert!(s.elements(arguments).eq([actual; 3]));
}

#[test]
fn failed_capture_does_not_hide_later_operands_or_publish_an_environment() {
    let mut s = Store::new(32).unwrap();
    let ty = nominal(&mut s, 0);
    let bad = s.intern(Term::Constant {
        value: ConstantId(7),
        ty,
    });
    let sig = signature(
        &mut s,
        [
            fixed(None),
            fixed(None),
            fixed(None),
            fixed(Some(bad)),
            fixed(Some(ty)),
        ],
    );
    let pair = s.pack([bad, ty]);
    let mut p = BindProgress::new(&s, sig, vec![Captured(pair), Written]).unwrap();
    let mut rejected = Vec::new();
    while let Some(request) = p.next(&mut s) {
        match request {
            BindRequest::Admit {
                formal,
                actual,
                origin,
                ..
            } => {
                let slot = s.signature_of(sig).formals[formal].slot.clone();
                if let Err(failure) = s.admit(&slot, actual) {
                    rejected.push((formal, origin, failure.kind));
                    p.skip_failed().unwrap();
                } else {
                    p.accept(&mut s).unwrap();
                }
            }
            BindRequest::Written {
                segment: 1,
                formal: Some(2),
            } => p.skip_failed().unwrap(),
            BindRequest::Default { value, .. } => p.supply(&mut s, value).unwrap(),
            other => panic!("unexpected request {other:?}"),
        }
    }
    assert_eq!(
        rejected,
        [
            (
                0,
                BindOrigin::Captured {
                    segment: 0,
                    offset: 0
                },
                FaultKind::ArgumentKind
            ),
            (3, BindOrigin::Default, FaultKind::ArgumentKind),
        ]
    );
    assert_eq!(p.bound().len(), 2);
    assert_eq!(p.bound()[&symbol(1)], ty);
    assert_eq!(p.bound()[&symbol(4)], ty);
    assert_eq!(p.finish(&mut s).unwrap_err().kind, FaultKind::Internal);
}

#[test]
fn pending_keeps_segments_and_forms_the_suffix_without_guessing_slots() {
    let mut s = Store::new(32).unwrap();
    let ty = nominal(&mut s, 0);
    let other = nominal(&mut s, 1);
    let first = s.intern(Term::DependentPack(symbol(7)));
    let second = s.intern(Term::DependentPack(symbol(8)));
    let sig = signature(
        &mut s,
        [fixed(None), fixed(None), fixed(Some(ty)), Slot::Pack],
    );
    let empty = s.pack([]);
    let one = s.pack([ty]);
    let two = s.pack([ty, other]);
    let tail = s.pack([other]);
    let inputs = vec![
        Captured(one),
        Written,
        Pending(first),
        Captured(empty),
        Written,
        Captured(two),
        Pending(second),
    ];
    let mut p = BindProgress::new(&s, sig, inputs).unwrap();
    accept(&mut s, &mut p, sig);
    assert_eq!(
        p.next(&mut s),
        Some(BindRequest::Written {
            segment: 1,
            formal: Some(1)
        })
    );
    p.supply(&mut s, ty).unwrap();
    accept(&mut s, &mut p, sig);
    assert_eq!(
        p.next(&mut s),
        Some(BindRequest::Written {
            segment: 4,
            formal: None
        })
    );
    p.supply(&mut s, other).unwrap();
    assert_eq!(p.next(&mut s), None);
    assert_eq!(p.bound().len(), 2);
    let segments = vec![
        Segment::Known(one),
        Segment::Known(one),
        Segment::Pending(first),
        Segment::Known(empty),
        Segment::Known(tail),
        Segment::Known(two),
        Segment::Pending(second),
    ];
    assert_eq!(
        p.finish(&mut s).unwrap(),
        Binding::Pending(ArgumentList::Pending(segments))
    );
}

#[test]
fn arity_and_protocol_errors_are_distinct() {
    let mut s = Store::new(32).unwrap();
    let ty = nominal(&mut s, 0);
    let sig = signature(&mut s, [fixed(None)]);
    let empty = s.pack([]);
    let p = BindProgress::new(&s, sig, vec![Captured(empty)]).unwrap();
    assert_eq!(p.finish(&mut s).unwrap_err().kind, FaultKind::Arity);
    let excess = BindProgress::new(&s, sig, vec![Written, Written]).unwrap();
    assert_eq!(excess.check_arity().unwrap_err().kind, FaultKind::Arity);
    let mut p = BindProgress::new(&s, sig, vec![Written]).unwrap();
    assert_eq!(p.skip_failed().unwrap_err().kind, FaultKind::Internal);
    assert_eq!(p.supply(&mut s, ty).unwrap_err().kind, FaultKind::Internal);
    assert!(matches!(p.next(&mut s), Some(BindRequest::Written { .. })));
    assert_eq!(p.accept(&mut s).unwrap_err().kind, FaultKind::Internal);
    p.supply(&mut s, ty).unwrap();
    assert_eq!(p.supply(&mut s, ty).unwrap_err().kind, FaultKind::Internal);
    assert!(p.bound().is_empty());
    assert_eq!(p.finish(&mut s).unwrap_err().kind, FaultKind::Internal);
}

#[test]
fn missing_required_and_failed_prefix_do_not_mask_each_other_or_a_late_default() {
    let mut s = Store::new(32).unwrap();
    let ty = nominal(&mut s, 0);
    for trailing in [None, Some(fixed(Some(ty)))] {
        let slots = [fixed(None), fixed(None)]
            .into_iter()
            .chain(trailing.clone());
        let sig = signature(&mut s, slots);
        let mut p = BindProgress::new(&s, sig, vec![Written]).unwrap();
        assert!(matches!(p.next(&mut s), Some(BindRequest::Written { .. })));
        p.skip_failed().unwrap();
        if trailing.is_some() {
            assert_eq!(
                p.next(&mut s),
                Some(BindRequest::Default {
                    formal: 2,
                    value: ty
                })
            );
            p.skip_failed().unwrap();
        }
        assert_eq!(p.next(&mut s), None);
        assert!(p.bound().is_empty());
        assert_eq!(p.check_arity().unwrap_err().kind, FaultKind::Arity);
        assert_eq!(p.finish(&mut s).unwrap_err().kind, FaultKind::Arity);
    }
}

#[test]
fn excess_from_a_capture_still_requests_the_independent_written_operand() {
    let mut s = Store::new(32).unwrap();
    let ty = nominal(&mut s, 0);
    let pair = s.pack([ty, ty]);
    let sig = signature(&mut s, [fixed(None), fixed(None)]);
    for failed in [false, true] {
        let mut p = BindProgress::new(&s, sig, vec![Captured(pair), Written]).unwrap();
        assert_eq!(p.check_arity().unwrap_err().kind, FaultKind::Arity);
        accept(&mut s, &mut p, sig);
        accept(&mut s, &mut p, sig);
        assert_eq!(
            p.next(&mut s),
            Some(BindRequest::Written {
                segment: 1,
                formal: None
            })
        );
        if failed {
            p.skip_failed().unwrap();
        } else {
            p.supply(&mut s, ty).unwrap();
        }
        assert_eq!(p.next(&mut s), None);
        assert_eq!(p.finish(&mut s).unwrap_err().kind, FaultKind::Arity);
    }
}

#[test]
fn scalar_admission_respects_kind_pack_family_and_constraint_failures() {
    let mut s = Store::new(32).unwrap();
    let ty = nominal(&mut s, 0);
    let other = nominal(&mut s, 1);
    let constant = s.intern(Term::Constant {
        value: ConstantId(1),
        ty,
    });
    let variable = s.intern(Term::Variable {
        symbol: symbol(7),
        domain: Domain::ANY,
    });
    let unknown = s.intern(Term::DependentPack(symbol(8)));
    let pack = s.pack([ty]);
    let concrete = s.intern(Term::Pack(pack));
    let sequence = s.intern(Term::Sequence {
        fixed: pack,
        tail: Some(unknown),
    });
    for t in [unknown, concrete, sequence] {
        assert_eq!(
            s.admit(&fixed(None), t).unwrap_err().kind,
            FaultKind::PackUnexpanded
        );
    }
    assert_eq!(
        s.admit(&fixed(None), variable).unwrap_err().kind,
        FaultKind::ArgumentKind
    );
    let needed = signature(&mut s, [fixed(None)]);
    let supplied = signature(&mut s, []);
    let family = s.intern(Term::FamilyVariable {
        symbol: symbol(9),
        signature: supplied,
    });
    let slot = Slot::Fixed {
        domain: Domain::only(Category::Family),
        constraint: None,
        family: Some(needed),
        default: None,
    };
    assert_eq!(
        s.admit(&slot, ty).unwrap_err().kind,
        FaultKind::FamilyArgumentKind
    );
    assert_eq!(
        s.admit(&slot, family).unwrap_err().kind,
        FaultKind::FamilySignature
    );
    let rich = Slot::Fixed {
        domain: Domain::only(Category::Value),
        constraint: Some(other),
        family: None,
        default: None,
    };
    assert_eq!(
        s.admit(&rich, constant).unwrap_err().kind,
        FaultKind::ConstantUnsupported
    );
}

#[test]
fn long_capture_tail_shares_storage_even_when_followed_by_written_arguments() {
    let mut s = Store::new(32).unwrap();
    let ty = nominal(&mut s, 0);
    let other = nominal(&mut s, 1);
    let sig = signature(&mut s, [fixed(None), Slot::Pack]);
    let long = s.pack(std::iter::repeat_n(ty, 8192));
    let before = s.metrics();
    let mut p = BindProgress::new(&s, sig, vec![Captured(long), Written]).unwrap();
    accept(&mut s, &mut p, sig);
    assert_eq!(
        p.next(&mut s),
        Some(BindRequest::Written {
            segment: 1,
            formal: Some(1)
        })
    );
    p.supply(&mut s, other).unwrap();
    let (_, env) = bound(&mut s, p);
    let Term::Pack(tail) = *s.term(s.binding(env, symbol(1)).unwrap()) else {
        panic!("expected a pack")
    };
    assert_eq!(s.len(tail), 8192);
    assert_eq!(s.element(tail, 8190), Some(ty));
    assert_eq!(s.element(tail, 8191), Some(other));
    let after = s.metrics();
    assert_eq!(after.work.bindings - before.work.bindings, 2);
    // One new written element and two bound arguments.
    assert!(after.packs.stored_elements - before.packs.stored_elements <= 3);
}
