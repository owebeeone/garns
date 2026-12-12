//! Project only paths read by the producer. Child views belong to answers,
//! never to the key of a member, selection or compatibility request.
use crate::{
    catalogue as q,
    db::{Db, Eval, Fact, Scalar, Stop, Uses},
};
use garns_kernel::{
    Facet, InputPath as I, Path, TermId,
    declarations::model::SymbolId,
    dependence::Dep,
    intern::{Map, map},
};
const ALL: [Facet; 6] =
    [Facet::Value, Facet::Kind, Facet::Type, Facet::Validity, Facet::Shape, Facet::Member];
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub(crate) enum Children {
    Bindings(Vec<(SymbolId, Fact)>),
    Elements(Vec<Fact>),
}
impl Db<'_> {
    pub(crate) fn pack_fact(&self, term: TermId, deps: Uses, elements: Vec<Fact>) -> Fact {
        let mut f = Fact::new(term, deps);
        if !elements.is_empty() {
            f.children = self.children_id(Children::Elements(elements));
        }
        f
    }
    pub(crate) fn list(&self, values: Vec<Fact>, deps: Uses) -> Eval<Fact> {
        let id = self.constant(Scalar::List(values.iter().map(|v| self.unalias(v.term)).collect()))?;
        Ok(self.pack_fact(id, deps, values))
    }
    pub(crate) fn element(&self, f: Fact, i: usize) -> Uses {
        if let Some(Children::Elements(items)) = self.children(f.children).as_deref()
            && let Some(child) = items.get(i)
        {
            return child.deps;
        }
        self.descend(f.deps, I::Element(self.store_path(0), i), &ALL)
    }
    fn store_path(&self, id: u32) -> Path {
        self.store().db.path(I::Root(id))
    }
    fn descend(&self, parent: Uses, step: I, facets: &[Facet]) -> Uses {
        let mut store = self.store();
        let mut result = Uses::default();
        for &facet in facets {
            let mut cursor = store.db.cursor(parent[facet]);
            while let Some((base, source)) = store.db.next(&mut cursor) {
                let child = match step {
                    I::Element(_, i) => I::Element(base, i),
                    I::Argument(_, i) => I::Argument(base, i),
                    I::Slice(_, i, j) => I::Slice(base, i, j),
                    I::Binding(_, s) => I::Binding(base, s),
                    I::Family(_) => I::Family(base),
                    I::Reference(_) => I::Reference(base),
                    I::Target(_) => I::Target(base),
                    I::Surface(_) => I::Surface(base),
                    I::Root(_) => continue,
                };
                let p = store.db.path(child);
                let a = store.db.atom(p, source);
                result[facet] = store.db.union(result[facet], a);
            }
        }
        result
    }
    fn lookup(
        &self,
        mut p: Path,
        facet: Facet,
        roots: &Map<u32, Fact>,
        indices: &mut Map<u32, Map<u32, Fact>>,
    ) -> Option<Fact> {
        let mut path = Vec::new();
        let mut outer = loop {
            let step = self.store().db.input(p);
            p = match step {
                I::Root(id) => break *roots.get(&id)?,
                I::Element(r, _)
                | I::Argument(r, _)
                | I::Binding(r, _)
                | I::Slice(r, _, _)
                | I::Family(r)
                | I::Target(r)
                | I::Surface(r)
                | I::Reference(r) => r,
            };
            path.push(step);
        };
        for (depth, step) in path.into_iter().enumerate().rev() {
            let children = self.children(outer.children);
            let value = match (children.as_deref(), step) {
                // A declared type exposes the target's children unchanged.
                (Some(_), I::Target(_))
                    if matches!(self.node(outer.term), garns_kernel::Term::Declared { .. }) =>
                {
                    Some(outer)
                }
                // A written application head never reads its payload (D-9.19).
                (Some(Children::Bindings(_)), I::Family(_)) => Some(Fact::closed(outer.term)),
                (Some(Children::Elements(items)), I::Element(_, i)) => items.get(i).copied(),
                // A complete value observation can represent a suffix after
                // forwarding. Only the observed interval contributes payload.
                (Some(Children::Elements(items)), I::Slice(_, start, end))
                    if depth == 0 && facet == Facet::Value =>
                {
                    items.get(start..end).map(|slice| {
                        let mut deps = Uses::default();
                        if outer.deps[facet] != Dep::default() {
                            for item in slice {
                                deps[facet] = self.union(deps[facet], item.deps[facet]);
                            }
                        }
                        Fact::new(outer.term, deps)
                    })
                }
                (Some(Children::Bindings(items)), I::Argument(_, i)) => items.get(i).map(|v| v.1),
                (Some(Children::Bindings(items)), I::Binding(_, s)) => {
                    let index = indices.entry(outer.children).or_insert_with(|| self.roots(items));
                    index.get(&s).copied()
                }
                _ => None,
            };
            outer = value.unwrap_or_else(|| Fact::new(outer.term, self.descend(outer.deps, step, &[facet])));
        }
        Some(outer)
    }
    pub(crate) fn roots(&self, items: &[(SymbolId, Fact)]) -> Map<u32, Fact> {
        items.iter().map(|(s, v)| (self.sym(*s).0, *v)).collect()
    }
    pub(crate) fn project(&self, value: Eval<Fact>, uses: &[(SymbolId, Uses)]) -> Eval<Fact> {
        if uses.is_empty() {
            return value;
        }
        // Only the dependency coordinates are inspected on this route.
        let term = match &value {
            Ok(f) => f.term,
            Err(_) => {
                let pack = self.store().pack([]);
                self.intern(garns_kernel::Term::Pack(pack))
            }
        };
        let bindings: Vec<_> = uses.iter().map(|&(s, d)| (s, Fact::new(term, d))).collect();
        self.substitute(value, &bindings)
    }
    // A projected value may itself carry binding and element proofs. Rewrite
    // each distinct child view once, in dependency order. The map is local
    // to this simultaneous substitution and contains no query answers.
    pub(crate) fn substitute(&self, value: Eval<Fact>, bindings: &[(SymbolId, Fact)]) -> Eval<Fact> {
        let indexed = self.roots(bindings);
        // R1 narrows kind, type and validity on a formal. The value,
        // shape and member roots still identify the forwarded child view,
        // even under a transparent alias. Keep the producer's other facets.
        let forwarded: Map<Dep, (Uses, Fact)> = bindings
            .iter()
            .filter(|(_, v)| v.children != 0)
            .map(|&(s, v)| {
                let root = self.root(s);
                (root[Facet::Value], (root, v))
            })
            .collect();
        let project = |v: Eval<Fact>| {
            if let Ok(f) = &v
                && f.children == 0
                && let Some((root, caller)) = forwarded.get(&f.deps[Facet::Value])
                && f.deps[Facet::Shape] == root[Facet::Shape]
                && f.deps[Facet::Member] == root[Facet::Member]
                && self.unalias(f.term) == self.unalias(caller.term)
            {
                if f.deps == *root {
                    return Ok(Fact { term: f.term, ..*caller });
                }
                let mut projected = self.immediate(v, &indexed)?;
                projected.children = caller.children;
                return Ok(projected);
            }
            // A union selected by pack index carries the individual
            // alternative proofs of that element through projection.
            if let Ok(f) = &v
                && f.children == 0
                && !forwarded.is_empty()
                && crate::reference::union::is(self, f.term)
            {
                let mut cursor = self.store().db.cursor(f.deps[Facet::Value]);
                loop {
                    let Some((path, source)) = self.store().db.next(&mut cursor) else { break };
                    if source == Facet::Value
                        && matches!(self.store().db.input(path), I::Element(_, _))
                        && let Some(child) = self.lookup(path, source, &indexed, &mut map())
                        && child.children != 0
                        && self.unalias(child.term) == self.unalias(f.term)
                    {
                        let mut projected = self.immediate(v, &indexed)?;
                        projected.children = child.children;
                        return Ok(projected);
                    }
                }
            }
            self.immediate(v, &indexed)
        };
        let leaf = matches!(&value, Ok(f) if f.children == 0);
        let mut root = project(value)?;
        if leaf || bindings.is_empty() {
            return Ok(root);
        }
        let mut rewritten: Map<u32, u32> = map();
        rewritten.insert(0, 0);
        let mut stack = vec![(root.children, false)];
        while let Some((id, ready)) = stack.pop() {
            if rewritten.contains_key(&id) {
                continue;
            }
            let view = self.children(id).expect("nonempty child view");
            if !ready {
                stack.push((id, true));
                match &*view {
                    Children::Bindings(v) => stack.extend(v.iter().map(|(_, f)| (f.children, false))),
                    Children::Elements(v) => stack.extend(v.iter().map(|f| (f.children, false))),
                }
                continue;
            }
            let mut output = (*view).clone();
            let apply = |item: &mut Fact| -> Eval<()> {
                let mut projected = project(Ok(*item))?;
                if item.children != 0 {
                    projected.children = rewritten[&item.children];
                }
                *item = projected;
                Ok(())
            };
            match &mut output {
                Children::Bindings(v) => {
                    for (_, item) in v {
                        apply(item)?;
                    }
                }
                Children::Elements(v) => {
                    for item in v {
                        apply(item)?;
                    }
                }
            }
            rewritten.insert(id, self.children_id(output));
        }
        root.children = rewritten[&root.children];
        Ok(root)
    }
    pub(crate) fn immediate(&self, value: Eval<Fact>, bindings: &Map<u32, Fact>) -> Eval<Fact> {
        if bindings.is_empty() {
            return value;
        }
        let mut paths: Map<Path, Uses> = map();
        let mut indices = map();
        let mut read = |dep: Dep| {
            if dep == Dep::default() {
                return;
            }
            let mut cursor = self.store().db.cursor(dep);
            loop {
                let atom = self.store().db.next(&mut cursor);
                let Some((p, facet)) = atom else { break };
                if let Some(f) = self.lookup(p, facet, bindings, &mut indices) {
                    paths.entry(p).or_default()[facet] = f.deps[facet];
                }
            }
        };
        match &value {
            Ok(f) => {
                for facet in ALL {
                    read(f.deps[facet]);
                }
            }
            Err(Stop::Failed(f)) => {
                let d = self.store().db.causes(&f.reasons);
                read(d);
            }
            Err(_) => return value,
        }
        if paths.is_empty() {
            return value;
        }
        let mut store = self.store();
        let site = store.db.site(paths);
        match value {
            Ok(mut f) => {
                f.deps = store.db.project(site, &f.deps);
                Ok(f)
            }
            Err(Stop::Failed(mut f)) => {
                f.reasons = store.db.project(site, &f.reasons);
                Err(Stop::Failed(f))
            }
            e => e,
        }
    }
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

    pub(crate) fn through(&self, f: Fact, v: Eval<Fact>) -> Eval<Fact> {
        let children = self.children(f.children);
        if matches!(v, Err(Stop::Failed(_)))
            && let Some(symbol) = self.signature_receiver(f.term)
        {
            // Substitute the signature and enclosing inputs simultaneously.
            let mut roots = match children.as_deref() {
                Some(Children::Bindings(items)) => self.roots(items),
                _ => map(),
            };
            roots.insert(self.sym(symbol).0, f);
            return self.immediate(v, &roots);
        }
        let mut inherited = Vec::new();
        let bindings = if let Some(Children::Bindings(values)) = children.as_deref() {
            values
        } else {
            // A formal can carry an instance. Its enclosing bindings are
            // paths inside that formal, not ambient roots of this use.
            let garns_kernel::Term::Application { family, arguments, .. } = self.node(self.unalias(f.term))
            else {
                return v;
            };
            let garns_kernel::Term::Family { symbol, .. } = self.node(family) else { return v };
            for (i, &s) in self.symbol(symbol).formals.iter().enumerate() {
                let term = self.store().element(arguments, i);
                if let Some(term) = term {
                    let d = self.descend(f.deps, I::Binding(self.store_path(0), self.sym(s).0), &ALL);
                    inherited.push((s, Fact::new(term, d)));
                }
            }
            &inherited
        };
        let mut value = self.substitute(v, bindings)?;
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
        Ok(value)
    }
    pub(crate) fn anchor(&self, v: Eval<Fact>, site: q::Site) -> Eval<Fact> {
        match v {
            Err(Stop::Failed(mut f)) if self.issue(&f.reported).1.0 == 0 => {
                let (kind, _, detail) = self.diagnostic(&f.reported);
                if let Stop::Failed(replacement) = self.fail_with(kind, site, Dep::default(), detail) {
                    if let [condition] = f.reasons.conditions()
                        && condition.fault == f.reported
                        && let garns_kernel::dependence::ConditionKind::AnyOf(dep) = condition.kind
                    {
                        f.reasons = q::Failure::one(replacement.reported.clone(), dep);
                    }
                    f.reported = if self.is_sealed(&f.reported) {
                        self.seal(replacement.reported)
                    } else {
                        replacement.reported
                    };
                }
                Err(Stop::Failed(f))
            }
            v => v,
        }
    }
}
