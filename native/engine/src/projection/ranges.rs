//! Lift lookup to consecutive positions. Only use an affine image when
//! every position takes the same path through the caller's child views.
use super::{ALL, Children, Db, Dep, Eval, Facet, Fact, Failure, I, Map, Path, Prefix, Stop, affine};
use garns_kernel::dependence::ConditionKind;

#[derive(Default)]
struct Ranges {
    indices: Map<u32, Map<u32, Fact>>,
    prefixes: Map<(Path, Facet), Prefix>,
    uniform: Map<u32, bool>,
    results: Map<Dep, Dep>,
}

impl Db<'_> {
    pub(super) fn project_ranges(
        &self,
        value: &Eval<Fact>,
        bindings: &Map<u32, Fact>,
        pack: bool,
    ) -> Option<Eval<Fact>> {
        let mut state = Ranges::default();
        match value {
            Ok(f) => {
                if !ALL.iter().any(|&k| self.store().db.has_runs(f.deps[k])) {
                    return None;
                }
                let mut result = *f;
                for k in ALL {
                    result.deps[k] = state.project(self, f.deps[k], bindings, pack)?;
                }
                Some(Ok(result))
            }
            Err(Stop::Failed(f)) => {
                let mut store = self.store();
                let all = store.db.causes(&f.reasons);
                if !store.db.has_runs(all) {
                    return None;
                }
                drop(store);
                let one = f.reasons.single_condition()?;
                let ConditionKind::AnyOf(dep) = one.kind else { return None };
                let mut result = f.clone();
                result.reasons = Failure::one(one.fault.clone(), state.project(self, dep, bindings, false)?);
                Some(Err(Stop::Failed(result)))
            }
            _ => None,
        }
    }
}

impl Ranges {
    fn project(&mut self, db: &Db<'_>, dep: Dep, bindings: &Map<u32, Fact>, pack: bool) -> Option<Dep> {
        if dep == Dep::default() {
            return Some(dep);
        }
        if let Some(&cached) = self.results.get(&dep) {
            return Some(cached);
        }
        let rows = db.store().db.runs(dep);
        let mut out = Dep::default();
        for ((p, k), n, rise) in rows {
            let part = if n == 1 {
                if let Some(actual) = db.lookup(p, k, bindings, &mut self.indices, &mut self.prefixes) {
                    let mut store = db.store();
                    if !pack
                        && k == Facet::Shape
                        && actual.children == 0
                        && matches!(store.db.input(p), I::Root(_))
                        && let Some(base) = affine::direct(&store.db, actual.deps)
                        && let I::Slice(parent, _, _) = store.db.input(base)
                    {
                        store.db.atom(parent, k)
                    } else {
                        actual.deps[k]
                    }
                } else {
                    db.store().db.atom(p, k)
                }
            } else {
                self.range(db, p, k, (n, rise), bindings)?
            };
            out = db.union(out, part);
        }
        self.results.insert(dep, out);
        Some(out)
    }

    fn range(
        &mut self,
        db: &Db<'_>,
        p: Path,
        k: Facet,
        (n, rise): (usize, bool),
        bindings: &Map<u32, Fact>,
    ) -> Option<Dep> {
        let (symbol, i) = db.store().db.position((p, k))?;
        let Some(&outer) = bindings.get(&symbol) else { return Some(db.store().db.run((p, k), n, rise)) };
        let step = db.store().db.input(p);
        if matches!(step, I::Element(..)) {
            return Self::elements(db, outer, k, i, n);
        }
        // Slice.Validity is a dependency of the whole outer fact. Only
        // Slice.Value would require inspecting the written prefix.
        if !matches!(step, I::Slice(..)) && outer.children != 0 {
            let view = db.children(outer.children);
            let Some(Children::Elements(items, None)) = view.as_deref() else { return None };
            if i.checked_add(n)? > items.len()
                || !*self
                    .uniform
                    .entry(outer.children)
                    .or_insert_with(|| items.iter().all(|&v| v == items[0]))
            {
                return None;
            }
            return Some(db.lookup(p, k, bindings, &mut self.indices, &mut self.prefixes)?.deps[k]);
        }
        if outer.deps[k] == Dep::default() {
            return Some(Dep::default());
        }
        Self::base(db, outer.deps[k], k)?;
        let first = db.lookup(p, k, bindings, &mut self.indices, &mut self.prefixes)?.deps[k];
        let mut store = db.store();
        let atom = store.db.next(&mut store.db.cursor(first))?;
        store.db.position(atom)?;
        Some(store.db.run(atom, n, rise))
    }

    fn base(db: &Db<'_>, dep: Dep, k: Facet) -> Option<Path> {
        let store = db.store();
        if store.db.set_len(dep) != 1 {
            return None;
        }
        let (p, f) = store.db.next(&mut store.db.cursor(dep))?;
        (k == f && matches!(store.db.input(p), I::Root(_) | I::Slice(..))).then_some(p)
    }

    // Consume just the written part of the interval at each level.
    // The remaining positions shift together through a forwarded tail.
    fn elements(db: &Db<'_>, mut outer: Fact, k: Facet, mut i: usize, mut n: usize) -> Option<Dep> {
        let mut out = Dep::default();
        while let Some(Children::Elements(items, tail)) = db.children(outer.children).as_deref() {
            let take = items.len().saturating_sub(i).min(n);
            for item in items.iter().skip(i).take(take) {
                out = db.union(out, item.deps[k]);
            }
            n -= take;
            if n == 0 {
                return Some(out);
            }
            i = i.checked_add(take)?.checked_sub(items.len())?;
            outer = (*tail)?;
        }
        if outer.deps[k] != Dep::default() {
            let base = Self::base(db, outer.deps[k], k)?;
            let mut store = db.store();
            let start = store.db.path(I::Element(base, i));
            store.db.position((start, k))?;
            let rest = store.db.run((start, k), n, false);
            out = store.db.union(out, rest);
        }
        Some(out)
    }
}
#[cfg(test)]
mod tests {
    use super::{Children, Db, Dep, Fact, I, Ranges};
    use crate::db::{Scalar, Uses};
    use garns_decl::declarations::Core;
    use garns_kernel::{
        Facet::{Kind, Validity, Value},
        intern::map,
    };
    use garns_syntax::Parser;

    #[test]
    fn ranged_projection_agrees_with_individual_lookups() {
        let parser = Parser::embedded().unwrap();
        let tree = parser.parse("module Wrap[module X] {}").ok().unwrap().0;
        let docs = vec![("/p/test.garns".into(), tree)];
        let mut core = Core::new(&parser, &docs).unwrap();
        core.link_all();
        let scope = core.file_scopes().next().unwrap().1;
        let db = Db::new(core, 64).unwrap();
        let x = db.symbol(db.core.lookup("Wrap", scope).unwrap()).formals[0];
        let Ok(term) = db.constant(Scalar::Int(1)) else { panic!("integer") };
        let path = |p| db.store().db.path(p);
        let input = path(I::Root(1));
        let parent = path(I::Root(2));
        let mut tail = Fact::closed(term);
        let suffix = path(I::Slice(parent, 3, 30));
        for field in [Kind, Validity] {
            tail.deps[field] = db.store().db.atom(suffix, field);
        }
        let mut local = Fact::closed(term);
        local.deps[Kind] = db.store().db.atom(parent, Value);
        local.deps[Value] = db.store().db.atom(parent, Kind);
        let closed = Fact::closed(term);
        let prefix =
            |items, rest| Fact { children: db.children_id(Children::Elements(items, rest)), ..closed };
        let wrap = |v| Fact { children: db.children_id(Children::Bindings(vec![(x, v)])), ..closed };
        let slices = [0, 1, 2].map(|i| path(I::Slice(input, 2 * i, 10 + i)));
        let elements = [1, 2, 3].map(|i| path(I::Element(input, i)));
        let nested = [0, 1, 2].map(|i| path(I::Argument(path(I::Element(input, i)), 0)));
        for (points, field, actual, supported) in [
            (slices, Validity, tail, true),
            (elements, Kind, prefix(vec![closed, local], Some(tail)), true),
            (nested, Value, prefix(vec![wrap(local); 3], None), true),
            (nested, Value, prefix(vec![wrap(closed), wrap(local), wrap(closed)], None), false),
        ] {
            let mut roots = map();
            roots.insert(1, actual);
            let mut input = Dep::default();
            let mut expected = Dep::default();
            for p in points {
                let atom = db.store().db.atom(p, field);
                input = db.union(input, atom);
                let item = db.lookup(p, field, &roots, &mut map(), &mut map()).unwrap();
                expected = db.union(expected, item.deps[field]);
            }
            assert_eq!(db.store().db.runs(input).len(), 1);
            assert_ne!(expected, Dep::default());
            assert_eq!(Ranges::default().project(&db, input, &roots, false), supported.then_some(expected));
            let mut deps = Uses::default();
            deps[Value] = input;
            let Ok(result) = db.immediate(Ok(Fact::new(term, deps)), &roots) else { panic!("projection") };
            assert_eq!(result.deps[Value], expected);
        }
    }
}
