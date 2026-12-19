//! Checked record construction. Dotted assignments traverse the actual
//! specialized field types. An unsupported effect never counts as access.
use super::*;

impl<'a> Library<'a> {
    pub(super) fn construct(&mut self, id: SymbolId, env: EnvironmentId, effect: &'a Value) {
        let scope = self.session.core.symbol(id).members().unwrap();
        let g = self.session.core.grammar();
        if crate::cst::has_token(effect, "from") {
            self.fail(
                id,
                effect,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "source and selector must be checked before constructing from a row",
            );
            return;
        }
        let Some(ty) = g.first(effect, "type_ref") else {
            return;
        };
        let Some(body) = g.first(effect, "object_literal") else {
            self.fail(
                id,
                effect,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "unchecked construction source",
            );
            return;
        };
        let Some(t) = self.checked_term(id, ty, scope, env) else {
            return;
        };
        let Some(root) = self
            .row(t, env)
            .filter(|(r, _)| self.session.core.symbol(*r).kind() == Kind::Record)
        else {
            self.fail(
                id,
                ty,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "expected a record constructor",
            );
            return;
        };
        let mut assigned = std::collections::BTreeSet::new();
        for binding in nodes(body) {
            let Some(path) = g
                .first(binding, "binding_head")
                .and_then(|h| g.first(h, "path"))
            else {
                self.fail(
                    id,
                    binding,
                    "E_NATIVE_REPORT_UNSUPPORTED",
                    "expected a static field binding",
                );
                continue;
            };
            let names = descendant_tokens(path)
                .map(|t| t.text.as_str())
                .collect::<Vec<_>>();
            if names.len() % 2 == 0 || names.iter().skip(1).step_by(2).any(|part| *part != ".") {
                self.fail(id, path, "E_MEMBER", "expected a static field path");
                continue;
            }
            let mut row = Some(root);
            let mut target = None;
            for &name in names.iter().step_by(2) {
                target = row.and_then(|r| self.field_term(id, r, name));
                row = target.and_then(|t| self.row(t, env));
            }
            let Some(target) = target else {
                self.fail(id, path, "E_MEMBER", "unknown record field");
                continue;
            };
            if assigned
                .iter()
                .any(|p: &Vec<&str>| p.starts_with(&names) || names.starts_with(p))
            {
                self.fail(id, path, "E_DUPLICATE", "overlapping record assignments");
                continue;
            }
            assigned.insert(names);
            if let Some(expr) = nodes(binding).nth(1) {
                if let Err(d) = self.session.field_default(expr, scope, env, target) {
                    self.record(id, d);
                }
            } else {
                self.fail(
                    id,
                    binding,
                    "E_NATIVE_REPORT_UNSUPPORTED",
                    "expected a field expression",
                );
            }
        }
    }

    pub(in crate::resolved_graph::build::library) fn construction_body(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        body: &'a Value,
    ) {
        let g = self.session.core.grammar();
        let mut todo = vec![body];
        while let Some(part) = todo.pop() {
            match g.rule(part) {
                "operation_body" | "effects_block" => todo.extend(nodes(part)),
                "operation_section" if first_text(part) == Some("effects") => {
                    todo.extend(nodes(part))
                }
                "new_effect" => self.construct(id, env, part),
                _ => self.fail(
                    id,
                    part,
                    "E_NATIVE_REPORT_UNSUPPORTED",
                    "unchecked operation body",
                ),
            }
        }
    }
}
