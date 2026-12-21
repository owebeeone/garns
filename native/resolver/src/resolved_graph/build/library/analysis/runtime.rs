//! Check runtime predicates in library and selected frames. Runtime
//! validation inputs are values of the underlying type, never constants.
use super::*;
mod query;
use crate::declarations::{kinds::ParameterKind, model::FormalRole};

// Concrete bindings with the same declaration can still have distinct
// arguments. Preserve the term for comparison and the symbol for publication.
#[derive(Clone, Copy, PartialEq)]
enum Operand {
    Known(SymbolId),
    Applied(SymbolId, TermId),
    Pending,
}

impl Operand {
    fn symbol(self) -> Option<SymbolId> {
        match self {
            Self::Known(s) | Self::Applied(s, _) => Some(s),
            Self::Pending => None,
        }
    }
}

#[derive(Default)]
struct Expression {
    read: Option<query::Read>,
    guarded: Option<(String, TermId)>,
    annotations: RuntimeTypes,
    pending: bool,
}

impl<'a> Library<'a> {
    // A computed record member is a parameterless callable. Its inputs are
    // sibling fields in the same selected frame, never additional stored data.
    pub(in crate::resolved_graph::build::library) fn check_derived(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
    ) {
        let core = &self.session.core;
        let s = core.symbol(id);
        let at = s.origin.node().unwrap();
        let g = core.grammar();
        let scope = s.scope;
        let ScopeRole::Owned(owner) = core.scope(scope).role else {
            self.fail(
                id,
                at,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "expected a computed record member",
            );
            return;
        };
        if core.symbol(owner).kind() != Kind::Record
            || !g.first(at, "path").is_some_and(|p| nodes(p).count() == 1)
        {
            self.fail(
                id,
                at,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "expected a simple computed record member",
            );
            return;
        }
        let Some(body) = after_token(at, "=") else {
            self.fail(id, at, "E_TYPE", "missing derived expression");
            return;
        };
        let mut facts = Expression::default();
        let result = match self.runtime_type(id, env, body, &BTreeMap::new(), &mut facts) {
            Ok(t) => t,
            Err((site, code)) => {
                self.fail(id, site, code, "invalid derived expression");
                return;
            }
        };
        if let Some(ty) = after_token(at, ":") {
            let Some(t) = self.checked_term(id, ty, scope, env) else {
                return;
            };
            if self.row(t, env).map(|(sym, _)| sym) != result.symbol() {
                self.fail(
                    id,
                    body,
                    "E_TYPE",
                    "derived result does not match its declared type",
                );
                return;
            }
        }
        self.retained.runtime.insert((id, env), facts.annotations);
    }

    fn runtime_operand(&self, t: TermId, env: EnvironmentId) -> Option<Operand> {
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

    fn compatible(&self, left: Operand, right: Operand) -> bool {
        match (left, right) {
            (Operand::Pending, _) | (_, Operand::Pending) => true,
            (Operand::Applied(_, a), Operand::Applied(_, b)) => self.session.store.equivalent(a, b),
            _ => left == right,
        }
    }

    pub(in crate::resolved_graph::build::library) fn check_runtime(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        library: Option<(&Json, usize)>,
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
        if words.contains(&".") {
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
            && !words.windows(2).any(|pair| {
                pair[1] == "("
                    && self
                        .session
                        .core
                        .lookup(pair[0], scope)
                        .is_some_and(|n| self.session.core.symbol(n).kind() == Kind::Predicate)
            })
        {
            // Bare validators and constant expressions use ordinary resolution.
            return false;
        }
        if words.windows(2).any(|pair| {
            pair[1] == "("
                && self.session.core.lookup(pair[0], scope).is_some_and(|n| {
                    matches!(self.session.core.symbol(n).kind(), Kind::Host | Kind::Task)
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
        }
        match self.runtime_type(id, env, body, &locals, &mut retained) {
            Ok(ty)
                if ty == Operand::Pending
                    || ty.symbol() == self.session.core.intrinsic("Boolean") =>
            {
                if let Some((fact, _)) = library {
                    if retained.pending {
                        self.obligation(id, body, "predicate", None, fact);
                    }
                } else {
                    self.retained
                        .runtime
                        .insert((id, env), retained.annotations);
                }
            }
            Ok(_) => self.fail(id, body, "E_TYPE", "expected Boolean predicate"),
            Err((at, code)) => self.fail(id, at, code, "invalid runtime predicate expression"),
        }
        true
    }
    // Record rules use stored fields in the current record frame. Views and
    // resource conditions have different receiver and publication contracts.
    pub(super) fn record_rule(&mut self, id: SymbolId, env: EnvironmentId, expr: &'a Value) {
        let mut facts = Expression::default();
        let mut locals = BTreeMap::new();
        let body = if let Some((name, payload, ty, rhs)) = self.guarded_field(id, env, expr) {
            facts.guarded = Some((name.to_owned(), payload));
            locals.insert(name, ty);
            rhs
        } else {
            expr
        };
        let result = self.runtime_type(id, env, body, &locals, &mut facts);
        let valid = matches!(result, Ok(Operand::Known(s)) if Some(s) == self.session.core.intrinsic("Boolean"))
            || matches!(result, Ok(Operand::Pending));
        if valid && facts.pending && !self.selected {
            let note = self.session.core.note(id);
            self.obligation(id, expr, "record rule", None, &json!({"file": note.file}));
        } else if !valid || facts.pending {
            self.fail(
                id,
                expr,
                "E_COLLECTION_TYPE",
                "expected a checked Boolean record rule",
            );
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
        if parts.next().is_some() || first_text(op) != Some("or") || !g.is(guard, "comparison") {
            return None;
        }
        let mut tokens = descendant_tokens(guard).map(|t| t.text.as_str());
        let name = tokens.next()?;
        tokens.eq(["==", "null"]).then_some((name, rhs))
    }

    // Only the right side of absent(field) or <condition> can rely on
    // presence. Never extend that assumption to a sibling rule or field.
    fn guarded_field(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        expr: &'a Value,
    ) -> Option<(&'a str, TermId, Operand, &'a Value)> {
        let g = self.session.core.grammar();
        let mut expr = expr;
        while matches!(g.rule(expr), "grouped" | "boolean_sequence") && nodes(expr).count() == 1 {
            expr = nodes(expr).next()?;
        }
        let mut parts = nodes(expr);
        let guard = parts.next()?;
        let op = parts.next()?;
        let rhs = parts.next()?;
        if parts.next().is_some() || first_text(op) != Some("or") {
            return None;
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
    fn rule_operand(
        &mut self,
        id: SymbolId,
        mut t: TermId,
        mut env: EnvironmentId,
    ) -> Option<Operand> {
        let mut seen = HashSet::new();
        while let Some((owner, bound)) = self.row(t, env) {
            let symbol = self.session.core.symbol(owner);
            if symbol.kind() != Kind::Intent {
                break;
            }
            if !seen.insert(owner) {
                return None;
            }
            let base = symbol.declaration()?.declared_type?;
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
        names: impl Iterator<Item = &'a str>,
        facts: &mut Expression,
    ) -> Result<(), (&'a Value, &'static str)> {
        let mut expected = None;
        for name in names {
            let term = if let Some((guarded, payload)) = &facts.guarded
                && guarded == name
            {
                *payload
            } else {
                self.field_term(id, (id, env), name)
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

    fn runtime_type(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        locals: &BTreeMap<&str, Operand>,
        facts: &mut Expression,
    ) -> Result<Operand, (&'a Value, &'static str)> {
        let core = &self.session.core;
        let g = core.grammar();
        let sym = core.symbol(id);
        let scope = sym.members().unwrap_or(sym.scope);
        let record = sym.kind() == Kind::Record;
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
                    | "product"
                    | "grouped"
                    | "negate"
                    | "boolean_sequence"
            )
        {
            return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
        }
        if sym.kind() == Kind::Derived && g.is(at, "boolean_sequence") && nodes(at).count() != 1 {
            return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
        }
        let condition = matches!(
            sym.kind(),
            Kind::Record | Kind::Predicate | Kind::Type | Kind::Intent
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
        let ty = match g.rule(at) {
            "true" | "false" => boolean,
            "number" if first_text(at).is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit())) => {
                integer
            }
            "string" => {
                let value = string_constant(at).ok_or((at, "E_CONSTANT_INVALID_VALUE"))?;
                facts.annotations.strings.insert(key, value);
                text
            }
            "validation_input" => *locals.get("$").ok_or((at, "E_TYPE"))?,
            "path" => {
                let name = first_text(at).ok_or((at, "E_NAME"))?;
                if let Some(read) = &facts.read
                    && (name == "row" || name == read.alias)
                {
                    self.row_operand(id, env, at, read)?
                } else if record && nodes(at).count() == 1 {
                    if let Some(&payload) = locals.get(name) {
                        facts.pending |= payload == Operand::Pending;
                        return Ok(payload);
                    }
                    let t = self
                        .field_term(id, (id, env), name)
                        .ok_or((at, "E_MEMBER"))?;
                    self.rule_operand(id, t, env).ok_or((at, "E_TYPE"))?
                } else if sym.kind() == Kind::Derived {
                    let field = core.names(sym.scope).get(name).ok_or((at, "E_MEMBER"))?;
                    let decl = core.symbol(field);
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
                    let target = Operand::Known(self.row(t, env).ok_or((at, "E_TYPE"))?.0);
                    if ![integer, text, boolean].contains(&target) {
                        return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
                    }
                    facts.annotations.targets.insert(key, field);
                    target
                } else if let Some(&local) = locals.get(name) {
                    if nodes(at).count() != 1 {
                        return Err((at, "E_TYPE"));
                    }
                    local
                } else if facts.read.is_some() {
                    // Only row and parameter paths have checked read edges.
                    return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
                } else {
                    let target = core.lookup(name, scope).ok_or((at, "E_NAME"))?;
                    facts.annotations.targets.insert(key, target);
                    let s = core.symbol(target);
                    if record && (name != "length" || s.kind() != Kind::BuiltinFunction) {
                        return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
                    }
                    if let Some(step) = g.first(at, "postfix_part") {
                        if first_text(step) != Some("(") || nodes(at).count() != 2 {
                            return Err((at, "E_TYPE"));
                        }
                        let args = g.named(step, "argument").collect::<Vec<_>>();
                        let (params, out) = if s.kind() == Kind::BuiltinFunction && name == "length"
                        {
                            (vec![(None, text)], integer)
                        } else if s.kind() == Kind::Predicate {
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
                                    self.runtime_operand(t, env).ok_or((at, "E_TYPE"))?,
                                ));
                            }
                            (types, boolean)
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
                            let actual = self.runtime_type(id, env, body, locals, facts)?;
                            if params[index].1 == Operand::Pending {
                                facts.pending = true;
                            }
                            if !self.compatible(actual, params[index].1) {
                                return Err((arg, "E_ARGUMENT_KIND"));
                            }
                            if let Some(symbol) = actual.symbol() {
                                facts
                                    .annotations
                                    .types
                                    .insert(std::ptr::from_ref(arg) as usize, symbol);
                            }
                        }
                        out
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
            "comparison" if condition && crate::cst::has_token(at, "in") => {
                let mut inputs = nodes(at);
                let lhs = inputs.next().ok_or((at, "E_TYPE"))?;
                let set = inputs.next().ok_or((at, "E_TYPE"))?;
                if !g.is(set, "set_literal") || nodes(set).next().is_none() {
                    return Err((set, "E_NATIVE_REPORT_UNSUPPORTED"));
                }
                if record {
                    let fields = std::iter::once(lhs)
                        .chain(nodes(set))
                        .filter_map(direct_field);
                    self.compare_fields(id, env, at, fields, facts)?;
                }
                let mut expected = self.runtime_type(id, env, lhs, locals, facts)?;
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
            "comparison" if condition && nodes(at).any(|part| g.is(part, "null")) => {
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
                    && nodes(at).all(|n| direct_field(n).is_some()) =>
            {
                self.compare_fields(id, env, at, nodes(at).filter_map(direct_field), facts)?;
                boolean
            }
            "argument" | "grouped" | "comparison" | "boolean_sequence" | "sum" | "product"
            | "negate" | "not_expr" => {
                let mut types = vec![];
                for part in nodes(at).filter(|x| !g.is(x, "boolean_operator")) {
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
                        types.push(self.runtime_type(id, env, part, &narrowed, facts)?);
                    } else {
                        types.push(self.runtime_type(id, env, part, locals, facts)?);
                    }
                }
                let first = types
                    .iter()
                    .copied()
                    .find(|t| *t != Operand::Pending)
                    .unwrap_or(Operand::Pending);
                if types.is_empty() {
                    return Err((at, "E_TYPE"));
                }
                if types.iter().any(|&t| !self.compatible(t, first)) {
                    return Err((at, "E_TYPE"));
                }
                match g.rule(at) {
                    "comparison" if record => {
                        let op = crate::cst::child_tokens(at).next().ok_or((at, "E_TYPE"))?;
                        match op.text.as_str() {
                            "==" | "!=" => boolean,
                            "<" | "<=" | ">" | ">=" if self.compatible(first, integer) => boolean,
                            _ => return Err((at, "E_TYPE")),
                        }
                    }
                    "comparison" => boolean,
                    "not_expr" if !self.compatible(first, boolean) => return Err((at, "E_TYPE")),
                    "boolean_sequence" if types.len() > 1 && !self.compatible(first, boolean) => {
                        return Err((at, "E_TYPE"));
                    }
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
            if facts.read.is_none() || self.session.core.symbol(symbol).kind() == Kind::BuiltinType
            {
                facts.annotations.types.insert(key, symbol);
            }
        } else {
            // A declared generic input alone does not make a constant body
            // dependent. Record the obligation when an expression uses it.
            facts.pending = true;
        }
        Ok(ty)
    }
}
