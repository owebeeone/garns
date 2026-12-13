use garns_resolver::cst::after_token;
use garns_resolver::declarations::Core;
use garns_resolver::declarations::model::{Diagnostic, ScopeId};
use garns_resolver::templates::{Session, TermId};
use garns_syntax::Parser;

pub fn program(source: &str, work: impl FnOnce(&mut Session<'_>, ScopeId) + Send) {
    program_with_depth(source, 4096, work);
}

pub fn program_with_depth(
    source: &str,
    max_depth: usize,
    work: impl FnOnce(&mut Session<'_>, ScopeId) + Send,
) {
    garns_resolver::stack::run(8192, || {
        let parser = Parser::embedded().unwrap();
        let (root, _) = parser
            .parse(source)
            .unwrap_or_else(|_| panic!("invalid test program: {source}"));
        let documents = vec![("/p/main.garns".to_owned(), root)];
        let mut core = Core::new(&parser, &documents).unwrap();
        core.link_all();
        assert!(core.diagnostics().is_empty(), "{:?}", core.diagnostics());
        let file = core.file_scopes().next().unwrap().1;
        let scope = core
            .symbol(core.lookup("Test", file).unwrap())
            .members()
            .unwrap();
        let mut session = Session::new(core, max_depth).unwrap();
        work(&mut session, scope);
    })
    .unwrap();
}

pub fn reference(
    session: &mut Session<'_>,
    scope: ScopeId,
    name: &str,
) -> Result<TermId, Diagnostic> {
    let view = session
        .core
        .symbol(session.core.names(scope).get(name).unwrap());
    let rhs = after_token(view.origin.node().unwrap(), "=").unwrap();
    session.resolve(
        rhs,
        view.members().unwrap(),
        session.store.empty_environment(),
    )
}

pub fn resolve(
    session: &mut Session<'_>,
    scope: ScopeId,
    name: &str,
) -> Result<TermId, Diagnostic> {
    reference(session, scope, name).map(|term| session.store.unalias(term))
}

/// Each uncached authored root owns one runtime; children stay in that runtime.
pub fn assert_scheduler_roots(s: &Session<'_>) {
    assert!(
        s.route_audit.root.is_empty(),
        "legacy root transitions: {:?}",
        s.route_audit.root
    );
    assert!(
        s.route_audit.in_task.is_empty(),
        "legacy nested transitions: {:?}",
        s.route_audit.in_task
    );
}

/// Repeating the same authored roots must reuse completed answers.
#[allow(dead_code)]
pub fn assert_warm<'a>(s: &mut Session<'a>, mut check: impl FnMut(&mut Session<'a>)) {
    let before = s.metrics().1;
    check(s);
    let cold = s.metrics().1;
    assert!(cold.unique_tasks > before.unique_tasks);
    check(s);
    let warm = s.metrics().1;
    assert_eq!(warm.unique_tasks, cold.unique_tasks);
    assert_eq!(warm.polls, cold.polls);
    assert_eq!(warm.requests, cold.requests);
    assert!(warm.completed_hits > cold.completed_hits);
}
