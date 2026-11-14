//! Source occurrences are observed by scheduled application producers. Canonical
//! applications and their retained decisions supply facts, never caller history.
use super::*;
use crate::cst::{nodes, position};
use crate::declarations::model::{Entity, FormalRole, Origin};
use crate::templates::{CandidateState, ReportCompletion, SelectionOutcome, Term};
use garns_values::{Constant, ConstantType, Scalar};
use std::collections::HashSet;

impl State<'_, '_> {
    pub(super) fn source_event_report(&self) -> Json {
        let mut applications = Vec::new();
        let mut selections = Vec::new();
        let mut rejections = Vec::new();
        let mut native = Vec::new();
        let mut app_seen = HashSet::new();
        let mut selection_seen = HashSet::new();
        let mut rejection_seen = HashSet::new();
        for event in self.session.source_application_events() {
            let Some((at, scope)) = self.session.report_source_site(event.site) else {
                continue;
            };
            let file = self.session.core.scope_file(scope);
            let (line, column) = position(at);
            let primary = event_symbol(self.session, event.receiver);
            let status = match event.completion {
                ReportCompletion::Started => "in_progress",
                ReportCompletion::Pending => "pending",
                ReportCompletion::Failed(_) => "failed",
                ReportCompletion::Resolved(term) if self.session.store.contains_dependent(term) => {
                    "pending"
                }
                ReportCompletion::Resolved(_) => "resolved",
            };
            let mut observed = json!({"file":file,"line":line,"column":column,"effects":event.effects,
                "caller_environment":format!("{:?}",event.environment),"receiver":format!("{:?}",event.receiver),"application":event.application.map(|term|format!("{term:?}")),
                "status":status,"failure":match event.completion {ReportCompletion::Failed(code)=>Some(code),_=>None},
                "bindings":[],"candidates":[]});
            observed["family"] = json!(primary.map(|symbol| symbol_uid(self.session, symbol)));
            observed["application_state"] =
                json!(event.application.map(
                    |application| match self.session.store.term(application) {
                        Term::Application { .. } => "bound",
                        Term::PendingApplication { .. } => "pending",
                        _ => "other",
                    }
                ));
            let mut bindings = Vec::new();
            for &(formal, argument) in &event.bindings {
                let value = self.session.uses.get(argument);
                let origin = self.session.uses.origin(value.site);
                bindings.push(json!({"formal":self.session.core.symbol(formal).name,
                    "kind":formal_kind(self.session,formal),"argument":term_uid(self.session,value.term),
                    "instance":term_instance(self.session,value.term)}));
                observed["bindings"].as_array_mut().unwrap().push(json!({"formal":symbol_uid(self.session,formal),
                    "argument":term_uid(self.session,value.term),"site":{"file":origin.file,"line":origin.line,"column":origin.column}}));
            }
            observed["source_rule"] = json!(self.session.core.grammar().rule(at));
            let syntax_projection = matches!(
                self.session.core.grammar().rule(at),
                "optional_generic" | "prefix_optional" | "argument_optional"
            );
            let requested = !syntax_projection
                && (primary
                    .is_some_and(|symbol| !self.session.core.symbol(symbol).formals.is_empty())
                    || authored_bracket(self.session.core.grammar(), at));
            let bound = event.application.is_some_and(|application| {
                matches!(
                    self.session.store.term(application),
                    Term::Application { .. }
                )
            });
            // Speculative source work is rolled back by the reference. Retain
            // its observations only in the explicitly marked native audit.
            if event.effects && requested && bound {
                if let Some(primary) = primary {
                    unique_push(
                        &mut applications,
                        &mut app_seen,
                        json!({"file":file,"line":line,
                        "template":symbol_uid(self.session,primary),"bindings":bindings}),
                    );
                }
            }
            if let Some(application) = event.application {
                if let Some((_, decision)) = self
                    .session
                    .application_decisions()
                    .find(|(term, _)| *term == application)
                {
                    let family = symbol_uid(self.session, decision.primary);
                    let arguments = application_arguments(self.session, application);
                    for candidate in &decision.candidates {
                        let stage = match candidate.state {
                            CandidateState::PatternRejected => "pattern",
                            CandidateState::AdmissionRejected => "admission",
                            CandidateState::ReplayRejected => "replay",
                            CandidateState::GuardRejected => "guard",
                            CandidateState::Pending => "pending",
                            CandidateState::Viable => "viable",
                        };
                        let detail = self
                            .session
                            .source_candidate_match_reason(application, candidate.candidate);
                        observed["candidates"].as_array_mut().unwrap().push(json!({"candidate":symbol_uid(self.session,candidate.candidate),
                            "state":stage,"failure":candidate.failure,"match_reason":detail,"needed_for_choice":candidate.needed_for_choice}));
                        if event.effects
                            && requested
                            && candidate.failure.is_none()
                            && !matches!(
                                candidate.state,
                                CandidateState::Pending | CandidateState::Viable
                            )
                        {
                            let (kind, reason) = match candidate.state {
                                CandidateState::PatternRejected => {
                                    ("pattern", "specialization pattern does not match")
                                }
                                CandidateState::GuardRejected => {
                                    ("substitution", "candidate requirement is false")
                                }
                                _ => (
                                    "substitution",
                                    "substituted candidate requirement does not match",
                                ),
                            };
                            unique_push(
                                &mut rejections,
                                &mut rejection_seen,
                                json!({"family":family,"candidate":symbol_uid(self.session,candidate.candidate),
                                "reason":reason,"kind":kind,"file":file,"line":line,"column":column,
                                "arguments":arguments.iter().map(|term|term_identity(self.session,*term,&mut HashSet::new())).collect::<Vec<_>>(),
                                "instance":term_instance(self.session,event.receiver)}),
                            );
                        }
                    }
                    let has_selection = !decision.candidates.is_empty()
                        || self
                            .session
                            .core
                            .symbol(decision.primary)
                            .declaration()
                            .is_some_and(|declaration| declaration.declaration_only)
                        || matches!(
                            self.session.store.term(event.receiver),
                            Term::FamilyView { .. }
                        );
                    if event.effects && requested && has_selection {
                        let selected = match decision.outcome {
                            SelectionOutcome::Primary => Some(decision.primary),
                            SelectionOutcome::Selected(symbol) => Some(symbol),
                            _ => None,
                        };
                        if let Some(selected) = selected {
                            unique_push(
                                &mut selections,
                                &mut selection_seen,
                                json!({"family":family,"selected":symbol_uid(self.session,selected),"file":file,"line":line,
                                "arguments":arguments.iter().map(|term|term_uid(self.session,*term)).collect::<Vec<_>>()}),
                            );
                        }
                    }
                }
            }
            native.push(observed);
        }
        json!({"template_applications":applications,"selection_trace":selections,"candidate_rejections":rejections,
            "native_source_application_events":native,
            "source_event_capabilities":{"template_applications":"actual_bound_source_occurrences","selection_trace":"actual_completed_source_selections",
                "candidate_rejections":"actual_source_candidate_states","soft_failure_detail":"retained_stage_and_match_reason",
                "pending_bindings":"explicit_native_events_without_fabricated_bindings"}})
    }
}

fn unique_push(values: &mut Vec<Json>, seen: &mut HashSet<String>, value: Json) {
    if seen.insert(value.to_string()) {
        values.push(value);
    }
}

fn authored_bracket(grammar: crate::cst::Grammar<'_>, at: &Value) -> bool {
    let mut pending = vec![at];
    while let Some(at) = pending.pop() {
        if matches!(
            grammar.rule(at),
            "bracket_arguments" | "argument_list" | "optional_generic"
        ) {
            return true;
        }
        pending.extend(nodes(at));
    }
    false
}

fn symbol_uid(session: &Session<'_>, symbol: SymbolId) -> String {
    let view = session.core.symbol(symbol);
    let (file, offset) = match view.origin {
        Origin::Builtin => ("<builtin>".into(), 0),
        Origin::Node { node, .. } => (
            session.core.note(symbol).file,
            match node {
                Value::Tree(node) => node.span.map_or(0, |span| span.start.offset),
                Value::Token(token) => token.span.start.offset,
            },
        ),
    };
    format!("{file}:{offset}:{}:{}", view.kind().as_str(), view.name)
}

fn formal_kind(session: &Session<'_>, formal: SymbolId) -> &'static str {
    match &session.core.symbol(formal).entity {
        Entity::Formal(view) => match view.role {
            FormalRole::Tagged(kind) => kind.as_str(),
            FormalRole::Module => "module",
            FormalRole::Family { .. } => "family",
            FormalRole::Pack => "pack",
        },
        _ => "unknown",
    }
}

fn event_symbol(session: &Session<'_>, mut term: TermId) -> Option<SymbolId> {
    loop {
        term = session.store.unalias(term);
        match *session.store.term(term) {
            Term::Nominal { symbol, .. }
            | Term::Bound { symbol, .. }
            | Term::Family { symbol, .. }
            | Term::Variable { symbol, .. }
            | Term::FamilyVariable { symbol, .. } => return Some(symbol),
            Term::FamilyView { family, .. }
            | Term::Application { family, .. }
            | Term::PendingApplication { family, .. } => term = family,
            Term::Declared { reference, .. } | Term::Surface(reference) => term = reference,
            Term::Component { definition, .. } => term = definition,
            _ => return None,
        }
    }
}

fn application_arguments(session: &Session<'_>, term: TermId) -> Vec<TermId> {
    match session.store.term(term) {
        Term::Application { arguments, .. } => session.store.elements(*arguments).collect(),
        _ => Vec::new(),
    }
}

fn term_uid(session: &Session<'_>, term: TermId) -> Option<String> {
    if let Some(value) = session.constant_value(term) {
        return Some(format!("constant:{}", constant_key(value)));
    }
    match *session.store.term(session.store.unalias(term)) {
        Term::Declared { reference, .. } | Term::Surface(reference) => term_uid(session, reference),
        Term::Component { .. } => session
            .component_view_context(term)
            .map(|(symbol, _, _)| symbol_uid(session, symbol)),
        Term::Application { .. } => session
            .published_application(term)
            .map(|(symbol, _)| symbol_uid(session, symbol))
            .or_else(|| event_symbol(session, term).map(|symbol| symbol_uid(session, symbol))),
        _ => event_symbol(session, term).map(|symbol| symbol_uid(session, symbol)),
    }
}

fn term_instance(session: &Session<'_>, term: TermId) -> Vec<String> {
    let term = session.store.unalias(term);
    let instance = match *session.store.term(term) {
        Term::Component { instance, .. } => Some(instance),
        Term::Bound { environment, .. } | Term::Family { environment, .. } => {
            session.store.environment_instance(environment)
        }
        Term::Declared { reference, .. } | Term::Surface(reference) => {
            return term_instance(session, reference);
        }
        Term::Application { .. } => session
            .published_application(term)
            .and_then(|(_, environment)| session.store.environment_instance(environment)),
        _ => None,
    };
    let mut sites = instance
        .map(|instance| {
            session
                .store
                .creation_sites(session.store.instance_key(instance).creation)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    sites.reverse();
    sites
        .into_iter()
        .map(|site| symbol_uid(session, site))
        .collect()
}

fn term_identity(session: &Session<'_>, term: TermId, active: &mut HashSet<TermId>) -> Json {
    let term = session.store.unalias(term);
    let uid = term_uid(session, term);
    if !active.insert(term) {
        return json!(["recursive", uid, term_instance(session, term), false]);
    }
    let mut surface = false;
    let mut inner = term;
    loop {
        match *session.store.term(inner) {
            Term::Declared { reference, .. } => inner = session.store.unalias(reference),
            Term::Surface(reference) => {
                surface = true;
                inner = session.store.unalias(reference);
            }
            _ => break,
        }
    }
    let symbol = event_symbol(session, inner);
    let environment = match *session.store.term(inner) {
        Term::Component { .. } => session
            .component_view_context(inner)
            .map(|(_, environment, _)| environment),
        Term::Bound { environment, .. } | Term::Family { environment, .. } => Some(environment),
        Term::Application { .. } => session
            .published_application(inner)
            .map(|(_, environment)| environment)
            .or_else(|| session.published_application_environment(inner)),
        _ => None,
    };
    let mut env = Vec::new();
    if let (Some(mut environment), Some(symbol)) = (environment, symbol) {
        let mut allowed = session
            .core
            .symbol(symbol)
            .formals
            .iter()
            .copied()
            .collect::<HashSet<_>>();
        let mut scope = Some(session.core.symbol(symbol).scope);
        while let Some(current) = scope {
            let view = session.core.scope(current);
            if let crate::declarations::model::ScopeRole::Owned(owner) = view.role {
                allowed.extend(session.core.symbol(owner).formals.iter().copied());
            }
            scope = view.parent;
        }
        let mut seen = HashSet::new();
        loop {
            for &(formal, value) in session.store.bindings(environment) {
                if allowed.contains(&formal) && seen.insert(formal) {
                    env.push(json!([
                        symbol_uid(session, formal),
                        term_identity(session, value, active)
                    ]));
                }
            }
            let Some(parent) = session.store.parent_environment(environment) else {
                break;
            };
            environment = parent;
        }
        env.sort_by_key(|value| value[0].as_str().unwrap_or("").to_owned());
    }
    let arguments = application_arguments(session, inner)
        .into_iter()
        .map(|term| term_identity(session, term, active))
        .collect::<Vec<_>>();
    active.remove(&term);
    json!([
        uid,
        term_instance(session, term),
        surface,
        env,
        arguments,
        null
    ])
}

fn python_repr(value: &str) -> String {
    let quote = if value.contains('\'') && !value.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut result = String::from(quote);
    for ch in value.chars() {
        match ch {
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            ch if ch == quote => {
                result.push('\\');
                result.push(ch);
            }
            ch if nonprinting(ch) => {
                let code = ch as u32;
                if code <= 0xff {
                    result.push_str(&format!("\\x{code:02x}"));
                } else if code <= 0xffff {
                    result.push_str(&format!("\\u{code:04x}"));
                } else {
                    result.push_str(&format!("\\U{code:08x}"));
                }
            }
            ch => result.push(ch),
        }
    }
    result.push(quote);
    result
}

fn nonprinting(ch: char) -> bool {
    // Rust's debug formatter escapes a leading combining mark to protect the
    // opening quote. Python repr does not; a printable prefix asks only about
    // the character's own printability, without that quote-specific rule.
    let mut bytes = [0; 5];
    bytes[0] = b'a';
    let length = ch.encode_utf8(&mut bytes[1..]).len();
    let text = std::str::from_utf8(&bytes[..1 + length]).expect("encoded scalar and ASCII prefix");
    let mut escaped = text.escape_debug();
    escaped.next();
    ch.is_control()
        || escaped.next() == Some('\\')
            && escaped.next() == Some('u')
            && escaped.next() == Some('{')
}

fn constant_type_key(ty: ConstantType) -> String {
    let (kind, name) = match ty.scalar {
        Scalar::Text => ("STRING", "string"),
        Scalar::Integer => ("INTEGER", "integer"),
        Scalar::Boolean => ("BOOLEAN", "boolean"),
    };
    let mut result = format!("<ValueKind.{kind}: '{name}'>");
    for _ in 0..ty.lists {
        result = format!("('list', {result})");
    }
    result
}

fn constant_key(value: &Constant) -> String {
    match value {
        Constant::Text(text) => format!("('string', {})", python_repr(text.as_str())),
        Constant::Integer(integer) => {
            let hex = integer.to_str_radix(16);
            format!(
                "('integer', {})",
                if let Some(number) = hex.strip_prefix('-') {
                    format!("-0x{number}")
                } else {
                    format!("0x{hex}")
                }
            )
        }
        Constant::Boolean(value) => {
            format!("('boolean', {})", if *value { "True" } else { "False" })
        }
        Constant::List(list) => {
            let mut values = list
                .items()
                .iter()
                .map(constant_key)
                .collect::<Vec<_>>()
                .join(", ");
            if list.items().len() == 1 {
                values.push(',');
            }
            format!(
                "('list', {}, ({values}))",
                constant_type_key(list.element())
            )
        }
    }
}
