//! Term and environment renderings in the grammar of `native/cases/RENDERING.md`,
//! printed by `garns_cases::render::Doc`. Read only: nothing is interned or cached.
//! Every node charges a lower bound of its printed size before its children are
//! built, so a rendering over the limit stops early, whatever the subterm sharing.

use crate::cst::position;
use crate::declarations::model::{Origin, ScopeRole, SymbolId};
use crate::templates::{
    Category, ConstraintId, Domain, EnvironmentId, InstanceId, PackBuiltin, Segment, Session, SignatureId, Slot, Term,
    TermId,
};
use garns_cases::render::{Doc, LIMIT};
use garns_values::Constant;
use std::cell::Cell;
use std::collections::HashSet;

/// The specialization selected for an application term when its query returned.
pub type Selected<'s> = &'s dyn Fn(TermId) -> Option<SymbolId>;

struct Oversize;
type Out = Result<Doc, Oversize>;

pub const CATEGORIES: [(Category, &str); 15] = [
    (Category::Type, "type"),
    (Category::Intent, "intent"),
    (Category::Target, "target"),
    (Category::Policy, "policy"),
    (Category::Component, "component"),
    (Category::Value, "value"),
    (Category::Record, "record"),
    (Category::Role, "role"),
    (Category::Projection, "projection"),
    (Category::Order, "order"),
    (Category::Fields, "fields"),
    (Category::Assignments, "assignments"),
    (Category::Module, "module"),
    (Category::Family, "family"),
    (Category::Concept, "concept"),
];

pub fn term(session: &Session<'_>, selected: Selected<'_>, term: TermId) -> String {
    print(session, selected, |r| r.term(term))
}

/// A step's environment (`EnvRef`): the `Context` form, which keeps every layer.
pub fn context(session: &Session<'_>, selected: Selected<'_>, environment: EnvironmentId) -> String {
    print(session, selected, |r| r.context(environment))
}

pub fn symbol(session: &Session<'_>, selected: Selected<'_>, symbol: SymbolId) -> String {
    print(session, selected, |r| r.symbol(symbol))
}

pub fn instance(session: &Session<'_>, selected: Selected<'_>, instance: InstanceId) -> String {
    print(session, selected, |r| r.instance(instance))
}

fn print(session: &Session<'_>, selected: Selected<'_>, build: impl FnOnce(&Renderer) -> Out) -> String {
    let renderer = Renderer { session, selected, budget: Cell::new(LIMIT) };
    match build(&renderer) {
        Ok(doc) => doc.render(),
        Err(Oversize) => format!("Oversize(limit={LIMIT})"),
    }
}

struct Renderer<'s, 'a> {
    session: &'s Session<'a>,
    selected: Selected<'s>,
    budget: Cell<usize>,
}

impl Renderer<'_, '_> {
    fn charge(&self, bytes: usize) -> Result<(), Oversize> {
        self.budget.set(self.budget.get().checked_sub(bytes).ok_or(Oversize)?);
        Ok(())
    }

    /// A node whose parentheses its caller has already charged.
    fn tag(&self, tag: &'static str, fields: Vec<(&'static str, Out)>) -> Out {
        let fields = fields.into_iter().map(|(name, doc)| doc.map(|doc| (name, doc))).collect::<Result<Vec<_>, _>>()?;
        self.charge(tag.len() + fields.iter().map(|(name, _)| name.len() + 1).sum::<usize>())?;
        Ok(Doc::Node(tag, fields))
    }

    fn node(&self, tag: &'static str, fields: Vec<(&'static str, Out)>) -> Out {
        self.charge(2)?;
        self.tag(tag, fields)
    }

    fn text(&self, text: &str) -> Out {
        self.charge(text.len() + 2)?;
        Ok(Doc::Text(text.to_owned()))
    }

    fn atom(&self, atom: impl ToString) -> Out {
        let atom = atom.to_string();
        self.charge(atom.len())?;
        Ok(Doc::Atom(atom))
    }

    fn list(&self, items: impl IntoIterator<Item = Out>) -> Out {
        items.into_iter().collect::<Result<Vec<_>, _>>().map(Doc::List)
    }

    fn opt(&self, term: Option<TermId>) -> Out {
        term.map_or_else(|| self.atom("none"), |term| self.term(term))
    }

    fn terms(&self, items: impl Iterator<Item = TermId>) -> Out {
        self.list(items.map(|term| self.term(term)))
    }

    fn term(&self, id: TermId) -> Out {
        self.charge(2)?;
        let session = self.session;
        let store = &session.store;
        match store.term(id) {
            Term::Component { instance, definition } => {
                self.tag("Component", vec![("instance", self.instance(*instance)), ("definition", self.term(*definition))])
            }
            Term::Alias { reference, target } => {
                self.tag("Alias", vec![("reference", self.term(*reference)), ("target", self.term(*target))])
            }
            Term::Declared { reference, target, transparent } => self.tag("Declared", vec![
                ("reference", self.term(*reference)),
                ("target", self.term(*target)),
                ("transparent", self.atom(transparent)),
            ]),
            Term::Surface(inner) => self.tag("Surface", vec![("term", self.term(*inner))]),
            Term::PackBuiltin(builtin) => {
                let name = if *builtin == PackBuiltin::Length { "length" } else { "element" };
                self.tag("PackBuiltin", vec![("builtin", self.atom(name))])
            }
            Term::Nominal { symbol, category } => {
                self.tag("Nominal", vec![("symbol", self.symbol(*symbol)), ("category", self.category(*category))])
            }
            Term::Bound { symbol, environment, category } => self.tag("Bound", vec![
                ("symbol", self.symbol(*symbol)),
                ("environment", self.environment(*environment)),
                ("category", self.category(*category)),
            ]),
            Term::Constant { value, ty } => {
                let value = self.constant(session.constants.get(value.0));
                self.tag("Constant", vec![("value", value), ("type", self.term(*ty))])
            }
            Term::Variable { symbol, domain } => {
                self.tag("Variable", vec![("symbol", self.symbol(*symbol)), ("domain", self.domain(*domain))])
            }
            Term::FamilyVariable { symbol, signature } => self
                .tag("FamilyVariable", vec![("symbol", self.symbol(*symbol)), ("signature", self.signature(*signature))]),
            Term::Family { symbol, environment, signature } => self.tag("Family", vec![
                ("symbol", self.symbol(*symbol)),
                ("environment", self.environment(*environment)),
                ("signature", self.signature(*signature)),
            ]),
            Term::FamilyView { family, formal, signature, environment } => self.tag("FamilyView", vec![
                ("family", self.term(*family)),
                ("formal", self.symbol(*formal)),
                ("signature", self.signature(*signature)),
                ("environment", self.environment(*environment)),
            ]),
            Term::Application { family, arguments, category } => {
                let selected = (self.selected)(id).map_or_else(|| self.atom("none"), |symbol| self.symbol(symbol));
                self.tag("Application", vec![
                    ("family", self.term(*family)),
                    ("arguments", self.terms(store.elements(*arguments))),
                    ("category", self.category(*category)),
                    ("selected", selected),
                ])
            }
            Term::Member { receiver, name } => {
                self.tag("Member", vec![("receiver", self.term(*receiver)), ("name", self.text(name))])
            }
            Term::Pack(pack) => self.tag("Pack", vec![("elements", self.terms(store.elements(*pack)))]),
            Term::Sequence { fixed, tail } => {
                self.tag("Sequence", vec![("fixed", self.terms(store.elements(*fixed))), ("tail", self.opt(*tail))])
            }
            Term::DependentPack(formal) => self.tag("DependentPack", vec![("formal", self.symbol(*formal))]),
            Term::PendingApplication { family, segments } => {
                let segments = self.list(segments.iter().map(|segment| match segment {
                    Segment::Known(pack) => self.node("Known", vec![("elements", self.terms(store.elements(*pack)))]),
                    Segment::Pending(term) => self.node("Pending", vec![("term", self.term(*term))]),
                }));
                self.tag("PendingApplication", vec![("family", self.term(*family)), ("segments", segments)])
            }
            Term::PendingReference { syntax, steps, template } => self.tag("PendingReference", vec![
                ("at", self.syntax(*syntax)),
                ("steps", self.atom(steps)),
                ("template", self.term(*template)),
            ]),
            Term::PendingExpansion { syntax, environment } => self.sited("PendingExpansion", *syntax, *environment),
            Term::PendingValue { syntax, environment } => self.sited("PendingValue", *syntax, *environment),
            Term::PendingIndex { receiver, index } => {
                self.tag("PendingIndex", vec![("receiver", self.term(*receiver)), ("index", self.term(*index))])
            }
            Term::PendingPackIndex { syntax, environment } => self.sited("PendingPackIndex", *syntax, *environment),
        }
    }

    fn sited(&self, tag: &'static str, syntax: u32, environment: EnvironmentId) -> Out {
        self.tag(tag, vec![("at", self.syntax(syntax)), ("environment", self.environment(environment))])
    }

    fn symbol(&self, id: SymbolId) -> Out {
        let core = &self.session.core;
        let symbol = core.symbol(id);
        let mut path = vec![symbol.name.as_str()];
        let mut scope = symbol.scope;
        while let ScopeRole::Owned(owner) = core.scope(scope).role {
            let owner = core.symbol(owner);
            path.push(&owner.name);
            scope = owner.scope;
        }
        path.reverse();
        let at = match symbol.origin {
            Origin::Builtin => self.atom("builtin"),
            Origin::Node { .. } => {
                let note = core.note(id);
                self.position(&note.file, note.line, note.column)
            }
        };
        let kind = self.atom(symbol.kind().as_str());
        self.node("Sym", vec![("path", self.text(&path.join("."))), ("kind", kind), ("at", at)])
    }

    fn position(&self, file: &str, line: usize, column: usize) -> Out {
        self.node("Pos", vec![("file", self.text(file)), ("line", self.atom(line)), ("column", self.atom(column))])
    }

    fn syntax(&self, index: u32) -> Out {
        let (node, scope) = self.session.syntax_nodes[index as usize];
        let (line, column) = position(node);
        self.position(&super::scope_path(&self.session.core, scope), line, column)
    }

    /// Bindings flattened over the parent chain; the nearest binding of a formal wins.
    fn environment(&self, environment: EnvironmentId) -> Out {
        let store = &self.session.store;
        let mut seen = HashSet::new();
        let mut bindings = Vec::new();
        let mut layer = Some(environment);
        while let Some(current) = layer {
            for &(formal, value) in store.bindings(current) {
                if seen.insert(formal) {
                    bindings.push(self.node("Bind", vec![("formal", self.symbol(formal)), ("value", self.term(value))])?);
                }
            }
            layer = store.parent_environment(current);
        }
        self.node("Env", vec![("bindings", Ok(Doc::Set(bindings)))])
    }

    fn context(&self, environment: EnvironmentId) -> Out {
        let store = &self.session.store;
        let owner = store.environment_owner(environment).map_or_else(|| self.atom("none"), |owner| self.symbol(owner));
        let instance = store.environment_instance(environment).map_or_else(|| self.atom("none"), |i| self.instance(i));
        let bindings = store.bindings(environment).iter().map(|&(formal, value)| {
            self.node("Bind", vec![("formal", self.symbol(formal)), ("value", self.term(value))])
        });
        let parent = store.parent_environment(environment).map_or_else(|| self.atom("none"), |parent| self.context(parent));
        self.node("Context", vec![
            ("owner", owner),
            ("instance", instance),
            ("bindings", bindings.collect::<Result<Vec<_>, _>>().map(Doc::Set)),
            ("parent", parent),
        ])
    }

    fn instance(&self, id: InstanceId) -> Out {
        let store = &self.session.store;
        let key = store.instance_key(id);
        let mut creation: Vec<SymbolId> = store.creation_sites(key.creation).collect();
        creation.reverse();
        let role_owner = key.role_owner.map_or_else(|| self.atom("none"), |owner| self.instance(owner));
        self.node("Instance", vec![
            ("declaration", self.symbol(key.declaration)),
            ("environment", self.environment(key.environment)),
            ("creation", self.list(creation.into_iter().map(|site| self.symbol(site)))),
            ("surface", self.atom(key.surface)),
            ("role_owner", role_owner),
        ])
    }

    fn signature(&self, id: SignatureId) -> Out {
        let formals = &self.session.store.signature_of(id).formals;
        let formals = self.list(formals.iter().map(|formal| match formal.slot {
            Slot::Pack => self.node("PackFormal", vec![("symbol", self.symbol(formal.symbol))]),
            Slot::Fixed { domain, constraint, default, family } => {
                let constraint = match formal.constraint_spelling {
                    Some(spelling) => self.spelling(spelling),
                    None => self.opt(constraint),
                };
                let family = family.map_or_else(|| self.atom("none"), |family| self.signature(family));
                self.node("Fixed", vec![
                    ("symbol", self.symbol(formal.symbol)),
                    ("domain", self.domain(domain)),
                    ("constraint", constraint),
                    ("default", self.opt(default)),
                    ("family", family),
                ])
            }
        }));
        self.node("Signature", vec![("formals", formals)])
    }

    fn spelling(&self, id: ConstraintId) -> Out {
        let tokens = self.session.store.constraint_tokens(id);
        self.node("Spelling", vec![("tokens", self.list(tokens.iter().map(|(_, text)| self.text(text))))])
    }

    fn domain(&self, domain: Domain) -> Out {
        let accepted = CATEGORIES.iter().filter(|(category, _)| domain.accepts(*category));
        accepted.map(|(_, name)| self.atom(name)).collect::<Result<Vec<_>, _>>().map(Doc::Set)
    }

    fn category(&self, category: Category) -> Out {
        self.atom(CATEGORIES.iter().find(|(c, _)| *c == category).map_or("", |(_, name)| name))
    }

    fn constant(&self, constant: &Constant) -> Out {
        match constant {
            Constant::Text(text) => self.text(text.as_str()),
            Constant::Integer(integer) => self.atom(integer),
            Constant::Boolean(flag) => self.atom(flag),
            Constant::List(list) => self.list(list.items().iter().map(|item| self.constant(item))),
        }
    }
}
