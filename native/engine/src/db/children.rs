//! Interned child views. A unary constructor spine often repeats exactly
//! the same six proof fields at every interior binding. Separate those
//! fields from the spine so a substitution can replace them once.
use super::{Db, Eval, Fact, Interner, Rc, SymbolId, TermId, Uses};
use crate::projection::Children;
use garns_kernel::Term;

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
struct Link {
    symbol: SymbolId,
    term: TermId,
    next: Option<u32>,
}

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
struct Run {
    first: u32,
    deps: Uses,
    leaf: (SymbolId, Fact),
}

#[derive(Clone, Eq, PartialEq, Hash)]
enum Tree {
    Plain(Rc<Children>),
    Run(Rc<Run>),
}

#[derive(Default)]
pub(super) struct Trees {
    views: Interner<Tree>,
    links: Interner<Link>,
}

impl Trees {
    fn push(&mut self, symbol: SymbolId, item: Fact) -> Option<Run> {
        let (next, leaf) = match self.views.get(item.children - 1) {
            Tree::Run(run) if run.deps == item.deps => (Some(run.first), run.leaf),
            Tree::Run(_) => return None,
            Tree::Plain(view) => {
                let Children::Bindings(items) = &**view else { return None };
                let &[leaf] = items.as_slice() else { return None };
                if leaf.1.children != 0 {
                    return None;
                }
                (None, leaf)
            }
        };
        let first = self.links.intern(Link { symbol, term: item.term, next }).0;
        Some(Run { first, deps: item.deps, leaf })
    }
}

impl Db<'_> {
    pub(crate) fn children_id(&self, c: Children) -> u32 {
        let t = &mut self.ids.borrow_mut().trees;
        let tree = if let Children::Bindings(items) = &c
            && let &[(symbol, item)] = items.as_slice()
            && item.children != 0
            && {
                let store = self.store();
                matches!(store.term(store.unalias(item.term)), Term::Application { .. })
            }
            && let Some(run) = t.push(symbol, item)
        {
            Tree::Run(Rc::new(run))
        } else {
            Tree::Plain(Rc::new(c))
        };
        t.views.intern(tree).0 + 1
    }

    pub(crate) fn children(&self, id: u32) -> Option<Rc<Children>> {
        let index = id.checked_sub(1)?;
        let t = &mut self.ids.borrow_mut().trees;
        let run = match t.views.get(index) {
            Tree::Plain(view) => return Some(view.clone()),
            Tree::Run(run) => **run,
        };
        let Link { symbol, term, next } = *t.links.get(run.first);
        let tail = match next {
            Some(first) => Tree::Run(Rc::new(Run { first, ..run })),
            None => Tree::Plain(Rc::new(Children::Bindings(vec![run.leaf]))),
        };
        let children = t.views.intern(tail).0 + 1;
        let item = Fact { term, deps: run.deps, children, capture: 0 };
        Some(Rc::new(Children::Bindings(vec![(symbol, item)])))
    }

    pub(crate) fn project_run(
        &self,
        id: u32,
        project: &impl Fn(Eval<Fact>) -> Eval<Fact>,
    ) -> Eval<Option<u32>> {
        let mut run = {
            let t = &self.ids.borrow().trees;
            let Tree::Run(run) = t.views.get(id - 1) else { return Ok(None) };
            **run
        };
        run.leaf.1 = project(Ok(run.leaf.1))?;
        if run.leaf.1.children != 0 {
            // Forwarding attached a new subtree. Rebuild its parents normally.
            return Ok(None);
        }
        // All interior facts are non-pack applications with children.
        // Only the leaf can forward an actual or select a union element.
        let view = self.children(id).expect("nonempty run");
        let Children::Bindings(items) = &*view else { return Ok(None) };
        run.deps = project(Ok(items[0].1))?.deps;
        Ok(Some(self.ids.borrow_mut().trees.views.intern(Tree::Run(Rc::new(run))).0 + 1))
    }
}

#[cfg(test)]
mod tests {
    use super::{Children, Db, Fact, Term, Uses};
    use garns_decl::{cst::after_token, declarations::Core};
    use garns_kernel::Facet::{Member, Value};
    use garns_syntax::Parser;

    #[test]
    fn replacing_shared_constructor_proofs_keeps_each_binding_and_the_forwarded_leaf() {
        let parser = Parser::embedded().unwrap();
        let source = "module Wrap[module X] {} module Box[module Y] {} module Empty {}
            alias A = Wrap[Box[Wrap[Box[Empty]]]]";
        let docs = vec![("/p/test.garns".into(), parser.parse(source).ok().unwrap().0)];
        let mut core = Core::new(&parser, &docs).unwrap();
        core.link_all();
        let scope = core.file_scopes().next().unwrap().1;
        let db = Db::new(core, 64).unwrap();
        let formal = |name| db.symbol(db.core.lookup(name, scope).unwrap()).formals[0];
        let (x, y) = (formal("Wrap"), formal("Box"));
        let alias = db.symbol(db.core.lookup("A", scope).unwrap());
        let rhs = after_token(alias.origin.node().unwrap(), "=").unwrap();
        let mut term = db.resolve(db.site(rhs, alias.members().unwrap())).unwrap();
        let mut links = Vec::new();
        for symbol in [x, y, x, y] {
            let Term::Application { arguments, .. } = db.node(db.unalias(term)) else { panic!() };
            links.push((term, symbol));
            term = db.store().element(arguments, 0).unwrap();
        }
        let leaf = Fact::new(term, db.root(x));
        let wrap = |mut item: Fact| {
            let mut deps = Uses::default();
            deps[Member] = item.deps[Value];
            for &(term, symbol) in links.iter().rev() {
                let children = db.children_id(Children::Bindings(vec![(symbol, item)]));
                item = Fact { term, deps, children, capture: 0 };
            }
            item
        };
        let input = wrap(leaf);
        let extra = db.children_id(Children::Bindings(vec![(x, Fact::closed(term))]));
        for children in [0, extra, 0] {
            let caller = Fact { term, deps: db.root(y), children, capture: 0 };
            let Ok(mut result) = db.substitute(Ok(input), &[(x, caller)]) else { panic!() };
            assert_eq!(result, wrap(caller));
            for &(term, symbol) in &links {
                assert_eq!(result.term, term);
                assert_eq!(result.deps[Member], caller.deps[Value]);
                let view = db.children(result.children).unwrap();
                let Children::Bindings(v) = &*view else { panic!() };
                assert_eq!(v[0].0, symbol);
                result = v[0].1;
            }
            assert_eq!(result, caller);
        }
    }
}
