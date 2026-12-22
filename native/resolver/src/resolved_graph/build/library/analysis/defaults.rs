//! Stored field defaults in their owning declaration frame.
use super::*;

struct Alternatives {
    // A typed input can match an entire arm before literal expansion.
    declared: HashSet<TermId>,
    arms: Vec<TermId>,
    nullable: bool,
}

impl<'a> Library<'a> {
    // Historical writes use integer ticks or textual timestamps. This
    // checks the storage carrier, without claiming runtime validation.
    pub(super) fn clock_result(
        &mut self,
        id: SymbolId,
        site: &'a Value,
        env: EnvironmentId,
        required: TermId,
    ) {
        let mut inner = required;
        while let Some(payload) = self.optional_payload(inner) {
            inner = payload;
        }
        if self.builtin_application(inner).is_some() {
            self.fail(id, site, "E_TYPE", "expected a scalar timestamp carrier");
            return;
        }
        if !self.selected && self.session.store.contains_dependent(inner) {
            let note = self.session.core.note(id);
            self.obligation(
                id,
                site,
                "transaction time",
                None,
                &json!({"file":note.file}),
            );
            return;
        }
        let valid = self
            .rule_operand(id, inner, env)
            .and_then(|v| v.symbol())
            .is_some_and(|s| {
                ["Text", "Integer"]
                    .iter()
                    .any(|name| Some(s) == self.session.core.intrinsic(name))
            });
        if !valid {
            self.fail(
                id,
                site,
                "E_TYPE",
                "expected a Text or Integer timestamp carrier",
            );
        }
    }
    pub(super) fn optional_payload(&self, ty: TermId) -> Option<TermId> {
        let store = &self.session.store;
        let Term::Application {
            family, arguments, ..
        } = *store.term(store.unalias(ty))
        else {
            return None;
        };
        let Term::Family { symbol, .. } = *store.term(family) else {
            return None;
        };
        if Some(symbol) != self.session.core.intrinsic("optional") {
            return None;
        }
        store.elements(arguments).next()
    }

    fn default_atom(&self, mut site: &'a Value) -> &'a Value {
        let g = self.session.core.grammar();
        while matches!(g.rule(site), "boolean_sequence" | "grouped") && nodes(site).count() == 1 {
            site = nodes(site).next().unwrap();
        }
        site
    }

    // For a stored field, a required runtime value supplies a typed input.
    // It cannot participate in a compile-time argument or constant expression.
    pub(in crate::resolved_graph::build::library) fn required_default(
        &mut self,
        id: SymbolId,
        site: &'a Value,
        scope: crate::declarations::model::ScopeId,
        env: EnvironmentId,
        required: TermId,
        fact: &Json,
    ) -> bool {
        let atom = self.default_atom(site);
        let core = &self.session.core;
        if !core.grammar().is(atom, "path") || nodes(atom).count() != 1 {
            return false;
        }
        let Some(target) = first_text(atom).and_then(|name| core.lookup(name, scope)) else {
            return false;
        };
        let value = core.symbol(target);
        if value.kind() != Kind::Value
            || !value
                .origin
                .node()
                .is_some_and(|n| core.grammar().is(n, "host_requirement"))
        {
            return false;
        }
        let outer = value.scope;
        let Some(ty) = value.declaration().and_then(|d| d.declared_type) else {
            self.fail(id, site, "E_TYPE", "expected a typed value requirement");
            return true;
        };
        let Some(actual) = self.checked_term(id, ty, outer, env) else {
            return true;
        };
        let expected = self.host_result_constraint(id, env, actual, required);
        let store = &self.session.store;
        if let Some(options) = self.alternatives(required, false)
            && !store.contains_dependent(actual)
            && options
                .declared
                .into_iter()
                .any(|arm| store.equivalent(actual, arm))
        {
            return true;
        }
        if !self.selected
            && (store.contains_dependent(actual) || store.contains_dependent(expected))
        {
            self.obligation(id, site, "field default", None, fact);
        } else if !store.equivalent(actual, expected) {
            self.fail(id, site, "E_TYPE", "incompatible required value");
        }
        true
    }

    // Check scalar literals against the direct carrier. The intent and its
    // runtime validation stay attached to the field's original declared type.
    pub(in crate::resolved_graph::build::library) fn literal_constraint(
        &mut self,
        id: SymbolId,
        site: &'a Value,
        env: EnvironmentId,
        ty: TermId,
        fact: &Json,
    ) -> TermId {
        let atom = self.default_atom(site);
        let g = self.session.core.grammar();
        let scalar = match g.rule(atom) {
            "true" | "false" | "string" | "number" => true,
            "negate" => nodes(atom)
                .next()
                .is_some_and(|n| g.is(self.default_atom(n), "number")),
            _ => false,
        };
        if !scalar {
            return ty;
        }
        let mut inner = ty;
        while let Some(payload) = self.optional_payload(inner) {
            inner = payload;
        }
        let Some((owner, frame)) = self.row(inner, env) else {
            return ty;
        };
        let s = self.session.core.symbol(owner);
        if s.kind() != Kind::Intent {
            return ty;
        }
        let Some(base) = s.declaration().and_then(|d| d.declared_type) else {
            return ty;
        };
        let scope = s.members().unwrap_or(s.scope);
        let Some(carrier) = self.checked_term(id, base, scope, frame) else {
            return ty;
        };
        if !self.selected && self.session.store.contains_dependent(carrier) {
            self.obligation(id, site, "field default", None, fact);
        }
        carrier
    }

    // Expand transparent alternatives only. A collection remains one arm,
    // even when its element points back to the enclosing declaration.
    fn alternatives(&self, ty: TermId, include_single: bool) -> Option<Alternatives> {
        let store = &self.session.store;
        let mut seen = HashSet::new();
        let mut todo = vec![ty];
        let mut arms = Vec::new();
        let mut nullable = false;
        let mut union = false;
        while let Some(t) = todo.pop() {
            let t = store.unalias(t);
            if !seen.insert(t) {
                continue;
            }
            match *store.term(t) {
                Term::Declared {
                    target,
                    transparent: true,
                    ..
                } => todo.push(target),
                Term::Application {
                    family, arguments, ..
                } => {
                    let Term::Family { symbol, .. } = *store.term(family) else {
                        arms.push(t);
                        continue;
                    };
                    if symbol == self.session.core.type_union() {
                        let Term::Pack(pack) = *store.term(store.element(arguments, 0)?) else {
                            return None;
                        };
                        union = true;
                        let items: Vec<_> = store.elements(pack).collect();
                        todo.extend(items.into_iter().rev());
                    } else if let Some(payload) = self.optional_payload(t) {
                        nullable = true;
                        todo.push(payload);
                    } else {
                        arms.push(t);
                    }
                }
                Term::Nominal { symbol, .. }
                    if Some(symbol) == self.session.core.intrinsic("null") =>
                {
                    nullable = true;
                }
                _ => arms.push(t),
            }
        }
        (union || include_single).then_some(Alternatives {
            declared: seen,
            arms,
            nullable,
        })
    }

    // A fixed builtin constructor is known even if one argument is open.
    pub(super) fn builtin_application(
        &self,
        term: TermId,
    ) -> Option<(SymbolId, crate::templates::PackId)> {
        let store = &self.session.store;
        // Each interned target precedes its declaration. Recursive references
        // are leaves, so following only transparent targets terminates.
        let mut root = store.unalias(term);
        while let Term::Declared {
            transparent: true,
            target,
            ..
        } = store.term(root)
        {
            root = store.unalias(*target);
        }
        let (family, args) = match store.term(root) {
            Term::Application {
                family, arguments, ..
            } => (*family, *arguments),
            Term::PendingApplication { family, segments } => match segments.as_slice() {
                [crate::templates::Segment::Known(pack)] => (*family, *pack),
                _ => return None,
            },
            _ => return None,
        };
        let Term::Family { symbol, .. } = *store.term(family) else {
            return None;
        };
        (self.session.core.symbol(symbol).kind() == Kind::BuiltinType).then_some((symbol, args))
    }

    // Empty collection literals have no entries to evaluate. Follow format
    // carriers in their own frames, retaining the field's declared type.
    fn empty_collection(
        &mut self,
        id: SymbolId,
        site: &'a Value,
        scope: crate::declarations::model::ScopeId,
        env: EnvironmentId,
        ty: TermId,
        fact: &Json,
        list: bool,
    ) -> Option<Option<TermId>> {
        let Some(symbol) = self.session.core.intrinsic("Text") else {
            self.fail(id, site, "E_INTERNAL", "missing Text type");
            return Some(None);
        };
        let text = self.session.store.intern(Term::Nominal {
            symbol,
            category: Category::Type,
        });
        let mut todo = vec![(ty, env)];
        let mut seen = HashSet::new();
        let mut pending = false;
        while let Some((current, frame_env)) = todo.pop() {
            if !seen.insert((current, frame_env)) {
                continue;
            }
            let Some(options) = self.alternatives(current, true) else {
                continue;
            };
            for arm in options.arms {
                let store = &self.session.store;
                if let Some((symbol, args)) = self.builtin_application(arm) {
                    if Some(symbol) == self.session.core.intrinsic("optional")
                        && let Some(inner) = store.element(args, 0)
                    {
                        todo.push((inner, frame_env));
                    } else if list {
                        if Some(symbol) == self.session.core.intrinsic("list") {
                            if store.contains_dependent(arm) {
                                pending = true;
                            } else {
                                // Evaluate in the literal's frame with the resolved
                                // list arm supplying the missing element type.
                                match self.session.field_default(site, scope, env, arm) {
                                    Ok(value) => return Some(Some(value)),
                                    Err(d) => {
                                        self.record(id, d);
                                        return Some(None);
                                    }
                                }
                            }
                        }
                    } else if Some(symbol) == self.session.core.intrinsic("object")
                        && store.len(args) == 2
                        && let Some(key) = store.element(args, 0)
                    {
                        if store.equivalent(key, text) && !store.contains_dependent(arm) {
                            return Some(None);
                        }
                        // A list of an unknown element type is still not a Text key.
                        pending |= store.equivalent(key, text)
                            || (store.contains_dependent(key)
                                && self.builtin_application(key).is_none());
                    }
                    continue;
                }
                if let Some((owner, frame)) = self.row(arm, frame_env)
                    && let decl = self.session.core.symbol(owner)
                    && decl.kind() == Kind::Format
                    && let Some(base) = decl.declaration().and_then(|d| d.declared_type)
                {
                    let scope = decl.members().unwrap_or(decl.scope);
                    let Some(carrier) = self.checked_term(id, base, scope, frame) else {
                        return Some(None);
                    };
                    todo.push((carrier, frame));
                } else {
                    pending |= store.contains_dependent(arm);
                }
            }
        }
        if pending && !self.selected {
            self.obligation(id, site, "field default", None, fact);
        } else if list {
            // Preserve ordinary constant diagnostics outside unions.
            self.alternatives(ty, false)?;
            self.fail(
                id,
                site,
                "E_CONSTRAINT",
                "field default does not match any union alternative",
            );
        } else {
            self.fail(
                id,
                site,
                "E_CONSTRAINT",
                "empty object default requires a text-keyed object type",
            );
        }
        Some(None)
    }

    // A variant is a value in the frame owned by its enum. The parent
    // identifies the exact selected provider of that enum.
    fn enum_identity(&self, term: TermId) -> Option<(SymbolId, EnvironmentId)> {
        let store = &self.session.store;
        let Term::Bound {
            symbol,
            environment,
            ..
        } = *store.term(store.unalias(term))
        else {
            return None;
        };
        if self.session.core.symbol(symbol).kind() != Kind::EnumVariant {
            return None;
        }
        Some((
            store.environment_owner(environment)?,
            store.parent_environment(environment)?,
        ))
    }

    // None delegates unrelated expressions to normal field admission.
    // Some carries the checked term, or no term for absence and diagnostics.
    pub(in crate::resolved_graph::build::library) fn contextual_default(
        &mut self,
        id: SymbolId,
        site: &'a Value,
        scope: crate::declarations::model::ScopeId,
        env: EnvironmentId,
        ty: TermId,
        fact: &Json,
    ) -> Option<Option<TermId>> {
        let atom = self.default_atom(site);
        let g = self.session.core.grammar();
        let list = g.is(atom, "list_literal");
        if (list || g.is(atom, "object_literal")) && nodes(atom).next().is_none() {
            return self.empty_collection(id, site, scope, env, ty, fact, list);
        }
        let Alternatives { arms, nullable, .. } = self.alternatives(ty, false)?;
        // An unknown element type cannot turn a collection into a scalar.
        let pending = arms.iter().any(|&arm| {
            let store = &self.session.store;
            if !store.contains_dependent(arm) {
                return false;
            }
            if let Term::Application { family, .. } | Term::PendingApplication { family, .. } =
                *store.term(arm)
                && let Term::Family { symbol, .. } = *store.term(family)
            {
                if Some(symbol) == self.session.core.intrinsic("list") {
                    return g.is(atom, "list_literal");
                }
                if Some(symbol) == self.session.core.intrinsic("object") {
                    return false;
                }
            }
            true
        });
        match g.rule(atom) {
            "null" if nullable => return Some(None),
            "null" => {}
            "path" => {
                let actual = match self.session.resolve_scheduled(site, scope, env) {
                    Ok(term) => term,
                    Err(d) => {
                        self.record(id, d);
                        return Some(None);
                    }
                };
                let identity = self.enum_identity(actual)?;
                for arm in arms {
                    if matches!(
                        self.session.store.term(arm),
                        Term::Nominal { .. } | Term::Bound { .. }
                    ) && self.row(arm, self.session.store.empty_environment()) == Some(identity)
                    {
                        return Some(Some(actual));
                    }
                }
            }
            "negate"
                if !nodes(atom)
                    .next()
                    .is_some_and(|n| g.is(self.default_atom(n), "number")) =>
            {
                return None;
            }
            "true" | "false" | "string" | "number" | "negate" => {
                for arm in arms {
                    if self.session.store.contains_dependent(arm) {
                        continue;
                    }
                    let expected = self.literal_constraint(id, site, env, arm, fact);
                    match self.session.field_default(site, scope, env, expected) {
                        Ok(value) => return Some(Some(value)),
                        Err(d) if matches!(d.code, "E_CONSTRAINT" | "E_CONSTANT_OPERAND_TYPE") => {}
                        Err(d) => {
                            self.record(id, d);
                            return Some(None);
                        }
                    }
                }
            }
            _ => return None,
        }
        if pending && !self.selected {
            self.obligation(id, site, "field default", None, fact);
        } else {
            self.fail(
                id,
                site,
                "E_CONSTRAINT",
                "field default does not match any union alternative",
            );
        }
        Some(None)
    }
}
