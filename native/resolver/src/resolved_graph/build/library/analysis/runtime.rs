//! Check runtime predicates in library and selected frames. Runtime
//! validation inputs are values of the underlying type, never constants.
use super::*;
use garns_values::validity::{ValidType, addition_types};
mod composed;
mod expressions;
mod indexing;
mod operation;
mod operators;
mod policy;
mod protocol;
mod query;
mod selections;
use crate::declarations::{kinds::ParameterKind, model::FormalRole};

type Usage<'a> = (SymbolId, &'a Value, &'a Value);
#[derive(Default)]
pub(in crate::resolved_graph::build::library) struct Derived<'a> {
    results: Map<(SymbolId, EnvironmentId), Option<Operand>>,
    pub(super) uses: Map<(SymbolId, EnvironmentId), Vec<Usage<'a>>>,
}

// Concrete bindings with the same declaration can still have distinct
// arguments. Preserve the term for comparison and the symbol for publication.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Operand {
    Known(SymbolId),
    Applied(SymbolId, TermId),
    Row(SymbolId, EnvironmentId),
    // An open arm may force an exact integer literal to Float64.
    NumericChoice,
    Pending,
}

impl Operand {
    pub(super) fn symbol(self) -> Option<SymbolId> {
        match self {
            Self::Known(s) | Self::Applied(s, _) => Some(s),
            Self::Row(..) | Self::Pending | Self::NumericChoice => None,
        }
    }
}

#[derive(Default)]
struct Expression<'a> {
    operation_condition: bool,
    assignment: bool,
    operator_error: Option<String>,
    resource_row: Option<rows::Row>,
    // Preserve pre-erasure terms for direct query paths only.
    query_parameters: BTreeMap<String, TermId>,
    query_paths: BTreeMap<usize, (TermId, EnvironmentId)>,
    parameters: BTreeMap<String, Operand>,
    sources: Vec<(&'a Value, TermId)>,
    read: Option<query::Read>,
    nested: Vec<query::Read>,
    presence: BTreeMap<usize, Operand>,
    guarded: Option<(String, TermId)>,
    annotations: RuntimeTypes,
    pending: bool,
    input: Option<TermId>,
    rule_calls: Vec<Usage<'a>>,
    policy_calls: Vec<(&'a Value, Option<TermId>)>,
    lists: BTreeMap<usize, Option<TermId>>,
}

impl<'a> Library<'a> {
    // A named derived declaration is a parameterless callable. A record
    // member can also read its sibling fields in the selected frame.
    fn derived_body(&mut self, id: SymbolId, env: EnvironmentId) {
        let core = &self.session.core;
        let s = core.symbol(id);
        let at = s.origin.node().unwrap();
        let g = core.grammar();
        let scope = s.scope;
        if !calls::simple_derived(&self.session, at) {
            self.fail(
                id,
                at,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "expected a simple derived name",
            );
            return;
        }
        let Some(body) = after_token(at, "=") else {
            self.fail(id, at, "E_TYPE", "missing derived expression");
            return;
        };
        let mut facts = Expression::default();
        let declared = if let Some(ty) = after_token(at, ":") {
            let Some(t) = self.checked_term(id, ty, scope, env) else {
                return;
            };
            Some(t)
        } else {
            None
        };
        if let Some(set) = g
            .first(body, "set_literal")
            .filter(|_| nodes(body).count() == 1)
        {
            let Some((family, args)) = declared.and_then(|t| self.builtin_application(t)) else {
                self.fail(id, set, "E_TYPE", "expected a declared set type");
                return;
            };
            let item = self.session.store.element(args, 0);
            let text = self.session.core.intrinsic("Text").map(Operand::Known);
            if Some(family) != self.session.core.intrinsic("set")
                || item.and_then(|t| self.runtime_operand(t, env)) != text
            {
                self.fail(id, set, "E_TYPE", "expected set[Text]");
                return;
            }
            for part in nodes(set) {
                if g.first(part, "string").is_none()
                    || nodes(part).count() != 1
                    || self
                        .runtime_type(id, env, part, &BTreeMap::new(), &mut facts)
                        .ok()
                        != text
                {
                    self.fail(id, part, "E_TYPE", "expected a Text literal in derived set");
                    return;
                }
            }
            self.derived.results.insert(
                (id, env),
                declared.and_then(|t| self.derived_operand(t, env)),
            );
            self.retained.runtime.insert((id, env), facts.annotations);
            return;
        }
        if self.null_literal(body) {
            match declared.and_then(|t| self.derived_operand(t, env)) {
                Some(Operand::Pending) => {
                    let note = self.session.core.note(id);
                    self.obligation(id, body, "derived", None, &json!({"file":note.file}));
                }
                Some(expected @ Operand::Applied(_, ty))
                    if self.optional_operand(expected, env).is_some() =>
                {
                    self.derived.results.insert((id, env), Some(expected));
                    facts.annotations.derived_result = Some(ty);
                    self.retained.runtime.insert((id, env), facts.annotations);
                }
                _ => self.fail(id, body, "E_TYPE", "null needs an optional result type"),
            }
            return;
        }
        let result = match self.runtime_type(id, env, body, &BTreeMap::new(), &mut facts) {
            Ok(t) => t,
            Err((site, code)) => {
                self.fail(id, site, code, "invalid derived expression");
                return;
            }
        };
        if let Some(t) = declared {
            if !self
                .composed_operand(t, env)
                .is_some_and(|expected| self.assignable(result, expected, env))
            {
                self.fail(
                    id,
                    body,
                    "E_TYPE",
                    "derived result does not match its declared type",
                );
                return;
            }
        }
        let output = declared
            .and_then(|t| self.composed_operand(t, env))
            .unwrap_or(result);
        self.derived.results.insert((id, env), Some(output));
        self.derived.uses.insert((id, env), facts.rule_calls);
        if (facts.pending || self.open_operand(output)) && !self.selected {
            let note = self.session.core.note(id);
            self.obligation(id, body, "derived", None, &json!({"file":note.file}));
        }
        self.retained.runtime.insert((id, env), facts.annotations);
    }

    // A constrained declaration is nominal. Use its own identity for
    // derived fields, even when its validation input has a scalar type.
    fn derived_operand(&self, t: TermId, env: EnvironmentId) -> Option<Operand> {
        let store = &self.session.store;
        let mut term = store.unalias(t);
        while let Term::Declared {
            transparent,
            target,
            reference,
        } = *store.term(term)
        {
            if !transparent {
                return self.runtime_operand(reference, env);
            }
            term = store.unalias(target);
        }
        self.runtime_operand(term, env)
    }

    pub(super) fn runtime_operand(&self, t: TermId, env: EnvironmentId) -> Option<Operand> {
        let store = &self.session.store;
        // Compare the carrier, as row() does for publication, but retain
        // the complete applied term even through multiple declared wrappers.
        let mut t = store.unalias(t);
        while let Term::Declared { target, .. } = *store.term(t) {
            t = store.unalias(target);
        }
        if store.category(t).is_some_and(|category| {
            !matches!(
                category,
                Category::Record | Category::Type | Category::Intent
            )
        }) {
            return None;
        }
        if let Term::Variable { domain, .. } = store.term(t)
            && ![Category::Type, Category::Intent, Category::Record]
                .into_iter()
                .any(|kind| domain.accepts(kind))
        {
            return None;
        }
        if !self.selected && store.contains_dependent(t) {
            return Some(Operand::Pending);
        }
        let (symbol, _) = self.row(t, env)?;
        Some(match store.term(t) {
            Term::Application { .. } | Term::Bound { .. } => Operand::Applied(symbol, t),
            _ => Operand::Known(symbol),
        })
    }

    fn carrier(&mut self, id: SymbolId, value: Operand, env: EnvironmentId) -> Operand {
        match value {
            Operand::Applied(_, t) => self.rule_operand(id, t, env).unwrap_or(value),
            Operand::Known(s)
                if matches!(
                    self.session.core.symbol(s).kind(),
                    Kind::Intent | Kind::Primitive | Kind::Format
                ) =>
            {
                let sym = self.session.core.symbol(s);
                let scope = sym.members().unwrap_or(sym.scope);
                let g = self.session.core.grammar();
                let site = sym.declaration().and_then(|d| d.declared_type).or_else(|| {
                    let property = g
                        .named(sym.origin.node()?, "primitive_property")
                        .find(|n| first_text(n) == Some("base"))?;
                    g.first(property, "path")
                });
                site.and_then(|base| self.checked_term(id, base, scope, env))
                    .and_then(|t| self.rule_operand(id, t, env))
                    .unwrap_or(value)
            }
            _ => value,
        }
    }

    fn null_literal(&self, mut value: &'a Value) -> bool {
        let g = self.session.core.grammar();
        while matches!(g.rule(value), "grouped" | "boolean_sequence") {
            let mut children = nodes(value);
            let (Some(child), None) = (children.next(), children.next()) else {
                return false;
            };
            value = child;
        }
        g.is(value, "null")
    }

    fn optional_operand(&mut self, expected: Operand, env: EnvironmentId) -> Option<Operand> {
        let Operand::Applied(_, t) = expected else {
            return None;
        };
        if !self.selected && self.session.store.contains_dependent(t) {
            let (family, args) = self.builtin_application(t)?;
            if Some(family) == self.session.core.intrinsic("optional") {
                return self.composed_operand(self.session.store.element(args, 0)?, env);
            }
            return None;
        }
        self.derived_operand(self.optional_payload(t)?, env)
    }

    // Only the receiving side can admit a present value. Comparisons
    // and the source operand keep their original types.
    fn assignable(&mut self, actual: Operand, mut expected: Operand, env: EnvironmentId) -> bool {
        let mut seen = HashSet::new();
        loop {
            if self.compatible(actual, expected) {
                return true;
            }
            if let Operand::Applied(_, ty) = expected
                && !self.selected
                && (!seen.insert(ty)
                    || (seen.len() > self.limit && self.session.store.contains_dependent(ty)))
            {
                return false;
            }
            let Some(inner) = self.optional_operand(expected, env) else {
                return false;
            };
            expected = inner;
        }
    }

    // A direct equality on two resolved local row paths can be proved
    // symbolically without choosing an instance for the enclosing module.
    fn proved_open_equality(&mut self, at: &'a Value, facts: &Expression<'a>) -> bool {
        let mut paths = nodes(at).map(|part| {
            facts.query_paths.get(&(std::ptr::from_ref(self.default_atom(part)) as usize)).copied()
        });
        let (Some(Some(a)), Some(Some(b)), None) = (paths.next(), paths.next(), paths.next()) else {
            return false;
        };
        for ((ty, frame), (other, bound)) in [(a, b), (b, a)] {
            if let Some(Operand::Known(carrier)) = self.declared_rule_carrier(ty, frame)
                && ((ty == other && frame == bound)
                    || self.runtime_operand(other, bound) == Some(Operand::Known(carrier)))
            {
                return true;
            }
        }
        false
    }

    fn query_scalar_pair(&mut self, id: SymbolId, at: &'a Value, facts: &Expression<'a>) -> bool {
        let mut terms = nodes(at).map(|part| {
            facts
                .query_paths
                .get(&(std::ptr::from_ref(self.default_atom(part)) as usize))
                .copied()
        });
        let (Some(Some(a)), Some(Some(b))) = (terms.next(), terms.next()) else {
            return false;
        };
        self.outward_scalar(id, a, b) || self.outward_scalar(id, b, a)
    }

    fn compatible(&self, left: Operand, right: Operand) -> bool {
        match (left, right) {
            (Operand::Row(target, frame), Operand::Applied(_, t))
            | (Operand::Applied(_, t), Operand::Row(target, frame)) => {
                self.endpoint(t, frame, false) == Some((target, frame))
            }
            (Operand::Pending, _) | (_, Operand::Pending) => true,
            (Operand::NumericChoice, Operand::Known(s))
            | (Operand::Known(s), Operand::NumericChoice) => ["Integer", "Float64"]
                .iter()
                .any(|n| self.session.core.intrinsic(n) == Some(s)),
            (Operand::Applied(_, a), Operand::Applied(_, b)) => self.compatible_applications(a, b),
            _ => left == right,
        }
    }

    pub(in crate::resolved_graph::build::library) fn check_runtime(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        library: Option<(&Json, usize)>,
    ) -> bool {
        let symbol = self.session.core.symbol(id);
        if let Some((_, depth)) = library
            && let Some(at) = symbol.origin.node()
            && let Some(body) = (match symbol.kind() {
                Kind::Intent | Kind::Type => after_token(at, "requires"),
                Kind::Predicate => after_token(at, "="),
                _ => None,
            })
            && !(symbol.kind() == Kind::Predicate && descendant_tokens(body).any(|t| t.text == "."))
            && calls::runtime_default(&self.session, symbol.scope, body)
            && first_text(body)
                .and_then(|name| self.session.core.lookup(name, symbol.scope))
                .and_then(|host| self.session.core.symbol(host).origin.node())
                .is_some_and(|decl| {
                    crate::cst::has_token(decl, "function")
                        || crate::cst::has_token(decl, "context")
                })
        {
            // Validate the direct host call in the same frame as selected analysis.
            self.call_sites(id, env, depth, &mut Walk::default());
            return true;
        }
        self.runtime_body(id, env, library, &mut Walk::default())
    }

    pub(super) fn runtime_body(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        library: Option<(&Json, usize)>,
        walk: &mut Walk,
    ) -> bool {
        let s = self.session.core.symbol(id);
        let at = s.origin.node().unwrap();
        let Some(body) = (match s.kind() {
            Kind::Predicate => after_token(at, "="),
            Kind::Intent | Kind::Type => after_token(at, "requires"),
            _ => None,
        }) else {
            return false;
        };
        let g = self.session.core.grammar();
        if !g.is(body, "boolean_sequence") {
            return false;
        }
        // Direct references to external callable slots need the usage walk.
        let words = descendant_tokens(body)
            .map(|t| t.text.as_str())
            .collect::<Vec<_>>();
        let projected = s.kind() == Kind::Predicate
            && words.contains(&".")
            && words.windows(2).filter(|w| w[1] == ".").all(|w| {
                g.first(at, "parameters").is_some_and(|ps| {
                    g.named(ps, "parameter")
                        .any(|p| first_text(p) == Some(w[0]))
                })
            });
        let existential = s.kind() == Kind::Predicate && g.first(body, "exists_expr").is_some();
        let protocol =
            s.kind() == Kind::Predicate && self.protocol_method(id, self.default_atom(body));
        let catalogue = s.kind() == Kind::Predicate
            && words.windows(4).any(|p| {
                p[1] == "."
                    && p[3] == "["
                    && self
                        .session
                        .core
                        .lookup(p[0], s.scope)
                        .is_some_and(|n| self.session.core.symbol(n).kind() == Kind::Target)
            });
        if !projected
            && !protocol
            && !catalogue
            && (library.is_none() || s.kind() != Kind::Predicate)
            && !existential
            && words.contains(&".")
            && (!words.contains(&"$") || is_call(&self.session, body))
        {
            return false;
        }
        let scope = s.members().unwrap_or(s.scope);
        if library.is_some()
            && s.kind() != Kind::Predicate
            && !words.contains(&"$")
            && !words.iter().any(|name| {
                self.session.core.lookup(name, scope).is_some_and(|n| {
                    matches!(&self.session.core.symbol(n).entity,
                    Entity::Formal(f) if f.role == FormalRole::Tagged(ParameterKind::Value))
                })
            })
            && !(words.len() == 1
                && self
                    .session
                    .core
                    .lookup(words[0], scope)
                    .is_some_and(|n| self.session.core.symbol(n).kind() == Kind::Predicate))
            && !words.windows(2).any(|pair| {
                pair[1] == "("
                    && self
                        .session
                        .core
                        .lookup(pair[0], scope)
                        .is_some_and(|n| self.session.core.symbol(n).kind() == Kind::Predicate)
            })
        {
            // Constant expressions use ordinary resolution.
            return false;
        }
        if words.windows(2).any(|pair| {
            pair[1] == "("
                && self.session.core.lookup(pair[0], scope).is_some_and(|n| {
                    let target = self.session.core.symbol(n);
                    matches!(target.kind(), Kind::Host | Kind::Task)
                        && ((s.kind() != Kind::Predicate && !words.contains(&"$"))
                            || (is_call(&self.session, body) && !projected)
                            || !target
                                .origin
                                .node()
                                .is_some_and(|site| crate::cst::has_token(site, "pure")))
                })
        }) {
            return false;
        }
        let base = s.declaration().and_then(|d| d.declared_type);
        let mut locals = BTreeMap::new();
        let mut retained = Expression::default();
        let params = self.parameters(id, env);
        if let Some(declared) = g.first(at, "parameters")
            && g.named(declared, "parameter").count() != params.len()
        {
            // Parameter resolution already diagnosed the missing type.
            return true;
        }
        if let Some((fact, depth)) = library
            && let Some(declared) = g.first(at, "parameters")
        {
            // Each parameter has a checked term at this point. Its validation
            // owner may need a concrete visit even if the body ignores it.
            for (site, (_, term)) in g.named(declared, "parameter").zip(&params) {
                if let Some(ty) = after_token(site, ":") {
                    self.observe_applications(id, ty, "parameter", *term, depth, fact);
                }
            }
        }
        for (name, t) in &params {
            if let Some(target) = self.runtime_operand(*t, env) {
                if let Some(declared) = self.derived_operand(*t, env) {
                    retained.parameters.insert(name.clone(), declared);
                }
                locals.insert(name.as_str(), target);
            } else {
                self.fail(id, at, "E_TYPE", "expected predicate parameter type");
                return true;
            }
        }
        if let Some(ty) = base {
            let Some(t) = self.checked_term(id, ty, scope, env) else {
                return true;
            };
            let Some(target) = self.runtime_operand(t, env) else {
                self.fail(id, ty, "E_TYPE", "expected validation input type");
                return true;
            };
            locals.insert("$", target);
            retained.input = Some(t);
            // A host supplies a collection here, not the final predicate.
            // Check the slot and retain usage in the current consumer walk.
            let mut todo = vec![body];
            while let Some(node) = todo.pop() {
                if g.is(node, "comparison")
                    && crate::cst::has_token(node, "in")
                    && let Some(rhs) = nodes(node).nth(1)
                    && is_call(&self.session, rhs)
                {
                    match self.validation_list(id, env, rhs, walk) {
                        Ok(element) => {
                            retained
                                .lists
                                .insert(std::ptr::from_ref(rhs) as usize, element);
                        }
                        Err(code) => {
                            self.fail(id, rhs, code, "invalid validation list provider");
                            return true;
                        }
                    }
                }
                todo.extend(nodes(node));
            }
        }
        match self.runtime_type(id, env, body, &locals, &mut retained) {
            Ok(ty)
                if ty == Operand::Pending
                    || ty.symbol() == self.session.core.intrinsic("Boolean") =>
            {
                if self.session.core.symbol(id).kind() == Kind::Predicate {
                    self.predicate_reads.extend(retained.sources);
                }
                if let Some((fact, _)) = library {
                    if retained.pending {
                        self.obligation(id, body, "predicate", None, fact);
                    }
                } else {
                    for (host, site, call) in retained.rule_calls {
                        self.rule_call(id, env, host, site, call, walk);
                    }
                    self.retained
                        .runtime
                        .insert((id, env), retained.annotations);
                }
            }
            Ok(_) => self.fail(id, body, "E_TYPE", "expected Boolean predicate"),
            Err((at, code)) => {
                let message = match code {
                    "E_WORLD_DEPENDENCY" => "a module predicate cannot depend on a world",
                    "E_HOST_CONSTRUCTION" => "interfaces and contexts require a supplied binding",
                    "E_VALIDATION_INPUT" => "$ requires a validation input",
                    _ => "invalid runtime predicate expression",
                };
                self.fail(id, at, code, message);
            }
        }
        true
    }
    // Resource rules read the declared row but own their calls and diagnostics.
    pub(super) fn stored_rule(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        resource_row: Option<rows::Row>,
        expr: &'a Value,
        walk: Option<&mut Walk>,
    ) {
        let mut facts = Expression {
            resource_row,
            ..Expression::default()
        };
        let mut locals = BTreeMap::new();
        let bodies = if resource_row.is_none()
            && let Some((name, payload, ty, rhs)) = self.guarded_field(id, env, expr)
        {
            facts.guarded = Some((name.to_owned(), payload));
            locals.insert(name, ty);
            rhs
        } else {
            vec![expr]
        };
        let mut missing = None;
        let valid = bodies.into_iter().all(|body| {
            let result = self.runtime_type(id, env, body, &locals, &mut facts);
            if let Err((site, "E_NAME" | "E_MEMBER")) = result
                && self.session.core.grammar().is(site, "path")
                && std::ptr::eq(self.default_atom(body), site)
                && nodes(site).count() == 1
                && let Some(name) = first_text(site)
                && self.session.core.lookup(name, self.session.core.symbol(id).scope).is_none()
            {
                missing = Some((site, name));
            }
            matches!(result, Ok(Operand::Known(s)) if Some(s) == self.session.core.intrinsic("Boolean"))
                || matches!(result, Ok(Operand::Pending))
        });
        if let Some((site, name)) = missing {
            self.fail(
                id,
                site,
                "E_NAME",
                &format!("unknown record rule identifier '{name}'"),
            );
        } else if valid && facts.pending && !self.selected {
            let note = self.session.core.note(id);
            self.obligation(id, expr, "record rule", None, &json!({"file": note.file}));
        } else if !valid || facts.pending {
            self.fail(
                id,
                expr,
                "E_COLLECTION_TYPE",
                "expected a checked Boolean record rule",
            );
        } else if let Some(walk) = walk {
            for (host, site, call) in facts.rule_calls {
                self.rule_call(id, env, host, site, call, walk);
            }
        }
    }

    fn present_operand(&self, value: Operand, env: EnvironmentId) -> Option<Operand> {
        match value {
            Operand::Applied(_, t) => self.runtime_operand(self.optional_payload(t)?, env),
            Operand::Pending => Some(Operand::Pending),
            _ => None,
        }
    }

    fn null_guard(&self, expr: &'a Value) -> Option<(&'a str, &'a Value)> {
        let g = self.session.core.grammar();
        if !g.is(expr, "boolean_sequence") {
            return None;
        }
        let mut parts = nodes(expr);
        let guard = parts.next()?;
        let op = parts.next()?;
        let rhs = parts.next()?;
        if !g.is(guard, "comparison") {
            return None;
        }
        let mut tokens = descendant_tokens(guard).map(|t| t.text.as_str());
        let name = tokens.next()?;
        let comparison = match first_text(op) {
            Some("or") => "==",
            Some("and") => "!=",
            _ => return None,
        };
        tokens.eq([comparison, "null"]).then_some((name, rhs))
    }

    // Only the right side of absent(field) or <condition> can rely on
    // presence. Never extend that assumption to a sibling rule or field.
    fn guarded_field(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        expr: &'a Value,
    ) -> Option<(&'a str, TermId, Operand, Vec<&'a Value>)> {
        let g = self.session.core.grammar();
        let mut expr = expr;
        while matches!(g.rule(expr), "grouped" | "boolean_sequence") && nodes(expr).count() == 1 {
            expr = nodes(expr).next()?;
        }
        let mut parts = nodes(expr);
        let guard = parts.next()?;
        let op = parts.next()?;
        if first_text(op) != Some("or") {
            return None;
        }
        // In a flat disjunction every later arm is reached only when
        // the absence test was false. Do not cross a mixed operator.
        let mut rhs = vec![parts.next()?];
        while let Some(next) = parts.next() {
            if first_text(next) != Some("or") {
                return None;
            }
            rhs.push(parts.next()?);
        }
        let name = if let Some((name, _)) = self.null_guard(expr) {
            name
        } else {
            let mut words = descendant_tokens(guard).map(|t| t.text.as_str());
            if words.next()? != "absent" || words.next()? != "(" {
                return None;
            }
            let name = words.next()?;
            if !words.eq([")"]) {
                return None;
            }
            let core = &self.session.core;
            let function = core.lookup("absent", core.symbol(id).members()?)?;
            if core.symbol(function).kind() != Kind::BuiltinFunction {
                return None;
            }
            name
        };
        let t = self.field_term(id, (id, env), name)?;
        let store = &self.session.store;
        let (family, arguments) = match store.term(store.unalias(t)) {
            Term::Application {
                family, arguments, ..
            } => (*family, *arguments),
            Term::PendingApplication { family, segments } if !self.selected => {
                let [crate::templates::Segment::Known(pack)] = &segments[..] else {
                    return None;
                };
                (*family, *pack)
            }
            _ => return None,
        };
        let Term::Family { symbol, .. } = *store.term(family) else {
            return None;
        };
        if Some(symbol) != self.session.core.intrinsic("optional") {
            return None;
        }
        let payload = store.elements(arguments).next()?;
        Some((name, payload, self.rule_operand(id, payload, env)?, rhs))
    }

    // Intent fields still have their declared identity for equality. For
    // scalar operations follow the carrier in its own selected environment.
    // Only a direct, public intent with a closed scalar carrier can prove
    // operations such as length or ordering against literals. compare_fields
    // still compares the original terms, including their distinct owners.
    fn declared_rule_carrier(&mut self, t: TermId, env: EnvironmentId) -> Option<Operand> {
        let member = self.public_constraint_member(self.session.store.unalias(t), env)?;
        let s = self.session.core.symbol(member);
        if s.kind() != Kind::Intent || !s.formals.is_empty() {
            return None;
        }
        let base = s.declaration()?.declared_type?;
        let scalar = self.session.resolve_scheduled(base, s.members().unwrap_or(s.scope), env).ok()?;
        let (symbol, _) = self.row(scalar, env)?;
        if !["Text", "Integer"].iter().any(|name| self.session.core.intrinsic(name) == Some(symbol)) {
            return None;
        }
        Some(Operand::Known(symbol))
    }

    pub(super) fn rule_operand(
        &mut self,
        id: SymbolId,
        mut t: TermId,
        mut env: EnvironmentId,
    ) -> Option<Operand> {
        let mut seen = HashSet::new();
        while let Some((owner, bound)) = self.row(t, env) {
            let symbol = self.session.core.symbol(owner);
            if !matches!(symbol.kind(), Kind::Intent | Kind::Primitive | Kind::Format) {
                break;
            }
            if !seen.insert(owner) {
                return None;
            }
            let g = self.session.core.grammar();
            let base = symbol.declaration()?.declared_type.or_else(|| {
                let property = g
                    .named(symbol.origin.node()?, "primitive_property")
                    .find(|n| first_text(n) == Some("base"))?;
                g.first(property, "path")
            })?;
            t = self.checked_term(id, base, symbol.members().unwrap_or(symbol.scope), bound)?;
            env = bound;
        }
        self.runtime_operand(t, env)
    }

    // Equality and membership compare declared fields before scalar
    // operations erase their intent identity. Ignore literals here.
    fn compare_fields(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        paths: impl Iterator<Item = (&'a str, &'a Value)>,
        facts: &mut Expression<'a>,
    ) -> Result<(), (&'a Value, &'static str)> {
        let mut expected = None;
        for (name, path) in paths {
            let term = if nodes(path).count() == 2 {
                self.relationship_key(id, env, path)
                    .ok_or((path, "E_MEMBER"))?
                    .0
            } else if let Some((guarded, payload)) = &facts.guarded
                && guarded == name
            {
                *payload
            } else {
                self.field_term(id, facts.resource_row.unwrap_or((id, env)), name)
                    .ok_or((at, "E_MEMBER"))?
            };
            let left = *expected.get_or_insert(term);
            if left != term {
                if !self.selected
                    && (self.session.store.contains_dependent(left)
                        || self.session.store.contains_dependent(term))
                {
                    facts.pending = true;
                    if !self.session.store.contains_dependent(term) {
                        expected = Some(term);
                    }
                } else {
                    return Err((at, "E_TYPE"));
                }
            }
        }
        Ok(())
    }

    fn variant_operand(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        term: TermId,
    ) -> Option<Operand> {
        let (symbol, environment) = self.retain_variant(id, env, at, term)?;
        if environment == self.session.store.empty_environment() {
            return Some(Operand::Known(symbol));
        }
        let ty = self.session.store.intern(Term::Bound {
            symbol,
            environment,
            category: Category::Type,
        });
        Some(Operand::Applied(symbol, ty))
    }

    fn runtime_type(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        locals: &BTreeMap<&str, Operand>,
        facts: &mut Expression<'a>,
    ) -> Result<Operand, (&'a Value, &'static str)> {
        let core = &self.session.core;
        let g = core.grammar();
        let sym = core.symbol(id);
        let scope = sym.members().unwrap_or(sym.scope);
        let record = matches!(sym.kind(), Kind::Record | Kind::Trait) || facts.resource_row.is_some();
        let boolean = Operand::Known(core.intrinsic("Boolean").ok_or((at, "E_INTERNAL"))?);
        let integer = Operand::Known(core.intrinsic("Integer").ok_or((at, "E_INTERNAL"))?);
        let text = Operand::Known(core.intrinsic("Text").ok_or((at, "E_INTERNAL"))?);
        let key = std::ptr::from_ref(at) as usize;
        if sym.kind() == Kind::Derived
            && !matches!(
                g.rule(at),
                "path"
                    | "string"
                    | "true"
                    | "false"
                    | "number"
                    | "sum"
                    | "concatenation"
                    | "product"
                    | "grouped"
                    | "negate"
                    | "comparison"
                    | "conditional"
                    | "boolean_sequence"
            )
        {
            return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
        }
        if sym.kind() == Kind::Derived && g.is(at, "boolean_sequence") && nodes(at).count() != 1 {
            return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
        }
        let condition = facts.operation_condition || facts.read.is_some()
            || matches!(
                sym.kind(),
                Kind::Target
                    | Kind::Record
                    | Kind::Trait
                    | Kind::Predicate
                    | Kind::Type
                    | Kind::Intent
                    | Kind::Query
                    | Kind::Question
                    | Kind::Derived
                    | Kind::Field
            );
        if condition && g.is(at, "comparison") {
            let mut operators = crate::cst::child_tokens(at);
            if nodes(at).count() != 2
                || !matches!(
                    operators.next().map(|t| t.text.as_str()),
                    Some("==" | "!=" | "<" | "<=" | ">" | ">=" | "in")
                )
                || operators.next().is_some()
            {
                return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
            }
        }
        let direct_field = |mut n: &'a Value| {
            while matches!(g.rule(n), "grouped" | "boolean_sequence") && nodes(n).count() == 1 {
                n = nodes(n).next()?;
            }
            if !g.is(n, "path") || nodes(n).count() != 1 {
                return None;
            }
            first_text(n)
        };
        let record_path = |mut n: &'a Value| {
            while matches!(g.rule(n), "grouped" | "boolean_sequence") && nodes(n).count() == 1 {
                n = nodes(n).next()?;
            }
            if !g.is(n, "path")
                || !(nodes(n).count() == 1
                    || (nodes(n).count() == 2 && nodes(n).nth(1).and_then(first_text) == Some(".")))
            {
                return None;
            }
            Some((first_text(n)?, n))
        };
        if g.is(at, "boolean_sequence")
            && let Some(input) = facts.input
            && let Some(rhs) = self.guarded_exact(id, env, at, input)
        {
            let mut inner = locals.clone();
            inner.insert(
                "$",
                Operand::Known(
                    self.session
                        .core
                        .intrinsic("ExactNumber")
                        .ok_or((at, "E_TYPE"))?,
                ),
            );
            let actual = self.runtime_type(id, env, rhs, &inner, facts)?;
            if !self.compatible(actual, boolean) {
                return Err((rhs, "E_TYPE"));
            }
            return Ok(boolean);
        }
        let core = &self.session.core;
        let sym = core.symbol(id);
        let ty = match g.rule(at) {
            "conditional" if matches!(sym.kind(), Kind::Derived | Kind::Field) => {
                self.conditional(id, env, at, locals, facts)?
            }
            "true" | "false" => boolean,
            "number" if first_text(at).is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit())) => {
                integer
            }
            "string" => {
                let value = string_constant(at).ok_or((at, "E_CONSTANT_INVALID_VALUE"))?;
                facts.annotations.strings.insert(key, value);
                text
            }
            "exists_expr" if facts.operation_condition || facts.read.is_some() || sym.kind() == Kind::Predicate => {
                let source = g.first(at, "path").ok_or((at, "E_TYPE"))?;
                let alias = g
                    .first(at, "name")
                    .and_then(first_text)
                    .ok_or((at, "E_NAME"))?;
                let bound = |name: &str| {
                    locals.contains_key(name)
                        || name == "row"
                        || facts.read.as_ref().is_some_and(|r| r.alias == name)
                        || facts.nested.iter().any(|r| r.alias == name)
                };
                if first_text(source).is_some_and(bound) {
                    return Err((source, "E_MEMBER"));
                }
                if bound(alias) {
                    return Err((at, "E_DUPLICATE"));
                }
                let (term, read) = self.read_source(id, env, source, alias)?;
                if self.selected && self.checked_graph_source(id, env, source, term).is_none() {
                    return Err((source, "E_MEMBER"));
                }
                let predicate = after_token(at, "where").ok_or((at, "E_TYPE"))?;
                facts.nested.push(read);
                facts.sources.push((source, term));
                let result = self.runtime_type(id, env, predicate, locals, facts);
                facts.nested.pop();
                if !self.compatible(result?, boolean) {
                    return Err((predicate, "E_TYPE"));
                }
                boolean
            }
            "supports_expr" if !self.selected && sym.kind() == Kind::Predicate => {
                let expr = nodes(at).next().ok_or((at, "E_TYPE"))?;
                self.runtime_type(id, env, expr, locals, facts)?;
                boolean
            }
            "postfix"
                if !self.selected
                    && sym.kind() == Kind::Predicate
                    && g.first(at, "list_literal").is_some() =>
            {
                let mut parts = nodes(at);
                let item = self.literal_element(id, env, parts.next().unwrap(), locals, facts)?;
                self.index_steps(id, env, parts, item, locals, facts)?
            }
            "every_expr"
                if record
                    || sym.kind() == Kind::Predicate
                    || facts.input.is_some() =>
            {
                let name = g
                    .first(at, "name")
                    .and_then(first_text)
                    .ok_or((at, "E_NAME"))?;
                let collection = after_token(at, "in").ok_or((at, "E_TYPE"))?;
                let literal = self.default_atom(collection);
                let element = if (!self.selected || facts.input.is_some()) && g.is(literal, "list_literal") {
                    self.literal_element(id, env, literal, locals, facts)?
                } else {
                    match self.runtime_type(id, env, collection, locals, facts)? {
                        Operand::Pending => Operand::Pending,
                        Operand::Applied(_, term) => {
                            let (family, args) = self
                                .builtin_application(term)
                                .ok_or((collection, "E_TYPE"))?;
                            if !["list", "set"]
                                .iter()
                                .any(|n| Some(family) == self.session.core.intrinsic(n))
                            {
                                return Err((collection, "E_TYPE"));
                            }
                            let item = self
                                .session
                                .store
                                .elements(args)
                                .next()
                                .ok_or((collection, "E_TYPE"))?;
                            self.runtime_operand(item, env)
                                .ok_or((collection, "E_TYPE"))?
                        }
                        _ => return Err((collection, "E_TYPE")),
                    }
                };
                let mut body = locals.clone();
                if body.insert(name, element).is_some()
                    || (record
                        && self
                            .session
                            .core
                            .symbol(id)
                            .members()
                            .is_some_and(|s| self.session.core.names(s).contains(name)))
                {
                    return Err((at, "E_DUPLICATE"));
                }
                let block = g.first(at, "condition_block").ok_or((at, "E_TYPE"))?;
                for part in nodes(block) {
                    let t = self.runtime_type(id, env, part, &body, facts)?;
                    if !self.compatible(t, boolean) {
                        return Err((part, "E_TYPE"));
                    }
                }
                boolean
            }
            "postfix" if facts.input.is_some() => {
                let mut parts = nodes(at);
                let root = parts.next().ok_or((at, "E_TYPE"))?;
                if !g.is(root, "validation_input") {
                    return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
                }
                let mut receiver = facts.input.ok_or((at, "E_TYPE"))?;
                for step in parts {
                    let mut tokens = descendant_tokens(step);
                    let (Some(dot), Some(field), None) =
                        (tokens.next(), tokens.next(), tokens.next())
                    else {
                        return Err((step, "E_MEMBER"));
                    };
                    if dot.text != "." {
                        return Err((step, "E_MEMBER"));
                    }
                    if !self.selected && self.session.store.contains_dependent(receiver) {
                        facts.pending = true;
                        return Ok(Operand::Pending);
                    }
                    let member = self
                        .session
                        .executable_member(receiver, step, scope, env, &field.text)
                        .map_err(|_| (step, "E_MEMBER"))?;
                    let (child, frame) = self.row(member, env).ok_or((step, "E_MEMBER"))?;
                    let decl = self.session.core.symbol(child);
                    if decl.kind() != Kind::Field {
                        return Err((step, "E_MEMBER"));
                    }
                    let ty = decl
                        .declaration()
                        .and_then(|d| d.declared_type)
                        .ok_or((step, "E_TYPE"))?;
                    receiver = self
                        .checked_term(id, ty, decl.scope, frame)
                        .ok_or((step, "E_TYPE"))?;
                    facts
                        .annotations
                        .targets
                        .insert(std::ptr::from_ref(step) as usize, child);
                }
                self.runtime_operand(receiver, env).ok_or((at, "E_TYPE"))?
            }
            "validation_input" => *locals.get("$").ok_or((at, "E_VALIDATION_INPUT"))?,
            "path" => {
                let name = first_text(at).ok_or((at, "E_NAME"))?;
                if sym.kind() == Kind::Predicate
                    && (!self.selected
                        || self.protocol_method(id, at)
                        || (nodes(at).count() == 4
                            && self.session.core.lookup(name, scope).is_some_and(|n| {
                                self.session.core.symbol(n).kind() == Kind::Target
                            })))
                    && let Some(ty) = self.protocol_path(id, env, at, locals, facts)?
                {
                    return Ok(ty);
                }
                let core = &self.session.core;
                let sym = core.symbol(id);
                if let Some(read) =
                    facts
                        .nested
                        .iter()
                        .rev()
                        .find(|r| name == r.alias)
                        .or_else(|| {
                            facts
                                .read
                                .as_ref()
                                .filter(|r| name == "row" || name == r.alias)
                        })
                {
                    self.row_operand(
                        id,
                        env,
                        at,
                        read,
                        &mut facts.sources,
                        &mut facts.query_paths,
                    )?
                } else if let Some(field) = self.inline_input_field(id, env, at) {
                    self.runtime_operand(field?, env).ok_or((at, "E_TYPE"))?
                } else if sym.kind() == Kind::Field && calls::runtime_default(&self.session, scope, at) {
                    self.policy_call_operand(id, env, at, facts)?
                } else if sym.kind() == Kind::Field && nodes(at).count() == 1 {
                    self.policy_input(id, env, at, name)?
                } else if record && nodes(at).count() == 1 {
                    if let Some(&payload) = locals.get(name) {
                        facts.pending |= payload == Operand::Pending;
                        return Ok(payload);
                    }
                    let t = self
                        .field_term(id, facts.resource_row.unwrap_or((id, env)), name)
                        .ok_or((at, "E_MEMBER"))?;
                    let frame = facts.resource_row.map_or(env, |row| row.1);
                    if !self.selected && facts.resource_row.is_none()
                        && let Some(known) = self.declared_rule_carrier(t, frame)
                    {
                        known
                    } else {
                        self.rule_operand(id, t, frame).ok_or((at, "E_TYPE"))?
                    }
                } else if (sym.kind() == Kind::Derived
                    || (name == "present"
                        && !locals.contains_key(name)
                        && facts.read.is_none()
                        && core
                            .lookup(name, scope)
                            .is_some_and(|s| core.symbol(s).kind() == Kind::BuiltinFunction)))
                    && is_call(&self.session, at)
                {
                    self.composed_call(id, env, at, locals, facts)?
                } else if sym.kind() == Kind::Derived
                    && core
                        .lookup(name, scope)
                        .is_none_or(|target| core.symbol(target).kind() != Kind::Value)
                {
                    let field = core.names(sym.scope).get(name).ok_or((at, "E_MEMBER"))?;
                    let decl = core.symbol(field);
                    if nodes(at).count() == 1 {
                        facts.annotations.targets.insert(key, field);
                        if let Some(&value) = locals.get(name) {
                            if self.session.core.symbol(id).kind() == Kind::Derived {
                                facts.annotations.present_fields.insert(key, field);
                            }
                            return Ok(value);
                        }
                        if decl.kind() == Kind::Derived {
                            let value = self.sibling_result(field, env).ok_or((at, "E_MEMBER"))?;
                            if let Operand::Known(symbol) = value
                                && self.session.core.symbol(symbol).kind() == Kind::BuiltinType
                            {
                                facts.annotations.types.insert(key, symbol);
                            } else {
                                facts.annotations.unsupported = Some("non-scalar derived sibling");
                            }
                            facts.pending |= self.open_operand(value);
                            return Ok(value);
                        }
                    }
                    if decl.kind() != Kind::Field || nodes(at).count() != 1 {
                        return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
                    }
                    let ty = decl
                        .declaration()
                        .and_then(|d| d.declared_type)
                        .ok_or((at, "E_TYPE"))?;
                    let t = self
                        .checked_term(id, ty, decl.scope, env)
                        .ok_or((at, "E_TYPE"))?;
                    let target = self.composed_operand(t, env).ok_or((at, "E_TYPE"))?;
                    facts.pending |= self.open_operand(target);
                    facts.annotations.targets.insert(key, field);
                    target
                } else if let Some(&local) = locals.get(name) {
                    if nodes(at).count() == 1 {
                        if let Some(t) = facts.query_parameters.get(name) {
                            facts.query_paths.insert(key, (*t, env));
                        }
                        local
                    } else if sym.kind() == Kind::Predicate
                        && nodes(at)
                            .nth(1)
                            .is_some_and(|step| g.first(step, "bracket_arguments").is_some())
                    {
                        let item = self.index_element(local, env).ok_or((at, "E_INDEX_TYPE"))?;
                        self.index_steps(id, env, nodes(at).skip(1), item, locals, facts)?
                    } else if sym.kind() == Kind::Predicate
                        && nodes(at).count() == 2
                        && nodes(at).nth(1).and_then(first_text) == Some(".")
                    {
                        let row = match local {
                            Operand::Known(s) => (s, env),
                            Operand::Applied(_, t) => self.row(t, env).ok_or((at, "E_TYPE"))?,
                            _ => return Err((at, "E_NATIVE_REPORT_UNSUPPORTED")),
                        };
                        let field = descendant_tokens(at).nth(2).ok_or((at, "E_MEMBER"))?;
                        let decl = core.symbol(row.0);
                        if decl.kind() != Kind::Record {
                            return Err((at, "E_TYPE"));
                        }
                        let member = decl
                            .members()
                            .and_then(|m| core.names(m).get(&field.text))
                            .ok_or((at, "E_MEMBER"))?;
                        let term = self
                            .field_term(id, row, &field.text)
                            .ok_or((at, "E_MEMBER"))?;
                        facts
                            .annotations
                            .predicate_fields
                            .insert(key, (row.0, row.1, member));
                        self.derived_operand(term, row.1).ok_or((at, "E_TYPE"))?
                    } else if facts.operation_condition || facts.assignment || matches!(sym.kind(), Kind::Query | Kind::Question) {
                        self.parameter_field(id, env, at, local, facts)?
                    } else {
                        return Err((at, "E_TYPE"));
                    }
                } else if nodes(at).count() == 1
                    && let Some(target) = core.lookup(name, scope)
                    && let decl = core.symbol(target)
                    && decl.kind() == Kind::Value
                    && decl.origin.node().is_some_and(|n| g.is(n, "constant_decl"))
                {
                    let site = decl.declaration().and_then(|d| d.declared_type).ok_or((at, "E_TYPE"))?;
                    let term = self.checked_term(id, site, decl.scope, env).ok_or((at, "E_TYPE"))?;
                    facts.annotations.targets.insert(key, target);
                    self.runtime_operand(term, env).ok_or((at, "E_TYPE"))?
                } else if sym.kind() == Kind::Record
                    && nodes(at).count() == 2
                    && nodes(at).nth(1).and_then(first_text) == Some(".")
                {
                    let (term, frame) =
                        self.relationship_key(id, env, at).ok_or((at, "E_MEMBER"))?;
                    self.rule_operand(id, term, frame).ok_or((at, "E_TYPE"))?
                } else if facts.operation_condition && nodes(at).count() > 1
                    && nodes(at).skip(1).all(|step| first_text(step) == Some("."))
                {
                    let term = self.checked_term(id, at, scope, env).ok_or((at, "E_MEMBER"))?;
                    self.variant_operand(id, env, at, term).ok_or((at, "E_TYPE"))?
                } else if facts.read.is_some() && is_call(&self.session, at) {
                    self.query_call(id, env, at, locals, facts)?
                } else if matches!(sym.kind(), Kind::Query | Kind::Question) {
                    let target = core
                        .lookup(name, scope)
                        .ok_or((at, "E_NATIVE_REPORT_UNSUPPORTED"))?;
                    let decl = core.symbol(target);
                    if decl.kind() == Kind::Host
                        && nodes(at).count() == 1
                        && decl.origin.node().is_some_and(|n| {
                            descendant_tokens(n)
                                .nth(1)
                                .is_some_and(|t| t.text == "context")
                        })
                    {
                        let site = decl
                            .declaration()
                            .and_then(|d| d.declared_type)
                            .ok_or((at, "E_TYPE"))?;
                        let term = self
                            .checked_term(id, site, decl.scope, env)
                            .ok_or((at, "E_TYPE"))?;
                        facts.annotations.targets.insert(key, target);
                        facts.query_paths.insert(key, (term, env));
                        self.derived_operand(term, env).ok_or((at, "E_TYPE"))?
                    } else if decl.kind() == Kind::Enum
                        && nodes(at).count() == 2
                        && nodes(at).nth(1).and_then(first_text) == Some(".")
                    {
                        let variant = descendant_tokens(at).nth(2).ok_or((at, "E_MEMBER"))?;
                        let child = decl
                            .members()
                            .and_then(|s| core.names(s).get(&variant.text))
                            .ok_or((at, "E_MEMBER"))?;
                        if core.symbol(child).kind() != Kind::EnumVariant {
                            return Err((at, "E_MEMBER"));
                        }
                        let term = self
                            .checked_term(id, at, scope, env)
                            .ok_or((at, "E_MEMBER"))?;
                        self.variant_operand(id, env, at, term).ok_or((at, "E_TYPE"))?
                    } else {
                        return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
                    }
                } else {
                    let target = core.lookup(name, scope).ok_or((at, "E_NAME"))?;
                    facts.annotations.targets.insert(key, target);
                    let s = core.symbol(target);
                    let pure = (record || facts.input.is_some() || sym.kind() == Kind::Predicate)
                        && s.kind() == Kind::Host
                        && s.origin.node().is_some_and(|n| {
                            g.is(n, "host_requirement")
                                && !crate::cst::has_token(n, "throws")
                                && descendant_tokens(n)
                                    .take(3)
                                    .map(|x| x.text.as_str())
                                    .eq(["requires", "pure", "function"])
                        });
                    if record
                        && !pure
                        && (!matches!(name, "length" | "matches")
                            || s.kind() != Kind::BuiltinFunction)
                    {
                        return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
                    }
                    if let Some(step) = g.first(at, "postfix_part") {
                        if first_text(step) != Some("(") || nodes(at).count() != 2 {
                            if s.kind() == Kind::Instance && sym.kind() == Kind::Predicate
                                && let Some(root) = nodes(at).next()
                                && let Err(error) = self.session.resolve_scheduled(root, scope, env)
                                && error.code == "E_WORLD_DEPENDENCY"
                            {
                                return Err((root, error.code));
                            }
                            return Err((at, "E_TYPE"));
                        }
                        if matches!(s.kind(), Kind::Signature | Kind::Context) {
                            return Err((at, "E_HOST_CONSTRUCTION"));
                        }
                        let args = g.named(step, "argument").collect::<Vec<_>>();
                        let (params, out) = if s.kind() == Kind::BuiltinFunction && name == "length"
                        {
                            (vec![(None, text)], integer)
                        } else if s.kind() == Kind::BuiltinFunction && name == "matches" {
                            (vec![(None, text), (None, text)], boolean)
                        } else if pure || s.kind() == Kind::Predicate {
                            let result = s.declaration().and_then(|d| d.declared_type);
                            let mut types = vec![];
                            let outer = s.scope;
                            for param in g
                                .first(s.origin.node().unwrap(), "parameters")
                                .into_iter()
                                .flat_map(|ps| g.named(ps, "parameter"))
                            {
                                let ty = after_token(param, ":").ok_or((param, "E_TYPE"))?;
                                let t = self
                                    .checked_term(id, ty, outer, env)
                                    .ok_or((at, "E_TYPE"))?;
                                types.push((
                                    first_text(param),
                                    self.derived_operand(t, env).ok_or((at, "E_TYPE"))?,
                                ));
                            }
                            let out = if pure {
                                let t = self
                                    .checked_term(id, result.ok_or((at, "E_TYPE"))?, outer, env)
                                    .ok_or((at, "E_TYPE"))?;
                                facts.rule_calls.push((target, at, step));
                                self.derived_operand(t, env).ok_or((at, "E_TYPE"))?
                            } else {
                                boolean
                            };
                            (types, out)
                        } else {
                            return Err((at, "E_TYPE"));
                        };
                        if params.len() != args.len() {
                            return Err((at, "E_ARGUMENT_KIND"));
                        }
                        let mut assigned = HashSet::new();
                        for (pos, arg) in args.into_iter().enumerate() {
                            let (index, body) = if let Some(value) = after_token(arg, "=") {
                                let label = first_text(arg).ok_or((arg, "E_NAME"))?;
                                let index = params
                                    .iter()
                                    .position(|(n, _)| *n == Some(label))
                                    .ok_or((arg, "E_NAME"))?;
                                (index, value)
                            } else {
                                (pos, nodes(arg).last().ok_or((arg, "E_TYPE"))?)
                            };
                            if !assigned.insert(index) {
                                return Err((arg, "E_DUPLICATE"));
                            }
                            let expected = params[index].1;
                            if expected == Operand::Pending {
                                facts.pending = true;
                            }
                            if self.null_literal(body) {
                                if expected != Operand::Pending
                                    && self.optional_operand(expected, env).is_none()
                                {
                                    return Err((arg, "E_ARGUMENT_KIND"));
                                }
                                continue;
                            }
                            let actual = self.runtime_type(id, env, body, locals, facts)?;
                            let valid = if self.session.core.symbol(target).kind()
                                == Kind::BuiltinFunction
                            {
                                let carrier = self.carrier(id, actual, env);
                                carrier == Operand::Pending
                                    || carrier == text
                                    || (name == "length"
                                        && carrier.symbol().is_some_and(|ty| {
                                            ["Bytes", "list", "set"]
                                                .iter()
                                                .any(|n| Some(ty) == self.session.core.intrinsic(n))
                                        }))
                            } else if record
                                && pure
                                && let Some((field, path)) = record_path(body)
                            {
                                // Operators see the scalar carrier. The host may
                                // additionally require the original nominal type.
                                let declared = if nodes(path).count() == 2 {
                                    self.relationship_key(id, env, path)
                                } else if let Some((name, term)) = &facts.guarded
                                    && name == field
                                {
                                    Some((*term, env))
                                } else if locals.contains_key(field) {
                                    None
                                } else {
                                    let row = facts.resource_row.unwrap_or((id, env));
                                    self.field_term(id, row, field).map(|t| (t, row.1))
                                };
                                self.assignable(actual, expected, env)
                                    || declared
                                        .and_then(|(term, frame)| self.derived_operand(term, frame))
                                        .is_some_and(|ty| self.assignable(ty, expected, env))
                            } else {
                                // Expressions use the carrier for operations. At an
                                // assignment, a parameter retains its declared identity,
                                // including after a scoped presence guard.
                                let source = direct_field(body)
                                    .and_then(|n| facts.parameters.get(n))
                                    .copied()
                                    .unwrap_or(actual);
                                self.assignable(source, expected, env)
                            };
                            if !valid {
                                return Err((arg, "E_ARGUMENT_KIND"));
                            }
                            if let Operand::Applied(_, term) = actual {
                                facts.annotations.argument_terms.insert(std::ptr::from_ref(arg) as usize, term);
                            } else if let Some(symbol) = actual.symbol() {
                                facts
                                    .annotations
                                    .types
                                    .insert(std::ptr::from_ref(arg) as usize, symbol);
                            }
                        }
                        out
                    } else if s.kind() == Kind::Value
                        && s.origin.node().is_some_and(|n| g.is(n, "host_requirement"))
                    {
                        let ty = s
                            .declaration()
                            .and_then(|d| d.declared_type)
                            .ok_or((at, "E_TYPE"))?;
                        let term = self
                            .checked_term(id, ty, s.scope, env)
                            .ok_or((at, "E_TYPE"))?;
                        self.runtime_operand(term, env).ok_or((at, "E_TYPE"))?
                    } else if s.kind() == Kind::Predicate
                        && matches!(sym.kind(), Kind::Type | Kind::Intent)
                        && locals.contains_key("$")
                        && sym
                            .origin
                            .node()
                            .and_then(|n| after_token(n, "requires"))
                            .is_some_and(|body| {
                                nodes(body).count() == 1 && nodes(body).any(|n| std::ptr::eq(n, at))
                            })
                    {
                        let params = self.parameters(target, env);
                        if params.len() != 1
                            || !self
                                .derived_operand(params[0].1, env)
                                .is_some_and(|v| self.assignable(locals["$"], v, env))
                        {
                            return Err((at, "E_ARGUMENT_KIND"));
                        }
                        boolean
                    } else if s.kind() == Kind::NameAlias {
                        let t = self
                            .checked_term(id, at, scope, env)
                            .ok_or((at, "E_TYPE"))?;
                        let Term::Constant { ty, .. } = *self.session.store.term(t) else {
                            return Err((at, "E_TYPE"));
                        };
                        self.runtime_operand(ty, env).ok_or((at, "E_TYPE"))?
                    } else if let Entity::Formal(f) = &s.entity {
                        if f.role != FormalRole::Tagged(ParameterKind::Value) {
                            return Err((at, "E_TYPE"));
                        }
                        let ty = f.constraint.ok_or((at, "E_TYPE"))?;
                        let t = self
                            .checked_term(id, ty, f.constraint_scope, env)
                            .ok_or((at, "E_TYPE"))?;
                        self.runtime_operand(t, env).ok_or((at, "E_TYPE"))?
                    } else {
                        return Err((at, "E_TYPE"));
                    }
                }
            }
            "comparison" if sym.kind() == Kind::Derived && crate::cst::has_token(at, "in") => {
                return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
            }
            "comparison" if condition && crate::cst::has_token(at, "in") => {
                let mut inputs = nodes(at);
                let lhs = inputs.next().ok_or((at, "E_TYPE"))?;
                let set = inputs.next().ok_or((at, "E_TYPE"))?;
                if let Some(&element) = facts.lists.get(&(std::ptr::from_ref(set) as usize)) {
                    let lhs = self.runtime_type(id, env, lhs, locals, facts)?;
                    let rhs = match element {
                        Some(item) => self.runtime_operand(item, env).ok_or((set, "E_TYPE"))?,
                        None => Operand::Pending,
                    };
                    if !self.compatible(lhs, rhs) {
                        return Err((set, "E_TYPE"));
                    }
                    facts.pending |= rhs == Operand::Pending;
                    return Ok(boolean);
                }
                if !g.is(set, "set_literal") || nodes(set).next().is_none() {
                    return Err((set, "E_NATIVE_REPORT_UNSUPPORTED"));
                }
                if record {
                    let guarded = facts.guarded.as_ref().map(|(name, _)| name.clone());
                    let guarded = guarded.as_deref();
                    let fields = std::iter::once(lhs)
                        .chain(nodes(set))
                        .filter_map(record_path)
                        .filter(|(name, _)| !locals.contains_key(name) || guarded == Some(*name));
                    self.compare_fields(id, env, at, fields, facts)?;
                }
                let mut expected = self.runtime_type(id, env, lhs, locals, facts)?;
                if !record {
                    expected = self.present_operand(expected, env).unwrap_or(expected);
                }
                for item in nodes(set) {
                    let actual = self.runtime_type(id, env, item, locals, facts)?;
                    if !self.compatible(expected, actual) {
                        return Err((item, "E_TYPE"));
                    }
                    if expected == Operand::Pending {
                        expected = actual;
                    }
                }
                boolean
            }
            "comparison"
                if condition
                    && sym.kind() != Kind::Derived
                    && nodes(at).any(|part| g.is(part, "null")) =>
            {
                let value = nodes(at)
                    .find(|part| !g.is(part, "null"))
                    .ok_or((at, "E_TYPE"))?;
                let ty = self.runtime_type(id, env, value, locals, facts)?;
                if !(crate::cst::has_token(at, "==") || crate::cst::has_token(at, "!="))
                    || self.present_operand(ty, env).is_none()
                {
                    return Err((at, "E_TYPE"));
                }
                boolean
            }
            "comparison"
                if record
                    && crate::cst::child_tokens(at)
                        .any(|op| matches!(op.text.as_str(), "==" | "!="))
                    && nodes(at).all(|n| {
                        record_path(n).is_some_and(|(name, _)| {
                            !locals.contains_key(name)
                                || facts
                                    .guarded
                                    .as_ref()
                                    .is_some_and(|(field, _)| field == name)
                        })
                    }) =>
            {
                self.compare_fields(id, env, at, nodes(at).filter_map(record_path), facts)?;
                boolean
            }
            "argument" | "grouped" | "comparison" | "boolean_sequence" | "sum" | "product"
            | "negate" | "not_expr" | "concatenation" => {
                // Preserve nominal constraints before checking numeric orderability.
                if facts.resource_row.is_some()
                    && g.is(at, "comparison")
                    && crate::cst::child_tokens(at)
                        .any(|op| matches!(op.text.as_str(), "<" | "<=" | ">" | ">="))
                    && nodes(at)
                        .all(|n| record_path(n).is_some_and(|(name, _)| !locals.contains_key(name)))
                {
                    self.compare_fields(id, env, at, nodes(at).filter_map(record_path), facts)?;
                }
                let mut types = vec![];
                let mut decimal = false;
                let already_pending = facts.pending;
                for part in nodes(at).filter(|x| !g.is(x, "boolean_operator")) {
                    if condition
                        && matches!(g.rule(at), "comparison" | "product")
                        && let Some((token, _)) = self.number_token(part)
                        && !token.bytes().all(|b| b.is_ascii_digit())
                    {
                        decimal = true;
                        types.push(integer);
                        continue;
                    }
                    if condition
                        && !record
                        && types.len() == 1
                        && let Some((name, _)) = self.null_guard(at)
                        && let Some(&original) = locals.get(name)
                        && let Some(payload) = self.present_operand(original, env)
                    {
                        // The guard itself reads the optional. Only its right arm
                        // reads the payload, even inside a larger condition.
                        let mut narrowed = locals.clone();
                        narrowed.insert(name, payload);
                        // Narrow the assignment type in the same lexical scope
                        // as its carrier. Restore it even when the arm fails.
                        let previous = facts.parameters.get(name).copied();
                        if let Some(inner) = previous.and_then(|t| self.optional_operand(t, env)) {
                            facts.parameters.insert(name.to_owned(), inner);
                        }
                        let result = self.runtime_type(id, env, part, &narrowed, facts);
                        if let Some(declared) = previous {
                            facts.parameters.insert(name.to_owned(), declared);
                        }
                        types.push(result?);
                    } else {
                        types.push(self.runtime_type(id, env, part, locals, facts)?);
                    }
                }
                if matches!(g.rule(at), "sum" | "product") && types.len() > 1
                    && (facts.operation_condition || facts.assignment || facts.read.is_some())
                    && types.iter().any(|t| t.symbol().is_some_and(|s| self.session.core.symbol(s).kind() == Kind::Intent))
                {
                    let result = self.operator_chain(id, env, at, &types, facts)?;
                    facts.pending |= result == Operand::Pending;
                    return Ok(result);
                }
                if !self.selected
                    && !already_pending
                    && facts.pending
                    && self.session.core.symbol(id).kind() == Kind::Query
                    && g.is(at, "comparison")
                    && (crate::cst::has_token(at, "==") || crate::cst::has_token(at, "!="))
                    && self.proved_open_equality(at, facts)
                {
                    facts.pending = false;
                    return Ok(boolean);
                }
                if !record
                    && self.session.core.symbol(id).kind() != Kind::Derived
                    && g.is(at, "comparison")
                    && types.len() == 2
                    && !self.compatible(types[0], types[1])
                {
                    let equality =
                        crate::cst::has_token(at, "==") || crate::cst::has_token(at, "!=");
                    if equality
                        && self.session.core.symbol(id).kind() == Kind::Query
                        && self.query_scalar_pair(id, at, facts)
                    {
                        return Ok(boolean);
                    }
                    if equality {
                        for ty in &mut types {
                            *ty = self.present_operand(*ty, env).unwrap_or(*ty);
                        }
                    }
                    for (ty, part) in types.iter_mut().zip(nodes(at)) {
                        if nodes(at).any(|peer| {
                            !std::ptr::eq(peer, part)
                                && matches!(
                                    g.rule(peer),
                                    "number" | "string" | "true" | "false" | "negate"
                                )
                        }) {
                            *ty = self.carrier(id, *ty, env);
                        }
                    }
                }
                let exact = Operand::Known(
                    self.session
                        .core
                        .intrinsic("ExactNumber")
                        .ok_or((at, "E_INTERNAL"))?,
                );
                let float = Operand::Known(
                    self.session
                        .core
                        .intrinsic("Float64")
                        .ok_or((at, "E_TYPE"))?,
                );
                // Bounds refer to coordinates on the primitive's exact grid.
                // A fractional cut need not itself be a representable point.
                // Keep nominal operands intact outside literal comparisons.
                if matches!(
                    self.session.core.symbol(id).kind(),
                    Kind::Predicate | Kind::Intent | Kind::Type
                ) && g.is(at, "comparison")
                    && types.len() == 2
                    && crate::cst::child_tokens(at)
                        .any(|op| matches!(op.text.as_str(), "<" | "<=" | ">" | ">=" | "==" | "!="))
                    && nodes(at).zip(types.iter().rev()).any(|(part, other)| {
                        self.number_token(part).is_some()
                            && other.symbol().is_some_and(|s| {
                                self.session.core.symbol(s).kind() == Kind::Primitive
                                    && self.exact_primitive(s)
                            })
                    })
                {
                    types.fill(exact);
                }
                let float_pair = g.is(at, "comparison") && types.contains(&float);
                let exact_product = record
                    && g.is(at, "product")
                    && types.contains(&exact)
                    && crate::cst::child_tokens(at).all(|t| matches!(t.text.as_str(), "*" | "%"));
                if float_pair {
                    for (part, ty) in nodes(at).zip(&mut types) {
                        if let Some((token, negative)) = self.number_token(part) {
                            if !Self::fits_float(token, negative) {
                                return Err((part, "E_TYPE"));
                            }
                            *ty = float;
                        }
                    }
                } else if decimal && !types.contains(&exact) {
                    return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
                }
                if exact_product {
                    for t in &mut types {
                        if *t == integer {
                            *t = exact;
                        }
                    }
                }
                let exact_bound = record
                    && g.is(at, "comparison")
                    && types.len() == 2
                    && types.contains(&exact)
                    && nodes(at)
                        .zip(&types)
                        .any(|(part, t)| *t == integer && self.number_token(part).is_some());
                if exact_bound {
                    types.fill(exact);
                }
                if matches!(
                    self.session.core.symbol(id).kind(),
                    Kind::Predicate | Kind::Type | Kind::Intent
                ) && matches!(g.rule(at), "comparison" | "product" | "sum")
                    && types.contains(&exact)
                {
                    for ty in &mut types {
                        if *ty == integer {
                            *ty = exact;
                        }
                    }
                }
                let first = types
                    .iter()
                    .copied()
                    .find(|t| !matches!(t, Operand::Pending | Operand::NumericChoice))
                    .or_else(|| types.iter().copied().find(|t| *t == Operand::NumericChoice))
                    .unwrap_or(Operand::Pending);
                if types.is_empty() {
                    return Err((at, "E_TYPE"));
                }
                if types.iter().any(|&t| !self.compatible(t, first)) {
                    return Err((at, "E_TYPE"));
                }
                // The CST flattens a chain like a + b - c. Every operator
                // must support text, even when the first one does.
                let text_chain = || {
                    crate::cst::child_tokens(at)
                        .all(|op| addition_types(&op.text).contains(&ValidType::TEXT))
                };
                match g.rule(at) {
                    "sum" | "concatenation" if first == text && text_chain() => text,
                    "concatenation" if first == Operand::Pending => Operand::Pending,
                    "concatenation" => return Err((at, "E_TYPE")),
                    "sum" if first == Operand::Pending && text_chain() => Operand::Pending,
                    "comparison"
                        if record || self.session.core.symbol(id).kind() == Kind::Derived =>
                    {
                        let op = crate::cst::child_tokens(at).next().ok_or((at, "E_TYPE"))?;
                        match op.text.as_str() {
                            "==" | "!=" => boolean,
                            "<" | "<=" | ">" | ">="
                                if exact_bound || float_pair || self.compatible(first, integer) =>
                            {
                                boolean
                            }
                            _ => return Err((at, "E_TYPE")),
                        }
                    }
                    "comparison"
                        if types.iter().any(|t| matches!(t, Operand::Row(..)))
                            && !(crate::cst::has_token(at, "==")
                                || crate::cst::has_token(at, "!=")) =>
                    {
                        return Err((at, "E_TYPE"));
                    }
                    "comparison"
                        if facts.operation_condition
                            && !crate::cst::has_token(at, "==")
                            && !crate::cst::has_token(at, "!=")
                            && (first.symbol().is_some_and(|s| self.session.core.symbol(s).kind() == Kind::Enum)
                                || matches!(first, Operand::Applied(_, t) if self.query_identity_target(t).is_some())) =>
                    {
                        return Err((at, "E_TYPE"));
                    }
                    "comparison" => boolean,
                    "not_expr" if !self.compatible(first, boolean) => return Err((at, "E_TYPE")),
                    "boolean_sequence" if types.len() > 1 && !self.compatible(first, boolean) => {
                        return Err((at, "E_TYPE"));
                    }
                    "product" | "sum" | "negate"
                        if first == exact
                            && matches!(
                                self.session.core.symbol(id).kind(),
                                Kind::Predicate | Kind::Type | Kind::Intent
                            ) =>
                    {
                        exact
                    }
                    "sum"
                        if self.session.core.symbol(id).kind() == Kind::Derived
                            && matches!(first, Operand::NumericChoice | Operand::Pending) =>
                    {
                        Operand::NumericChoice
                    }
                    "sum"
                        if self.session.core.symbol(id).kind() == Kind::Derived
                            && first == float =>
                    {
                        float
                    }
                    "product" if exact_product => exact,
                    "product" | "sum" | "negate" if !self.compatible(first, integer) => {
                        return Err((at, "E_TYPE"));
                    }
                    "not_expr" => boolean,
                    "boolean_sequence" if types.len() > 1 => boolean,
                    "product" | "sum" | "negate" => integer,
                    _ => first,
                }
            }
            _ => return Err((at, "E_NATIVE_REPORT_UNSUPPORTED")),
        };
        if let Some(symbol) = ty.symbol() {
            // The checked projection carries its declared type. A whole row
            // names the resource and must not synthesize a builtin record.
            if self.session.core.symbol(symbol).kind() == Kind::BuiltinType
                && matches!(ty, Operand::Known(_))
            {
                facts.annotations.types.insert(key, symbol);
            }
        } else if ty == Operand::Pending {
            // A declared generic input alone does not make a constant body
            // dependent. Record the obligation when an expression uses it.
            facts.pending = true;
        }
        Ok(ty)
    }
}
