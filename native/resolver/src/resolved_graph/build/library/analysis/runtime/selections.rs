//! Additional closed library queries. Ordering on a union refers to the
//! common projected labels, never the source of the last arm.
use super::super::contracts::words;
use super::*;
const UNSUPPORTED: &str = "E_NATIVE_REPORT_UNSUPPORTED";

impl<'a> Library<'a> {
    pub(in crate::resolved_graph::build::library) fn extended_selection(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        body: &'a Value,
        params: &[(String, TermId)],
        depth: usize,
        fact: &mut Json,
    ) -> Option<Result<(), &'static str>> {
        let g = self.session.core.grammar();
        let block = g.first(body, "query_block")?;
        if g.first(body, "filter_section").is_some()
            && nodes(body)
                .map(|n| g.rule(n))
                .eq(["filter_section", "query_block"])
            && nodes(block).count() == 1
            && let Some(selection) = g.first(block, "query_selection")
        {
            self.clauses(id, env, depth, fact, selection, params);
            return Some(Ok(()));
        }
        if nodes(body).count() != 1 || !params.is_empty() {
            return None;
        }
        if let Some(union) = g.first(block, "query_union") {
            let order = g.first(block, "ordering")?;
            if !nodes(block)
                .map(|n| g.rule(n))
                .eq(["query_union", "ordering"])
                || !crate::cst::child_tokens(block)
                    .map(|t| t.text.as_str())
                    .eq(["{", "order", "}"])
            {
                return None;
            }
            return Some(self.ordered_union(id, env, depth, fact, union, order));
        }
        let selection = g.first(block, "query_selection")?;
        if nodes(block).count() == 1 && crate::cst::has_token(selection, "with") {
            return Some(self.context_projection(id, env, selection));
        }
        None
    }
    fn context_projection(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        selection: &'a Value,
    ) -> Result<(), &'static str> {
        let g = self.session.core.grammar();
        if !nodes(selection)
            .map(|n| g.rule(n))
            .eq(["boolean_sequence", "projections"])
            || !crate::cst::child_tokens(selection)
                .map(|t| t.text.as_str())
                .eq(["with"])
        {
            return Err(UNSUPPORTED);
        }
        let path = words(g.first(selection, "boolean_sequence").ok_or(UNSUPPORTED)?);
        let [root, ".", field] = path.as_slice() else {
            return Err(UNSUPPORTED);
        };
        let core = &self.session.core;
        let provider = core.lookup(root, core.symbol(id).scope).ok_or("E_NAME")?;
        let shape = self.context_shape(provider, env).ok_or("E_TYPE")?;
        let term = self.field_term(id, shape, field).ok_or("E_MEMBER")?;
        let target = self.endpoint(term, shape.1, false).ok_or("E_TYPE")?;
        let row = self.resource_record(target).ok_or("E_TYPE")?;
        if self.selected {
            let path =
                self.default_atom(g.first(selection, "boolean_sequence").ok_or(UNSUPPORTED)?);
            let (_, args) = self
                .builtin_application(self.session.store.unalias(term))
                .ok_or("E_TYPE")?;
            let resource = self.session.store.element(args, 0).ok_or("E_TYPE")?;
            self.observations.push((
                "selection".to_owned(),
                resource,
                super::super::references::access_position(path),
            ));
        }
        let mut seen = HashSet::new();
        for item in nodes(g.first(selection, "projections").ok_or(UNSUPPORTED)?) {
            let label = words(item);
            let [name] = label.as_slice() else {
                return Err(UNSUPPORTED);
            };
            if !seen.insert(*name) {
                return Err("E_DUPLICATE");
            }
            self.field_term(id, row, name).ok_or("E_MEMBER")?;
        }
        Ok(())
    }
    fn ordered_union(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        depth: usize,
        fact: &mut Json,
        union: &'a Value,
        order: &'a Value,
    ) -> Result<(), &'static str> {
        let g = self.session.core.grammar();
        let mut contract = None;
        for arm in nodes(union) {
            if !g.is(arm, "query_selection") || !crate::cst::has_token(arm, "show") {
                return Err(UNSUPPORTED);
            }
            let source = g.first(arm, "boolean_sequence").ok_or(UNSUPPORTED)?;
            let t = self
                .checked_term(id, source, self.session.core.symbol(id).scope, env)
                .ok_or("E_TYPE")?;
            let row = self.row(t, env).ok_or("E_TYPE")?;
            if self.session.core.symbol(row.0).kind() != Kind::Target {
                return Err("E_TYPE");
            }
            let mut labels = HashSet::new();
            for item in nodes(g.first(arm, "projections").ok_or(UNSUPPORTED)?) {
                let label = match words(item).as_slice() {
                    ["row"] => "row",
                    [label, "=", _]
                        if !matches!(*label, "row" | "identity")
                            && after_token(item, "=")
                                .is_some_and(|v| g.is(self.default_atom(v), "string")) =>
                    {
                        *label
                    }
                    _ => return Err(UNSUPPORTED),
                };
                if !labels.insert(label) {
                    return Err("E_DUPLICATE");
                }
            }
            if !labels.contains("row") {
                return Err("E_TYPE");
            }
            let shape = (row, labels);
            if contract.as_ref().is_some_and(|previous| *previous != shape) {
                return Err("E_TYPE");
            }
            contract = Some(shape);
            self.clauses(id, env, depth, fact, arm, &[]);
        }
        let (_, labels) = contract.ok_or(UNSUPPORTED)?;
        for item in nodes(order) {
            let v = words(item);
            let [label] = v.as_slice() else {
                return Err(UNSUPPORTED);
            };
            if *label != "identity" && !labels.contains(label) {
                return Err("E_NAME");
            }
        }
        Ok(())
    }
}
