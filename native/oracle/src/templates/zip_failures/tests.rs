use super::super::guard_projection::{InputPath, ProjectionSeed};
use super::super::reference_uses::UseContext;
use super::*;

fn session(
    test: impl for<'a> FnOnce(
        &mut Session<'a>,
        crate::declarations::model::ScopeId,
        &'a garns_syntax::Value,
    ) + Send,
) {
    crate::stack::run(8192, || {
        let parser = garns_syntax::Parser::embedded().unwrap();
        let (root, _) = parser
            .parse("module Test[type A,type B,type C] {public alias Good=Integer}")
            .unwrap_or_else(|_| panic!("synthetic program parses"));
        let docs = vec![("/p/zip.garns".into(), root)];
        let mut core = crate::declarations::Core::new(&parser, &docs).unwrap();
        core.link_all();
        let file = core.file_scopes().next().unwrap().1;
        let owner = core.lookup("Test", file).unwrap();
        let scope = core.symbol(owner).members().unwrap();
        let at = core.symbol(owner).origin.node().unwrap();
        let mut s = Session::new(core, 4096).unwrap();
        test(&mut s, scope, at);
    })
    .unwrap();
}

#[test]
fn canonical_shapes_classify_all_masks_and_orders_without_caller_poisoning() {
    session(|s, scope, at| {
        let symbols = ["A", "B", "C"].map(|name| s.core.lookup(name, scope).unwrap());
        let term = s
            .intern_constant(garns_values::Constant::Integer(1.into()), at, scope, 0)
            .unwrap();
        let semantic = s
            .store
            .environment(symbols.map(|symbol| (symbol, term)).to_vec());
        let site = s.use_site(at, scope);
        let token = s.substitution.fresh_token();
        let seed = s.guard_proofs.seeds.len() as u32;
        s.guard_proofs.seeds.push(ProjectionSeed::new(token, site));
        let mut facts = Vec::new();
        for (symbol, length) in symbols.into_iter().zip([1, 1, 2]) {
            let path = s.guard_proofs.intern_path(InputPath::Root(symbol)).0;
            let argument = s.projected_argument(term, path, seed);
            facts.push((length, s.uses.get(argument).shape_evidence));
        }
        let FailureCause::Zip(id) = s.zip_failure(facts) else {
            unreachable!()
        };
        let recipe = s.abstract_zip_failure(id, seed).unwrap();
        for order in [[0, 1, 2, 3, 4, 5, 6, 7], [7, 6, 5, 4, 3, 2, 1, 0]] {
            for mask in order {
                let token = s.substitution.fresh_token();
                let permission = s.uses.token(token);
                let closed = s.uses.closed();
                let bindings = symbols
                    .into_iter()
                    .enumerate()
                    .map(|(i, symbol)| {
                        let argument = s.uses.argument(
                            term,
                            site,
                            if mask & (1 << i) != 0 {
                                permission
                            } else {
                                closed
                            },
                        );
                        (symbol, argument)
                    })
                    .collect();
                let context = UseContext {
                    token,
                    environment: s
                        .uses
                        .extend_environment(s.uses.empty_environment(), bindings),
                };
                let cause = s.project_zip_failure(
                    recipe,
                    ProjectionCaller {
                        context,
                        semantic,
                        site,
                    },
                );
                let expected = mask & 4 != 0 || mask & 3 == 3;
                for _ in 0..2 {
                    assert_eq!(
                        s.failure_can_reject("E_PACK_LENGTH_MISMATCH", cause, token)
                            .unwrap(),
                        expected,
                        "mask {mask:03b}"
                    );
                }
            }
        }
        // One immutable fact sequence and one canonical sequence; consumers
        // add projection views, never an eight-mask copy of those sequences.
        assert_eq!(s.zip_failures.recipes.len(), 1);
        assert_eq!(
            s.zip_failures
                .uses
                .iter()
                .filter(|n| matches!(n, ZipUse::Facts(_)))
                .count(),
            1
        );
    });
}

#[test]
fn fixed_contradictions_match_pairwise_rule_for_lengths_permutations_and_masks() {
    session(|s, _, _| {
        for lengths in [
            [0, 0, 2],
            [0, 2, 0],
            [2, 0, 0],
            [1, 1, 2],
            [1, 2, 1],
            [2, 1, 1],
            [0, 1, 2],
        ] {
            for mask in 0..8 {
                let token = s.substitution.fresh_token();
                let permission = s.uses.token(token);
                let closed = s.uses.closed();
                let facts = lengths
                    .into_iter()
                    .enumerate()
                    .map(|(i, length)| {
                        (
                            length,
                            if mask & (1 << i) != 0 {
                                permission
                            } else {
                                closed
                            },
                        )
                    })
                    .collect();
                let cause = s.zip_failure(facts);
                let expected = (0..3).all(|i| {
                    (0..3).all(|j| lengths[i] == lengths[j] || mask & ((1 << i) | (1 << j)) != 0)
                });
                assert_eq!(
                    s.failure_can_reject("E_PACK_LENGTH_MISMATCH", cause, token)
                        .unwrap(),
                    expected,
                    "{lengths:?} {mask:03b}"
                );
            }
        }
    });
}

#[test]
fn deferred_projection_recovers_after_resource_failure_and_grows_linearly() {
    fn work(depth: usize, fail_first: bool) -> u64 {
        let mut work = 0;
        session(|s, scope, at| {
            let symbol = s.core.lookup("A", scope).unwrap();
            let term = s
                .intern_constant(garns_values::Constant::Integer(1.into()), at, scope, 0)
                .unwrap();
            let semantic = s.store.environment(vec![(symbol, term)]);
            let initial = s.retained_evaluation_frame(semantic, at, scope, None);
            let argument = s
                .use_binding(initial.context.environment, symbol)
                .unwrap()
                .unwrap();
            let shape = s.uses.get(argument).shape_evidence;
            let closed = s.uses.closed();
            let FailureCause::Zip(id) = s.zip_failure(vec![(1, closed), (1, closed), (2, shape)])
            else {
                unreachable!()
            };
            let before = s.uses.evidence_steps;
            let mut recipe = s.abstract_zip_failure(id, initial.seed).unwrap();
            for _ in 0..depth {
                let frame = s.retained_evaluation_frame(semantic, at, scope, None);
                let cause = s.project_zip_failure(
                    recipe,
                    ProjectionCaller {
                        context: frame.context,
                        semantic,
                        site: s.uses.get(argument).site,
                    },
                );
                let FailureCause::Zip(id) = cause else {
                    unreachable!()
                };
                recipe = s.abstract_zip_failure(id, frame.seed).unwrap();
            }
            let token = s.substitution.fresh_token();
            let permission = s.uses.token(token);
            let site = s.uses.get(argument).site;
            let argument = s.uses.argument(term, site, permission);
            let context = UseContext {
                token,
                environment: s
                    .uses
                    .extend_environment(s.uses.empty_environment(), vec![(symbol, argument)]),
            };
            let cause = s.project_zip_failure(
                recipe,
                ProjectionCaller {
                    context,
                    semantic,
                    site,
                },
            );
            if fail_first {
                s.store.max_depth = 4;
                assert_eq!(
                    s.failure_can_reject("E_PACK_LENGTH_MISMATCH", cause, token)
                        .unwrap_err()
                        .code,
                    "E_ALIAS_LIMIT"
                );
                s.store.max_depth = 4096;
            }
            assert!(
                s.failure_can_reject("E_PACK_LENGTH_MISMATCH", cause, token)
                    .unwrap()
            );
            assert!(
                s.failure_can_reject("E_PACK_LENGTH_MISMATCH", cause, token)
                    .unwrap()
            );
            work = s.uses.evidence_steps - before;
            assert_eq!(s.zip_failures.recipes.len(), depth + 1);
            assert_eq!(
                s.zip_failures
                    .recipes
                    .iter()
                    .filter(|n| matches!(n, ZipRecipe::Facts(_)))
                    .count(),
                1
            );
            let good = s.core.lookup("Good", scope).unwrap();
            let view = s.core.symbol(good);
            let rhs = crate::cst::after_token(view.origin.node().unwrap(), "=").unwrap();
            s.resolve_scheduled(rhs, view.members().unwrap(), s.store.empty_environment())
                .unwrap();
        });
        work
    }
    work(16, true);
    let small = work(64, false);
    let large = work(256, false);
    assert!(
        large * 10 <= small * 45,
        "zip projection work {small} -> {large}"
    );
}

#[test]
fn mandatory_operation_storage_and_projection_grow_linearly() {
    fn work(count: usize) -> u64 {
        let mut work = 0;
        session(|s, scope, at| {
            let symbol = s.core.lookup("A", scope).unwrap();
            let term = s
                .intern_constant(garns_values::Constant::Integer(1.into()), at, scope, 0)
                .unwrap();
            let semantic = s.store.environment(vec![(symbol, term)]);
            let frame = s.retained_evaluation_frame(semantic, at, scope, None);
            let argument = s
                .use_binding(frame.context.environment, symbol)
                .unwrap()
                .unwrap();
            let shape = s.uses.get(argument).shape_evidence;
            let site = s.uses.get(argument).site;
            let closed = s.uses.closed();
            let diagnostic = s.diagnostic(
                Failure::new(
                    "E_PACK_LENGTH_MISMATCH",
                    "synthetic independent zip operation",
                ),
                at,
                scope,
            );
            let before = s.uses.evidence_steps;
            let mut retained = UseFailure {
                diagnostic: diagnostic.clone(),
                cause: s.zip_failure(vec![(1, closed), (2, shape)]),
            };
            for _ in 1..count {
                let later = UseFailure {
                    diagnostic: diagnostic.clone(),
                    cause: s.zip_failure(vec![(1, closed), (2, shape)]),
                };
                s.retain_required_failure(&mut retained, &later);
            }
            let FailureCause::Zip(id) = retained.cause else {
                unreachable!()
            };
            let recipe = s.abstract_zip_failure(id, frame.seed).unwrap();
            let token = s.substitution.fresh_token();
            let permission = s.uses.token(token);
            let argument = s.uses.argument(term, site, permission);
            let context = UseContext {
                token,
                environment: s
                    .uses
                    .extend_environment(s.uses.empty_environment(), vec![(symbol, argument)]),
            };
            let cause = s.project_zip_failure(
                recipe,
                ProjectionCaller {
                    context,
                    semantic,
                    site,
                },
            );
            assert!(
                s.failure_can_reject("E_PACK_LENGTH_MISMATCH", cause, token)
                    .unwrap()
            );
            assert!(
                s.failure_can_reject("E_PACK_LENGTH_MISMATCH", cause, token)
                    .unwrap()
            );
            assert_eq!(
                s.zip_failures
                    .recipes
                    .iter()
                    .filter(|n| matches!(n, ZipRecipe::Facts(_)))
                    .count(),
                count
            );
            let mut error = UseFailure { diagnostic, cause };
            let fixed = UseFailure {
                diagnostic: s.diagnostic(Failure::new("E_MEMBER", "fixed sibling"), at, scope),
                cause: FailureCause::Ordinary(closed),
            };
            s.retain_required_failure(&mut error, &fixed);
            assert!(
                !s.failure_can_reject("E_PACK_LENGTH_MISMATCH", error.cause, token)
                    .unwrap()
            );
            assert_eq!(
                s.failure_for_caller(error, token).unwrap().diagnostic.code,
                "E_MEMBER"
            );
            work = s.uses.evidence_steps - before;
        });
        work
    }
    let small = work(64);
    let large = work(256);
    assert!(
        large * 10 <= small * 45,
        "required checks work {small} -> {large}"
    );
}
