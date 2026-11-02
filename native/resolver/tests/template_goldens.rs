//! Reviewed source-to-result examples; identity and work counters stay direct.
#[path = "support/graph_golden.rs"]
mod graph_golden;
mod support;

use garns_resolver::declarations::kinds::{Kind, Visibility};
use garns_resolver::templates::{Session, Term, TermId};
use garns_values::Constant;

fn value(value: &Constant) -> String {
    match value {
        Constant::Integer(value) => value.to_string(),
        Constant::Boolean(value) => value.to_string(),
        Constant::Text(value) => serde_json::to_string(value.as_str()).unwrap(),
        Constant::List(value) => format!(
            "[{}]",
            value
                .items()
                .iter()
                .map(self::value)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn result(session: &Session<'_>, term: TermId) -> String {
    let term = session.store.unalias(term);
    match session.store.term(term) {
        Term::Declared { reference, .. } => result(session, *reference),
        Term::Nominal { symbol, .. } | Term::Bound { symbol, .. } | Term::Family { symbol, .. } => {
            session.core.symbol(*symbol).name.clone()
        }
        Term::FamilyView { family, .. } => result(session, *family),
        Term::Application {
            family, arguments, ..
        } => {
            let mut values = Vec::new();
            for term in session.store.elements(*arguments) {
                if let Term::Pack(pack) = *session.store.term(term) {
                    values.extend(
                        session
                            .store
                            .elements(pack)
                            .map(|term| result(session, term)),
                    );
                } else {
                    values.push(result(session, term));
                }
            }
            format!("{}[{}]", result(session, *family), values.join(", "))
        }
        Term::Constant { .. } => value(session.constant_value(term).unwrap()),
        other => panic!("golden needs a closed argument/value result: {other:?}"),
    }
}

#[test]
fn reviewed_template_examples_match_their_expected_results() {
    for (name, source, expected) in [
        (
            "expansions",
            include_str!("data/templates/expansions.garns"),
            include_str!("data/templates/expansions.expected"),
        ),
        (
            "defaults",
            include_str!("data/templates/defaults.garns"),
            include_str!("data/templates/defaults.expected"),
        ),
        (
            "family patterns",
            include_str!("data/templates/family_patterns.garns"),
            include_str!("data/templates/family_patterns.expected"),
        ),
        (
            "alias probes",
            include_str!("data/templates/alias_probes.garns"),
            include_str!("data/templates/alias_probes.expected"),
        ),
        (
            "index probes",
            include_str!("data/templates/index_probes.garns"),
            include_str!("data/templates/index_probes.expected"),
        ),
    ] {
        support::program(source, |session, scope| {
            let queries: Vec<_> = session
                .core
                .names(scope)
                .iter()
                .filter(|&(_, symbol)| {
                    let view = session.core.symbol(symbol);
                    view.kind() == Kind::NameAlias && view.visibility == Visibility::Public
                })
                .map(|(name, _)| name.to_owned())
                .collect();
            let mut actual = String::new();
            for query in queries {
                let answer = match support::resolve(session, scope, &query) {
                    Ok(term) => result(session, term),
                    Err(error) => format!("error {}", error.code),
                };
                actual.push_str(&format!("{query} = {answer}\n"));
            }
            assert_eq!(actual, expected.replace("\r\n", "\n"), "{name}");
        });
    }
}

#[test]
fn peeling_matches_the_resolved_graph_json_golden() {
    let (graph, imported) = graph_golden::check(
        include_str!("data/templates/peeling.garns"),
        &[&["Test", "empty"], &["Test", "many"]],
        "templates/peeling.resolved.garns.json",
    );
    for graph in [&graph, &imported] {
        let roots: Vec<_> = graph.roots().map(|root| root.declaration()).collect();
        assert_ne!(roots[0].identity(), roots[1].identity());
        let first = roots[0].alias_target().unwrap();
        let second = roots[1].alias_target().unwrap();
        assert_eq!(first.identity(), second.identity());
        assert_eq!(first.name(), "Integer");
    }
}
