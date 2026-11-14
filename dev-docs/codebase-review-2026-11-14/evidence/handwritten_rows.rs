//! Review gap check (not part of the lane): re-executes the hand-written
//! `.expected` rows with the text runner that commit 6d820a6 replaced.
//! `value` and `result` are copied from b836420:tests/template_goldens.rs; the
//! only changes are per-row comparison (instead of one whole-file assert), a
//! non-panicking arm for unrenderable terms, and two extra query orders.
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
        other => format!("<unrenderable {other:?}>"),
    }
}

const FIXTURES: [(&str, &str, &str); 10] = [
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
        "peeling",
        include_str!("data/templates/peeling.garns"),
        include_str!("data/templates/peeling.expected"),
    ),
    (
        "family_patterns",
        include_str!("data/templates/family_patterns.garns"),
        include_str!("data/templates/family_patterns.expected"),
    ),
    (
        "alias_patterns",
        include_str!("data/templates/alias_patterns.garns"),
        include_str!("data/templates/alias_patterns.expected"),
    ),
    (
        "alias_probes",
        include_str!("data/templates/alias_probes.garns"),
        include_str!("data/templates/alias_probes.expected"),
    ),
    (
        "argument_probes",
        include_str!("data/templates/argument_probes.garns"),
        include_str!("data/templates/argument_probes.expected"),
    ),
    (
        "index_probes",
        include_str!("data/templates/index_probes.garns"),
        include_str!("data/templates/index_probes.expected"),
    ),
    (
        "family_probes",
        include_str!("data/templates/family_probes.garns"),
        include_str!("data/templates/family_probes.expected"),
    ),
    (
        "nested_probes",
        include_str!("data/templates/nested_probes.garns"),
        include_str!("data/templates/nested_probes.expected"),
    ),
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Order {
    /// Declaration order in one session: exactly what the old runner did.
    Declared,
    /// Reverse declaration order in one session.
    Reversed,
    /// One fresh session per query.
    Isolated,
}

fn public_aliases(session: &Session<'_>, scope: garns_resolver::declarations::model::ScopeId) -> Vec<String> {
    session
        .core
        .names(scope)
        .iter()
        .filter(|&(_, symbol)| {
            let view = session.core.symbol(symbol);
            view.kind() == Kind::NameAlias && view.visibility == Visibility::Public
        })
        .map(|(name, _)| name.to_owned())
        .collect()
}

fn answer(session: &mut Session<'_>, scope: garns_resolver::declarations::model::ScopeId, query: &str) -> String {
    match support::resolve(session, scope, query) {
        Ok(term) => result(session, term),
        Err(error) => format!("error {}", error.code),
    }
}

/// Returns one `query = answer` line per public alias, in declaration order,
/// whatever order the queries were evaluated in.
fn evaluate(source: &str, order: Order) -> Vec<String> {
    let (send, receive) = std::sync::mpsc::channel();
    let names_send = send.clone();
    support::program(source, move |session, scope| {
        let queries = public_aliases(session, scope);
        let mut lines = vec![String::new(); queries.len()];
        match order {
            Order::Declared => {
                for (index, query) in queries.iter().enumerate() {
                    lines[index] = format!("{query} = {}", answer(session, scope, query));
                }
            }
            Order::Reversed => {
                for (index, query) in queries.iter().enumerate().rev() {
                    lines[index] = format!("{query} = {}", answer(session, scope, query));
                }
            }
            Order::Isolated => {}
        }
        names_send.send((queries, lines)).unwrap();
    });
    let (queries, mut lines) = receive.recv().unwrap();
    if order == Order::Isolated {
        for (index, query) in queries.iter().enumerate() {
            let send = send.clone();
            let query = query.clone();
            support::program(source, move |session, scope| {
                let line = format!("{query} = {}", answer(session, scope, &query));
                send.send((vec![query.clone()], vec![line])).unwrap();
            });
            lines[index] = receive.recv().unwrap().1.remove(0);
        }
    }
    lines
}

fn run(order: Order) {
    let mut total = 0;
    let mut passed = 0;
    let mut failures = Vec::new();
    for (name, source, expected) in FIXTURES {
        let expected: Vec<String> = expected
            .replace("\r\n", "\n")
            .lines()
            .map(str::to_owned)
            .collect();
        let actual = evaluate(source, order);
        let mut file_passed = 0;
        for index in 0..expected.len().max(actual.len()) {
            total += 1;
            let want = expected.get(index).map(String::as_str).unwrap_or("<no expected row>");
            let got = actual.get(index).map(String::as_str).unwrap_or("<no actual row>");
            println!("HANDWRITTEN {order:?} ROW {name}: {got}");
            if want == got {
                passed += 1;
                file_passed += 1;
            } else {
                failures.push(format!(
                    "{name} row {}:\n    expected: {want}\n    actual:   {got}",
                    index + 1
                ));
            }
        }
        println!(
            "HANDWRITTEN {order:?} {name}: {file_passed}/{} rows pass (expected file has {} rows, runner produced {})",
            expected.len().max(actual.len()),
            expected.len(),
            actual.len()
        );
    }
    println!(
        "HANDWRITTEN {order:?} TOTAL: {passed}/{total} rows pass, {} fail",
        failures.len()
    );
    for failure in &failures {
        println!("HANDWRITTEN {order:?} FAIL {failure}");
    }
    assert!(failures.is_empty(), "{} of {total} hand-written rows differ", failures.len());
}

#[test]
fn handwritten_rows_in_declaration_order_as_the_old_runner_ran_them() {
    run(Order::Declared);
}

#[test]
fn handwritten_rows_in_reverse_order() {
    run(Order::Reversed);
}

#[test]
fn handwritten_rows_one_fresh_session_per_query() {
    run(Order::Isolated);
}
