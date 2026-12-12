//! A complete site for a finite range of element paths through formal rebasing.
use super::{ALL, Db, Dep, Eval, Facet, Fact, I, Map, Path, Stop, Uses};
use garns_kernel::dependence::{Db as Sets, Site};

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub(crate) struct Input {
    formal: Path,
    actual: Path,
    offset: Option<usize>,
}

#[derive(Clone, Eq, PartialEq, Hash)]
pub(crate) enum Coordinates {
    Elements { formal: Path, parent: Uses, children: u32 },
    Direct { width: usize, rules: Vec<Input>, fixed: Vec<(Path, Uses)> },
}

// Site bindings are immutable inputs, independent of the facts that will
// use them. Omitted coordinates are never projected through this site.
impl Coordinates {
    pub(crate) fn intern(&self, db: &Db, sets: &mut Sets) -> Option<(Dep, Site)> {
        let mut domain = Dep::default();
        let mut paths = Vec::new();
        let Self::Direct { rules, width, fixed } = self else {
            let Self::Elements { formal, parent, children } = *self else { return None };
            let view = db.children(children);
            let Some(super::Children::Elements(items, None)) = view.as_deref() else { return None };
            paths.push((formal, parent));
            for (index, item) in items.iter().enumerate() {
                paths.push((sets.path(I::Element(formal, index)), item.deps));
            }
            for &(path, _) in &paths {
                for facet in ALL {
                    let atom = sets.atom(path, facet);
                    domain = sets.union(domain, atom);
                }
            }
            return Some((domain, sets.site(paths)));
        };
        // A non-pack formal can have independently closed or redirected
        // fields under R1. Supply its exact six fields at the root only.
        for &(formal, deps) in fixed {
            for facet in ALL {
                let atom = sets.atom(formal, facet);
                domain = sets.union(domain, atom);
            }
            paths.push((formal, deps));
        }
        for &Input { formal, actual, offset } in rules {
            let mut add = |from: Path, to: Path, facets: &[Facet], db: &mut Sets| {
                let mut use_ = Uses::default();
                for &facet in facets {
                    let source = db.atom(from, facet);
                    domain = db.union(domain, source);
                    use_[facet] = db.atom(to, facet);
                }
                paths.push((from, use_));
            };
            // A captured suffix reads the parent length at its root only.
            // Every element below it still includes the captured offset.
            let root_fields: &[Facet] = if offset.is_some() { &[Facet::Shape] } else { &ALL };
            add(formal, actual, root_fields, sets);
            if offset.is_none() && matches!(sets.input(actual), I::Element(_, _)) {
                continue;
            }
            for i in 0..*width {
                let from = sets.path(I::Element(formal, i));
                let to = sets.path(I::Element(actual, i + offset.unwrap_or(0)));
                add(from, to, &[Facet::Value, Facet::Type, Facet::Kind, Facet::Member], sets);
            }
        }
        Some((domain, sets.site(paths)))
    }
}

// Require every facet to refer to the same input and property.
pub(super) fn direct(sets: &Sets, deps: Uses) -> Option<Path> {
    let mut base = None;
    for facet in ALL {
        if sets.set_len(deps[facet]) != 1 {
            return None;
        }
        let (path, f) = sets.next(&mut sets.cursor(deps[facet]))?;
        if f != facet || base.is_some_and(|p| p != path) {
            return None;
        }
        base = Some(path);
    }
    base
}

impl Db<'_> {
    pub(crate) fn affine_site(&self, value: &Eval<Fact>, bindings: &Map<u32, Fact>) -> Option<Site> {
        if bindings.len() > 4 {
            return None;
        }
        let mut store = self.store();
        let db = &mut store.db;
        let support = match value {
            Ok(f) => ALL.iter().fold(Dep::default(), |d, &k| db.union(d, f.deps[k])),
            Err(Stop::Failed(f)) => db.causes(&f.reasons),
            _ => return None,
        };
        let n = db.set_len(support);
        if n < 2 || !reads_elements(db, support, bindings) {
            return None;
        }
        if bindings.len() == 1
            && let Some((&id, f)) = bindings.iter().next()
            && let Some(super::Children::Elements(items, None)) = self.children(f.children).as_deref()
            && n >= items.len()
        {
            let formal = db.path(I::Root(id));
            let coords = Coordinates::Elements { formal, parent: f.deps, children: f.children };
            let (domain, site) = self.intern_coords(db, coords)?;
            return (db.union(domain, support) == domain).then_some(site);
        }
        // A written constructor may forward a pack as its argument.
        // Keep the argument step in the source. The outer family, payload
        // and other paths remain outside this site's certified domain.
        if bindings.len() == 1
            && let Some((&id, f)) = bindings.iter().next()
            && let Some(super::Children::Bindings(items)) = self.children(f.children).as_deref()
            && let [(_, argument)] = items.as_slice()
            && argument.children == 0
            && let Some(actual) = direct(db, argument.deps)
            && matches!(db.input(actual), I::Root(_))
        {
            let parent = db.path(I::Root(id));
            let formal = db.path(I::Argument(parent, 0));
            let rules = vec![Input { formal, actual, offset: None }];
            let coords = Coordinates::Direct { rules, width: n.next_power_of_two(), fixed: vec![] };
            let (domain, site) = self.intern_coords(db, coords)?;
            return (db.union(domain, support) == domain).then_some(site);
        }
        let mut rules = Vec::new();
        let mut fixed = Vec::new();
        for (&id, f) in bindings {
            if f.children != 0 {
                return None;
            }
            let formal = db.path(I::Root(id));
            let Some(mut actual) = direct(db, f.deps) else {
                if f.deps[Facet::Kind] != Dep::default() || db.set_len(f.deps[Facet::Value]) != 1 {
                    return None;
                }
                let (value, Facet::Value) = db.next(&mut db.cursor(f.deps[Facet::Value]))? else {
                    return None;
                };
                if !matches!(db.input(value), I::Root(_)) {
                    return None;
                }
                fixed.push((formal, f.deps));
                continue;
            };
            let mut offset = None;
            if let I::Slice(outer, shift, _) = db.input(actual) {
                actual = outer;
                offset = Some(shift);
            }
            rules.push(Input { formal, actual, offset });
        }
        // Use geometric widths so successive prefixes reuse the same site.
        // The support may be sparse. Compare canonical sets to establish
        // coverage of every requested atom before calling kernel projection.
        if rules.is_empty() {
            return None;
        }
        let coords = Coordinates::Direct { rules, width: n.next_power_of_two(), fixed };
        let (domain, site) = self.intern_coords(db, coords)?;
        (db.union(domain, support) == domain).then_some(site)
    }
}

// Only prepare an element range for a proof that can use it. Inspect
// at most the direct fields of the bound roots plus their first child.
// This prefilter is not a coverage test. Always check the whole domain.
fn reads_elements(db: &Sets, support: Dep, bindings: &Map<u32, Fact>) -> bool {
    let mut cursor = db.cursor(support);
    while let Some((path, _)) = db.next(&mut cursor) {
        match db.input(path) {
            I::Root(id) if bindings.contains_key(&id) => {}
            I::Argument(p, 0) if matches!(db.input(p), I::Root(id) if bindings.contains_key(&id)) => {}
            I::Element(p, _) => {
                let root = match db.input(p) {
                    I::Argument(parent, 0) => parent,
                    _ => p,
                };
                return matches!(db.input(root), I::Root(id) if bindings.contains_key(&id));
            }
            _ => return false,
        }
    }
    false
}
