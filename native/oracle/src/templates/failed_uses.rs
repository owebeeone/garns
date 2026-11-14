//! Independent written operands remain checked after a dependent receiver fails.
//! Query-use memoization shares their formation with ordinary argument consumption.
use super::*;
use crate::cst::nodes;
use garns_syntax::Value;

impl<'a> Session<'a> {
    pub(super) fn literal_list(&self, mut node: &'a Value) -> Option<Vec<&'a Value>> {
        loop {
            let rule = self.core.grammar().rule(node);
            if rule == "list_literal" {
                return Some(nodes(node).collect());
            }
            if !matches!(
                rule,
                "argument"
                    | "boolean_sequence"
                    | "argument_boolean"
                    | "grouped"
                    | "type_expr"
                    | "argument_type_expr"
            ) {
                return None;
            }
            let mut children = nodes(node);
            let (Some(child), None) = (children.next(), children.next()) else {
                return None;
            };
            node = child;
        }
    }
}
