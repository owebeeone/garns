//! Check single-resource reads in the resolver frame that selected the resource.
//! Projection labels introduce names. Only their right sides read values.
use super::*;

pub(super) struct Read {
    pub(super) alias: String,
    source: (SymbolId, EnvironmentId),
    row: (SymbolId, EnvironmentId),
    record: TermId,
}

impl<'a> Library<'a> {
    pub(in crate::resolved_graph::build::library) fn clauses(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        depth: usize,
        fact: &mut Json,
        clause: &'a Value,
        params: &[(String, TermId)],
    ) {
        let g = self.session.core.grammar();
        let scope = self.session.core.symbol(id).scope;
        if nodes(clause).any(|part| {
            !matches!(
                g.rule(part),
                "path" | "name" | "boolean_sequence" | "projections" | "ordering"
            )
        }) || crate::cst::child_tokens(clause).any(|t| {
            !matches!(
                t.text.as_str(),
                "from" | "as" | "where" | "show" | "order" | "bounded"
            ) && !t.text.bytes().all(|b| b.is_ascii_digit())
        }) {
            self.fail(
                id,
                clause,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "unsupported query clauses",
            );
            return;
        }
        let Some(path) = g.first(clause, "path") else {
            self.fail(id, clause, "E_TYPE", "missing read source");
            return;
        };
        if params
            .iter()
            .any(|(name, _)| first_text(path) == Some(name.as_str()))
        {
            self.fail(id, path, "E_MEMBER", "query parameter shadows the relation");
            return;
        }
        let Some(term) = self.checked_term(id, path, scope, env) else {
            return;
        };
        if self.session.store.contains_dependent(term) {
            self.obligation(id, path, "selection", None, fact);
            return;
        }
        let Some((source, bound)) = self.row(term, env) else {
            self.fail(id, path, "E_TYPE", "expected a read source");
            return;
        };
        let symbol = self.session.core.symbol(source);
        let source_scope = symbol.scope;
        let Some(ty) = symbol
            .declaration()
            .and_then(|d| d.declared_type)
            .filter(|_| symbol.kind() == Kind::Target)
        else {
            self.fail(
                id,
                path,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "expected a resource with a declared row",
            );
            return;
        };
        let Some(record) = self.checked_term(id, ty, source_scope, bound) else {
            return;
        };
        let Some(row) = self.row(record, bound) else {
            self.fail(id, path, "E_TYPE", "expected a record row");
            return;
        };
        self.observe(id, path, "selection", term, env, depth, fact);
        let alias = g
            .first(clause, "name")
            .and_then(first_text)
            .unwrap_or("row");
        let mut locals = BTreeMap::new();
        for (name, t) in params {
            if name == alias || name == "row" {
                self.fail(
                    id,
                    clause,
                    "E_DUPLICATE",
                    "row alias conflicts with query parameter",
                );
                return;
            }
            let Some(operand) = self.runtime_operand(*t, env) else {
                self.fail(id, clause, "E_TYPE", "expected query parameter type");
                return;
            };
            locals.insert(name.as_str(), operand);
        }
        let mut retained = Expression::default();
        retained.read = Some(Read {
            alias: alias.to_owned(),
            source: (source, bound),
            row,
            record,
        });
        let mut expressions = vec![];
        if let Some(condition) = after_token(clause, "where") {
            expressions.push((condition, true));
        }
        if let Some(show) = g.first(clause, "projections") {
            for item in g.named(show, "projection_item") {
                if let Some(expr) = nodes(item).last() {
                    expressions.push((expr, false));
                }
            }
        }
        if let Some(order) = g.first(clause, "ordering") {
            for item in g.named(order, "ordered_expr") {
                if let Some(expr) = nodes(item).next() {
                    expressions.push((expr, false));
                }
            }
        }
        for (expr, condition) in expressions {
            match self.runtime_type(id, env, expr, &locals, &mut retained) {
                Ok(t)
                    if condition
                        && t != Operand::Pending
                        && t.symbol() != self.session.core.intrinsic("Boolean") =>
                {
                    self.fail(id, expr, "E_TYPE", "expected a Boolean query condition");
                }
                Ok(_) => {}
                Err((site, code)) => self.fail(id, site, code, "invalid query expression"),
            }
        }
        if retained.pending {
            self.obligation(id, clause, "selection", None, fact);
        }
        if self.selected {
            self.retained
                .runtime
                .insert((id, env), retained.annotations);
        }
    }

    pub(super) fn row_operand(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        read: &Read,
    ) -> Result<Operand, (&'a Value, &'static str)> {
        let g = self.session.core.grammar();
        let key = (id, env, std::ptr::from_ref(at) as usize);
        let mut parts = nodes(at).skip(1);
        let Some(step) = parts.next() else {
            if self.selected {
                self.retained.references.insert(key, read.source);
            }
            return self
                .runtime_operand(read.record, read.source.1)
                .ok_or((at, "E_TYPE"));
        };
        if parts.next().is_some() || first_text(step) != Some(".") {
            return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
        }
        let name = g
            .first(step, "name")
            .and_then(first_text)
            .ok_or((step, "E_MEMBER"))?;
        let members = self
            .session
            .core
            .symbol(read.row.0)
            .members()
            .ok_or((step, "E_TYPE"))?;
        let field = self
            .session
            .core
            .names(members)
            .get(name)
            .ok_or((step, "E_MEMBER"))?;
        let term = self
            .field_term(id, read.row, name)
            .ok_or((step, "E_MEMBER"))?;
        if self.selected {
            self.retained.references.insert(key, read.source);
            self.retained.projections.insert(key, (field, false));
        }
        self.runtime_operand(term, read.row.1)
            .ok_or((step, "E_TYPE"))
    }
}
