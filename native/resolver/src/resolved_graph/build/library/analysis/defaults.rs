//! Stored field defaults in their owning declaration frame.
mod arms;
mod numeric;
mod projected;
use super::*;

enum EntryType {
    Uniform(TermId),
    Record((SymbolId, EnvironmentId)),
}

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

    pub(in crate::resolved_graph::build::library) fn default_atom(
        &self,
        mut site: &'a Value,
    ) -> &'a Value {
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
                .is_some_and(|n| matches!(core.grammar().rule(n), "host_requirement" | "constant_decl"))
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
    pub(super) fn list_arm(&self, t: TermId) -> bool {
        self.alternatives(t, true).is_some_and(|arms| {
            arms.arms.iter().any(|&item| {
                self.builtin_application(item)
                    .is_some_and(|(symbol, _)| Some(symbol) == self.session.core.intrinsic("list"))
            })
        })
    }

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

    // Empty and populated children must prove the same format properties.
    fn collection_format_supported(&self, owner: SymbolId) -> bool {
        let core = &self.session.core;
        let Some(node) = core.symbol(owner).origin.node() else {
            return false;
        };
        core.grammar().named(node, "format_property").all(|prop| {
            matches!(
                first_text(prop),
                Some("canonical" | "unique_text_keys" | "preserve_unknown" | "missing_distinct_from_null")
            )
        })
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
        // A record-owned symbolic constructor fixes the empty shape.
        // A module parameter still needs its provider. Concrete instances
        // and constrained formats continue through ordinary validation.
        if symbolic_record_field(&self.session, id, ty, Some(env)).is_some()
            && self.proven_policy_inputs(id, site, scope, env, ty)
        {
            return Some(None);
        }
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
                                // There are no elements to convert. The public
                                // contract still has to establish their type.
                                if !self.selected
                                    && self.session.core.symbol(id).kind() == Kind::Field
                                    && self.proved_declaration_type(id, frame_env, arm)
                                {
                                    return Some(None);
                                }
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
                    && self.collection_format_supported(owner)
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
    pub(super) fn exact_complement(
        &self,
        input: TermId,
        variant: TermId,
        env: EnvironmentId,
    ) -> bool {
        let Some(options) = self.alternatives(input, false) else {
            return false;
        };
        let Some(owner) = self.enum_identity(variant) else {
            return false;
        };
        let core = &self.session.core;
        !options.nullable
            && options.arms.len() == 2
            && core.symbol(owner.0).members().is_some_and(|s| core.names(s).iter().count() == 1)
            && options.arms.iter().any(|&arm| {
                matches!(self.session.store.term(arm), Term::Nominal { .. } | Term::Bound { .. })
                    && self.row(arm, env) == Some(owner)
            })
            && options.arms.iter().any(|&arm| {
                matches!(self.session.store.term(arm), Term::Nominal { symbol, .. }
                    if Some(*symbol) == core.intrinsic("ExactNumber"))
            })
    }

    pub(super) fn enum_identity(&self, term: TermId) -> Option<(SymbolId, EnvironmentId)> {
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

    // A null default has no value payload. Its admission depends on the
    // outer constructor even when an inner type is not yet bound.
    pub(super) fn null_default(
        &mut self,
        id: SymbolId,
        site: &'a Value,
        ty: TermId,
        env: EnvironmentId,
        fact: &Json,
    ) {
        let mut todo = vec![(ty, env)];
        let mut seen = HashSet::new();
        let mut pending = false;
        while let Some((current, outer)) = todo.pop() {
            if !seen.insert((current, outer)) {
                continue;
            }
            let Some(options) = self.alternatives(current, true) else {
                continue;
            };
            if options.nullable {
                return;
            }
            for arm in options.arms {
                if let Some((family, _)) = self.builtin_application(arm) {
                    if Some(family) == self.session.core.intrinsic("optional") {
                        return;
                    }
                    continue;
                }
                if let Some((owner, frame)) = self.row(arm, outer)
                    && let decl = self.session.core.symbol(owner)
                    && decl.kind() == Kind::Format
                    && let Some(base) = decl.declaration().and_then(|d| d.declared_type)
                {
                    let scope = decl.members().unwrap_or(decl.scope);
                    let Some(t) = self.checked_term(id, base, scope, frame) else {
                        return;
                    };
                    todo.push((t, frame));
                } else {
                    pending |= self.open_constructor(arm);
                }
            }
        }
        if pending && !self.selected {
            self.obligation(id, site, "field default", None, fact);
        } else {
            self.fail(
                id,
                site,
                "E_CONSTRAINT",
                "null default requires a nullable field",
            );
        }
    }

    // Supply a carrier to the homogeneous constant checker only for present
    // literals. Keep the original field and its optional item declaration.
    fn list_carrier(&mut self, id: SymbolId, env: EnvironmentId, ty: TermId) -> Option<TermId> {
        let store = &self.session.store;
        let mut t = ty;
        let mut families = Vec::new();
        let mut changed = false;
        loop {
            if let Term::Declared {
                transparent: true,
                target,
                ..
            } = *store.term(store.unalias(t))
            {
                t = target;
                continue;
            }
            if let Some(inner) = self.optional_payload(t) {
                changed |= !families.is_empty();
                t = inner;
                continue;
            }
            let Term::Application {
                family, arguments, ..
            } = *store.term(store.unalias(t))
            else {
                break;
            };
            let Term::Family { symbol, .. } = *store.term(family) else {
                break;
            };
            if Some(symbol) != self.session.core.intrinsic("list") {
                break;
            }
            families.push(family);
            t = store.element(arguments, 0)?;
        }
        if !changed || store.contains_dependent(ty) {
            return None;
        }
        if let Some((owner, frame)) = self.row(t, env)
            && let decl = self.session.core.symbol(owner)
            && decl.kind() == Kind::Intent
        {
            let base = decl.declaration()?.declared_type?;
            let scope = decl.members().unwrap_or(decl.scope);
            t = self.checked_term(id, base, scope, frame)?;
        }
        for family in families.into_iter().rev() {
            let arguments = self.session.store.pack([t]);
            t = self.session.store.intern(Term::Application {
                family,
                arguments,
                category: Category::Type,
            });
        }
        Some(t)
    }

    // A variant denotes its enum in a specific provider frame. Never
    // compare the spelling alone or erase the frame of a qualified item.
    pub(super) fn enum_destination(&self, ty: TermId) -> Option<(SymbolId, EnvironmentId)> {
        let alternatives = self.alternatives(ty, true)?;
        let [arm] = alternatives.arms.as_slice() else {
            return None;
        };
        let owner = self.row(*arm, self.session.store.empty_environment())?;
        (self.session.core.symbol(owner.0).kind() == Kind::Enum).then_some(owner)
    }

    // Admit labels only when a single object carrier determines both
    // key and value types. Never choose between record and object arms.
    fn collection_item(&self, ty: TermId, list: bool) -> Option<TermId> {
        let store = &self.session.store;
        let mut item = None;
        let alternatives = self.alternatives(ty, true)?;
        for arm in alternatives.arms {
            if let Some((symbol, args)) = self.builtin_application(arm) {
                if list && Some(symbol) == self.session.core.intrinsic("list") {
                    if item.is_some() {
                        return None;
                    }
                    item = store.element(args, 0);
                } else if !list && Some(symbol) == self.session.core.intrinsic("object") {
                    let mut key = store.unalias(store.element(args, 0)?);
                    while let Term::Declared {
                        transparent: true,
                        target,
                        ..
                    } = *store.term(key)
                    {
                        key = store.unalias(target);
                    }
                    if item.is_some()
                        || !matches!(store.term(key), Term::Nominal { symbol, .. }
                            if Some(*symbol) == self.session.core.intrinsic("Text"))
                    {
                        return None;
                    }
                    item = store.element(args, 1);
                }
            } else if !matches!(store.term(arm), Term::Nominal {symbol, ..} | Term::Bound {symbol, ..}
                if matches!(self.session.core.symbol(*symbol).kind(), Kind::BuiltinType | Kind::Primitive))
            {
                return None;
            }
        }
        let value = item?;
        // A guarded recursive reference is a leaf in the term graph.
        // Re-enter its own declaration only after descending a literal.
        for candidate in alternatives.declared {
            if let Term::Declared {
                transparent: true,
                reference,
                ..
            } = *store.term(candidate)
                && reference == store.unalias(value)
            {
                return Some(candidate);
            }
        }
        Some(value)
    }

    fn exact_object_number(&self, expected: TermId) -> Option<TermId> {
        let mut result = None;
        let core = &self.session.core;
        for arm in self.alternatives(expected, false)?.arms {
            if let Some((symbol, _)) = self.builtin_application(arm)
                && [core.intrinsic("list"), core.intrinsic("object")].contains(&Some(symbol))
            {
                continue;
            }
            let Term::Nominal { symbol, .. } = *self.session.store.term(arm) else {
                return None;
            };
            if Some(symbol) == core.intrinsic("ExactNumber") {
                result = Some(arm);
            } else if ![core.intrinsic("Text"), core.intrinsic("Boolean")].contains(&Some(symbol)) {
                return None;
            }
        }
        result
    }

    // A format supplies context for its literal, never a replacement for
    // the field type. Resolve each layer where the format was declared.
    // Do not select among competing formats or erase independent limits.
    fn formatted_item(
        &mut self,
        id: SymbolId,
        mut ty: TermId,
        list: bool,
        mut env: EnvironmentId,
    ) -> Option<TermId> {
        let mut seen = HashSet::new();
        loop {
            let options = self.alternatives(ty, true)?;
            let [arm] = options.arms.as_slice() else {
                return None;
            };
            let (owner, frame) = self.transparent_row(*arm, env)?;
            let decl = self.session.core.symbol(owner);
            if decl.kind() != Kind::Format || !seen.insert((owner, frame)) {
                return None;
            }
            if !self.collection_format_supported(owner) {
                return None;
            }
            ty = self.checked_term(
                id,
                decl.declaration()?.declared_type?,
                decl.members().unwrap_or(decl.scope),
                frame,
            )?;
            if let Some(item) = self.collection_item(ty, list) {
                return Some(item);
            }
            env = frame;
        }
    }

    // A nonempty, complete label set can identify a plain record even
    // alongside an open JSON map. Never choose by successful conversion.
    fn entry_type(
        &mut self,
        id: SymbolId,
        ty: TermId,
        list: bool,
        env: EnvironmentId,
    ) -> Option<EntryType> {
        if let Some(item) = self
            .collection_item(ty, list)
            .or_else(|| self.formatted_item(id, ty, list, env))
        {
            return Some(EntryType::Uniform(item));
        }
        if list {
            return None;
        }
        let core = &self.session.core;
        let g = core.grammar();
        let mut record = None;
        for arm in self.alternatives(ty, true)?.arms {
            let row = self.row(arm, env)?;
            match core.symbol(row.0).kind() {
                Kind::Record
                    if record.is_none()
                        && !matches!(self.session.store.term(arm), Term::Declared { .. }) =>
                {
                    let at = core.symbol(row.0).origin.node()?;
                    let body = g.first(g.first(at, "record_extent")?, "record_body")?;
                    if !nodes(body).all(|field| g.is(field, "field_decl")) {
                        return None;
                    }
                    record = Some(row);
                }
                Kind::BuiltinType => {}
                _ => return None,
            }
        }
        record.map(EntryType::Record)
    }

    pub(super) fn policy_object(
        &mut self,
        id: SymbolId,
        atom: &'a Value,
        scope: crate::declarations::model::ScopeId,
        env: EnvironmentId,
        ty: TermId,
        fact: &Json,
        todo: &mut Vec<(&'a Value, Option<TermId>)>,
    ) -> bool {
        let Some(item) = self.entry_type(id, ty, false, env) else {
            return false;
        };
        if !self.projected_literal(id, atom, env, ty) {
            let start = todo.len();
            self.object_entries(id, atom, scope, env, item, fact, Some(todo));
            todo[start..].reverse();
        }
        true
    }

    fn object_entries(
        &mut self,
        id: SymbolId,
        atom: &'a Value,
        scope: crate::declarations::model::ScopeId,
        env: EnvironmentId,
        item: EntryType,
        fact: &Json,
        mut policies: Option<&mut Vec<(&'a Value, Option<TermId>)>>,
    ) {
        let g = self.session.core.grammar();
        let mut work = vec![(atom, item)];
        while let Some((object, carrier)) = work.pop() {
            let mut labels = HashSet::new();
            for entry in nodes(object) {
                let (value, expected) = if g.is(object, "list_literal") {
                    let EntryType::Uniform(item) = carrier else {
                        unreachable!()
                    };
                    (entry, item)
                } else {
                    let mut parts = nodes(entry);
                    let (Some(head), Some(value), None) =
                        (parts.next(), parts.next(), parts.next())
                    else {
                        self.fail(id, entry, "E_TYPE", "expected a named object entry");
                        continue;
                    };
                    let Some(label) = g
                        .first(head, "path")
                        .filter(|path| nodes(path).count() == 1)
                        .and_then(first_text)
                    else {
                        self.fail(id, head, "E_TYPE", "expected a simple object key");
                        continue;
                    };
                    if !labels.insert(label) {
                        self.fail(id, head, "E_DUPLICATE", "duplicate object key");
                    }
                    let ty = match carrier {
                        EntryType::Uniform(item) => item,
                        EntryType::Record(row) => {
                            let Some(ty) = self.field_term(id, row, label) else {
                                self.fail(id, head, "E_TYPE", "unknown record field");
                                continue;
                            };
                            ty
                        }
                    };
                    (value, ty)
                };
                let nested = self.default_atom(value);
                if matches!(g.rule(nested), "object_literal" | "list_literal")
                    && nodes(nested).next().is_some()
                {
                    // Nonempty literals supply a present value. Open optional
                    // applications need the same unwrapping as top-level policies.
                    let payload = self.collection_payload(expected);
                    if let Some(inner) =
                        self.entry_type(id, payload, g.is(nested, "list_literal"), env)
                    {
                        work.push((nested, inner));
                    } else {
                        self.fail(
                            id,
                            value,
                            "E_CONSTRAINT",
                            "expected a unique collection carrier",
                        );
                    }
                } else if let Some(todo) = policies.as_deref_mut()
                    && self.policy_inputs(scope, nested).0
                {
                    // Queue values only. Labels and record coverage are checked here.
                    todo.push((value, Some(expected)));
                } else if matches!(g.rule(nested), "number" | "negate")
                    && let Some(carrier) = self.exact_object_number(expected)
                    && self.numeric_default(id, value, env, carrier, fact)
                {
                    // One numeric carrier. A competing numeric arm must use ordinary admission.
                } else if self
                    .contextual_default(id, value, scope, env, expected, fact)
                    .is_none()
                    && let Some(constraint) =
                        self.default_constraint(id, value, env, expected, fact)
                    && let Some(Err(d)) = self.default_value(value, scope, env, constraint)
                {
                    self.record(id, d);
                }
            }
            if let EntryType::Record((owner, _)) = carrier
                && let Some(scope) = self.session.core.symbol(owner).members()
                && self.session.core.names(scope).iter().any(|(name, field)| {
                    self.session.core.symbol(field).kind() == Kind::Field && !labels.contains(name)
                })
            {
                self.fail(id, object, "E_CONSTRAINT", "incomplete record default");
            }
        }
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
        if self.projected_literal(id, site, env, ty) {
            return Some(None);
        }
        if (list || g.is(atom, "object_literal")) && nodes(atom).next().is_none() {
            return self.empty_collection(id, site, scope, env, ty, fact, list);
        }
        if g.is(atom, "object_literal")
            && let Some(item) = self.entry_type(id, ty, false, env)
        {
            self.object_entries(id, atom, scope, env, item, fact, None);
            return Some(None);
        }
        if let Some(result) = self.proven_default(id, site, scope, env, ty) {
            // A bare value parameter and a compound pending expression both
            // need their length checked again in the concrete instance.
            if result.is_some_and(|t| self.session.store.contains_dependent(t)) {
                self.obligation(id, site, "field default", None, fact);
                return Some(None);
            }
            return Some(result);
        }
        if self.numeric_default(id, site, env, ty, fact) {
            return Some(None);
        }
        if g.is(atom, "null") {
            self.null_default(id, site, ty, env, fact);
            return Some(None);
        }
        if list
            && let Some((family, args)) = self.builtin_application(ty)
            && Some(family) == self.session.core.intrinsic("list")
            && let Some(item) = self.session.store.element(args, 0)
            && let Some(owner) = self.enum_destination(item)
            && nodes(atom).all(|child| g.is(self.default_atom(child), "path"))
        {
            for child in nodes(atom) {
                match self.session.resolve_checked(child, scope, env) {
                    Ok(actual) if self.enum_identity(actual) == Some(owner) => {}
                    Ok(_) => self.fail(
                        id,
                        child,
                        "E_CONSTRAINT",
                        "expected a variant of the declared enum",
                    ),
                    Err(d) => self.record(id, d),
                }
            }
            return Some(None);
        }
        if list && let Some(carrier) = self.list_carrier(id, env, ty) {
            let result = self.session.field_default(site, scope, env, carrier);
            // A pending list can contain independently invalid siblings.
            // Check them now, and localize aggregate type errors to an item.
            let inspect = match &result {
                Ok(term) => self.session.store.contains_dependent(*term),
                Err(d) => d.code == "E_CONSTANT_OPERAND_TYPE",
            };
            if inspect {
                let mut todo = vec![(atom, carrier)];
                let mut invalid = false;
                while let Some((value, expected)) = todo.pop() {
                    if g.is(self.default_atom(value), "list_literal")
                        && let Some((family, args)) = self.builtin_application(expected)
                        && Some(family) == self.session.core.intrinsic("list")
                        && let Some(inner) = self.session.store.element(args, 0)
                    {
                        let start = todo.len();
                        todo.extend(nodes(self.default_atom(value)).map(|child| (child, inner)));
                        todo[start..].reverse();
                    } else if let Err(item) =
                        self.session.field_default(value, scope, env, expected)
                    {
                        self.record(id, item);
                        invalid = true;
                    }
                }
                if invalid {
                    return Some(None);
                }
            }
            return Some(match result {
                Ok(value) => Some(value),
                Err(d) => {
                    self.record(id, d);
                    None
                }
            });
        }
        let direct_enum = g.is(atom, "path") && self.enum_destination(ty).is_some();
        let Alternatives { arms, .. } = self.alternatives(ty, direct_enum)?;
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
            "path" => {
                let actual = match self.session.resolve_checked(site, scope, env) {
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
                    let expected = match self.integer_default_constraint(id, site, env, arm) {
                        Ok(Some(base)) => base,
                        Ok(None) => self.literal_constraint(id, site, env, arm, fact),
                        Err(()) => continue,
                    };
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
