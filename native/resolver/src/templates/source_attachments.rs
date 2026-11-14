//! Target-scope evidence is retained by the successful source creation producer.
//! Consumers receive the actual checked module term and authored clause.
use super::resolve::Answer;
use super::{Category, InstanceId, Session, Term, TermId};
use crate::declarations::kinds::Kind;
use crate::declarations::model::{Entity, FormalRole, SymbolId};
use garns_syntax::Value;

#[derive(Clone, Copy)]
pub(crate) struct ResolvedTargetScope<'a> {
    pub module: TermId,
    pub clause: &'a Value,
}

#[derive(Clone, Copy)]
pub(crate) struct CreationAttachment<'a> {
    pub instance: InstanceId,
    pub creation: SymbolId,
    pub module: TermId,
    pub clause: &'a Value,
}

impl<'a> ResolvedTargetScope<'a> {
    pub(in crate::templates) fn attach(
        self,
        instance: InstanceId,
        creation: SymbolId,
    ) -> CreationAttachment<'a> {
        CreationAttachment {
            instance,
            creation,
            module: self.module,
            clause: self.clause,
        }
    }
}

/// The TypeReference task has already completed the actual semantic request.
/// This leaf checks its result; it performs no lookup, binding or application.
pub(in crate::templates) fn checked_target_scope<'a>(
    session: &mut Session<'a>,
    creation: SymbolId,
    module: TermId,
    clause: &'a Value,
) -> Answer<ResolvedTargetScope<'a>> {
    let mut target = session.store.unalias(module);
    let mut visited = crate::intern::map();
    let valid = loop {
        if visited.insert(target, ()).is_some() {
            break false;
        }
        match *session.store.term(target) {
            Term::Surface(inner) | Term::FamilyView { family: inner, .. } => {
                target = session.store.unalias(inner);
            }
            Term::Family { symbol, .. }
            | Term::Nominal { symbol, .. }
            | Term::Bound { symbol, .. } => {
                break session.core.symbol(symbol).kind() == Kind::Module;
            }
            Term::Application { .. } => {
                break session
                    .published_application(target)
                    .is_some_and(|(symbol, _)| session.core.symbol(symbol).kind() == Kind::Module);
            }
            Term::Variable { domain, .. } => break domain.accepts(Category::Module),
            Term::FamilyVariable { symbol, .. } => {
                break matches!(&session.core.symbol(symbol).entity,Entity::Formal(formal) if matches!(formal.role,FormalRole::Family {..}|FormalRole::Module));
            }
            // A dependent member has no demanded result category yet. Preserve
            // that actual unresolved term; its concrete use is checked again.
            Term::Member { .. } | Term::PendingReference { .. } => break true,
            Term::PendingApplication { family, .. } => {
                target = session.store.unalias(family);
            }
            _ => break false,
        }
    };
    if !valid {
        return session.fail(
            "E_TARGET_MODULE",
            "target metadata requires a module definition",
            clause,
            session.core.symbol(creation).scope,
        );
    }
    Ok(ResolvedTargetScope { module, clause })
}
