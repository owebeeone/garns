//! Language D4 requires one replay per fixed position, including sequences
//! shared between formal slots. Compare equal and unequal actual values.
use garns_kernel::declarations::model::{Id, SymbolId};
use garns_kernel::{Category, ConstantId, InputPath, Store, Term};

#[test]
fn every_fixed_position_of_each_sequence_has_a_replay_site() {
    let mut store = Store::new(64).unwrap();
    let ty = store.intern(Term::Nominal {
        symbol: SymbolId::from_index(0),
        category: Category::Type,
    });
    let [a, b] = [5, 7].map(|n| {
        store.intern(Term::Constant {
            value: ConstantId(n),
            ty,
        })
    });
    let check = store.intern(Term::PendingValue {
        syntax: 0,
        environment: store.empty_environment(),
    });
    let fixed = store.pack([check, check]);
    let sequence = store.intern(Term::Sequence { fixed, tail: None });
    let pair = store.pack([sequence, sequence]);
    let pattern = store.intern(Term::Pack(pair));
    for values in [[a, a], [a, b]] {
        let contents = store.pack(values);
        let term = store.intern(Term::Pack(contents));
        let pack = store.pack([term, term]);
        let actual = store.intern(Term::Pack(pack));
        let roots = [50, 51].map(SymbolId::from_index);
        let (deduction, record) = store.deduce_recorded(pattern, actual, &roots).unwrap();
        assert_eq!(
            deduction.unwrap().checks.len(),
            if values[0] == values[1] { 1 } else { 2 }
        );
        assert!(record.matched && record.replay);
        assert_eq!(record.inputs().count(), 2);
        for (i, root) in record.inputs().enumerate() {
            assert_eq!(store.db.input(root.path), InputPath::Root(50 + i as u32));
            assert_eq!(root.child_count(), 2);
            for (j, value) in values.into_iter().enumerate() {
                let element = root.child(&mut store.db, j).unwrap();
                assert_eq!(
                    store.db.input(element.path),
                    InputPath::Element(root.path, j)
                );
                assert_eq!(element.deferred(), Some((check, value)));
            }
        }
    }
}
