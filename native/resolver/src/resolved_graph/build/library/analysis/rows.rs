//! Typed row projections and guards. Resolve types in each row's own frame.
//! A joined relation must prove a complete unconditional key.
use super::*;

pub(super) type Row = (SymbolId, EnvironmentId);
pub(super) type Rows<'a> = BTreeMap<&'a str, Row>;

pub(super) struct Join<'a> {
    pub(super) relation: Row,
    pub(super) alias: &'a str,
    pub(super) left_columns: HashSet<(&'a str, &'a str)>,
}

impl<'a> Library<'a> {
    pub(super) fn field_term(
        &mut self,
        id: SymbolId,
        (owner, env): Row,
        name: &str,
    ) -> Option<TermId> {
        let core = &self.session.core;
        let child = core.names(core.symbol(owner).members()?).get(name)?;
        let symbol = core.symbol(child);
        if symbol.kind() != Kind::Field {
            return None;
        }
        let ty = symbol.declaration()?.declared_type?;
        self.checked_term(id, ty, symbol.scope, env)
    }
    fn operand(&mut self, id: SymbolId, rows: &Rows<'_>, words: &[&str]) -> Option<TermId> {
        match words {
            [field] => self.field_term(id, *rows.get("")?, field),
            [alias, ".", field] => self.field_term(id, *rows.get(alias)?, field),
            _ => None,
        }
    }
    fn row_literal(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        term: TermId,
        words: &[&str],
    ) -> bool {
        let [word] = words else { return false };
        let payload = self.optional_payload(term);
        if *word == "null" {
            return payload.is_some();
        }
        let name = match *word {
            "true" | "false" => "Boolean",
            s if s.starts_with('"')
                && serde_json::from_str::<String>(s).is_ok_and(|v| Constant::text(&v).is_ok()) =>
            {
                "Text"
            }
            s if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) => "Integer",
            _ => return false,
        };
        let value = payload.unwrap_or(term);
        if self.session.core.symbol(id).kind() == Kind::Target {
            return self
                .rule_operand(id, value, env)
                .and_then(runtime::Operand::symbol)
                == self.session.core.intrinsic(name);
        }
        matches!(self.session.store.term(self.session.store.unalias(value)),
            Term::Nominal {symbol, ..} if Some(*symbol) == self.session.core.intrinsic(name))
    }

    pub(super) fn predicate(&mut self, id: SymbolId, expr: &'a Value, rows: &Rows<'_>) {
        let words = descendant_tokens(expr)
            .map(|t| t.text.as_str())
            .collect::<Vec<_>>();
        let env = rows
            .get("row")
            .map(|r| r.1)
            .unwrap_or(self.session.store.empty_environment());
        let valid = words.split(|v| matches!(*v, "and" | "or")).all(|parts| {
            if matches!(parts, ["true"] | ["false"]) {
                return true;
            }
            if let Some(i) = parts.iter().position(|w| matches!(*w, "==" | "!=")) {
                let lhs = &parts[..i];
                let rhs = &parts[i + 1..];
                return match (self.operand(id, rows, lhs), self.operand(id, rows, rhs)) {
                    (Some(a), Some(b)) => a == b,
                    (Some(a), None) => self.row_literal(id, env, a, rhs),
                    (None, Some(b)) => self.row_literal(id, env, b, lhs),
                    _ => false,
                };
            }
            self.operand(id, rows, parts).is_some_and(|t| {
                self.row(t, self.session.store.empty_environment())
                    .is_some_and(|(id, _)| {
                        let s = self.session.core.symbol(id);
                        matches!(s.entity, Entity::Builtin(_)) && s.name == "Boolean"
                    })
            })
        });
        if !valid {
            if let Some((site, message)) = self.view_call_issue(id, expr, Some(rows)) {
                self.fail(id, site, "E_COLLECTION_CALL", &message);
                return;
            }
            if let [alias, ".", field] = words.as_slice()
                && let Some(&(row, _)) = rows.get(alias)
                && let Some(scope) = self.session.core.symbol(row).members()
                && self.session.core.names(scope).get(field).is_none()
            {
                self.fail(
                    id,
                    expr,
                    "E_MEMBER",
                    &format!("unknown row field '{field}'"),
                );
                return;
            }
            self.fail(
                id,
                expr,
                "E_COLLECTION_TYPE",
                "expected a Boolean field, literal or equality of compatible row fields",
            );
        }
    }
    pub(super) fn row_guard(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        clause: &'a Value,
        mut walk: Option<&mut Walk>,
    ) {
        let sym = self.session.core.symbol(id);
        let g = self.session.core.grammar();
        let mut rows = Rows::new();
        if matches!(sym.kind(), Kind::Record | Kind::Trait) {
            rows.insert("", (id, env));
        } else if let Some(ty) = sym.declaration().and_then(|d| d.declared_type)
            && let Some(t) = self.checked_term(id, ty, sym.scope, env)
            && let Some(row) = self.row(t, env)
        {
            rows.insert("row", row);
        }
        // Keep resource validation inside the portable constraint grammar.
        // A record rule has a separate publication contract.
        let expanded = rows.contains_key("row")
            && (g.first(clause, "condition_block").is_some()
                || ["when", ":"]
                    .iter()
                    .filter_map(|token| after_token(clause, token))
                    .any(|expr| descendant_tokens(expr).any(|t| t.text == "(")));
        if expanded
            && !crate::resolved_graph::build::application::syntax(
                g,
                clause,
                self.session.core.scope_file(self.session.core.symbol(id).scope),
            )
            .is_ok_and(|syntax| crate::resolved_graph::import::constraint_shape(&syntax))
        {
            self.fail(
                id,
                clause,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "unsupported resource constraint syntax",
            );
            return;
        }
        if !rows.is_empty()
            && g.is(clause, "rule_decl")
            && !crate::cst::has_token(clause, "timing")
            && let Some(block) = g.first(clause, "condition_block")
        {
            for condition in nodes(block) {
                self.stored_rule(
                    id,
                    env,
                    rows.get("row").copied(),
                    condition,
                    walk.as_deref_mut(),
                );
            }
            return;
        }
        if let Some(expr) = after_token(
            clause,
            if g.is(clause, "rule_decl") {
                ":"
            } else {
                "when"
            },
        ) && !crate::cst::has_token(clause, "timing")
        {
            if expanded || (rows.contains_key("") && g.is(clause, "rule_decl")) {
                self.stored_rule(id, env, rows.get("row").copied(), expr, walk);
            } else {
                self.predicate(id, expr, &rows);
            }
        } else {
            self.fail(
                id,
                clause,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "unsupported row condition block or timing",
            );
        }
    }
    // Only the identity carrier can bridge an intent and a bare identity.
    // Never erase the environment of the selected resource.
    fn identity_carrier(&mut self, mut term: TermId, mut env: EnvironmentId) -> Option<TermId> {
        let mut seen = HashSet::new();
        loop {
            if let Some(target) = self.query_identity_target(term) {
                return Some(target);
            }
            let (owner, bound) = self.transparent_row(term, env)?;
            let s = self.session.core.symbol(owner);
            if s.kind() != Kind::Intent || !seen.insert((owner, bound)) {
                return None;
            }
            term = self
                .session
                .resolve_scheduled(
                    s.declaration()?.declared_type?,
                    s.members().unwrap_or(s.scope),
                    bound,
                )
                .ok()?;
            env = bound;
        }
    }

    fn join_field(
        &mut self,
        id: SymbolId,
        mut row: Row,
        words: &[&str],
    ) -> Option<(TermId, EnvironmentId)> {
        let mut rest = words;
        loop {
            let [".", field, next @ ..] = rest else {
                return None;
            };
            let term = self.field_term(id, row, field)?;
            if next.is_empty() {
                return Some((term, row.1));
            }
            let scope = self.session.core.symbol(row.0).members()?;
            let child = self.session.core.names(scope).get(field)?;
            let node = self.session.core.symbol(child).origin.node()?;
            if crate::cst::has_token(self.field_modifiers(node), "optional") {
                return None;
            }
            let target = self.identity_carrier(term, row.1)?;
            row = self.resource_record(self.endpoint(target, row.1, true)?)?;
            rest = next;
        }
    }

    pub(super) fn join_row(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        join: &'a Value,
        rows: &mut Rows<'a>,
    ) -> Result<Join<'a>, (&'a Value, &'static str)> {
        let invalid = (
            join,
            "expected a typed equality join covering a unique right key",
        );
        let g = self.session.core.grammar();
        let path = g.first(join, "path").ok_or(invalid)?;
        let t = self
            .checked_term(id, path, self.session.core.symbol(id).scope, env)
            .ok_or(invalid)?;
        let (dep, bound) = self.row(t, env).ok_or(invalid)?;
        self.retained
            .references
            .insert((id, env, std::ptr::from_ref(path) as usize), (dep, bound));
        let source = self.session.core.symbol(dep);
        if source.is_keyless_resource()
            || !matches!(source.kind(), Kind::Source | Kind::View | Kind::Target)
        {
            return Err(invalid);
        }
        let at = source.origin.node().ok_or(invalid)?;
        let ty = source
            .declaration()
            .ok_or(invalid)?
            .declared_type
            .ok_or(invalid)?;
        let row = self
            .checked_term(id, ty, source.scope, bound)
            .ok_or(invalid)?;
        let label = g.first(join, "name").ok_or(invalid)?;
        let alias = first_text(label).ok_or(invalid)?;
        if rows.contains_key(alias) {
            return Err((label, "duplicate relation alias in join"));
        }
        rows.insert(alias, self.row(row, bound).ok_or(invalid)?);
        let condition = after_token(join, "on").ok_or(invalid)?;
        let words = descendant_tokens(condition)
            .map(|t| t.text.as_str())
            .collect::<Vec<_>>();
        let mut right = HashSet::new();
        let mut left_columns = HashSet::new();
        for pair in words.split(|v| *v == "and") {
            let eq = pair.iter().position(|v| *v == "==").ok_or(invalid)?;
            let (mut a, mut b) = (&pair[..eq], &pair[eq + 1..]);
            if a.first() == Some(&alias) {
                std::mem::swap(&mut a, &mut b);
            }
            let [other, ".", field] = b else {
                return Err(invalid);
            };
            let [left, steps @ ..] = a else {
                return Err(invalid);
            };
            if left == other || *other != alias || !right.insert(*field) {
                return Err(invalid);
            }
            let (l, le) = self
                .join_field(id, *rows.get(left).ok_or(invalid)?, steps)
                .ok_or(invalid)?;
            let (r, re) = self
                .join_field(id, *rows.get(other).ok_or(invalid)?, &b[1..])
                .ok_or(invalid)?;
            if !self.session.store.equivalent(l, r) {
                let mismatch = (
                    condition,
                    "join keys have incompatible nominal types or selected resource identities",
                );
                let target = self.identity_carrier(l, le).ok_or(mismatch)?;
                let other_target = self.identity_carrier(r, re).ok_or(mismatch)?;
                if !self.session.store.equivalent(target, other_target) {
                    return Err(mismatch);
                }
            }
            if let [".", name] = steps {
                left_columns.insert((*left, *name));
            }
        }
        let body = g
            .first(at, "resource_extent")
            .and_then(|e| g.first(e, "resource_body"))
            .unwrap_or(at);
        let unique = nodes(body).any(|key| {
            matches!(
                g.rule(key),
                "collection_key" | "identity_clause" | "unique_clause"
            ) && !crate::cst::has_token(key, "when")
                && g.first(key, "path_list").is_some_and(|list| {
                    nodes(list).all(|p| {
                        let mut tokens = descendant_tokens(p);
                        tokens
                            .next()
                            .is_some_and(|v| right.contains(v.text.as_str()))
                            && tokens.next().is_none()
                    })
                })
        });
        unique
            .then_some(Join {
                relation: (dep, bound),
                alias,
                left_columns,
            })
            .ok_or((
                condition,
                "join equality must cover a complete unconditional right key",
            ))
    }
}

impl<'a> Library<'a> {
    // An external resource exposes its identity as the signature field
    // "key". Resolve each side under its declaring owner.
    pub(in crate::resolved_graph::build::library) fn check_external_key(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        signature: Option<&'a Value>,
        key: &'a Value,
    ) {
        let scope = self.session.core.symbol(id).scope;
        let Some(actual) = self.checked_term(id, key, scope, env) else { return };
        let store = &self.session.store;
        let mut base = actual;
        while let Term::Declared { transparent: true, target, .. } = store.term(base) {
            base = store.unalias(*target);
        }
        if !store.contains_dependent(base)
            && !matches!(store.category(base), Some(Category::Type | Category::Intent))
        {
            self.fail(id, key, "E_TYPE", "expected a scalar identity type");
            return;
        }
        let Some(site) = signature else { return };
        let Some(term) = self.checked_term(id, site, scope, env) else { return };
        let Some((signature, bound)) = self.row(term, env) else { return };
        let decl = self.session.core.symbol(signature);
        if decl.kind() != Kind::Signature {
            return;
        }
        let Some(scope_id) = decl.members() else { return };
        let members = self.session.core.names(scope_id);
        if members.iter().any(|(name, field)| {
            name != "key" || self.session.core.symbol(field).kind() != Kind::Field
        }) {
            self.fail(id, site, "E_CONFORMANCE", "external resource supplies only the identity key");
            return;
        }
        let Some(field) = members.get("key") else { return };
        let Some((optional, expected)) = self.signature_field(id, field, bound) else { return };
        let store = &self.session.store;
        if !store.contains_dependent(expected) && !store.contains_dependent(actual)
            && (optional || !store.equivalent(actual, expected))
        {
            self.fail(id, site, "E_CONFORMANCE", "resource identity does not match signature key");
        }
    }

    // Structural fields have exact types. A present value can initialize
    // an optional slot, but this does not widen the declared field contract.
    pub(in crate::resolved_graph::build::library) fn check_signature_fields(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        site: &'a Value,
    ) -> bool {
        // This probe only owns resolved signatures. Trait applications
        // and other unresolved conformances retain their existing handling.
        let scope = self.session.core.symbol(id).scope;
        let term = match self.session.resolve_scheduled(site, scope, env) {
            Ok(term) => term,
            Err(error) => {
                self.record(id, error);
                return false;
            }
        };
        let core = &self.session.core;
        let Some((signature, bound)) = self
            .row(term, env)
            .filter(|(s, _)| core.symbol(*s).kind() == Kind::Signature)
        else {
            return false;
        };
        let Some(members) = core.symbol(signature).members() else {
            return false;
        };
        let mut complete = core
            .names(members)
            .iter()
            .all(|(_, field)| core.symbol(field).kind() == Kind::Field);
        let fields: Vec<_> = core
            .names(members)
            .iter()
            .filter(|&(_, field)| core.symbol(field).kind() == Kind::Field)
            .map(|(name, field)| {
                let supplied = core
                    .symbol(id)
                    .members()
                    .and_then(|scope| core.names(scope).get(name))
                    .filter(|&s| core.symbol(s).kind() == Kind::Field);
                (field, supplied)
            })
            .collect();
        for (field, supplied) in fields {
            let Some(actual) = supplied else {
                self.fail(
                    id,
                    site,
                    "E_CONFORMANCE",
                    "missing required signature field",
                );
                return true;
            };
            let Some(expected) = self.signature_field(id, field, bound) else {
                complete = false;
                continue;
            };
            let Some(provided) = self.signature_field(id, actual, env) else {
                complete = false;
                continue;
            };
            let store = &self.session.store;
            if store.contains_dependent(expected.1) || store.contains_dependent(provided.1) {
                complete = false;
                continue;
            }
            if expected.0 != provided.0 || !store.equivalent(expected.1, provided.1) {
                self.fail(
                    id,
                    site,
                    "E_CONFORMANCE",
                    "field does not match the declared signature",
                );
                return true;
            }
        }
        complete
    }

    fn signature_field(
        &mut self,
        id: SymbolId,
        field: SymbolId,
        env: EnvironmentId,
    ) -> Option<(bool, TermId)> {
        let symbol = self.session.core.symbol(field);
        let site = symbol.origin.node()?;
        let ty = self.checked_term(id, symbol.declaration()?.declared_type?, symbol.scope, env)?;
        let payload = self
            .builtin_application(ty)
            .filter(|(family, _)| Some(*family) == self.session.core.intrinsic("optional"))
            .and_then(|(_, args)| self.session.store.elements(args).next());
        let optional = payload.is_some()
            || self
                .session
                .core
                .grammar()
                .token_named(self.field_modifiers(site), "KW_OPTIONAL")
                .is_some();
        Some((optional, payload.unwrap_or(ty)))
    }
}
