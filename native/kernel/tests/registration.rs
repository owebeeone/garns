//! A key depends on the normalized pattern, including its repeated variables.
//! The number of authored nodes that produced a shape cannot affect it.
use garns_kernel::declarations::model::{Id, SymbolId};
use garns_kernel::{Candidate, Category, Domain, Registry, Store, Term};

#[test]
fn sharing_after_normalization_cannot_bypass_duplicate_registration() {
    let mut s = Store::new(64).unwrap();
    let [x, y] = [0, 1].map(|i| {
        s.intern(Term::Variable {
            symbol: SymbolId::from_index(i),
            domain: Domain::only(Category::Type),
        })
    });
    let family = s.intern(Term::Nominal {
        symbol: SymbolId::from_index(2),
        category: Category::Family,
    });
    let label = s.intern(Term::Alias {
        reference: y,
        target: x,
    });
    let named = s.intern(Term::Declared {
        reference: y,
        target: x,
        transparent: true,
    });
    let opaque = s.intern(Term::Declared {
        reference: y,
        target: x,
        transparent: false,
    });
    for application in [true, false] {
        let [a, b, c, d] = [x, label, named, opaque].map(|arg| {
            let fixed = s.pack([arg]);
            s.intern(if application {
                Term::Application {
                    family,
                    arguments: fixed,
                    category: Category::Module,
                }
            } else {
                Term::Sequence { fixed, tail: None }
            })
        });
        let [plain, right, left, both, declared, distinct] =
            [[a, a], [a, b], [b, a], [b, b], [a, c], [a, d]].map(|pair| {
                let elements = s.pack(pair);
                s.intern(Term::Pack(elements))
            });
        let key = s.pattern_key(plain).unwrap();
        assert_ne!(s.pattern_key(distinct).unwrap(), key);
        for other in [right, left, both, declared] {
            assert_eq!(s.pattern_key(other).unwrap(), key);
            for [first, second] in [[plain, other], [other, plain]] {
                let mut registry = Registry::default();
                let first = Candidate {
                    id: 1,
                    pattern: first,
                };
                let second = Candidate {
                    id: 2,
                    pattern: second,
                };
                assert_eq!(registry.register(&mut s, first).unwrap(), None);
                assert_eq!(registry.register(&mut s, second).unwrap(), Some(1));
                assert_eq!(
                    registry
                        .register_guarded(&mut s, second, vec![(9, "different".into())])
                        .unwrap(),
                    None
                );
                assert_eq!(registry.candidates().len(), 2);
            }
        }
    }
}
