//! Retain typed runtime predicates in the same selected frame. Runtime
//! validation inputs are values of the underlying type, never constants.
use super::*;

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
        let mut facts = RuntimeTypes::default();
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
            if self.row(t, env).map(|(sym, _)| sym) != Some(result) {
                self.fail(
                    id,
                    body,
                    "E_TYPE",
                    "derived result does not match its declared type",
                );
                return;
            }
        }
        self.retained.runtime.insert((id, env), facts);
    }

    pub(super) fn check_runtime(&mut self, id: SymbolId, env: EnvironmentId) -> bool {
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
        let params = self.parameters(id, env);
        for (name, t) in &params {
            if let Some((target, _)) = self.row(*t, env) {
                locals.insert(name.as_str(), target);
            }
        }
        if let Some(ty) = base
            && let Some(t) = self.checked_term(id, ty, scope, env)
            && let Some((target, _)) = self.row(t, env)
        {
            locals.insert("$", target);
        }
        let mut retained = RuntimeTypes::default();
        match self.runtime_type(id, env, body, &locals, &mut retained) {
            Ok(ty) if Some(ty) == self.session.core.intrinsic("Boolean") => {
                self.retained.runtime.insert((id, env), retained);
            }
            Ok(_) => self.fail(id, body, "E_TYPE", "expected Boolean predicate"),
            Err((at, code)) => self.fail(id, at, code, "invalid runtime predicate expression"),
        }
        true
    }
    fn runtime_type(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        locals: &BTreeMap<&str, SymbolId>,
        facts: &mut RuntimeTypes,
    ) -> Result<SymbolId, (&'a Value, &'static str)> {
        let core = &self.session.core;
        let g = core.grammar();
        let sym = core.symbol(id);
        let scope = sym.members().unwrap_or(sym.scope);
        let boolean = core.intrinsic("Boolean").ok_or((at, "E_INTERNAL"))?;
        let integer = core.intrinsic("Integer").ok_or((at, "E_INTERNAL"))?;
        let text = core.intrinsic("Text").ok_or((at, "E_INTERNAL"))?;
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
        let ty = match g.rule(at) {
            "true" | "false" => boolean,
            "number" if first_text(at).is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit())) => {
                integer
            }
            "string" => {
                let value = string_constant(at).ok_or((at, "E_CONSTANT_INVALID_VALUE"))?;
                facts.strings.insert(key, value);
                text
            }
            "validation_input" => *locals.get("$").ok_or((at, "E_TYPE"))?,
            "path" => {
                let name = first_text(at).ok_or((at, "E_NAME"))?;
                if sym.kind() == Kind::Derived {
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
                    let (target, _) = self.row(t, env).ok_or((at, "E_TYPE"))?;
                    if ![integer, text, boolean].contains(&target) {
                        return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
                    }
                    facts.targets.insert(key, field);
                    target
                } else if let Some(&local) = locals.get(name) {
                    if nodes(at).count() != 1 {
                        return Err((at, "E_TYPE"));
                    }
                    local
                } else {
                    let target = core.lookup(name, scope).ok_or((at, "E_NAME"))?;
                    facts.targets.insert(key, target);
                    let s = core.symbol(target);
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
                                    self.row(t, env).ok_or((at, "E_TYPE"))?.0,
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
                            if actual != params[index].1 {
                                return Err((arg, "E_ARGUMENT_KIND"));
                            }
                            facts.types.insert(std::ptr::from_ref(arg) as usize, actual);
                        }
                        out
                    } else if s.kind() == Kind::NameAlias {
                        let t = self
                            .checked_term(id, at, scope, env)
                            .ok_or((at, "E_TYPE"))?;
                        let Term::Constant { ty, .. } = *self.session.store.term(t) else {
                            return Err((at, "E_TYPE"));
                        };
                        self.row(ty, env).ok_or((at, "E_TYPE"))?.0
                    } else if let Entity::Formal(f) = &s.entity {
                        let ty = f.constraint.ok_or((at, "E_TYPE"))?;
                        let t = self
                            .checked_term(id, ty, f.constraint_scope, env)
                            .ok_or((at, "E_TYPE"))?;
                        self.row(t, env).ok_or((at, "E_TYPE"))?.0
                    } else {
                        return Err((at, "E_TYPE"));
                    }
                }
            }
            "argument" | "grouped" | "comparison" | "boolean_sequence" | "sum" | "product"
            | "negate" | "not_expr" => {
                let mut types = vec![];
                for part in nodes(at).filter(|x| !g.is(x, "boolean_operator")) {
                    types.push(self.runtime_type(id, env, part, locals, facts)?);
                }
                let first = *types.first().ok_or((at, "E_TYPE"))?;
                if types.iter().any(|&t| t != first) {
                    return Err((at, "E_TYPE"));
                }
                match g.rule(at) {
                    "comparison" => boolean,
                    "not_expr" if first != boolean => return Err((at, "E_TYPE")),
                    "boolean_sequence" if types.len() > 1 && first != boolean => {
                        return Err((at, "E_TYPE"));
                    }
                    "product" | "sum" | "negate" if first != integer => return Err((at, "E_TYPE")),
                    _ => first,
                }
            }
            _ => return Err((at, "E_NATIVE_REPORT_UNSUPPORTED")),
        };
        facts.types.insert(key, ty);
        Ok(ty)
    }
}
