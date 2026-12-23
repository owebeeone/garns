//! Keep declared alias occurrences separate from transparent type equality.
use super::*;
use crate::templates::Segment;

impl<'a> Builder<'_, 'a> {
    // Actuals may be unused by the alias body. Prepare each independently
    // in the caller frame, sharing the semantic term cache with ordinary fields.
    fn prepared_type(
        &mut self,
        t: TermId,
        site: SymbolId,
        owner: usize,
        depth: usize,
    ) -> Result<Target, Error> {
        let t = self.session.store.unalias(t);
        if matches!(
            self.session.store.term(t),
            Term::PendingApplication { .. } | Term::Application { .. }
        ) && let Some(order) = super::library::symbolic_record_field(self.session, site, t, None)
        {
            for item in order {
                if self.terms.contains_key(&item) {
                    continue;
                }
                let target = if let Term::PendingApplication { family, segments } =
                    self.session.store.term(item)
                {
                    let [crate::templates::Segment::Known(pack)] = segments.as_slice() else {
                        unreachable!()
                    };
                    let Term::Family {
                        symbol,
                        environment,
                        ..
                    } = *self.session.store.term(*family)
                    else {
                        unreachable!()
                    };
                    if self.session.core.symbol(symbol).kind() == Kind::Record {
                        let bindings = self
                            .session
                            .core
                            .symbol(symbol)
                            .formals
                            .iter()
                            .copied()
                            .zip(self.session.store.elements(*pack))
                            .collect();
                        let provider = self.record_provider(symbol, environment)?;
                        let bound =
                            self.session
                                .store
                                .owned_environment(environment, symbol, bindings);
                        let row = self.owned_record_at(symbol, bound, provider, depth + 1)?;
                        Target::Declaration(row)
                    } else {
                        let args = self
                            .session
                            .store
                            .elements(*pack)
                            .map(|a| self.terms[&self.session.store.unalias(a)])
                            .collect();
                        self.contextual(
                            item,
                            symbol,
                            self.session.store.empty_environment(),
                            "application",
                            args,
                            site,
                        )?
                    }
                } else {
                    self.selected_target(item, site, owner)?
                };
                self.terms.insert(item, target);
            }
        }

        self.selected_target(t, site, owner)
    }

    fn applied_field(
        &mut self,
        declared: TermId,
        site: SymbolId,
        owner: usize,
        depth: usize,
    ) -> Result<usize, Error> {
        let Target::Declaration(ty) = self.prepared_type(declared, site, owner, depth)? else {
            return Err(self.unsupported(site, "expected declared field type"));
        };
        let store = &self.session.store;
        let Term::Alias { reference, .. } = *store.term(declared) else {
            return Ok(ty);
        };
        let (family, pack) = match store.term(reference) {
            Term::Application {
                family, arguments, ..
            } => (*family, *arguments),
            Term::PendingApplication { family, segments } => {
                let [Segment::Known(pack)] = segments.as_slice() else {
                    return Err(self.unsupported(site, "alias argument pack remains open"));
                };
                (*family, *pack)
            }
            Term::Bound { symbol, .. } | Term::Nominal { symbol, .. }
                if self.session.core.symbol(*symbol).kind() == Kind::NameAlias =>
            {
                let symbol = *symbol;
                let instance = match *store.term(reference) {
                    Term::Bound { environment, .. } => store.environment_instance(environment),
                    _ => None,
                };
                let provider = instance
                    .map(|i| self.component_node(i))
                    .transpose()?
                    .unwrap_or(owner);
                let node = self.allocate_owned(symbol, provider);
                if matches!(self.nodes[node].view, View::Base) {
                    self.nodes[node].view = View::Alias { target: ty };
                }
                return Ok(node);
            }
            _ => return Ok(ty),
        };
        let Term::Family {
            symbol,
            environment,
            ..
        } = *store.term(family)
        else {
            return Ok(ty);
        };
        if self.session.core.symbol(symbol).kind() != Kind::NameAlias {
            return Ok(ty);
        }
        let actuals: Vec<_> = store.elements(pack).collect();
        let provider = store
            .environment_instance(environment)
            .map(|i| self.component_node(i))
            .transpose()?;
        let selected = self
            .session
            .published_application(reference)
            .map_or(symbol, |(s, _)| s);
        let arguments = actuals
            .into_iter()
            .map(|arg| self.prepared_type(arg, site, owner, depth))
            .collect::<Result<Vec<_>, _>>()?;
        let key = (symbol, selected, provider, arguments.clone());
        if let Some(&node) = self.applied_aliases.get(&key) {
            if !matches!(self.nodes[node].view,View::Alias{target} if target==ty) {
                return Err(self.unsupported(site, "conflicting targets for one applied alias"));
            }
            return Ok(node);
        }
        let formals = self.session.core.symbol(symbol).formals.clone();
        if formals.len() != arguments.len() {
            return Err(self.unsupported(site, "alias argument count disagrees with formals"));
        }
        let bindings = formals
            .into_iter()
            .zip(arguments.iter().copied())
            .map(|(formal, actual)| (self.formal(formal), actual))
            .collect();
        let node = self.append(symbol, View::Alias { target: ty });
        self.nodes[node].context = Context {
            role: "applied_alias",
            identity_owner: provider,
            bindings,
            arguments,
            definition: self.header(selected),
            ..Context::default()
        };
        self.applied_aliases.insert(key, node);
        Ok(node)
    }

    pub(in crate::resolved_graph::build) fn field_type(
        &mut self,
        declared: TermId,
        site: SymbolId,
        owner: usize,
        at: &'a Value,
        local: EnvironmentId,
        depth: usize,
    ) -> Result<usize, Error> {
        let union = self.session.core.type_union();
        let store = &self.session.store;
        let Term::Application {
            family, arguments, ..
        } = *store.term(declared)
        else {
            return self.applied_field(declared, site, owner, depth);
        };
        if !matches!(store.term(family),Term::Family{symbol,..} if *symbol==union)
            || !crate::cst::has_token(at, "|")
        {
            return self.applied_field(declared, site, owner, depth);
        }
        let Some(Term::Pack(pack)) = store.element(arguments, 0).map(|t| store.term(t)) else {
            return Err(self.unsupported(site, "missing union pack"));
        };
        let expected: Vec<_> = store.elements(*pack).collect();
        // Concrete union formation erases transparent arm wrappers. Recover
        // the selected references at the checked sites in the same session.
        let scope = self.session.core.symbol(site).scope;
        let mut arms = Vec::new();
        for arm in nodes(at) {
            let term = self
                .session
                .resolve_scheduled(arm, scope, local)
                .map_err(|d| semantic(vec![d]))?;
            arms.push(library::field_aliases(self.session, term));
        }
        if arms.len() != expected.len()
            || !arms
                .iter()
                .zip(expected)
                .all(|(&a, b)| self.session.store.equivalent(a, b))
        {
            return Err(self.unsupported(site, "union arm selection disagrees with checked type"));
        }
        if !arms
            .iter()
            .any(|&a| matches!(self.session.store.term(a), Term::Alias { .. }))
        {
            return self.applied_field(declared, site, owner, depth);
        }
        let items = arms
            .into_iter()
            .map(|a| {
                self.applied_field(a, site, owner, depth)
                    .map(Target::Declaration)
            })
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(&node) = self.declared_unions.get(&items) {
            return Ok(node);
        }
        let pack = self.packs.len();
        self.packs.push(items.clone());
        let node = self.append(union, View::Type { fields: vec![] });
        self.nodes[node].context = Context {
            role: "application",
            definition: self.header(union),
            arguments: vec![Target::Pack(pack)],
            ..Context::default()
        };
        self.declared_unions.insert(items, node);
        Ok(node)
    }
}
