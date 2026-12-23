//! Native selection of conventional application targets. This is an internal
//! plan for checking/publication, not an assertion that selected bodies passed.
use crate::cst::{descendant_tokens, nodes};
use crate::declarations::files;
use crate::declarations::kinds::Kind;
use crate::declarations::model::{Diagnostic, SymbolId};
use crate::templates::{EnvironmentId, Session, Term, TermId};

pub(crate) struct Target {
    pub name: &'static str,
    pub expected: Kind,
    pub outcome: Result<Selection, Diagnostic>,
}

pub(crate) struct Selection {
    pub term: TermId,
    pub symbol: SymbolId,
    pub environment: EnvironmentId,
    pub worlds: Vec<TermId>,
}

fn diagnostic(
    session: &Session<'_>,
    symbol: SymbolId,
    code: &'static str,
    message: &str,
) -> Diagnostic {
    let note = session.core.note(symbol);
    Diagnostic {
        code,
        message: message.to_owned(),
        file: note.file,
        line: note.line,
        column: note.column,
        related: Vec::new(),
        source_node: None,
        cycle_origin: None,
    }
}

/// Select only defaults named in the entry scope. Explicitly selected imported
/// bindings participate; unused imported defaults are not roots.
pub(crate) fn targets(session: &mut Session<'_>, entry: &str) -> Result<Vec<Target>, Diagnostic> {
    let scope = session
        .core
        .file_scopes()
        .find(|(path, _)| files::key(path) == files::key(entry))
        .map(|(_, scope)| scope)
        .ok_or_else(|| Diagnostic {
            code: "E_ANALYZE_ENTRY",
            message: "analysis requires a supplied entry file".into(),
            file: entry.to_owned(),
            line: 1,
            column: 1,
            related: Vec::new(),
            source_node: None,
            cycle_origin: None,
        })?;
    let mut targets = Vec::new();
    for (name, expected) in [
        ("mainBuild", Kind::Build),
        ("mainDeployment", Kind::Deployment),
    ] {
        if let Some(symbol) = session.core.names(scope).get(name) {
            let outcome = target(session, symbol, expected);
            targets.push(Target {
                name,
                expected,
                outcome,
            });
        }
    }
    if targets.is_empty() {
        return Err(Diagnostic {
            code: "E_ANALYZE_NO_TARGET",
            message: "entry file must name mainBuild or mainDeployment".into(),
            file: entry.to_owned(),
            line: 1,
            column: 1,
            related: Vec::new(),
            source_node: None,
            cycle_origin: None,
        });
    }
    Ok(targets)
}

fn target(
    session: &mut Session<'_>,
    authored: SymbolId,
    expected: Kind,
) -> Result<Selection, Diagnostic> {
    let (term, symbol, environment) = consumer(session, authored, expected).map_err(crate::templates::QueryDiagnostics::into_primary)?;
    let selected = session.core.symbol(symbol);
    let at = selected.origin.node().ok_or_else(|| {
        diagnostic(
            session,
            authored,
            "E_INTERNAL",
            "selected target has no syntax",
        )
    })?;
    if nodes(at).any(|part| session.core.grammar().rule(part) == "base_spec") {
        return Err(diagnostic(
            session,
            authored,
            "E_SCHEDULER_UNSUPPORTED",
            "inherited consumer configuration is not yet selected",
        ));
    }
    let scope = selected.members().ok_or_else(|| {
        diagnostic(
            session,
            authored,
            "E_INTERNAL",
            "selected target has no scope",
        )
    })?;
    let body = session
        .core
        .grammar()
        .first(at, "module_body")
        .unwrap_or(at);
    let mut worlds = Vec::new();
    let mut creations = Vec::new();
    for clause in nodes(body) {
        let grammar = session.core.grammar();
        let rule = grammar.rule(clause);
        if matches!(
            rule,
            "name"
                | "template_parameters"
                | "template_requires_clause"
                | "template_requires_all_clause"
        ) {
            continue;
        }
        let creation = if rule == "create_decl" {
            Some(clause)
        } else if rule == "declaration"
            && nodes(clause).all(|part| matches!(grammar.rule(part), "create_decl" | "visibility"))
        {
            grammar.first(clause, "create_decl")
        } else {
            None
        };
        if let Some(creation) = creation {
            if nodes(creation).any(|part| grammar.is(part, "target_scope_clause")) {
                return Err(unsupported_clause(session, symbol, creation));
            }
            let name = grammar.first(creation, "name").ok_or_else(|| {
                diagnostic(session, authored, "E_INTERNAL", "creation has no name")
            })?;
            creations.push((
                creation,
                session.resolve_scheduled(name, scope, environment)?,
            ));
            continue;
        }
        // Closed grammar selectors have no semantic reference to resolve.
        // Reference-bearing deployment configuration remains unsupported.
        if rule == "build_property"
            && descendant_tokens(clause)
                .next()
                .is_some_and(|token| matches!(token.text.as_str(), "language" | "api" | "contract"))
        {
            continue;
        }
        if !matches!(
            session.core.grammar().rule(clause),
            "build_property" | "deployment_property"
        ) || descendant_tokens(clause)
            .next()
            .is_none_or(|token| token.text != "world")
        {
            return Err(unsupported_clause(session, symbol, clause));
        }
        let path = session
            .core
            .grammar()
            .first(clause, "path")
            .ok_or_else(|| {
                diagnostic(
                    session,
                    authored,
                    "E_INTERNAL",
                    "world property has no path",
                )
            })?;
        let world = session.resolve_scheduled(path, scope, environment)?;
        let world = session.store.unalias(world);
        if declaration_kind(session, world) != Some(Kind::World) {
            return Err(diagnostic(
                session,
                authored,
                "E_CONFIGURATION_KIND",
                "application root must be a world",
            ));
        }
        let Some((world_symbol, _)) = context(session, world) else {
            return Err(diagnostic(
                session,
                authored,
                "E_WORLD_INCOMPLETE",
                "a consumer requires a created fully bound world",
            ));
        };
        if session.core.symbol(world_symbol).kind() != Kind::World {
            return Err(diagnostic(
                session,
                authored,
                "E_CONFIGURATION_KIND",
                "application root must be a world",
            ));
        }
        if !matches!(session.store.term(world), Term::Component { .. }) {
            return Err(diagnostic(
                session,
                authored,
                "E_WORLD_INCOMPLETE",
                "a consumer requires a created fully bound world",
            ));
        }
        if !worlds.contains(&world) {
            worlds.push(world);
        }
    }
    for (creation, created) in creations {
        let created = session.store.unalias(created);
        if !worlds.contains(&created) {
            return Err(unsupported_clause(session, symbol, creation));
        }
    }
    if worlds.is_empty() {
        return Err(diagnostic(
            session,
            authored,
            "E_ANALYZE_NO_WORLD",
            "target must select at least one concrete world",
        ));
    }
    Ok(Selection {
        term,
        symbol,
        environment,
        worlds,
    })
}

pub(crate) fn consumer(
    session: &mut Session<'_>,
    authored: SymbolId,
    expected: Kind,
) -> Result<(TermId, SymbolId, EnvironmentId), crate::templates::QueryDiagnostics> {
    let view = session.core.symbol(authored);
    let at = view.origin.node().ok_or_else(|| {
        diagnostic(
            session,
            authored,
            "E_ANALYZE_TARGET_KIND",
            "application target must be authored",
        )
    })?;
    let name = session.core.grammar().first(at, "name").ok_or_else(|| {
        diagnostic(
            session,
            authored,
            "E_INTERNAL",
            "application target has no authored name",
        )
    })?;
    let authored_scope = view.scope;
    let term =
        session.resolve_checked(name, authored_scope, session.store.empty_environment())?;
    let mut term = session.store.unalias(term);
    if declaration_kind(session, term) != Some(expected) {
        return Err(diagnostic(
            session,
            authored,
            "E_ANALYZE_TARGET_KIND",
            "conventional target has the wrong declaration kind",
        ).into());
    }
    if matches!(
        session.store.term(term),
        Term::Nominal { .. } | Term::Bound { .. }
    ) {
        term = session.apply_scheduled(
            term,
            name,
            authored_scope,
            session.store.empty_environment(),
        )?;
    }
    let (symbol, environment) = context(session, term).ok_or_else(|| {
        diagnostic(
            session,
            authored,
            "E_ANALYZE_UNBOUND",
            "analysis requires a fully bound target",
        )
    })?;
    if session.core.symbol(symbol).kind() != expected {
        return Err(diagnostic(
            session,
            authored,
            "E_ANALYZE_TARGET_KIND",
            "conventional target has the wrong declaration kind",
        ).into());
    }
    Ok((term, symbol, environment))
}

fn unsupported_clause(
    session: &Session<'_>,
    owner: SymbolId,
    at: &garns_syntax::Value,
) -> Diagnostic {
    let mut error = diagnostic(
        session,
        owner,
        "E_SCHEDULER_UNSUPPORTED",
        "selected consumer clause is not yet checked or published",
    );
    (error.line, error.column) = crate::cst::position(at);
    error.source_node = Some(at as *const garns_syntax::Value as usize);
    error
}

pub(crate) fn declaration_kind(session: &Session<'_>, mut term: TermId) -> Option<Kind> {
    loop {
        term = session.store.unalias(term);
        match *session.store.term(term) {
            Term::Component { instance, .. } => {
                return Some(
                    session
                        .core
                        .symbol(session.store.instance_key(instance).declaration)
                        .kind(),
                );
            }
            Term::Nominal { symbol, .. }
            | Term::Bound { symbol, .. }
            | Term::Family { symbol, .. } => return Some(session.core.symbol(symbol).kind()),
            Term::Application { family, .. } => {
                if let Some((symbol, _)) = session.published_application(term) {
                    return Some(session.core.symbol(symbol).kind());
                }
                term = family;
            }
            _ => return None,
        }
    }
}

pub(crate) fn context(
    session: &mut Session<'_>,
    term: TermId,
) -> Option<(SymbolId, EnvironmentId)> {
    match *session.store.term(term) {
        Term::Component { instance, .. } => {
            let key = session.store.instance_key(instance);
            Some((
                key.declaration,
                session
                    .store
                    .component_environment(key.environment, key.declaration, instance),
            ))
        }
        Term::Nominal { symbol, .. } => Some((symbol, session.store.empty_environment())),
        Term::Bound {
            symbol,
            environment,
            ..
        } => Some((symbol, environment)),
        Term::Application { .. } if !session.store.contains_dependent(term) => {
            session.published_application(term)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declarations::Core;
    use garns_syntax::Parser;

    fn select(source: &str, check: impl FnOnce(&mut Session<'_>, Vec<Target>) + Send) {
        crate::stack::run(8192, || {
            let parser = Parser::embedded().unwrap();
            let (root, _) = parser
                .parse(source)
                .unwrap_or_else(|_| panic!("invalid synthetic application: {source}"));
            let documents = vec![("main.garns".into(), root)];
            let mut core = Core::new(&parser, &documents).unwrap();
            core.link_all();
            assert!(core.diagnostics().is_empty());
            let mut session = Session::new(core, 128).unwrap();
            let roots = targets(&mut session, "main.garns").unwrap();
            check(&mut session, roots);
        })
        .unwrap();
    }

    #[test]
    fn both_consumers_reuse_one_authored_world() {
        select(
            "world App {} create App as app build mainBuild {world app language python} deployment mainDeployment {world app}",
            |s, roots| {
                assert_eq!(roots.len(), 2);
                let first = roots[0].outcome.as_ref().unwrap();
                let second = roots[1].outcome.as_ref().unwrap();
                assert_eq!(first.worlds, second.worlds);
                assert_eq!(s.store.instance_count(), 1);
                assert!(s.route_audit.root.is_empty());
                assert!(s.route_audit.in_task.is_empty());
            },
        );
    }

    #[test]
    fn created_consumers_keep_separate_world_instances() {
        select(
            "world App[type T] {} build Build[type T] {create App[T] as app world app} deployment Deploy[type T] {create App[T] as app world app} create Build[Text] as mainBuild create Deploy[Text] as mainDeployment",
            |s, roots| {
                assert_ne!(
                    roots[0].outcome.as_ref().unwrap().worlds,
                    roots[1].outcome.as_ref().unwrap().worlds
                );
                assert_eq!(s.store.instance_count(), 4);
            },
        );
    }

    #[test]
    fn invalid_targets_preserve_healthy_sibling_outcomes() {
        select(
            "world App {} create App as app module mainBuild {} deployment mainDeployment {world app}",
            |_, roots| {
                assert_eq!(
                    roots[0].outcome.as_ref().err().unwrap().code,
                    "E_ANALYZE_TARGET_KIND"
                );
                assert!(roots[1].outcome.is_ok());
            },
        );
        for (source, expected) in [
            ("build mainBuild {}", "E_ANALYZE_NO_WORLD"),
            ("alias mainBuild=1", "E_ANALYZE_TARGET_KIND"),
            ("module mainBuild[type T] {}", "E_ANALYZE_TARGET_KIND"),
            ("build mainBuild[type T] {}", "E_ANALYZE_UNBOUND"),
            (
                "world App {} build mainBuild {world App}",
                "E_WORLD_INCOMPLETE",
            ),
            (
                "module App {} create App as app build mainBuild {world app}",
                "E_CONFIGURATION_KIND",
            ),
        ] {
            select(source, |_, roots| {
                assert_eq!(roots[0].outcome.as_ref().err().unwrap().code, expected);
            });
        }
    }
    #[test]
    fn defaults_are_discovered_only_in_the_entry_scope_including_selected_imports() {
        for selected in [false, true] {
            crate::stack::run(8192, || {
                let parser = Parser::embedded().unwrap();
                let common = "world App {} create App as app export build Api {world app} export build mainBuild {world app}";
                let entry = if selected { "import \"common.garns\" as p select {Api as mainBuild}" } else { "import \"common.garns\" as p" };
                let documents = [("common.garns".to_owned(), common), ("entry.garns".to_owned(), entry)].into_iter()
                    .map(|(path, source)| (path, parser.parse(source).unwrap_or_else(|_| panic!("invalid synthetic import")).0)).collect::<Vec<_>>();
                let mut core = Core::new(&parser, &documents).unwrap();
                core.link_all();
                assert!(core.diagnostics().is_empty());
                let mut session = Session::new(core, 128).unwrap();
                let roots = targets(&mut session, "entry.garns");
                if selected {
                    let roots = roots.unwrap();
                    assert_eq!(roots.len(), 1);
                    assert_eq!(roots[0].name, "mainBuild");
                    assert_eq!(roots[0].expected, Kind::Build);
                    assert!(roots[0].outcome.is_ok());
                } else {
                    assert_eq!(roots.err().unwrap().code, "E_ANALYZE_NO_TARGET");
                    assert_eq!(session.store.instance_count(), 0);
                }
            }).unwrap();
        }
    }
}
