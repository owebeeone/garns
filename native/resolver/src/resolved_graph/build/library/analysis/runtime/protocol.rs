//! Non-scalar references and signature method calls.
//! Keep identity, instance and declaration frames until the last projection.
use super::*;
use crate::declarations::references::{Step, spine};

type Checked<'a, T> = Result<T, (&'a Value, &'static str)>;
impl<'a> Library<'a> {
    pub(super) fn protocol_method(&self, id: SymbolId, at: &'a Value) -> bool {
        let core = &self.session.core;
        let Ok(Some(path)) = spine(core.grammar(), at) else {
            return false;
        };
        let Some(provider) = path
            .name
            .and_then(|name| core.lookup(name, core.symbol(id).scope))
        else {
            return false;
        };
        matches!(
            (core.symbol(provider).kind(), path.steps.as_slice()),
            (Kind::Member, [Step::Member { .. }, Step::Runtime { .. }])
                | (
                    Kind::Host,
                    [
                        Step::Member { .. },
                        Step::Member { .. },
                        Step::Runtime { .. }
                    ]
                )
        )
    }

    pub(super) fn protocol_path(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        locals: &BTreeMap<&str, Operand>,
        facts: &mut Expression<'a>,
    ) -> Checked<'a, Option<Operand>> {
        let core = &self.session.core;
        let g = core.grammar();
        let scope = core.symbol(id).scope;
        let Some(path) = spine(g, at).ok().flatten() else {
            return Ok(None);
        };
        let Some(root) = path.name else {
            return Ok(None);
        };
        if let Some(local) = locals.get(root) {
            let [
                Step::Member { name: first, .. },
                Step::Member { name: last, .. },
            ] = path.steps.as_slice()
            else {
                return Ok(None);
            };
            let row = match *local {
                Operand::Applied(_, t) => self.row(t, env).ok_or((at, "E_TYPE"))?,
                Operand::Known(s) => (s, env),
                _ => return Ok(None),
            };
            if core.symbol(row.0).kind() != Kind::Record {
                return Err((at, "E_TYPE"));
            }
            let term = self.field_term(id, row, first).ok_or((at, "E_MEMBER"))?;
            let (symbol, bound) = self.row(term, row.1).ok_or((at, "E_TYPE"))?;
            let decl = self.session.core.symbol(symbol);
            if decl.kind() != Kind::Intent {
                return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
            }
            let base = decl
                .declaration()
                .and_then(|d| d.declared_type)
                .ok_or((at, "E_TYPE"))?;
            let ty = self
                .checked_term(id, base, decl.members().unwrap_or(decl.scope), bound)
                .ok_or((at, "E_TYPE"))?;
            let resource = self.endpoint(ty, bound, false).ok_or((at, "E_TYPE"))?;
            let record = self.resource_record(resource).ok_or((at, "E_TYPE"))?;
            let t = self.field_term(id, record, last).ok_or((at, "E_MEMBER"))?;
            return self
                .runtime_operand(t, record.1)
                .map(Some)
                .ok_or((at, "E_TYPE"));
        }
        let Some(symbol) = core.lookup(root, scope) else {
            return Ok(None);
        };
        let decl = core.symbol(symbol);
        let steps = path.steps.as_slice();
        if root == "present"
            && decl.kind() == Kind::BuiltinFunction
            && let [Step::Runtime { at: call }] = steps
            && first_text(call) == Some("(")
            && nodes(call).count() == 1
            && let Some(arg) = g.first(call, "argument").filter(|a| nodes(a).count() == 1)
            && let Ok(Some(inner)) = spine(g, arg)
            && let [
                Step::Member { name: inverse, .. },
                Step::Member { name: field, .. },
            ] = inner.steps.as_slice()
            && let Some(Operand::Applied(_, term)) = inner.name.and_then(|n| locals.get(n))
            && let Some(target) = self.endpoint(*term, env, false)
        {
            // Presence quantifies over the matching inverse rows. Do not
            // expose a row operand for scalar chain navigation.
            let candidates = self.inverse_matches(target, inverse, scope, env, arg, None);
            let [candidate] = candidates.as_slice() else {
                return Err((
                    arg,
                    if candidates.is_empty() {
                        "E_MEMBER"
                    } else {
                        "E_AMBIGUOUS"
                    },
                ));
            };
            let row = self
                .resource_record(candidate.source)
                .ok_or((arg, "E_TYPE"))?;
            self.field_term(id, row, field).ok_or((arg, "E_MEMBER"))?;
            return Ok(self.session.core.intrinsic("Boolean").map(Operand::Known));
        }
        if let [
            prefix @ ..,
            Step::Bracket { arguments, .. },
            Step::Member { name, .. },
        ] = steps
            && matches!(decl.kind(), Kind::Target | Kind::NameAlias)
        {
            let (cat, frame) = match prefix {
                [Step::Member { name, .. }] if decl.kind() == Kind::Target => {
                    let member = decl
                        .members()
                        .and_then(|m| core.names(m).get(name))
                        .ok_or((at, "E_MEMBER"))?;
                    (member, env)
                }
                [] if decl.kind() == Kind::NameAlias => {
                    let head = nodes(at).next().ok_or((at, "E_NAME"))?;
                    let t = self
                        .checked_term(id, head, scope, env)
                        .ok_or((at, "E_TYPE"))?;
                    self.row(t, env).ok_or((at, "E_TYPE"))?
                }
                _ => return Ok(None),
            };
            let (row, key) = self.catalogue_row(cat, frame).map_err(|code| (at, code))?;
            let [index] = arguments.as_slice() else {
                return Err((at, "E_ARITY"));
            };
            let actual = self.runtime_type(id, env, index, locals, facts)?;
            let expected = self.runtime_operand(key, row.1).ok_or((at, "E_TYPE"))?;
            if !self.assignable(actual, expected, env) {
                return Err((index, "E_INDEX_TYPE"));
            }
            let field = self.field_term(id, row, name).ok_or((at, "E_MEMBER"))?;
            return self
                .runtime_operand(field, row.1)
                .map(Some)
                .ok_or((at, "E_TYPE"));
        }
        if let Entity::Formal(f) = &decl.entity
            && f.role == FormalRole::Tagged(ParameterKind::Value)
            && let [Step::Member { name, .. }] = steps
        {
            let shape = self.declared_row(symbol, env).ok_or((at, "E_TYPE"))?;
            let term = self.field_term(id, shape, name).ok_or((at, "E_MEMBER"))?;
            return self
                .runtime_operand(term, shape.1)
                .map(Some)
                .ok_or((at, "E_TYPE"));
        }
        let [
            prefix @ ..,
            Step::Member { name, .. },
            Step::Runtime { at: call },
        ] = steps
        else {
            return Ok(None);
        };
        if first_text(call) != Some("(") {
            return Err((call, "E_TYPE"));
        }
        let key = (id, env, std::ptr::from_ref(at) as usize);
        let signature = match prefix {
            [] if decl.kind() == Kind::Member => {
                self.declared_row(symbol, env).ok_or((at, "E_TYPE"))?
            }
            [Step::Member { name: proof, .. }] if decl.kind() == Kind::Host => {
                let shape = self.context_shape(symbol, env).ok_or((at, "E_TYPE"))?;
                let ty = self.field_term(id, shape, proof).ok_or((at, "E_MEMBER"))?;
                let core = &self.session.core;
                let field = core
                    .symbol(shape.0)
                    .members()
                    .and_then(|m| core.names(m).get(proof))
                    .ok_or((at, "E_MEMBER"))?;
                self.retained.projections.insert(key, (field, false));
                self.row(ty, shape.1).ok_or((at, "E_TYPE"))?
            }
            _ => return Ok(None),
        };
        let core = &self.session.core;
        let owner = core.symbol(signature.0);
        if owner.kind() != Kind::Signature {
            return Err((at, "E_TYPE"));
        }
        let method = owner
            .members()
            .and_then(|m| core.names(m).get(name))
            .ok_or((at, "E_MEMBER"))?;
        // Associated targets also use the Method symbol kind. They are
        // never callable, and predicates require nonthrowing functions.
        if core.symbol(method).kind() != Kind::Method
            || !core.symbol(method).origin.node().is_some_and(|node| {
                first_text(node) == Some("function") && !crate::cst::has_token(node, "throws")
            })
        {
            return Err((at, "E_TYPE"));
        }
        let params = self.parameters(method, signature.1);
        if params.len() != nodes(call).count() {
            return Err((call, "E_ARITY"));
        }
        for ((_, term), arg) in params.into_iter().zip(nodes(call)) {
            if !g.is(arg, "argument") || nodes(arg).count() != 1 {
                return Err((arg, "E_ARGUMENT_KIND"));
            }
            let (symbol, frame) = self.row(term, signature.1).ok_or((arg, "E_TYPE"))?;
            let core = &self.session.core;
            if core.symbol(symbol).kind() != Kind::Enum {
                return Err((arg, "E_TYPE"));
            }
            let value = nodes(arg).next().ok_or((arg, "E_ARGUMENT_KIND"))?;
            let path = self.default_atom(value);
            let Some(label) = spine(g, path).ok().flatten().and_then(|p| p.name) else {
                return Err((arg, "E_TYPE"));
            };
            if locals.contains_key(label) {
                return Err((arg, "E_TYPE"));
            }
            let variant = core
                .symbol(symbol)
                .members()
                .and_then(|m| core.names(m).get(label))
                .ok_or((arg, "E_NAME"))?;
            if descendant_tokens(arg).count() != 1
                || core.symbol(variant).kind() != Kind::EnumVariant
            {
                return Err((arg, "E_TYPE"));
            }
            self.retained.enum_values.insert(
                (id, env, std::ptr::from_ref(path) as usize),
                (variant, symbol, frame),
            );
        }
        self.retained.references.insert(key, (symbol, env));
        self.retained.calls.insert(
            (id, env, std::ptr::from_ref(*call) as usize),
            (method, signature.1),
        );
        let decl = self.session.core.symbol(method);
        let result = decl
            .declaration()
            .and_then(|d| d.declared_type)
            .ok_or((*call, "E_TYPE"))?;
        let t = self
            .checked_term(id, result, decl.scope, signature.1)
            .ok_or((at, "E_TYPE"))?;
        self.runtime_operand(t, signature.1)
            .map(Some)
            .ok_or((at, "E_TYPE"))
    }
}
