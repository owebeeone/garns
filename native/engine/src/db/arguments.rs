//! Presentation of independent argument failures. The binder keeps the
//! original causal conditions for projection and candidate classification.
use super::*;
use garns_decl::declarations::model::{Entity, Note, ScopeRole};
use k::dependence::ConditionKind;

impl<'a> Db<'a> {
    pub(crate) fn group_argument_errors(&self, errors: &mut [(usize, Stop)]) {
        if errors.len() < 2 || !self.checks_library() {
            return;
        }
        // A binder's leading arity fault can depend on the receiver's
        // signature. Retain its cause: only if that fault actually wins
        // classification should it present the independent siblings.
        let mut members = Vec::new();
        for (index, (_, stop)) in errors.iter().enumerate() {
            let Stop::Failed(f) = stop else { continue };
            let Some(c) = f.reasons.single_condition() else {
                continue;
            };
            if c.fault != f.reported
                || !matches!(c.kind,ConditionKind::AnyOf(dep) if dep==Dep::default() || index==0 && self.fault(&c.fault)==FaultKind::Arity)
            {
                continue;
            }
            let d = self.diagnostic(&f.reported);
            if matches!(
                d.0,
                FaultKind::Arity | FaultKind::ArgumentKind | FaultKind::Name
            ) && d.1.0 != 0
                && !matches!(d.2, Detail::Arguments(_))
            {
                members.push((index, d));
            }
        }
        if members.len() < 2 {
            return;
        }
        let (index, (_, site, _)) = members[0];
        let group = self
            .ids
            .borrow_mut()
            .argument_groups
            .intern(members.into_iter().map(|(_, d)| d).collect())
            .0;
        if let Stop::Failed(f) = &mut errors[index].1 {
            self.reposition(f, site, Detail::Arguments(group));
        }
    }

    pub(crate) fn missing_input(
        &self,
        member: SymbolId,
        parameter: SymbolId,
        term: TermId,
        forwarded: q::Site,
    ) -> Option<Detail> {
        let actual = self.actual_symbol(term)?;
        if self.symbol(actual).kind() != Kind::Module
            || self.symbol(self.owner_of(member)?).kind() != Kind::Module
        {
            return None;
        }
        Some(Detail::MissingInput {
            member,
            parameter,
            actual,
            forwarded,
        })
    }

    fn owner_of(&self, id: SymbolId) -> Option<SymbolId> {
        let ScopeRole::Owned(owner) = self.core.scope(self.symbol(id).scope).role else {
            return None;
        };
        Some(owner)
    }

    fn formal_at(&self, site: q::Site) -> Option<SymbolId> {
        let loc = self.loc(site);
        let path = spine(self.g(), loc.at).ok()??;
        if !path.steps.is_empty() {
            return None;
        }
        let formal = self.core.lookup(path.name?, loc.scope)?;
        matches!(self.symbol(formal).entity, Entity::Formal(_)).then_some(formal)
    }

    // Resolve the relative formal only at the concrete use. Two creations
    // that share the same application may have different source coordinates.
    fn caller_argument(&self, site: q::Site, env: EnvironmentId) -> Option<q::Site> {
        let formal = self.formal_at(site)?;
        let owner = self.owner_of(formal)?;
        let index = self
            .symbol(owner)
            .formals
            .iter()
            .position(|&f| f == formal)?;
        let creator = {
            let store = self.store();
            let key = store.instance_key(store.environment_instance(env)?);
            if key.declaration != owner {
                return None;
            }
            let creator = store.creation_sites(key.creation).next()?;
            creator
        };
        let decl = self.symbol(creator);
        let reference = self.g().first(decl.origin.node()?, "type_ref")?;
        let path = spine(self.g(), reference).ok()??;
        let [Step::Bracket { arguments, .. }] = path.steps.as_slice() else {
            return None;
        };
        if self.core.lookup(path.name?, decl.scope) != Some(owner)
            || arguments
                .iter()
                .take(index + 1)
                .any(|arg| self.g().is(arg, "pack_expansion"))
        {
            return None;
        }
        Some(self.site(arguments.get(index)?, decl.scope))
    }

    pub fn argument_diagnostics(
        &self,
        error: Diagnostic,
        env: EnvironmentId,
    ) -> (Diagnostic, Vec<Diagnostic>) {
        let (kind, at, detail) = error;
        match detail {
            Detail::Arguments(id) => {
                let group = self.ids.borrow().argument_groups.get(id).clone();
                (group[0], group[1..].to_vec())
            }
            Detail::FamilyMember(_) if kind == FaultKind::Constraint => (
                (kind, at, Detail::Plain),
                vec![(FaultKind::FamilyArgumentKind, at, detail)],
            ),
            Detail::MissingInput { .. } => (
                (kind, self.caller_argument(at, env).unwrap_or(at), detail),
                vec![],
            ),
            _ => (error, vec![]),
        }
    }

    fn argument_note(&self, site: q::Site, parameter: SymbolId) -> Option<Note> {
        let loc = self.loc(site);
        let (line, column) = position(loc.at);
        let owner = &self.symbol(self.owner_of(parameter)?).name;
        let name = &self.symbol(parameter).name;
        Some(Note {
            file: self.core.scope_file(loc.scope).to_owned(),
            line,
            column,
            declaration: format!("argument {owner}.{name}"),
        })
    }

    pub fn argument_notes(&self, site: q::Site, detail: Detail) -> Option<(String, Vec<Note>)> {
        // Single-diagnostic consumers must still see the primary's
        // captured notes and explanation, without publishing the group.
        if let Detail::Arguments(id) = detail {
            let (_, at, primary) = self.ids.borrow().argument_groups.get(id)[0];
            return self.capture_diagnostic(at, primary);
        }
        if let Detail::FamilyMember(member) = detail {
            return Some((
                format!(
                    "{} expects a module family, got a selected component",
                    self.symbol(member).name
                ),
                vec![self.core.note(member)],
            ));
        }
        let Detail::MissingInput {
            member,
            parameter,
            actual,
            forwarded,
        } = detail
        else {
            return None;
        };
        let mut notes = [self.owner_of(member)?, member, parameter, actual]
            .map(|s| self.core.note(s))
            .to_vec();
        if site != forwarded {
            notes.push(self.argument_note(site, self.formal_at(forwarded)?)?);
        }
        notes.push(self.argument_note(forwarded, parameter)?);
        Some((
            format!(
                "supplied module argument {} does not provide required member {}",
                self.symbol(actual).name,
                self.symbol(member).name
            ),
            notes,
        ))
    }
}
