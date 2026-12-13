//! Recover a source site and lexical scope from a file position.
use crate::{catalogue::Site, db::Db};
use garns_decl::cst::{descendant_tokens, nodes};
use garns_syntax::Value;
use std::cmp::Reverse;

type Position = (usize, usize);

fn bounds(value: &Value) -> Option<(Position, Position)> {
    let Value::Tree(node) = value else { return None };
    let span = node.span?;
    Some(((span.start.line, span.start.column), (span.end.line, span.end.column)))
}

impl Db<'_> {
    /// Within the innermost declaration use the outermost child at this
    /// position. Headers resolve in the containing scope, bodies in the
    /// declaration's own scope.
    pub fn site_at(&self, file: &str, at: Position) -> Option<Site> {
        let (_, _, owner) = self
            .core
            .symbols()
            .filter_map(|(id, symbol)| {
                let (start, end) = bounds(symbol.origin.node()?)?;
                (start <= at && at <= end && self.core.note(id).file == file).then_some((
                    Reverse(start),
                    end,
                    symbol,
                ))
            })
            .min_by_key(|(start, end, _)| (*start, *end))?;
        let mut node = owner.origin.node()?;
        let body = descendant_tokens(node).find(|t| t.text == "{").map(|t| t.span.start);
        let scope =
            if body.is_some_and(|p| (p.line, p.column) <= at) { owner.members()? } else { owner.scope };
        loop {
            node = nodes(node).find(|child| bounds(child).is_some_and(|(a, b)| a <= at && at <= b))?;
            if bounds(node)?.0 == at {
                return Some(self.site(node, scope));
            }
        }
    }
}

use garns_kernel::{
    Category, CreationId, Domain, EnvironmentId, InstanceId, InstanceKey, Term, TermId,
    declarations::model::SymbolId,
};

impl Db<'_> {
    /// Reconstruct an external context in this linked program. The supplied
    /// symbol spellings must identify its declarations, including builtins.
    /// Contexts can contain nominal and variable arguments. Unsupported
    /// arguments or inconsistent layers fail instead of using an empty scope.
    pub fn context_from(&self, text: &str, symbols: &[(String, SymbolId)]) -> Option<EnvironmentId> {
        Reader { text, symbols, db: self }.read()
    }
}

type Bindings = Vec<(SymbolId, TermId)>;

struct Reader<'a, 'db> {
    text: &'a str,
    symbols: &'a [(String, SymbolId)],
    db: &'a Db<'db>,
}

fn category(name: &str) -> Option<Category> {
    use Category::*;
    [
        Type,
        Intent,
        Target,
        Policy,
        Component,
        Value,
        Record,
        Role,
        Projection,
        Order,
        Fields,
        Assignments,
        Module,
        Family,
        Concept,
    ]
    .into_iter()
    .find(|c| format!("{c:?}").to_ascii_lowercase() == name)
}

impl Reader<'_, '_> {
    fn eat(&mut self, token: &str) -> Option<()> {
        self.text = self.text.strip_prefix(token)?;
        Some(())
    }
    fn symbol(&mut self) -> Option<SymbolId> {
        let mut matches = self
            .symbols
            .iter()
            .filter_map(|(spelling, id)| self.text.strip_prefix(spelling).map(|rest| (*id, rest)));
        let (id, rest) = matches.next()?;
        if matches.next().is_some() {
            return None;
        }
        self.text = rest;
        Some(id)
    }
    fn argument(&mut self) -> Option<TermId> {
        let term = if self.eat("Nominal(symbol=").is_some() {
            let symbol = self.symbol()?;
            self.eat(",category=")?;
            let (name, rest) = self.text.split_once(')')?;
            self.text = rest;
            Term::Nominal { symbol, category: category(name)? }
        } else {
            self.eat("Variable(symbol=")?;
            let symbol = self.symbol()?;
            self.eat(",domain={")?;
            let (names, rest) = self.text.split_once("})")?;
            self.text = rest;
            let mut cats = names.split(',').map(category);
            let first = Domain::only(cats.next()??);
            let domain = cats.try_fold(first, |d, c| Some(d.union(Domain::only(c?))))?;
            Term::Variable { symbol, domain }
        };
        Some(self.db.store().intern(term))
    }
    fn bindings(&mut self) -> Option<Bindings> {
        self.eat(",bindings={")?;
        let mut seen = std::collections::HashSet::new();
        let mut bindings = Vec::new();
        while self.eat("}").is_none() {
            if !bindings.is_empty() {
                self.eat(",")?;
            }
            self.eat("Bind(formal=")?;
            let formal = self.symbol()?;
            if !seen.insert(formal) {
                return None;
            }
            self.eat(",value=")?;
            bindings.push((formal, self.argument()?));
            self.eat(")")?;
        }
        Some(bindings)
    }
    // Context and instance fields can nest inside one another. Explicit
    // continuations keep the host stack independent of the input depth.
    fn read(&mut self) -> Option<EnvironmentId> {
        enum Next {
            Context,
            Instance,
            Bind(Option<SymbolId>),
            Layer(Option<SymbolId>, Option<InstanceId>, Bindings),
            Creation(SymbolId),
            Role(SymbolId, EnvironmentId, CreationId, bool),
        }
        let mut todo = vec![Next::Context];
        let (mut environment, mut instance) = (None, None);
        while let Some(next) = todo.pop() {
            match next {
                Next::Context if self.eat("none").is_some() => environment = None,
                Next::Context => {
                    self.eat("Context(owner=")?;
                    let owner = if self.eat("none").is_some() { None } else { Some(self.symbol()?) };
                    self.eat(",instance=")?;
                    todo.extend([Next::Bind(owner), Next::Instance]);
                }
                Next::Instance if self.eat("none").is_some() => instance = None,
                Next::Instance => {
                    self.eat("Instance(declaration=")?;
                    let declaration = self.symbol()?;
                    self.eat(",environment=")?;
                    todo.extend([Next::Creation(declaration), Next::Context]);
                }
                Next::Creation(declaration) => {
                    self.eat(",creation=[")?;
                    let mut creation = self.db.store().root_creation();
                    while self.eat("]").is_none() {
                        if creation != self.db.store().root_creation() {
                            self.eat(",")?;
                        }
                        let site = self.symbol()?;
                        creation = self.db.store().creation(creation, site);
                    }
                    self.eat(",surface=")?;
                    let surface = self.eat("true").is_some();
                    if !surface {
                        self.eat("false")?;
                    }
                    self.eat(",role_owner=")?;
                    todo.extend([
                        Next::Role(declaration, environment.take()?, creation, surface),
                        Next::Instance,
                    ]);
                }
                Next::Role(declaration, environment, creation, surface) => {
                    self.eat(")")?;
                    let key =
                        InstanceKey { declaration, environment, creation, surface, role_owner: instance };
                    instance = Some(self.db.new_instance(key, None).ok()?);
                }
                Next::Bind(owner) => {
                    let bindings = self.bindings()?;
                    self.eat(",parent=")?;
                    todo.extend([Next::Layer(owner, instance.take(), bindings), Next::Context]);
                }
                Next::Layer(owner, selected, bindings) => {
                    self.eat(")")?;
                    environment = Some(match (environment, owner) {
                        (None, None) if selected.is_none() => self.db.store().environment(bindings),
                        (Some(p), owner) if self.db.store().environment_instance(p) == selected => {
                            match owner {
                                Some(o) => self.db.store().owned_environment(p, o, bindings),
                                None => self.db.store().extend_environment(p, bindings),
                            }
                        }
                        (Some(p), Some(o)) if bindings.is_empty() => {
                            self.db.store().component_environment(p, o, selected?)
                        }
                        _ => return None,
                    });
                }
            }
        }
        self.text.is_empty().then_some(environment?)
    }
}
