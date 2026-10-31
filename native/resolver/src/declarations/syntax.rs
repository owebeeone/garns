//! Syntax helpers (the reference's cst.py / model.py).

use garns_syntax::Value;

use super::Core;

pub(super) const DEFINITIONS: &[(&str, &str)] = &[
    ("module_decl", "module"), ("concept_decl", "concept"), ("create_decl", "instance"),
    ("alias_template_decl", "name_alias"), ("name_alias_decl", "name_alias"),
    ("world_decl", "world"), ("build_decl", "build"), ("deployment_decl", "deployment"),
    ("renamer_decl", "renamer"), ("primitive_decl", "primitive"), ("alias_decl", "type"),
    ("intent_decl", "intent"), ("enum_decl", "enum"), ("value_decl", "value_type"),
    ("format_decl", "format"), ("record_decl", "record"), ("trait_decl", "trait"),
    ("context_decl", "context"), ("resource_decl", "target"), ("policy_decl", "policy"),
    ("predicate_decl", "predicate"), ("source_decl", "source"), ("view_decl", "view"),
    ("contextual_decl", "function"), ("derived_decl", "derived"), ("member_decl", "member"),
    ("signature_decl", "signature"), ("operation_decl", "operation"), ("query_decl", "query"),
    ("question_decl", "question"), ("recipe_decl", "recipe"), ("profile_decl", "profile"),
    ("workflow_decl", "workflow"), ("coordination_decl", "coordination"),
    ("representation_catalogue", "representation_catalogue"), ("field_decl", "field"),
    ("relationship_decl", "field"), ("use_field", "field"), ("host_requirement", "host"),
    ("profile_member", "derived_operation"), ("signature_member", "method"),
    ("context_use", "context_alias"), ("shared_inherit", "shared"), ("catalogue_decl", "catalogue"),
    ("store_decl", "store"), ("projection_decl", "projection"), ("replica_decl", "replica"),
];

pub(super) const BODIES: &[&str] = &["module_body", "record_body", "resource_body", "operation_body", "read_body"];

pub(super) const EXTENTS: &[&str] = &["record_extent", "conformed_record_extent", "resource_extent", "conformed_resource_extent"];

impl<'a> Core<'a> {
    pub(super) fn kind(&self, value: &Value) -> &'a str {
        match value {
            Value::Tree(node) => self.parser.symbol(node.kind),
            Value::Token(token) => self.parser.symbol(token.kind),
        }
    }

    pub(super) fn is_node(value: &Value) -> bool {
        matches!(value, Value::Tree(_))
    }

    pub(super) fn children(&self, value: &'a Value) -> Vec<&'a Value> {
        match value {
            Value::Tree(node) => node.children.iter().filter(|c| Self::is_node(c)).collect(),
            Value::Token(_) => Vec::new(),
        }
    }

    pub(super) fn children_of(&self, value: &'a Value, kind: &str) -> Vec<&'a Value> {
        self.children(value).into_iter().filter(|c| self.kind(c) == kind).collect()
    }

    pub(super) fn first(&self, value: &'a Value, kind: &str) -> Option<&'a Value> {
        self.children(value).into_iter().find(|c| self.kind(c) == kind)
    }

    pub(super) fn tokens(value: &Value) -> Vec<&str> {
        let mut out = Vec::new();
        fn walk<'v>(value: &'v Value, out: &mut Vec<&'v str>) {
            match value {
                Value::Token(token) => out.push(token.text.as_str()),
                Value::Tree(node) => node.children.iter().for_each(|c| walk(c, out)),
            }
        }
        walk(value, &mut out);
        out
    }

    pub(super) fn all_children(value: &'a Value) -> &'a [Value] {
        match value {
            Value::Tree(node) => &node.children,
            Value::Token(_) => &[],
        }
    }

    pub(super) fn after_token(&self, value: &'a Value, text: &str) -> Option<&'a Value> {
        let mut found = false;
        for item in Self::all_children(value) {
            if found && Self::is_node(item) {
                return Some(item);
            }
            if let Value::Token(token) = item {
                if token.text == text {
                    found = true;
                }
            }
        }
        None
    }

    pub(super) fn name_text(&self, value: &'a Value) -> String {
        Self::tokens(value).first().map(|s| s.to_string()).unwrap_or_default()
    }

    pub(super) fn spelling(&self, value: &'a Value) -> String {
        if let Some(named) = self.first(value, "name") {
            return self.name_text(named);
        }
        if let Some(path) = self.first(value, "path") {
            return self.static_names(path).ok().flatten().map(|n| n.join(".")).unwrap_or_default();
        }
        String::new()
    }

    pub(super) fn declaration_body(&self, value: &'a Value) -> &'a Value {
        if BODIES.contains(&self.kind(value)) {
            return value;
        }
        for part in self.children(value) {
            if BODIES.contains(&self.kind(part)) {
                return part;
            }
            if EXTENTS.contains(&self.kind(part)) {
                let body = self.declaration_body(part);
                if !std::ptr::eq(body, part) {
                    return body;
                }
            }
        }
        value
    }

    /// `static_names`: a plain dotted path, `Ok(None)` for other reference shapes, and
    /// `Err((message, node))` where the reference raises `CSTError`.
    pub(super) fn static_names(&self, value: &'a Value) -> Result<Option<Vec<String>>, (String, &'a Value)> {
        let kind = self.kind(value);
        if kind == "callable_path" {
            let parts = Self::all_children(value);
            let first_is_name = matches!(parts.first(), Some(Value::Token(t)) if self.parser.symbol(t.kind) == "NAME");
            if parts.is_empty() || !first_is_name || parts.len() % 2 != 1 {
                return Ok(None);
            }
            let mut result = vec![Self::tokens(&parts[0])[0].to_string()];
            let mut index = 1;
            while index < parts.len() {
                let dot = matches!(&parts[index], Value::Token(t) if t.text == ".");
                if !dot || self.kind(&parts[index + 1]) != "name" {
                    return Ok(None);
                }
                result.push(self.name_text(&parts[index + 1]));
                index += 2;
            }
            return Ok(Some(result));
        }
        let value = self.scalar(value);
        let kind = self.kind(value);
        if kind == "name" || kind == "identifier" {
            return Ok(Some(vec![self.name_text(value)]));
        }
        if kind != "path" && kind != "postfix" {
            return Ok(None);
        }
        let parts = self.children(value);
        let Some(root) = parts.first() else {
            return Err(("missing reference receiver".into(), value));
        };
        let mut names = Vec::new();
        let rooted = self.kind(root) == "name";
        if rooted {
            names.push(self.name_text(root));
        }
        let mut plain = rooted;
        for part in &parts[1..] {
            match self.kind(part) {
                "pack_index" => plain = false,
                "postfix_part" => match self.step_member(part)? {
                    Some(name) => names.push(name),
                    None => plain = false,
                },
                _ => return Err(("unexpected reference syntax child".into(), part)),
            }
        }
        Ok(plain.then_some(names))
    }

    /// The member name of a `. name` postfix step; `None` for other step kinds.
    pub(super) fn step_member(&self, part: &'a Value) -> Result<Option<String>, (String, &'a Value)> {
        let parts = self.children(part);
        let texts: Vec<&str> = Self::all_children(part)
            .iter()
            .filter_map(|c| if let Value::Token(t) = c { Some(t.text.as_str()) } else { None })
            .collect();
        if parts.iter().any(|p| self.kind(p) == "bracket_arguments") {
            return Ok(None);
        }
        if texts.first() == Some(&".") && parts.len() == 1 && self.kind(parts[0]) == "name" {
            return Ok(Some(self.name_text(parts[0])));
        }
        if matches!(texts.first(), Some(&"(") | Some(&"without")) || (texts.first() == Some(&"[") && parts.len() == 1) {
            return Ok(None);
        }
        Err(("unknown reference suffix".into(), part))
    }

    pub(super) fn scalar(&self, mut value: &'a Value) -> &'a Value {
        loop {
            let kind = self.kind(value);
            let parts = self.children(value);
            if (kind == "boolean_sequence" || kind == "argument_boolean") && parts.len() == 1 {
                value = parts[0];
                continue;
            }
            if kind == "argument" && !parts.is_empty() {
                value = *parts.last().unwrap();
                continue;
            }
            return value;
        }
    }

    pub(super) fn parameter_kind(&self, value: &'a Value) -> Option<String> {
        if let Some(tagged) = self.first(value, "parameter_kind") {
            return Some(self.name_text(tagged));
        }
        let module = Self::all_children(value).iter().any(|c| matches!(c, Value::Token(t) if t.text == "module"));
        if module {
            return Some(if self.first(value, "template_parameters").is_some() { "module_family" } else { "module" }.into());
        }
        None
    }
}
