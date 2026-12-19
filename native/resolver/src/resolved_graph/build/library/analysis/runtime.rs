//! Retain typed runtime predicates in the same selected frame. Runtime
//! validation inputs are values of the underlying type, never constants.
use super::*;

impl<'a> Library<'a> {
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
        if words.contains(&".")
            || (!words.contains(&"$")
                && !words.contains(&"length")
                && !words.contains(&"/")
                && s.kind() != Kind::Predicate)
        {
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
        let outer = s.scope;
        let base = s.declaration().and_then(|d| d.declared_type);
        let mut locals = BTreeMap::new();
        if let Some(p) = g.first(at, "parameters") {
            for item in g.named(p, "parameter") {
                let Some(ty) = after_token(item, ":") else {
                    return false;
                };
                let Some(t) = self.checked_term(id, ty, outer, env) else {
                    return true;
                };
                if let Some((target, _)) = self.row(t, env) {
                    if locals
                        .insert(first_text(item).unwrap_or(""), target)
                        .is_some()
                    {
                        self.fail(id, item, "E_DUPLICATE", "duplicate parameter");
                    }
                }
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
        let ty = match g.rule(at) {
            "true" | "false" => boolean,
            "number" if first_text(at).is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit())) => {
                integer
            }
            "string" => text,
            "validation_input" => *locals.get("$").ok_or((at, "E_TYPE"))?,
            "path" => {
                let name = first_text(at).ok_or((at, "E_NAME"))?;
                if let Some(&local) = locals.get(name) {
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
                            (vec![text], integer)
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
                                types.push(self.row(t, env).ok_or((at, "E_TYPE"))?.0);
                            }
                            (types, boolean)
                        } else {
                            return Err((at, "E_TYPE"));
                        };
                        if params.len() != args.len() {
                            return Err((at, "E_ARGUMENT_KIND"));
                        }
                        for (arg, param) in args.into_iter().zip(params) {
                            if self.runtime_type(id, env, arg, locals, facts)? != param {
                                return Err((arg, "E_ARGUMENT_KIND"));
                            }
                        }
                        out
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
