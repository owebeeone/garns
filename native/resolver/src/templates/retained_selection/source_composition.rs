//! Bound inheritance and borrowing are source dependencies in the same scheduler.
//! Member search is an iterative walk over completed edge targets; evaluation of
//! authored references and the eventual declaration remain ordinary graph nodes.
use super::source_uses::{UseAnswer, UseOp, request};
use super::*;
use crate::cst::nodes;
use crate::declarations::kinds::Modifier;
use crate::declarations::model::{Entity, ScopeRole};
use crate::templates::reference_uses::{FailureCause, UseContext, UseFailure};
use crate::templates::uses::{ArgumentUse, UseId};

mod collection_contract;
pub(super) mod contracts;
mod edges;
mod lexical;
mod lookup;
mod storage;
mod validate;

pub(crate) use edges::CompositionEdge;
use edges::{EdgeUse, edges};
pub(super) use lexical::{lexical, name_origin};
pub(super) use lookup::lookup;
pub(super) use validate::validate;

fn error(s: &Session<'_>, site: u32, code: &'static str, message: impl Into<String>) -> UseFailure {
    super::source_uses::failure(s, site, code, message)
}

fn inside(s: &Session<'_>, symbol: SymbolId, mut scope: ScopeId) -> bool {
    loop {
        let view = s.core.scope(scope);
        if view.role == ScopeRole::Owned(symbol) {
            return true;
        }
        let Some(parent) = view.parent else {
            return false;
        };
        scope = parent;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declarations::Core;
    use garns_syntax::Parser;

    mod contract_cases;

    fn selected(source: &str, work: impl FnOnce(&mut Session<'_>, TermId, SymbolId) + Send) {
        crate::stack::run(8192, || {
            let parser = Parser::embedded().unwrap();
            let (root, _) = parser
                .parse(source)
                .unwrap_or_else(|_| panic!("invalid synthetic composition source"));
            let documents = vec![("/synthetic/composition.garns".to_owned(), root)];
            let mut core = Core::new(&parser, &documents).unwrap();
            core.link_all();
            assert!(core.diagnostics().is_empty());
            let file = core.file_scopes().next().unwrap().1;
            let owner = core.lookup("Child", file).unwrap();
            let test = core
                .symbol(core.lookup("Test", file).unwrap())
                .members()
                .unwrap();
            let alias = core.names(test).get("Selected").unwrap();
            let at =
                crate::cst::after_token(core.symbol(alias).origin.node().unwrap(), "=").unwrap();
            let scope = core.symbol(alias).members().unwrap();
            let mut session = Session::new(core, 4096).unwrap();
            let component = session
                .resolve_scheduled(at, scope, session.store.empty_environment())
                .unwrap();
            work(&mut session, component, owner);
        })
        .unwrap();
    }

    #[test]
    fn selected_composition_closure_exposes_real_edges_and_aliases_cannot_allocate() {
        selected(
            "module Base[public type T] {public alias Item=T} create Base[Text] as provider module Child {public shared inherit provider public alias Result=Item} create Child as child module Test {alias Selected=child}",
            |s, child, owner| {
                let view = s.core.symbol(owner);
                let (at, scope) = (view.origin.node().unwrap(), view.scope);
                s.composition_scheduled(child, at, scope).unwrap();
                let edges: Vec<_> = s
                    .composition_edges()
                    .filter(|edge| edge.owner == child && edge.shared)
                    .cloned()
                    .collect();
                assert!(!edges.is_empty());
                let borrowed = edges[0].target;
                assert_ne!(borrowed, child);
                let before = s.store.counters.instances;
                let result = s
                    .resolve_member_scheduled(
                        child,
                        "Result",
                        at,
                        scope,
                        s.store.empty_environment(),
                    )
                    .unwrap();
                assert!(matches!(
                    s.store.term(s.store.unalias(result)),
                    Term::Nominal {
                        category: Category::Type,
                        ..
                    }
                ));
                assert_eq!(s.store.counters.instances, before);
                assert_eq!(before, 2);
                s.composition_scheduled(child, at, scope).unwrap();
                assert_eq!(s.store.counters.instances, before);
            },
        );
    }

    #[test]
    fn selected_composition_checks_unused_override_declarations() {
        selected(
            "module Base {public type Item=Text} module Child inherits Base {public type Item=Integer} create Child as child module Test {alias Selected=child}",
            |s, child, owner| {
                let view = s.core.symbol(owner);
                assert_eq!(
                    s.composition_scheduled(child, view.origin.node().unwrap(), view.scope)
                        .unwrap_err()
                        .code,
                    "E_OVERRIDE_REQUIRED"
                );
            },
        );
    }
    #[test]
    fn policy_overrides_use_scheduled_parameter_contracts_and_modifier_checks() {
        for (base, local, expected) in [
            ("replaceable policy P:true", "override policy P:false", None),
            (
                "replaceable policy P:true",
                "policy P:false",
                Some("E_OVERRIDE_REQUIRED"),
            ),
            (
                "final policy P:true",
                "override policy P:false",
                Some("E_OVERRIDE_FORBIDDEN"),
            ),
            (
                "replaceable policy P:true",
                "override type P=Text",
                Some("E_OVERRIDE_KIND"),
            ),
            (
                "replaceable policy P(x:Text):true",
                "override policy P(x:Text):false",
                None,
            ),
            (
                "replaceable policy P(x:Text):true",
                "override policy P(x:Integer):false",
                Some("E_OVERRIDE_CONTRACT"),
            ),
            (
                "replaceable policy P(x:Text):true",
                "override policy P:false",
                Some("E_OVERRIDE_CONTRACT"),
            ),
            (
                "replaceable policy P(x:Text):true",
                "override policy P(x:Text,y:Text):false",
                Some("E_OVERRIDE_CONTRACT"),
            ),
            (
                "replaceable predicate P(x:Text)=true",
                "override predicate P(y:Text)=false",
                None,
            ),
        ] {
            selected(
                &format!(
                    "module Base {{public {base}}} module Child inherits Base {{public {local}}} create Child as child module Test {{alias Selected=child}}"
                ),
                |s, child, owner| {
                    for _ in 0..2 {
                        let view = s.core.symbol(owner);
                        let result =
                            s.composition_scheduled(child, view.origin.node().unwrap(), view.scope);
                        if let Some(code) = expected {
                            assert_eq!(result.unwrap_err().code, code);
                        } else {
                            result.unwrap();
                        }
                        assert_eq!(s.store.counters.instances, 1);
                    }
                },
            );
        }
    }

    #[test]
    fn explicit_member_and_derived_overrides_compare_actual_result_types() {
        for (base, local, expected) in [
            ("replaceable member P:Text", "override member P:Text", None),
            (
                "replaceable member P:Text",
                "override member P:Integer",
                Some("E_OVERRIDE_CONTRACT"),
            ),
            (
                "replaceable derived P:Text=\"base\"",
                "override derived P:Text=\"child\"",
                None,
            ),
            (
                "replaceable derived P:Text=\"base\"",
                "override derived P:Integer=1",
                Some("E_OVERRIDE_CONTRACT"),
            ),
        ] {
            selected(
                &format!(
                    "module Base {{public {base}}} module Child inherits Base {{public {local}}} create Child as child module Test {{alias Selected=child}}"
                ),
                |s, child, owner| {
                    let view = s.core.symbol(owner);
                    let result =
                        s.composition_scheduled(child, view.origin.node().unwrap(), view.scope);
                    if let Some(code) = expected {
                        assert_eq!(result.unwrap_err().code, code);
                    } else {
                        result.unwrap();
                    }
                },
            );
        }
    }

    #[test]
    fn policy_override_parameter_types_keep_actual_base_and_derived_bindings() {
        for (actual, expected) in [("Text", None), ("Integer", Some("E_OVERRIDE_CONTRACT"))] {
            selected(
                &format!(
                    "module Base[type T] {{public replaceable policy P(x:T):true}} module Child[type U] inherits Base[Text] {{public override policy P(x:U):false}} create Child[{actual}] as child module Test {{alias Selected=child}}"
                ),
                |s, child, owner| {
                    let view = s.core.symbol(owner);
                    let result =
                        s.composition_scheduled(child, view.origin.node().unwrap(), view.scope);
                    if let Some(code) = expected {
                        assert_eq!(result.unwrap_err().code, code);
                    } else {
                        result.unwrap();
                    }
                    assert_eq!(s.store.counters.instances, 1);
                },
            );
        }
    }

    #[test]
    fn selected_storage_requires_named_inheritance_including_owned_descendants() {
        let storage = "module Leaf {record Row {id:Text} public resource Items of Row {identity(id) supplied}}";
        for (base, inherited, expected) in [
            (
                "module Base inherits Leaf as leaf {}",
                "Base",
                Some("E_INHERITANCE_NAME"),
            ),
            (
                "module Base {public create Leaf as leaf}",
                "Base",
                Some("E_INHERITANCE_NAME"),
            ),
            (
                "module Base {public create Leaf as leaf}",
                "Base as base",
                None,
            ),
            (
                "module Base {public alias Item=Text}",
                "Base as Item",
                Some("E_INHERITANCE_ALIAS"),
            ),
        ] {
            selected(
                &format!(
                    "{storage} {base} module Child inherits {inherited} {{}} create Child as child module Test {{alias Selected=child}}"
                ),
                |s, child, owner| {
                    let view = s.core.symbol(owner);
                    let result =
                        s.composition_scheduled(child, view.origin.node().unwrap(), view.scope);
                    if let Some(code) = expected {
                        assert_eq!(result.unwrap_err().code, code);
                    } else {
                        result.unwrap();
                        assert_eq!(s.store.counters.instances, 2);
                    }
                },
            );
        }
    }
    #[test]
    fn selected_inheritance_chain_keeps_linear_dependency_and_storage_work() {
        let mut previous = None;
        for width in [8, 16, 32] {
            let mut source = "module Layer0[public type T] {public alias Item=T} ".to_owned();
            for index in 1..=width {
                source.push_str(&format!(
                    "module Layer{index}[type T] inherits Layer{}[T] {{}} ",
                    index - 1
                ));
            }
            source.push_str(&format!("module Child inherits Layer{width}[Text] {{}} create Child as child module Test {{alias Selected=child}}"));
            selected(&source, |s, child, owner| {
                let view = s.core.symbol(owner);
                let (at, scope) = (view.origin.node().unwrap(), view.scope);
                s.composition_scheduled(child, at, scope).unwrap();
                let work = [
                    s.store.counters.frames,
                    s.store.counters.retained_tasks,
                    s.uses.retained_records(),
                    s.store.pack_work().stored_elements,
                ];
                if let Some(before) = previous {
                    for (now, before) in work.into_iter().zip(before) {
                        assert!(
                            now <= 3 * before + 128,
                            "inheritance grew from {before} to {now}"
                        );
                    }
                }
                previous = Some(work);
                assert_eq!(s.store.counters.instances, 1);
            });
        }
    }
    #[test]
    fn publication_lookup_keeps_source_target_and_fixed_root_access_separate() {
        selected(
            "module Provider {private alias Secret=Text public alias Visible=Text} module Base {public alias Inherited=Text} world Child inherits Base as base {public create Provider as provider public alias provider as aliasProvider private alias provider as hidden} create Child as child module Test {alias Selected=child}",
            |s, root, owner| {
                let at = s.core.symbol(owner).origin.node().unwrap();
                let provider = s
                    .lookup_for_publication(root, root, "provider", true, at)
                    .unwrap();
                let alias = s
                    .lookup_for_publication(root, root, "aliasProvider", true, at)
                    .unwrap();
                assert_eq!(provider.target, alias.target);
                let Term::Bound { symbol, .. } = *s.store.term(alias.source.unwrap()) else {
                    panic!("missing alias source");
                };
                assert_eq!(s.core.symbol(symbol).kind(), Kind::NameAlias);
                assert_eq!(
                    s.lookup_for_publication(root, provider.target, "Secret", false, at)
                        .unwrap_err()
                        .code,
                    "E_VISIBILITY"
                );
                assert_eq!(
                    s.lookup_for_publication(root, provider.target, "Base", false, at)
                        .unwrap_err()
                        .code,
                    "E_MEMBER"
                );
                assert!(
                    s.lookup_for_publication(root, root, "Base", true, at)
                        .is_ok()
                );
                assert_eq!(
                    s.lookup_for_publication(root, root, "hidden", true, at)
                        .unwrap()
                        .target,
                    provider.target
                );
                let base = s
                    .lookup_for_publication(root, root, "base", true, at)
                    .unwrap();
                assert!(base.source.is_none());
                assert_eq!(
                    s.component_view_context(base.target).unwrap().2,
                    s.component_view_context(root).unwrap().2
                );
                assert!(
                    s.lookup_for_publication(root, root, "Inherited", true, at)
                        .unwrap()
                        .source
                        .is_some()
                );
                assert_eq!(s.store.counters.instances, 2);
            },
        );
    }

    #[test]
    fn schema_type_purpose_admits_null_without_enabling_value_evaluation() {
        selected(
            "module Child {public type Empty=null public type Maybe=optional[null] public alias Bad=null} create Child as child module Test {alias Selected=child}",
            |s, root, owner| {
                let view = s.core.symbol(owner);
                let at = view.origin.node().unwrap();
                let scope = view.members().unwrap();
                let env = s
                    .declaration_body_context(root, at, scope)
                    .unwrap()
                    .unwrap()
                    .1;
                let empty = s.core.names(scope).get("Empty").unwrap();
                let node =
                    crate::cst::after_token(s.core.symbol(empty).origin.node().unwrap(), "=")
                        .unwrap();
                let null = s.resolve_type_scheduled(node, scope, env).unwrap();
                assert!(
                    matches!(s.store.term(null), Term::Nominal {symbol, category: Category::Value} if s.core.symbol(*symbol).kind() == Kind::Null)
                );
                assert_eq!(
                    s.resolve_scheduled(node, scope, env).unwrap_err().code,
                    "E_CONSTANT_UNSUPPORTED"
                );
                let alias = s
                    .resolve_member_scheduled(root, "Empty", at, scope, env)
                    .unwrap();
                assert!(s.store.equivalent(alias, null));
                let maybe = s
                    .resolve_member_scheduled(root, "Maybe", at, scope, env)
                    .unwrap();
                assert_eq!(s.store.category(maybe), Some(Category::Type));
                assert_eq!(
                    s.resolve_member_scheduled(root, "Bad", at, scope, env)
                        .unwrap_err()
                        .code,
                    "E_CONSTANT_UNSUPPORTED"
                );
            },
        );
    }

    #[test]
    fn publication_definition_context_does_not_rebind_to_root_instance() {
        selected(
            "world Child {derived result=1} create Child as child module Test {alias Selected=child}",
            |s, root, owner| {
                let at = s.core.symbol(owner).origin.node().unwrap();
                let initial = s
                    .lookup_for_publication(root, root, "result", true, at)
                    .unwrap();
                let definition = s.store.intern(Term::Bound {
                    symbol: owner,
                    environment: s.store.empty_environment(),
                    category: Category::Module,
                });
                let member = s
                    .lookup_for_publication(root, definition, "result", false, at)
                    .unwrap();
                let Term::Bound {
                    environment: initial_env,
                    ..
                } = *s.store.term(initial.source.unwrap())
                else {
                    panic!("initial source");
                };
                let Term::Bound {
                    environment: member_env,
                    ..
                } = *s.store.term(member.source.unwrap())
                else {
                    panic!("member source");
                };
                assert!(s.store.environment_instance(initial_env).is_some());
                assert!(s.store.environment_instance(member_env).is_none());
                assert_ne!(initial.source, member.source);
            },
        );
    }
}
