//! Comparison of two runs of one script (plan §3.3), and of a stated expectation with an
//! observation (`RENDERING.md`, "Stated expectations"). The only place that compares
//! diagnostic fields; messages are recorded but not compared (DR-8).

use crate::summary::summary;
use crate::{DiagnosticView, Observed, Rendered};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// `result`, `dependent` and identity.
    Full,
    /// One session per query: `result` and `dependent` only.
    ResultOnly,
}

/// Positions index the observations (one per `Query` or `Apply` step).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mismatch {
    Length { expected: usize, observed: usize },
    Result(usize),
    Dependent(usize),
    /// The two positions share a class on one side only.
    SameClass(usize, usize),
    /// The two positions are equivalent on one side only.
    Equivalent(usize, usize),
}

pub fn same_diagnostic(a: &DiagnosticView, b: &DiagnosticView) -> bool {
    a.code == b.code && a.file == b.file && a.line == b.line && a.column == b.column
        && a.related == b.related
}

pub fn same_result(a: &Rendered, b: &Rendered) -> bool {
    match (a, b) {
        (Rendered::Term(a), Rendered::Term(b)) => a == b,
        (Rendered::Error(a), Rendered::Error(b)) => same_diagnostic(a, b),
        _ => false,
    }
}

/// The code of a replay fault (`E_REPLAY_SITE`, `E_REPLAY_ENVIRONMENT`,
/// `E_REPLAY_RECEIVER`): the replay could not run the step, so the observation says
/// nothing about the engine.
pub fn replay_fault(observed: &Observed) -> Option<&str> {
    match &observed.result {
        Rendered::Error(d) if d.code.starts_with("E_REPLAY_") => Some(&d.code),
        _ => None,
    }
}

/// The first of `codes` that is not `disposed`: a replay fault with no disposition.
/// Here because this is the one file that compares codes.
pub fn undisposed<'a>(codes: impl IntoIterator<Item = &'a str>, disposed: Option<&str>) -> Option<&'a str> {
    codes.into_iter().find(|&code| Some(code) != disposed)
}

/// Whether `observed` meets a stated expectation: `ok` (any term), `dependent` (a
/// dependent term), `error CODE`, optionally followed by `line N` and `column N`, or the
/// summary of the term. `dependent` and identity are compared only when stated.
pub fn stated(text: &str, observed: &Observed) -> bool {
    match &observed.result {
        Rendered::Term(term) => {
            text == "ok" || (text == "dependent" && observed.dependent) || summary(term).as_deref() == Some(text)
        }
        Rendered::Error(d) => {
            let words: Vec<&str> = text.split(' ').collect();
            if words.len() < 2 || words[0] != "error" || words[1] != d.code {
                return false;
            }
            words[2..].chunks(2).all(|pair| match pair {
                ["line", n] => n.parse() == Ok(d.line),
                ["column", n] => n.parse() == Ok(d.column),
                _ => false,
            })
        }
        Rendered::Stated(_) => false,
    }
}

pub fn compare(expected: &[Observed], observed: &[Observed], mode: Mode) -> Vec<Mismatch> {
    if expected.len() != observed.len() {
        return vec![Mismatch::Length { expected: expected.len(), observed: observed.len() }];
    }
    let mut out = Vec::new();
    for (i, (e, o)) in expected.iter().zip(observed).enumerate() {
        if let Rendered::Stated(text) = &e.result {
            if !stated(text, o) {
                out.push(Mismatch::Result(i));
            }
            continue;
        }
        if !same_result(&e.result, &o.result) {
            out.push(Mismatch::Result(i));
        }
        if e.dependent != o.dependent {
            out.push(Mismatch::Dependent(i));
        }
    }
    if mode == Mode::Full {
        identity(expected, observed, &mut out);
    }
    out
}

/// Order-invariant identity: the partition of term positions by `class`, and the
/// equivalence relation induced by `equivalent_to`, must be equal. Error positions
/// have no identity and take no part.
fn identity(expected: &[Observed], observed: &[Observed], out: &mut Vec<Mismatch>) {
    let terms: Vec<usize> = (0..expected.len())
        .filter(|&i| is_term(&expected[i]) && is_term(&observed[i]))
        .collect();
    let (mut left, mut right) = (Classes::new(expected), Classes::new(observed));
    for (n, &i) in terms.iter().enumerate() {
        for &j in &terms[n + 1..] {
            let same = |s: &[Observed]| s[i].class == s[j].class;
            if same(expected) != same(observed) {
                out.push(Mismatch::SameClass(i, j));
            }
            if left.related(expected, i, j) != right.related(observed, i, j) {
                out.push(Mismatch::Equivalent(i, j));
            }
        }
    }
}

fn is_term(observed: &Observed) -> bool {
    matches!(observed.result, Rendered::Term(_))
}

/// Union-find over class labels, linked by `equivalent_to`.
struct Classes(HashMap<u32, u32>);

impl Classes {
    fn new(run: &[Observed]) -> Self {
        let mut classes = Classes(HashMap::new());
        for o in run.iter().filter(|o| is_term(o)) {
            for &other in &o.equivalent_to {
                let (a, b) = (classes.root(o.class), classes.root(other));
                classes.0.insert(a, b);
            }
        }
        classes
    }

    fn root(&mut self, class: u32) -> u32 {
        let parent = *self.0.entry(class).or_insert(class);
        if parent == class {
            return class;
        }
        let root = self.root(parent);
        self.0.insert(class, root);
        root
    }

    fn related(&mut self, run: &[Observed], i: usize, j: usize) -> bool {
        self.root(run[i].class) == self.root(run[j].class)
    }
}
