//! Project only paths read by the producer. Child views belong to answers,
//! never to the key of a member, selection or compatibility request.
use crate::{
    catalogue as q,
    db::{Db, Eval, Fact, Scalar, Stop, Uses},
};
use garns_kernel::{
    Facet, InputPath as I, Path, TermId,
    declarations::model::SymbolId,
    dependence::{Dep, Failure, Fault},
    intern::{Map, map},
};
pub(crate) mod affine;
mod ranges;
const ALL: [Facet; 6] =
    [Facet::Value, Facet::Kind, Facet::Type, Facet::Validity, Facet::Shape, Facet::Member];
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub(crate) enum Children {
    Bindings(Vec<(SymbolId, Fact)>),
    // Materialized prefix and an optional, already formed pack.
    Elements(Vec<Fact>, Option<Fact>),
}
// An ordinary condition permits a direct test of root ownership. The
// marker is local to this test and never becomes a query diagnostic.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct RootUse;
impl Fault for RootUse {
    fn permits_rejection(&self) -> bool {
        true
    }
}

// A binder owns one index per signature. Only accepted arguments extend
// its prefix, and written-only calls need no index unless admission fails.
#[derive(Default)]
pub(crate) struct BindingIndex {
    prepared: usize,
    indexed: Map<u32, Fact>,
    forwarded: Map<Dep, (Uses, Fact)>,
}
impl BindingIndex {
    pub(crate) fn project(
        &mut self,
        db: &Db<'_>,
        value: Eval<Fact>,
        bindings: &[(SymbolId, Fact)],
    ) -> Eval<Fact> {
        let added = &bindings[self.prepared..];
        self.indexed.reserve(added.len());
        for &(s, v) in added {
            self.indexed.insert(db.sym(s).0, v);
            // R1 narrows kind, type and validity on a formal. The value,
            // shape and member roots still identify the forwarded child view,
            // even under a transparent alias. Keep the producer's other facets.
            if v.children != 0 {
                let root = db.root(s);
                self.forwarded.insert(root[Facet::Value], (root, v));
            }
        }
        self.prepared = bindings.len();
        db.substitute_indexed(value, &self.indexed, &self.forwarded)
    }
}
// The same producer path can occur in several observations. Cache prefixes only
// during one substitution. Forwarded singleton paths stay symbolic until the leaf.
#[derive(Clone, Copy)]
enum Prefix {
    Known(Fact),
    Forwarded(TermId, Path, Facet),
}
fn reparent(step: I, base: Path) -> I {
    match step {
        I::Element(_, i) => I::Element(base, i),
        I::Argument(_, i) => I::Argument(base, i),
        I::Slice(_, i, j) => I::Slice(base, i, j),
        I::Binding(_, s) => I::Binding(base, s),
        I::Family(_) => I::Family(base),
        I::Reference(_) => I::Reference(base),
        I::Target(_) => I::Target(base),
        I::Surface(_) => I::Surface(base),
        I::Root(_) => step,
    }
}
fn parent(step: I) -> Option<Path> {
    match step {
        I::Element(r, _)
        | I::Argument(r, _)
        | I::Binding(r, _)
        | I::Slice(r, _, _)
        | I::Family(r)
        | I::Target(r)
        | I::Surface(r)
        | I::Reference(r) => Some(r),
        I::Root(_) => None,
    }
}
impl Db<'_> {
    pub(crate) fn pack_fact(&self, term: TermId, deps: Uses, elements: Vec<Fact>) -> Fact {
        let mut f = Fact::new(term, deps);
        if !elements.is_empty() {
            f.children = self.children_id(Children::Elements(elements, None));
        }
        f
    }
    pub(crate) fn list(&self, values: Vec<Fact>, deps: Uses) -> Eval<Fact> {
        let id = self.constant(Scalar::List(values.iter().map(|v| self.unalias(v.term)).collect()))?;
        Ok(self.pack_fact(id, deps, values))
    }
    pub(crate) fn element(&self, f: Fact, i: usize) -> Uses {
        self.element_fact(f, i, &ALL).deps
    }
    /// The selected term and its nested element or binding metadata travel together.
    pub(crate) fn child(&self, parent: Fact, i: usize, term: TermId) -> Fact {
        Fact { term, ..self.element_fact(parent, i, &ALL) }
    }
    fn element_fact(&self, mut f: Fact, mut i: usize, facets: &[Facet]) -> Fact {
        while let Some(Children::Elements(prefix, tail)) = self.children(f.children).as_deref() {
            if let Some(&child) = prefix.get(i) {
                return child;
            }
            let Some(next) = *tail else { break };
            f = next;
            i -= prefix.len();
        }
        Fact::new(f.term, self.descend(f.deps, I::Element(self.store_path(0), i), facets))
    }
    // A value observation may span the written prefix and the forwarded
    // suffix. Keep a slice of a formal symbolic until its caller is known.
    fn slice_value(&self, mut f: Fact, base: Path, mut start: usize, mut end: usize) -> Option<Fact> {
        let mut deps = Uses::default();
        let term = f.term;
        let value = Facet::Value;
        while start < end && f.deps[value] != Dep::default() {
            let view = self.children(f.children);
            let Some(Children::Elements(prefix, tail)) = view.as_deref() else {
                let part = self.descend(f.deps, I::Slice(base, start, end), &[value]);
                deps[value] = self.union(deps[value], part[value]);
                break;
            };
            let n = prefix.len();
            for item in &prefix[start.min(n)..end.min(n)] {
                deps[value] = self.union(deps[value], item.deps[value]);
            }
            if end <= n {
                break;
            }
            f = (*tail)?;
            start = start.saturating_sub(n);
            end -= n;
        }
        Some(Fact::new(term, deps))
    }
    fn store_path(&self, id: u32) -> Path {
        self.store().db.path(I::Root(id))
    }
    fn descend(&self, parent: Uses, step: I, facets: &[Facet]) -> Uses {
        self.rebase(parent, &[step], facets)
    }
    // Once an explicit child view runs out, append the remaining steps
    // in order. Only the last path needs an atom in the dependence set.
    fn rebase(&self, parent: Uses, path: &[I], facets: &[Facet]) -> Uses {
        let mut store = self.store();
        let mut result = Uses::default();
        for &facet in facets {
            let mut cursor = store.db.cursor(parent[facet]);
            while let Some((base, source)) = store.db.next(&mut cursor) {
                let mut base = base;
                for &step in path.iter().rev() {
                    let child = reparent(step, base);
                    base = store.db.path(child);
                }
                let a = store.db.atom(base, source);
                result[facet] = store.db.union(result[facet], a);
            }
        }
        result
    }
    fn explicit_child(
        &self,
        outer: Fact,
        step: I,
        facet: Facet,
        terminal: bool,
        indices: &mut Map<u32, Map<u32, Fact>>,
    ) -> Option<Fact> {
        let children = self.children(outer.children);
        match (children.as_deref(), step) {
            // A declared type exposes the target's children unchanged.
            (Some(_), I::Target(_))
                if matches!(self.node(outer.term), garns_kernel::Term::Declared { .. }) =>
            {
                Some(outer)
            }
            // A written application head never reads its payload (D-9.19).
            (Some(Children::Bindings(_)), I::Family(_)) => Some(Fact::closed(outer.term)),
            (Some(Children::Elements(..)), I::Element(_, i)) => Some(self.element_fact(outer, i, &[facet])),
            (Some(Children::Elements(..)), I::Slice(base, start, end))
                if terminal && facet == Facet::Value =>
            {
                self.slice_value(outer, base, start, end)
            }
            (Some(Children::Bindings(items)), I::Argument(_, i)) => items.get(i).map(|v| v.1),
            (Some(Children::Bindings(items)), I::Binding(_, s)) => {
                let index = indices.entry(outer.children).or_insert_with(|| self.roots(items));
                index.get(&s).copied()
            }
            _ => None,
        }
    }
    fn lookup(
        &self,
        mut p: Path,
        facet: Facet,
        roots: &Map<u32, Fact>,
        indices: &mut Map<u32, Map<u32, Fact>>,
        prefixes: &mut Map<(Path, Facet), Prefix>,
    ) -> Option<Fact> {
        let mut path = Vec::new();
        let mut prefix = loop {
            // A terminal Slice.Value can observe a whole range. A prefix
            // cannot use the answer for that terminal observation.
            if !path.is_empty()
                && let Some(&known) = prefixes.get(&(p, facet))
            {
                break known;
            }
            let step = self.store().db.input(p);
            if let I::Root(id) = step {
                break Prefix::Known(*roots.get(&id)?);
            }
            p = parent(step)?;
            path.push(step);
        };
        for (depth, &step) in path.iter().enumerate().rev() {
            prefix = match prefix {
                Prefix::Forwarded(term, base, source) => {
                    Prefix::Forwarded(term, self.store().db.path(reparent(step, base)), source)
                }
                Prefix::Known(outer) => {
                    if let Some(child) = self.explicit_child(outer, step, facet, depth == 0, indices) {
                        Prefix::Known(child)
                    } else if outer.deps[facet] == Dep::default() {
                        return Some(Fact::closed(outer.term));
                    } else if depth > 0 && self.store().db.set_len(outer.deps[facet]) == 1 {
                        let mut store = self.store();
                        let mut cursor = store.db.cursor(outer.deps[facet]);
                        let (base, source) = store.db.next(&mut cursor).expect("one source");
                        let next = store.db.path(reparent(step, base));
                        Prefix::Forwarded(outer.term, next, source)
                    } else {
                        let deps = self.rebase(outer.deps, &path[..=depth], &[facet]);
                        return Some(Fact::new(outer.term, deps));
                    }
                }
            };
            if depth > 0 {
                prefixes.insert((parent(path[depth - 1])?, facet), prefix);
            }
        }
        match prefix {
            Prefix::Known(f) => Some(f),
            Prefix::Forwarded(term, base, source) => {
                let mut deps = Uses::default();
                deps[facet] = self.store().db.atom(base, source);
                Some(Fact::new(term, deps))
            }
        }
    }
    pub(crate) fn capture_input(&self, path: Path, bindings: &Map<u32, Fact>) -> Option<Fact> {
        self.lookup(path, Facet::Value, bindings, &mut map(), &mut map())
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
    pub(crate) fn substitute(&self, value: Eval<Fact>, bindings: &[(SymbolId, Fact)]) -> Eval<Fact> {
        BindingIndex::default().project(self, value, bindings)
    }
    // A projected value may itself carry binding and element proofs. Rewrite
    // each distinct child view once, in dependency order. The map is local
    // to this simultaneous substitution and contains no query answers.
    fn substitute_indexed(
        &self,
        value: Eval<Fact>,
        indexed: &Map<u32, Fact>,
        forwarded: &Map<Dep, (Uses, Fact)>,
    ) -> Eval<Fact> {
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
                let mut projected = self.immediate(v, indexed)?;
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
                        && let Some(child) = self.lookup(path, source, indexed, &mut map(), &mut map())
                        && child.children != 0
                        && self.unalias(child.term) == self.unalias(f.term)
                    {
                        let mut projected = self.immediate(v, indexed)?;
                        projected.children = child.children;
                        return Ok(projected);
                    }
                }
            }
            self.immediate(v, indexed)
        };
        let leaf = matches!(&value, Ok(f) if f.children == 0);
        let root = project(value)?;
        if leaf || indexed.is_empty() {
            return Ok(root);
        }
        self.project_children(root, indexed, project)
    }

    // Inherited members use the same nonrecursive child walk, with the
    // identity transformation for semantic proofs.
    pub(crate) fn project_children(
        &self,
        mut root: Fact,
        indexed: &Map<u32, Fact>,
        project: impl Fn(Eval<Fact>) -> Eval<Fact>,
    ) -> Eval<Fact> {
        // Compressed runs and ordinary views must project the same leaf.
        let project_item = |value: Eval<Fact>| {
            let item = value?;
            let mut projected = project(Ok(item))?;
            if item.capture != 0 {
                projected.capture = self.bind_capture(item.capture, indexed);
            } else if projected.capture == 0
                && matches!(self.node(self.unalias(item.term)), garns_kernel::Term::Pack(_))
                && let Some(path) = self.capture_path(item)
                && matches!(self.store().db.input(path), I::Binding(_, _))
                && let Some(actual) = self.capture_input(path, indexed)
            {
                projected.capture = actual.capture;
            }
            Ok(projected)
        };
        let mut rewritten: Map<u32, u32> = map();
        rewritten.insert(0, 0);
        let mut stack = vec![(root.children, false)];
        while let Some((id, ready)) = stack.pop() {
            if rewritten.contains_key(&id) {
                continue;
            }
            if !ready && let Some(result) = self.project_run(id, &project_item)? {
                rewritten.insert(id, result);
                continue;
            }
            let view = self.children(id).expect("nonempty child view");
            if !ready {
                stack.push((id, true));
                match &*view {
                    Children::Bindings(v) => stack.extend(v.iter().map(|(_, f)| (f.children, false))),
                    Children::Elements(v, tail) => {
                        stack.extend(v.iter().chain(tail).map(|f| (f.children, false)));
                    }
                }
                continue;
            }
            let mut output = (*view).clone();
            let apply = |item: &mut Fact| -> Eval<()> {
                let mut projected = project_item(Ok(*item))?;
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
                Children::Elements(v, tail) => {
                    for item in v.iter_mut().chain(tail) {
                        apply(item)?;
                    }
                }
            }
            rewritten.insert(id, self.children_id(output));
        }
        root.children = rewritten[&root.children];
        Ok(root)
    }
    // For one bound symbol the root trie can skip entire ambient subtrees.
    // Remove its direct facets in a scratch set only. Any remaining local
    // atom is a descendant and still requires the normal path lookup.
    fn direct_root(&self, dep: Dep, symbol: u32, uses: Uses, paths: &mut Map<Path, Uses>) -> bool {
        let mut store = self.store();
        let db = &mut store.db;
        if db.set_len(dep) <= 1 {
            return false;
        }
        if !db.classify(&Failure::one(RootUse, dep), &[symbol]).soft {
            return true;
        }
        let root = db.path(I::Root(symbol));
        let mut remaining = dep;
        for facet in ALL {
            remaining = db.remove(remaining, (root, facet));
        }
        if remaining == dep
            || (remaining != Dep::default() && db.classify(&Failure::one(RootUse, remaining), &[symbol]).soft)
        {
            return false;
        }
        paths.insert(root, uses);
        true
    }

    pub(crate) fn immediate(&self, mut value: Eval<Fact>, bindings: &Map<u32, Fact>) -> Eval<Fact> {
        if bindings.is_empty() {
            return value;
        }
        self.project_capture(&mut value, bindings);
        // A returned pack can be indexed again. Keep its original shape
        // coordinate for that later descent, including through aliases.
        let pack = matches!(&value, Ok(f) if matches!(self.node(self.unalias(f.term)),
            garns_kernel::Term::Pack(_) | garns_kernel::Term::DependentPack(_) |
            garns_kernel::Term::PendingExpansion { .. }));
        if !pack && let Some(site) = self.affine_site(&value, bindings) {
            return self.apply_site(value, site);
        }
        if let Some(result) = self.project_ranges(&value, bindings, pack) {
            return result;
        }
        let mut paths: Map<Path, Uses> = map();
        let mut indices = map();
        let mut prefixes = map();
        let mut read = |dep: Dep| {
            if dep == Dep::default() {
                return;
            }
            if bindings.len() == 1
                && let Some((&symbol, actual)) = bindings.iter().next()
                && self.direct_root(dep, symbol, actual.deps, &mut paths)
            {
                return;
            }
            let mut cursor = self.store().db.cursor(dep);
            loop {
                let atom = self.store().db.next(&mut cursor);
                let Some((p, facet)) = atom else { break };
                if let Some(f) = self.lookup(p, facet, bindings, &mut indices, &mut prefixes) {
                    paths.entry(p).or_default()[facet] = f.deps[facet];
                }
            }
        };
        match &value {
            Ok(f) => {
                // Different observations often share an identical proof.
                // One lookup supplies every path used by that proof.
                for (i, facet) in ALL.into_iter().enumerate() {
                    if !ALL[..i].iter().any(|&other| f.deps[other] == f.deps[facet]) {
                        read(f.deps[facet]);
                    }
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
        // D-9.12. A suffix capture's length reads len(parent) minus a
        // fixed prefix. Its payload and shape use the same captured view.
        // Change the bare Shape use only. Descendants were rebased above
        // through the slice and must retain the offset.
        for (&path, uses) in &mut paths {
            let shape = uses[Facet::Shape];
            let db = &mut store.db;
            if !pack
                && shape != Dep::default()
                && let I::Root(id) = db.input(path)
                && bindings[&id].children == 0
                && let Some(p) = affine::direct(db, bindings[&id].deps)
                && let I::Slice(parent, _, _) = db.input(p)
            {
                uses[Facet::Shape] = db.atom(parent, Facet::Shape);
            }
        }
        let site = store.db.site(paths);
        drop(store);
        self.apply_site(value, site)
    }
    fn apply_site(&self, value: Eval<Fact>, site: garns_kernel::dependence::Site) -> Eval<Fact> {
        let mut store = self.store();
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
#[cfg(test)]
mod capture_tests {
    use super::{ALL, Db, Dep, Fact, I, Path, Stop, Uses, q};
    use garns_decl::declarations::{Core, model::SymbolId};
    use garns_kernel::{
        Facet::{Kind, Member, Shape, Type, Value},
        Term,
        dependence::ConditionKind,
    };
    use garns_syntax::Parser;

    fn program(check: impl FnOnce(&Db<'_>, SymbolId, u32)) {
        let parser = Parser::embedded().unwrap();
        let source = "module Parent[...Xs] {} module Child[...Tail] {}";
        let docs = vec![("/p/test.garns".into(), parser.parse(source).ok().unwrap().0)];
        let mut core = Core::new(&parser, &docs).unwrap();
        core.link_all();
        let scope = core.file_scopes().next().unwrap().1;
        let db = Db::new(core, 64).unwrap();
        let pack = |name| db.symbol(db.core.lookup(name, scope).unwrap()).formals[0];
        check(&db, pack("Child"), db.sym(pack("Parent")).0);
    }

    fn capture(db: &Db<'_>, path: Path) -> Uses {
        let mut uses = Uses::default();
        for field in ALL {
            uses[field] = db.store().db.atom(path, field);
        }
        uses
    }

    #[test]
    fn a_capture_reads_its_parent_length_and_its_own_elements() {
        program(|db, tail, owner| {
            let Ok(term) = db.constant(super::Scalar::Int(2)) else { panic!("integer") };
            let parent = db.store_path(owner);
            let root = db.store_path(db.sym(tail).0);
            let first = db.store().db.path(I::Element(root, 0));
            let xs = db.store().db.path(I::Argument(parent, 0));
            for base in [parent, xs] {
                for offset in [0, 1, 4] {
                    let slice = db.store().db.path(I::Slice(base, offset, offset + 2));
                    let middle = db.store().db.path(I::Element(base, offset));
                    let forwarded = capture(db, slice);
                    let mut read = Uses::default();
                    read[Value] = db.store().db.atom(root, Shape);
                    read[Kind] = db.store().db.atom(first, Kind);
                    for wide in [false, true, false] {
                        if wide {
                            read[Shape] = db.store().db.atom(first, Shape);
                            read[Member] = db.store().db.atom(first, Member);
                            read[Type] = db.store().db.atom(root, Value);
                        } else {
                            read[Shape] = Dep::default();
                            read[Member] = Dep::default();
                            read[Type] = Dep::default();
                        }
                        let result = db.project(Ok(Fact::new(term, read)), &[(tail, forwarded)]);
                        let Ok(output) = result else { panic!("projection failed") };
                        let sets = &mut db.store().db;
                        assert_eq!(output.deps[Value], sets.atom(base, Shape));
                        assert_eq!(output.deps[Kind], sets.atom(middle, Kind));
                        if wide {
                            assert_eq!(output.deps[Shape], sets.atom(middle, Shape));
                            assert_eq!(output.deps[Member], sets.atom(middle, Member));
                            assert_eq!(output.deps[Type], sets.atom(slice, Value));
                        }
                    }
                }
            }
        });
    }

    #[test]
    fn a_tail_zip_keeps_measured_lengths_and_fixed_contradictions() {
        program(|db, tail, owner| {
            let parent = db.store_path(owner);
            let root = db.store_path(db.sym(tail).0);
            let shape = db.store().db.atom(root, Shape);
            let wanted = db.store().db.atom(parent, Shape);
            let fixed = Dep::default();
            let reported = q::Issue::Rejectable(q::FaultId(0));
            for length in [0, 3] {
                let slice = db.store().db.path(I::Slice(parent, 2, length + 2));
                let forwarded = capture(db, slice);
                for other in [1, 2] {
                    let inputs = [(length as u32, shape), (1, fixed), (other, fixed)];
                    let reasons = db.store().db.zip(reported.clone(), inputs);
                    let report = q::FailureReport { reported: reported.clone(), reasons };
                    let result = db.project(Err(Stop::Failed(report)), &[(tail, forwarded)]);
                    let Err(Stop::Failed(output)) = result else { panic!("expected failure") };
                    let ConditionKind::Zip(rows) = &output.reasons.conditions()[0].kind else {
                        panic!("expected a zip");
                    };
                    assert_eq!(&**rows, &[(length as u32, wanted), (1, fixed), (other, fixed)]);
                    let sets = &mut db.store().db;
                    assert_eq!(sets.classify(&output.reasons, &[owner]).soft, other == 1);
                    assert!(!sets.classify(&output.reasons, &[]).soft);
                }
            }
        });
    }

    #[test]
    fn fixed_fields_and_tail_members_share_only_identical_projections() {
        program(|db, tail, owner| {
            let Ok(term) = db.constant(super::Scalar::Int(1)) else { panic!("integer") };
            let parent = db.store_path(owner);
            let other = db.sid(q::Symbol(owner));
            let root = db.store_path(db.sym(tail).0);
            let slice = db.store().db.path(I::Slice(parent, 2, 4));
            let from = db.store().db.path(I::Element(root, 1));
            let to = db.store().db.path(I::Element(parent, 3));
            let mut read = capture(db, parent);
            read[Member] = db.store().db.atom(from, Member);
            let mut fixed = capture(db, root);
            fixed[Kind] = Dep::default();
            for redirect in [true, false, true] {
                fixed[Type] = if redirect { fixed[Value] } else { Dep::default() };
                let bindings = [(tail, capture(db, slice)), (other, fixed)];
                let actuals = [(tail, Fact::new(term, bindings[0].1)), (other, Fact::new(term, fixed))];
                let input = Ok(Fact::new(term, read));
                assert!(db.affine_site(&input, &db.roots(&actuals)).is_some());
                let result = db.project(input, &bindings);
                let Ok(output) = result else { panic!("projection failed") };
                let mut expected = fixed;
                expected[Member] = db.store().db.atom(to, Member);
                assert_eq!(output.deps, expected);
            }
        });
    }
    #[test]
    fn shared_prefixes_preserve_positions_offsets_and_source_facets() {
        program(|db, tail, owner| {
            let pack = db.store().pack([]);
            let term = db.intern(Term::Pack(pack));
            let parent = db.store_path(owner);
            let root = db.store_path(db.sym(tail).0);
            let path = |step| db.store().db.path(step);
            let atom = |p, facet| db.store().db.atom(p, facet);
            let heads = |base, i| {
                let x = path(I::Element(base, i));
                let y = path(I::Argument(x, 0));
                [path(I::Family(x)), path(I::Family(y)), path(I::Argument(y, 0))]
            };
            let [a, b, x] = heads(root, 0);
            let [c, d, y] = heads(root, 1);
            let mut read = Uses::default();
            read[Value] = db.union(atom(a, Value), atom(b, Value));
            read[Member] = db.union(atom(c, Value), atom(d, Value));
            read[Kind] = db.union(atom(x, Kind), atom(y, Kind));
            for offset in [2, 5, 2] {
                let slice = path(I::Slice(parent, offset, offset + 2));
                let mut forwarded = Uses::default();
                forwarded[Value] = atom(slice, Member);
                forwarded[Kind] = atom(slice, Type);
                let result = db.project(Ok(Fact::new(term, read)), &[(tail, forwarded)]);
                let Ok(output) = result else { panic!("expected a projected fact") };
                let [a, b, x] = heads(parent, offset);
                let [c, d, y] = heads(parent, offset + 1);
                assert_eq!(output.deps[Value], db.union(atom(a, Member), atom(b, Member)));
                assert_eq!(output.deps[Member], db.union(atom(c, Member), atom(d, Member)));
                assert_eq!(output.deps[Kind], db.union(atom(x, Type), atom(y, Type)));
            }
        });
    }

    #[test]
    fn indexing_a_forwarded_pack_keeps_its_shape_offset() {
        program(|db, tail, owner| {
            let Ok(item) = db.constant(super::Scalar::Int(1)) else { panic!("integer") };
            let pack = db.store().pack([item, item]);
            let term = db.intern(Term::Pack(pack));
            let parent = db.store_path(owner);
            let slice = db.store().db.path(I::Slice(parent, 1, 3));
            let root = db.store_path(db.sym(tail).0);
            let expected = db.store().db.path(I::Element(parent, 1));
            let actual = [(tail, capture(db, slice))];
            let source = Fact::new(term, capture(db, root));
            let Ok(view) = db.project(Ok(source), &actual) else { panic!("pack projection") };
            let element = db.child(view, 0, item);
            assert_eq!(element.deps, capture(db, expected));
            let Ok(direct) = db.project(Ok(db.child(source, 0, item)), &actual) else {
                panic!("element projection")
            };
            assert_eq!(element, direct);
        });
    }
}
