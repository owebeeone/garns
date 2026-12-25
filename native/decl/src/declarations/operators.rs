//! Unnamed module signatures. No inherited member search or construction of
//! instances here. Resolve forward references after collection and linking.
use super::{
    Core,
    kinds::{Kind, Modifier, Visibility},
    model::{Note, ScopeId, ScopeRole, SymbolId},
    references::{Step, spine},
};
use crate::{
    cst::{after_token, child_tokens, descendant_tokens, position},
    intern::map,
};
use garns_syntax::Value;
use std::collections::hash_map::Entry;

impl<'a> Core<'a> {
    /// Only static, transparent aliases can denote an owned intent. Follow
    /// aliases iteratively to keep even cyclic and deep chains stack safe.
    fn operator_type(&self, scope: ScopeId, mut at: &'a Value) -> Option<SymbolId> {
        let ScopeRole::Owned(owner) = self.scope(scope).role else {
            return None;
        };
        let mut seen = map();
        loop {
            let path = spine(self.grammar, at).ok()??;
            let root = self.lookup(path.name?, scope)?;
            let id = match path.steps.as_slice() {
                [] => root,
                [Step::Member { name, .. }] if root == owner => self.names(scope).get(name)?,
                _ => return None,
            };
            let symbol = self.symbol(id);
            if !matches!(
                symbol.kind(),
                Kind::NameAlias | Kind::Type | Kind::ValueType
            ) {
                return Some(id);
            }
            if symbol.scope != scope || !symbol.formals.is_empty() || seen.insert(id, ()).is_some()
            {
                return None;
            }
            let node = symbol.origin.node()?;
            // A constrained declared type has its own identity, matching
            // the engine's definition of transparent declared types.
            if symbol.kind() != Kind::NameAlias
                && descendant_tokens(node).any(|t| t.text == "requires")
            {
                return None;
            }
            at = after_token(node, "=").or_else(|| self.grammar.first(node, "path"))?;
        }
    }

    fn operator_intent(&self, scope: ScopeId, at: &'a Value) -> Option<SymbolId> {
        let id = self.operator_type(scope, at)?;
        let symbol = self.symbol(id);
        let decl = symbol.declaration()?;
        if decl.kind != Kind::Intent
            || symbol.scope != scope
            || symbol.visibility != Visibility::Public
            || !symbol.formals.is_empty()
            || decl.modifiers.contains(Modifier::Override)
            || self.operator_type(scope, decl.declared_type?)? != self.intrinsic("Integer")?
        {
            return None;
        }
        Some(id)
    }

    pub(super) fn link_operators(&mut self) {
        let mut origins = map();
        'declarations: for (scope, at) in std::mem::take(&mut self.pending_operators) {
            let ScopeRole::Owned(owner) = self.scope(scope).role else {
                continue;
            };
            let module = self.symbol(owner);
            if module.kind() != Kind::Module || !module.formals.is_empty() {
                let _ = self.error(
                    "E_TYPE",
                    "operator requires a non-generic module".into(),
                    at,
                    scope,
                    &[owner],
                );
                continue;
            }
            let Some(op) = child_tokens(at)
                .map(|t| t.text.as_str())
                .find(|s| matches!(*s, "+" | "-" | "*"))
            else {
                continue;
            };
            let mut types = Vec::with_capacity(3);
            for (role, reference) in ["left operand", "right operand", "result"]
                .into_iter()
                .zip(self.grammar.named(at, "type_ref"))
            {
                if let Some(intent) = self.operator_intent(scope, reference) {
                    types.push(intent);
                } else {
                    let written: String = descendant_tokens(reference)
                        .map(|t| t.text.as_str())
                        .collect();
                    let message = format!(
                        "operator {op} {role} {written} must name a public non-generic Integer intent declared directly in {}",
                        module.name
                    );
                    let _ = self.error("E_TYPE", message, reference, scope, &[owner]);
                    continue 'declarations;
                }
            }
            let [left, right, result] = types[..] else {
                continue;
            };
            let label = format!(
                "operator {op}({}.{}, {}.{})",
                module.name,
                self.symbol(left).name,
                module.name,
                self.symbol(right).name
            );
            match origins.entry((left, op, right)) {
                Entry::Occupied(first) => {
                    let _ = self.report(
                        "E_DUPLICATE",
                        format!("duplicate {label}"),
                        at,
                        scope,
                        vec![Note::clone(first.get())],
                    );
                    continue;
                }
                Entry::Vacant(entry) => {
                    let (line, column) = position(at);
                    entry.insert(Note {
                        file: self.scope_file(scope).to_owned(),
                        line,
                        column,
                        declaration: label.clone(),
                    });
                }
            }
            if op == "+" && left == right && left != result {
                let _ = self.error(
                    "E_TYPE",
                    format!(
                        "{label} must return {}.{}",
                        module.name,
                        self.symbol(left).name
                    ),
                    at,
                    scope,
                    &[left, result],
                );
                continue;
            }
            self.operators.push((left, op, right, result));
        }
    }
}
