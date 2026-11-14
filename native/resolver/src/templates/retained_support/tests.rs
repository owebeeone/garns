use super::*;
use crate::templates::reference_uses::FailureCause;

#[test]
fn support_failure_keeps_the_nested_permission_boundary_and_original_child_error() {
    crate::stack::run(8192, || {
        let parser = garns_syntax::Parser::embedded().unwrap();
        let (root, _) = parser
            .parse("module Child {}")
            .unwrap_or_else(|_| panic!("invalid support boundary fixture"));
        let documents = vec![("/p/support.garns".to_owned(), root)];
        let core = crate::declarations::Core::new(&parser, &documents).unwrap();
        let scope = core.file_scopes().next().unwrap().1;
        let primary = core.lookup("Child", scope).unwrap();
        let source = core.symbol(primary).origin.node().unwrap();
        let mut session = Session::new(core, 4096).unwrap();
        let environment = session.store.empty_environment();
        let (outer_boundary, outer) = session.substitution.interface();
        for (code, has_nested, expected) in [
            ("E_MEMBER", true, SupportOutcome::False),
            ("E_MEMBER", false, SupportOutcome::Hard),
            ("E_INTERNAL", true, SupportOutcome::Hard),
        ] {
            let (nested_boundary, nested) = session.substitution.interface();
            let mut evidence = session.uses.token(outer);
            if has_nested {
                let nested = session.uses.token(nested);
                evidence = session.uses.join(evidence, nested);
            }
            let diagnostic =
                session.diagnostic(Failure::new(code, "actual probe failure"), source, scope);
            let result = session
                .retained_support_failure(
                    UseFailure {
                        diagnostic,
                        cause: FailureCause::Ordinary(evidence),
                    },
                    None,
                    source,
                    scope,
                    environment,
                )
                .unwrap();
            assert_eq!(result.outcome, expected);
            assert_eq!(result.child_failure.as_ref().unwrap().code, code);
            assert_eq!(session.substitution.current(), Some(nested));
            session.substitution.leave(nested_boundary);
            let outer_rejects = session
                .substitution
                .can_reject(
                    &Failure::new(code, "outer consumer"),
                    result.stage.evidence,
                    &mut session.uses,
                    &mut session.store,
                )
                .unwrap();
            assert_eq!(outer_rejects, expected == SupportOutcome::False);
            if expected == SupportOutcome::Hard {
                assert_eq!(result.stage.evidence, session.uses.closed());
                assert_eq!(result.stage.failure.as_ref().unwrap().code, code);
            }
        }
        let signature = session.store.signature(Signature {
            formals: Vec::new(),
        });
        let family = session.store.intern(Term::Family {
            symbol: primary,
            environment,
            signature,
        });
        let arguments = session.store.pack(Vec::new());
        let application = session.store.intern(Term::Application {
            family,
            arguments,
            category: Category::Module,
        });
        let context = UseContext {
            token: session.substitution.fresh_token(),
            environment: session.uses.empty_environment(),
        };
        let prepared = PreparedSupport {
            application,
            primary,
            environment,
            context,
            source_frame: None,
            formation: session.uses.closed(),
            parent_seed: 0,
            source,
            scope,
            caller_environment: environment,
        };
        let original = session.diagnostic(
            Failure::new("E_ALIAS_LIMIT", "actual child resource failure"),
            source,
            scope,
        );
        let result = session
            .retained_support_finish(prepared, Err(original.clone()), 0)
            .unwrap();
        assert_eq!(result.outcome, SupportOutcome::Hard);
        assert_eq!(result.stage.evidence, session.uses.closed());
        assert_eq!(result.stage.failure.as_ref().unwrap().code, original.code);
        assert_eq!(
            result.stage.failure.as_ref().unwrap().message,
            original.message
        );
        assert_eq!(result.child_failure.as_ref().unwrap().code, original.code);
        assert_eq!(session.substitution.current(), Some(outer));
        assert!(!session.retained_selections.contains_key(&application));
        session.substitution.leave(outer_boundary);
    })
    .unwrap();
}
