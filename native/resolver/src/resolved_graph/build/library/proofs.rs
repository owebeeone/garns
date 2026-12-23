//! Prove type formation in an open library without assigning an actual provider.
use super::*;
use crate::declarations::{
    kinds::{ParameterKind, Visibility},
    model::FormalRole,
};
use crate::templates::{Domain, Segment};

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Expected {
    Type,
    Relationship,
    OptionalRelationship,
    ExplicitIdentity,
    Target,
}

impl<'a> Library<'a> {
    pub(super) fn proved_declaration_type(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        ty: TermId,
    ) -> bool {
        let decl = self.session.core.symbol(id);
        let Some(node) = decl.origin.node() else {
            return false;
        };
        let g = self.session.core.grammar();
        let has_default = match decl.kind() {
            Kind::Field if matches!(g.rule(node), "field_decl" | "use_field") => {
                let scope = decl.scope;
                let modifiers = g.first(node, "field_block").unwrap_or(node);
                g.named(modifiers, "field_modifier")
                    .filter_map(|m| after_token(m, "default"))
                    .any(|site| !self.proven_policy_inputs(id, site, scope, env, ty))
            }
            Kind::NameAlias if !decl.formals.is_empty()
                && decl.formals.iter().all(|&p| matches!(
                    &self.session.core.symbol(p).entity, Entity::Formal(f)
                    if f.role == FormalRole::Tagged(ParameterKind::Type) && f.constraint.is_none()
                )) => false,
            Kind::Field if g.is(node, "relationship_decl") => false,
            Kind::Method if g.is(node, "signature_member") => false,
            // A plain identity wrapper has no additional validation body.
            // The target proof still has to establish keyed resource status.
            Kind::Intent
                if !self.selected && nodes(node).map(|n| g.rule(n)).eq([
                    "name", "template_parameters", "boolean_sequence",
                ]) && self.fixed_constructor(ty).is_some_and(|(symbol, _)| {
                    Some(symbol) == self.session.core.intrinsic("identity")
                }) => false,
            // A governed identity intent has no independent runtime
            // predicate. The Target proof below requires the keyed
            // resource contract and every application still binds it.
            Kind::Intent if !self.selected
                && g.first(node, "existence_block").is_some_and(|b| {
                    descendant_tokens(b).map(|t|t.text.as_str()).eq(["{","existence","governed","}"])
                })
                && nodes(node).map(|n|g.rule(n)).eq(["name","template_parameters","boolean_sequence","existence_block"])
                && self.fixed_constructor(ty).is_some_and(|(symbol,_)|Some(symbol)==self.session.core.intrinsic("identity")) => false,
            Kind::Type
                if decl.formals.is_empty()
                    && !crate::cst::has_token(node, "requires")
                    && matches!(self.session.store.term(ty), Term::Member { .. }) =>
            {
                false
            }
            _ => return false,
        };
        let types = Domain::only(Category::Type)
            .union(Domain::only(Category::Record))
            .union(Domain::only(Category::Intent));
        let expected = if g.is(node, "relationship_decl") {
            Expected::Relationship
        } else if g
            .named(node, "field_modifier")
            .any(|modifier| crate::cst::first_text(modifier) == Some("inverse"))
        {
            // A type formal need not be an identity. Optional wrappers do
            // not discharge the inverse role of an ordinary field.
            Expected::ExplicitIdentity
        } else {
            Expected::Type
        };
        let mut work = vec![(ty, expected)];
        let mut seen = HashSet::new();
        while let Some((term, expected)) = work.pop() {
            let store = &self.session.store;
            let t = store.unalias(term);
            if !seen.insert((t, expected)) {
                continue;
            }
            if expected == Expected::Type
                && !store.contains_dependent(t)
                && store.category(t).is_some_and(|c| types.accepts(c))
            {
                continue;
            }
            match *store.term(t) {
                Term::Variable { .. } | Term::Member { .. }
                    if expected == Expected::ExplicitIdentity =>
                {
                    return false;
                }
                // A default may still need the particular payload, even when
                // the outer optional or collection constructor is known.
                Term::Variable { domain, .. }
                    if expected == Expected::Type && !has_default && types.includes(domain) => {}
                Term::Variable { symbol, .. } if expected != Expected::Type => {
                    let Entity::Formal(formal) = &self.session.core.symbol(symbol).entity else {
                        return false;
                    };
                    let Some(site) = formal.constraint else {
                        return false;
                    };
                    if formal.role != FormalRole::Tagged(ParameterKind::Target) {
                        return false;
                    }
                    let scope = formal.constraint_scope;
                    let Ok(contract) = self.session.resolve_scheduled(site, scope, env) else {
                        return false;
                    };
                    let store = &self.session.store;
                    let Term::Nominal { symbol, .. } = *store.term(store.unalias(contract)) else {
                        return false;
                    };
                    if Some(symbol) != self.session.core.intrinsic("resource") {
                        return false;
                    }
                }
                Term::Member { .. } => {
                    let Some(member) = self
                        .public_constraint_member(t, env)
                        .or_else(|| self.fixed_module_record(t, env))
                    else {
                        return false;
                    };
                    let symbol = self.session.core.symbol(member);
                    let valid = if expected != Expected::Type {
                        symbol.kind() == Kind::Target && !symbol.is_keyless_resource()
                    } else {
                        matches!(
                            symbol.kind(),
                            Kind::Intent
                                | Kind::Type
                                | Kind::Enum
                                | Kind::Primitive
                                | Kind::ValueType
                                | Kind::Record
                        )
                    };
                    if !valid || !symbol.formals.is_empty() {
                        return false;
                    }
                }
                Term::Declared {
                    reference,
                    target,
                    transparent: true,
                } if expected == Expected::Type
                    && matches!(
                        store.term(reference),
                        Term::Bound { .. } | Term::Nominal { .. }
                    ) =>
                {
                    work.push((target, Expected::Type));
                }
                Term::PendingApplication { .. } | Term::Application { .. }
                    if expected != Expected::Target =>
                {
                    let Some((family, args)) = self.fixed_constructor(t) else {
                        return false;
                    };
                    let core = &self.session.core;
                    if core.symbol(family).kind() == Kind::Record {
                        if expected != Expected::Type || has_default {
                            return false;
                        }
                        work.extend(args.into_iter().map(|a| (a, Expected::Type)));
                        continue;
                    }
                    if family == core.type_union() && expected == Expected::Type {
                        let [arms] = args.as_slice() else {
                            return false;
                        };
                        let Term::Pack(pack) = *store.term(*arms) else {
                            return false;
                        };
                        work.extend(store.elements(pack).map(|a| (a, Expected::Type)));
                        continue;
                    }
                    let input = match (core.symbol(family).name.as_str(), args.len(), expected) {
                        // Binding permits a bare target only directly inside
                        // the relationship's outer optional constructor.
                        ("optional", 1, Expected::Relationship) => Expected::OptionalRelationship,
                        ("optional", 1, Expected::OptionalRelationship) => {
                            Expected::ExplicitIdentity
                        }
                        ("optional", 1, _) => expected,
                        ("identity", 1, _) => Expected::Target,
                        ("list" | "set", 1, Expected::Type) | ("object", 2, Expected::Type) => {
                            Expected::Type
                        }
                        _ => return false,
                    };
                    work.extend(args.into_iter().map(|a| (a, input)));
                }
                _ => return false,
            }
        }
        true
    }

    // Use the same fixed-signature requirement as symbolic publication.
    fn fixed_constructor(&self, term: TermId) -> Option<(SymbolId, Vec<TermId>)> {
        let store = &self.session.store;
        let (constructor, args) = match store.term(term) {
            Term::PendingApplication { family, segments } => {
                let [Segment::Known(args)] = segments.as_slice() else {
                    return None;
                };
                (*family, *args)
            }
            Term::Application {
                family, arguments, ..
            } => (*family, *arguments),
            _ => return None,
        };
        let Term::Family { symbol, .. } = *store.term(constructor) else {
            return None;
        };
        (self.session.core.symbol(symbol).kind() == Kind::BuiltinType
            || open_record_constructor(&self.session, symbol, store.len(args)))
            .then(|| (symbol, store.elements(args).collect()))
    }

    // For F[M].R, admission follows from the same resolved surface on both
    // module parameters. Prove only the public record kind, never a binding
    // or equality between R at distinct applications.
    fn fixed_module_record(&mut self, t: TermId, env: EnvironmentId) -> Option<SymbolId> {
        use garns_kernel::Slot;
        let store = &self.session.store;
        let Term::Member { receiver, name } = *store.term(t) else {
            return None;
        };
        let Term::PendingApplication {
            family,
            ref segments,
        } = *store.term(store.unalias(receiver))
        else {
            return None;
        };
        let [Segment::Known(pack)] = segments.as_slice() else {
            return None;
        };
        let Term::Family {
            symbol, signature, ..
        } = *store.term(family)
        else {
            return None;
        };
        let owner = self.session.core.symbol(symbol);
        let node = owner.origin.node()?;
        let g = self.session.core.grammar();
        if owner.kind() != Kind::Module
            || !g.is(node, "module_decl")
            || nodes(node)
                .any(|n| !matches!(g.rule(n), "name" | "template_parameters" | "module_body"))
        {
            return None;
        }
        let body = g.first(node, "module_body")?;
        if nodes(body).any(|m| {
            matches!(
                g.rule(m),
                "module_requirement" | "shared_inherit" | "adopt_decl"
            )
        }) {
            return None;
        }
        let record = self
            .session
            .core
            .names(owner.members()?)
            .get(store.name_text(name))?;
        let member = self.session.core.symbol(record);
        if member.kind() != Kind::Record
            || member.visibility != Visibility::Public
            || !member.formals.is_empty()
        {
            return None;
        }
        let [slot] = store.signature_of(signature).formals.as_slice() else {
            return None;
        };
        let Slot::Fixed {
            domain,
            constraint: Some(required),
            family: None,
            default: None,
        } = slot.slot
        else {
            return None;
        };
        if domain != Domain::only(Category::Module)
            || !matches!(store.term(required), Term::Surface(_))
            || store.contains_dependent(required)
        {
            return None;
        }
        if store.len(*pack) != 1 {
            return None;
        }
        let arg = store.unalias(store.element(*pack, 0)?);
        let Term::Variable { symbol, .. } = *store.term(arg) else {
            return None;
        };
        let Entity::Formal(actual) = &self.session.core.symbol(symbol).entity else {
            return None;
        };
        if actual.role != FormalRole::Module {
            return None;
        }
        let (site, scope) = (actual.constraint?, actual.constraint_scope);
        let supplied = self.session.resolve_scheduled(site, scope, env).ok()?;
        if self.session.store.unalias(supplied) != required {
            return None;
        }
        // A specialized family cannot expose an implicit common surface.
        let surface = self
            .session
            .executable_member(family, site, scope, env, "Surface")
            .ok()?;
        matches!(self.session.store.term(surface), Term::Surface(inner) if *inner == family)
            .then_some(record)
    }

    // Follow only promises made by the public header. A bare generic module
    // with specializations has no implicit common surface. Ask the scheduler
    // for that surface instead of assuming its primary body always wins.
    pub(super) fn public_constraint_member(
        &mut self,
        mut t: TermId,
        env: EnvironmentId,
    ) -> Option<SymbolId> {
        let mut path = Vec::new();
        let store = &self.session.store;
        while let Term::Member { receiver, name } = *store.term(t) {
            path.push(store.name_text(name).to_owned());
            t = store.unalias(receiver);
        }
        let Term::Variable { mut symbol, .. } = *store.term(t) else {
            return None;
        };
        while let Some(name) = path.pop() {
            if name == "Surface" {
                return None;
            }
            let Entity::Formal(formal) = &self.session.core.symbol(symbol).entity else {
                return None;
            };
            if !matches!(
                formal.role,
                FormalRole::Module | FormalRole::Tagged(ParameterKind::Component)
            ) {
                return None;
            }
            let (site, scope) = (formal.constraint?, formal.constraint_scope);
            let contract = self.session.resolve_scheduled(site, scope, env).ok()?;
            let contract = self.session.store.unalias(contract);
            let surface = match *self.session.store.term(contract) {
                Term::Surface(_) => contract,
                Term::Nominal { symbol, .. }
                | Term::Bound { symbol, .. }
                | Term::Family { symbol, .. }
                    if self.session.core.symbol(symbol).kind() == Kind::Module =>
                {
                    self.session
                        .executable_member(contract, site, scope, env, "Surface")
                        .ok()?
                }
                _ => return None,
            };
            let Term::Surface(inner) = *self.session.store.term(surface) else {
                return None;
            };
            let owner = match *self.session.store.term(inner) {
                Term::Nominal { symbol, .. }
                | Term::Bound { symbol, .. }
                | Term::Family { symbol, .. } => symbol,
                _ => return None,
            };
            let core = &self.session.core;
            let members = core.symbol(owner).members()?;
            symbol = core.names(members).get(&name)?;
            if core.symbol(symbol).visibility != Visibility::Public {
                return None;
            }
        }
        Some(symbol)
    }
}
