//! Project a receiver's formal bindings and lexical environment.
use super::{ALL, Children, Db, Eval, Fact, I, Stop, SymbolId, TermId, map};

impl Db<'_> {
    // The family declaration is the signature input of Apply. It cannot
    // alias a formal in the enclosing instance. A concrete module may
    // become a zero-slot family at the binder.
    pub(crate) fn signature_receiver(&self, term: TermId) -> Option<SymbolId> {
        use garns_kernel::{Category::Module, Term};
        match self.node(self.unalias(term)) {
            Term::Family { symbol, .. }
            | Term::Nominal { symbol, category: Module }
            | Term::Bound { symbol, category: Module, .. } => Some(symbol),
            _ => None,
        }
    }

    pub(crate) fn relative_bindings(&self, f: Fact) -> Option<Vec<(SymbolId, Fact)>> {
        use garns_kernel::{Category, Term};
        let mut inherited = Vec::new();
        let add = |inherited: &mut Vec<_>, s: SymbolId, term| {
            let d = self.descend(f.deps, I::Binding(self.store_path(0), self.sym(s).0), &ALL);
            inherited.push((s, Fact::new(term, d)));
        };
        // A module actual carries its own arguments and the bindings of
        // its lexical parents. Both are paths relative to the receiver.
        let environment = match self.node(self.unalias(f.term)) {
            Term::Application { family, arguments, .. } => {
                let Term::Family { symbol, environment, .. } = self.node(family) else { return None };
                for (i, &s) in self.symbol(symbol).formals.iter().enumerate() {
                    let term = self.store().element(arguments, i);
                    if let Some(term) = term {
                        add(&mut inherited, s, term);
                    }
                }
                environment
            }
            Term::Bound { category: Category::Module, environment, .. }
            | Term::Family { environment, .. } if self.capture_path(f).is_some() => environment,
            _ => return None,
        };
        if environment != self.empty() && self.capture_path(f).is_some() {
            let mut seen = map();
            for &(s, _) in &inherited {
                seen.insert(s, ());
            }
            let mut current = Some(environment);
            while let Some(env) = current {
                let entries = self.store().bindings(env).to_vec();
                for (s, term) in entries {
                    if seen.insert(s, ()).is_none() {
                        add(&mut inherited, s, term);
                    }
                }
                current = self.store().parent_environment(env);
            }
        }
        Some(inherited)
    }

    pub(crate) fn through(&self, f: Fact, v: Eval<Fact>) -> Eval<Fact> {
        let children = self.children(f.children);
        if matches!(v, Err(Stop::Failed(_)))
            && let Some(symbol) = self.signature_receiver(f.term)
        {
            // Substitute the signature and enclosing inputs simultaneously.
            let mut roots = match children.as_deref() {
                Some(Children::Bindings(items)) => self.roots(items),
                _ => self.relative_bindings(f).map(|inputs| self.roots(&inputs)).unwrap_or_else(map),
            };
            roots.insert(self.sym(symbol).0, f);
            return self.immediate(v, &roots);
        }
        let inherited;
        let bindings = if let Some(Children::Bindings(values)) = children.as_deref() {
            values
        } else {
            let Some(inputs) = self.relative_bindings(f) else { return v };
            inherited = inputs;
            &inherited
        };
        let value = self.substitute(v, bindings)?;
        Ok(self.with_enclosing_bindings(value, bindings))
    }

    // A nested module can read any enclosing formal, including a module
    // whose own children carry pack origins. Local bindings take precedence.
    pub(crate) fn with_enclosing_bindings(&self, mut value: Fact, bindings: &[(SymbolId, Fact)]) -> Fact {
        if matches!(
            self.node(self.unalias(value.term)),
            garns_kernel::Term::Family { .. }
                | garns_kernel::Term::Application { .. }
                | garns_kernel::Term::Bound { .. }
        ) {
            let nested = self.children(value.children);
            let mut combined = match nested.as_deref() {
                Some(Children::Bindings(v)) => v.clone(),
                _ => vec![],
            };
            let local = self.roots(&combined);
            combined.extend(bindings.iter().filter(|v| !local.contains_key(&self.sym(v.0).0)).copied());
            if !combined.is_empty() {
                value.children = self.children_id(Children::Bindings(combined));
            }
        }
        value
    }
}
