//! The core's syntax interpretation boundary: CST shapes decoded into small borrowed
//! views (no second AST). Collection consumes `DeclarationView` and `FormalView`;
//! linking consumes the `ImportView` and `ExportView` records collection keeps. A
//! shape the grammar does not produce is a `Malformed` error, never a default value.
//! Reference shapes the reference itself rejects (`CSTError`) are `ShapeError`s, which
//! become `E_STATIC_PATH` diagnostics.

use garns_syntax::Value;

use super::kinds::{FormalCategory, Kind, Modifier, Modifiers, ParameterKind, Visibility};
use super::model::Malformed;
use crate::cst::{after_token, children, descendant_tokens, first_text, has_token, nodes, Grammar};

/// The kind a grammar rule declares, for rules that declare a symbol.
pub(super) fn definition(rule: &str) -> Option<Kind> {
    Some(match rule {
        "module_decl" => Kind::Module,
        "concept_decl" => Kind::Concept,
        "create_decl" => Kind::Instance,
        "alias_template_decl" | "name_alias_decl" => Kind::NameAlias,
        "world_decl" => Kind::World,
        "build_decl" => Kind::Build,
        "deployment_decl" => Kind::Deployment,
        "renamer_decl" => Kind::Renamer,
        "primitive_decl" => Kind::Primitive,
        "alias_decl" => Kind::Type,
        "intent_decl" => Kind::Intent,
        "enum_decl" => Kind::Enum,
        "value_decl" => Kind::ValueType,
        "format_decl" => Kind::Format,
        "record_decl" => Kind::Record,
        "trait_decl" => Kind::Trait,
        "context_decl" => Kind::Context,
        "resource_decl" => Kind::Target,
        "policy_decl" => Kind::Policy,
        "predicate_decl" => Kind::Predicate,
        "source_decl" => Kind::Source,
        "view_decl" => Kind::View,
        "contextual_decl" => Kind::Function,
        "derived_decl" => Kind::Derived,
        "member_decl" => Kind::Member,
        "signature_decl" => Kind::Signature,
        "operation_decl" => Kind::Operation,
        "query_decl" => Kind::Query,
        "question_decl" => Kind::Question,
        "recipe_decl" => Kind::Recipe,
        "profile_decl" => Kind::Profile,
        "workflow_decl" => Kind::Workflow,
        "coordination_decl" => Kind::Coordination,
        "representation_catalogue" => Kind::RepresentationCatalogue,
        "field_decl" | "relationship_decl" | "use_field" => Kind::Field,
        "host_requirement" => Kind::Host,
        "profile_member" => Kind::DerivedOperation,
        "signature_member" => Kind::Method,
        "context_use" => Kind::ContextAlias,
        "shared_inherit" => Kind::Shared,
        "catalogue_decl" => Kind::Catalogue,
        "store_decl" => Kind::Store,
        "projection_decl" => Kind::Projection,
        "replica_decl" => Kind::Replica,
        _ => return None,
    })
}

/// Rules whose `path` children must be plain dotted names.
pub(super) fn owns_static_paths(rule: &str) -> bool {
    matches!(
        rule,
        "name_alias_decl" | "shared_inherit" | "context_use" | "module_requirement" | "adopt_property"
            | "depends_clause" | "path_list" | "binding_head" | "world_property" | "build_property"
            | "deployment_property" | "deployment_decl" | "specialization_decl" | "primitive_property"
            | "format_property" | "field_modifier" | "rule_decl" | "host_requirement" | "input_section"
            | "derived_decl" | "placement" | "placement_path" | "publication" | "projection_decl"
            | "replica_decl" | "copy_property" | "backend_decl" | "representation_default"
            | "representation_overlay" | "renamer_decl" | "coordination_decl" | "coordination_property"
            | "queue_transition"
    )
}

/// Rules whose subtree declares nothing in the enclosing scope.
pub(super) fn skips_collection(rule: &str) -> bool {
    matches!(
        rule,
        "parameters" | "template_parameters" | "type_ref" | "import_decl" | "export_decl" | "export_item"
            | "name" | "base_spec" | "rule_decl" | "conformance" | "unique_clause" | "identity_clause" | "adopt_decl"
    )
}

fn is_body(rule: &str) -> bool {
    matches!(rule, "module_body" | "record_body" | "resource_body" | "operation_body" | "read_body")
}

fn is_extent(rule: &str) -> bool {
    matches!(rule, "record_extent" | "conformed_record_extent" | "resource_extent" | "conformed_resource_extent")
}

/// Declarations without a body whose own children are their members.
fn members_are_children(rule: &str) -> bool {
    matches!(rule, "resource_decl" | "signature_decl" | "enum_decl" | "world_decl" | "build_decl" | "deployment_decl" | "profile_decl")
}

/// A reference shape the reference rejects with `CSTError`.
pub(super) struct ShapeError<'a> {
    pub message: &'static str,
    pub at: &'a Value,
}

fn name_text(name: &Value) -> Result<&str, Malformed> {
    first_text(name).ok_or_else(|| Malformed::at(name, "empty name"))
}

/// `visibility` keyword of a declaration, `Private` when absent.
pub(super) fn declared_visibility(g: Grammar<'_>, node: &Value) -> Result<Visibility, Malformed> {
    match g.first(node, "visibility") {
        None => Ok(Visibility::Private),
        Some(written) => {
            let text = name_text(written)?;
            Visibility::parse(text).ok_or_else(|| Malformed::at(written, format!("unknown visibility {text}")))
        }
    }
}

/// Modifiers written on a `declaration`.
pub(super) fn written_modifiers(g: Grammar<'_>, node: &Value) -> Result<Modifiers, Malformed> {
    let mut modifiers = Modifiers::NONE;
    for written in g.named(node, "declaration_modifier") {
        let text = name_text(written)?;
        let modifier = Modifier::written(text).ok_or_else(|| Malformed::at(written, format!("unknown modifier {text}")))?;
        modifiers = modifiers.with(modifier);
    }
    Ok(modifiers)
}

/// A declaration's name: its `name` child, or its static `path`. `None` when the path is
/// not a plain dotted name (static path admission reports that).
fn declared_name<'a>(g: Grammar<'a>, node: &'a Value) -> Result<Option<String>, Malformed> {
    if let Some(name) = g.first(node, "name") {
        return Ok(Some(name_text(name)?.to_owned()));
    }
    if let Some(path) = g.first(node, "path") {
        return Ok(static_names(g, path).ok().flatten().map(|names| names.join(".")));
    }
    Err(Malformed::at(node, format!("{} without a name", g.rule(node))))
}

/// The body that holds a declaration's members: the node itself if it has none.
fn declaration_body<'a>(g: Grammar<'a>, node: &'a Value) -> &'a Value {
    if is_body(g.rule(node)) {
        return node;
    }
    for part in nodes(node) {
        if is_body(g.rule(part)) {
            return part;
        }
        if is_extent(g.rule(part)) {
            let body = declaration_body(g, part);
            if !std::ptr::eq(body, part) {
                return body;
            }
        }
    }
    node
}

/// One declaring node, decoded.
pub(super) struct DeclarationView<'a> {
    pub kind: Kind,
    pub name: String,
    /// Marks the declaration's own syntax adds (`contextual`, `associated extern`).
    pub marks: Modifiers,
    pub formals: Vec<FormalView<'a>>,
    pub requires: Vec<&'a Value>,
    pub requires_all: Vec<&'a Value>,
    /// Child nodes collected into the declaration's members.
    pub members: Vec<&'a Value>,
    pub variants: Vec<(String, &'a Value)>,
    pub declared_type: Option<&'a Value>,
    pub declaration_only: bool,
}

impl<'a> DeclarationView<'a> {
    /// Decode a node whose rule declares `kind`; `None` when its name is not static.
    pub fn decode(g: Grammar<'a>, node: &'a Value, rule: &str, kind: Kind) -> Result<Option<Self>, Malformed> {
        let Some(name) = declared_name(g, node)? else { return Ok(None) };
        let leading: Vec<&str> = descendant_tokens(node).take(2).map(|t| t.text.as_str()).collect();
        let mut kind = kind;
        let mut marks = Modifiers::NONE;
        if rule == "view_decl" && leading.first() == Some(&"contextual") {
            marks = marks.with(Modifier::Contextual);
        }
        if rule == "host_requirement" && leading == ["requires", "value"] {
            kind = Kind::Value;
        } else if rule == "host_requirement" && leading == ["requires", "task"] {
            kind = Kind::Task;
        }
        if rule == "signature_member" && leading.first() == Some(&"associated") {
            kind = Kind::Target;
            marks = marks.with(Modifier::Associated).with(Modifier::Extern);
        }
        let formals = match g.first(node, "template_parameters") {
            Some(header) => FormalView::decode_header(g, header)?,
            None => Vec::new(),
        };
        let body = declaration_body(g, node);
        let members: Vec<&'a Value> = if !std::ptr::eq(body, node) {
            nodes(body).collect()
        } else if members_are_children(rule) {
            nodes(node).filter(|c| !g.is(c, "name") && !g.is(c, "template_parameters")).collect()
        } else {
            Vec::new()
        };
        let mut variants = Vec::new();
        if rule == "enum_decl" {
            for variant in g.named(node, "enum_name") {
                variants.push((descendant_tokens(variant).map(|t| t.text.as_str()).collect(), variant));
            }
        }
        let mut declared_type = if rule == "policy_decl" { None } else { after_token(node, ":") };
        if matches!(kind, Kind::Source | Kind::View | Kind::Target) {
            declared_type = declared_type.or_else(|| after_token(node, "of"));
        }
        if rule == "use_field" {
            declared_type = Some(nodes(node).next().ok_or_else(|| Malformed::at(node, "use_field without a field"))?);
        }
        if matches!(kind, Kind::Type | Kind::Intent | Kind::ValueType | Kind::Format) {
            declared_type = declared_type.or_else(|| after_token(node, "="));
        }
        Ok(Some(Self {
            kind,
            name,
            marks,
            formals,
            requires: g.named(node, "template_requires_clause").collect(),
            requires_all: g.named(node, "template_requires_all_clause").collect(),
            members,
            variants,
            declared_type,
            declaration_only: matches!(rule, "module_decl" | "world_decl") && g.first(node, "module_body").is_none(),
        }))
    }
}

/// One template formal, decoded.
pub(super) struct FormalView<'a> {
    pub node: &'a Value,
    pub name: String,
    pub public: bool,
    pub category: FormalCategory,
    pub constraint: Option<&'a Value>,
    pub default: Option<&'a Value>,
    /// A family formal's own formals.
    pub nested: Vec<FormalView<'a>>,
}

impl<'a> FormalView<'a> {
    /// The formals of a `template_parameters` header, in order.
    pub fn decode_header(g: Grammar<'a>, header: &'a Value) -> Result<Vec<Self>, Malformed> {
        nodes(header)
            .filter(|c| g.is(c, "template_parameter") || g.is(c, "pack_parameter"))
            .map(|formal| Self::decode(g, formal))
            .collect()
    }

    fn decode(g: Grammar<'a>, node: &'a Value) -> Result<Self, Malformed> {
        let category = if g.is(node, "pack_parameter") {
            FormalCategory::Pack
        } else if let Some(tag) = g.first(node, "parameter_kind") {
            let text = name_text(tag)?;
            FormalCategory::Tagged(ParameterKind::parse(text).ok_or_else(|| Malformed::at(tag, format!("unknown parameter kind {text}")))?)
        } else if has_token(node, "module") {
            if g.first(node, "template_parameters").is_some() { FormalCategory::Family } else { FormalCategory::Module }
        } else {
            return Err(Malformed::at(node, "template formal without a category"));
        };
        let name = g.first(node, "name").ok_or_else(|| Malformed::at(node, "template formal without a name"))?;
        let nested = match (category, g.first(node, "template_parameters")) {
            (FormalCategory::Family, Some(header)) => Self::decode_header(g, header)?,
            _ => Vec::new(),
        };
        Ok(Self {
            node,
            name: name_text(name)?.to_owned(),
            public: descendant_tokens(node).next().is_some_and(|t| t.text == "public"),
            category,
            constraint: if has_token(node, ":") { after_token(node, ":") } else { None },
            default: if has_token(node, "=") { nodes(node).last() } else { None },
            nested,
        })
    }
}

/// An `import "path" as alias select {...}` declaration.
#[derive(Clone)]
pub(super) struct ImportView<'a> {
    pub node: &'a Value,
    /// The string literal as written, for messages.
    pub literal: &'a str,
    /// The decoded path.
    pub path: String,
    pub alias: String,
    pub selections: Vec<Selection<'a>>,
}

#[derive(Clone)]
pub(super) struct Selection<'a> {
    pub node: &'a Value,
    pub name: String,
    pub alias: String,
    /// `select {export X}`: re-exported by the importing file.
    pub export: bool,
}

impl<'a> ImportView<'a> {
    /// The `import_decl` children of `node`, in order.
    pub fn decode_all(g: Grammar<'a>, node: &'a Value) -> Result<Vec<Self>, Malformed> {
        g.named(node, "import_decl").map(|import| Self::decode(g, import)).collect()
    }

    fn decode(g: Grammar<'a>, node: &'a Value) -> Result<Self, Malformed> {
        let literal = g.token_named(node, "STRING").ok_or_else(|| Malformed::at(node, "import without a path"))?;
        let path: String = serde_json::from_str(&literal.text).map_err(|_| Malformed::at(node, "undecodable import path"))?;
        let alias = g.first(node, "name").ok_or_else(|| Malformed::at(node, "import without a name"))?;
        let mut selections = Vec::new();
        for selection in g.named(node, "selection") {
            let names = g.named(selection, "name").map(name_text).collect::<Result<Vec<_>, _>>()?;
            let (Some(first), Some(last)) = (names.first(), names.last()) else {
                return Err(Malformed::at(selection, "selection without a name"));
            };
            selections.push(Selection {
                node: selection,
                name: (*first).to_owned(),
                alias: (*last).to_owned(),
                export: descendant_tokens(selection).any(|t| t.text == "export"),
            });
        }
        Ok(Self { node, literal: &literal.text, path, alias: name_text(alias)?.to_owned(), selections })
    }
}

/// One export of a file, in source order.
#[derive(Clone)]
pub(super) enum ExportView<'a> {
    /// `export module M ...`: the file-scope declaration of that name, if its name is static.
    Declared { node: &'a Value, name: Option<String> },
    /// `export a.b as c`, or `export builtin x`.
    Item { node: &'a Value, path: Vec<String>, builtin: bool, alias: Option<String> },
}

impl<'a> ExportView<'a> {
    /// The exports among the children of a file root.
    pub fn decode_all(g: Grammar<'a>, root: &'a Value) -> Result<Vec<Self>, Malformed> {
        let mut exports = Vec::new();
        for node in nodes(root) {
            match g.rule(node) {
                "exported_decl" => {
                    let declaration = nodes(node)
                        .find(|n| definition(g.rule(n)).is_some())
                        .ok_or_else(|| Malformed::at(node, "export without a declaration"))?;
                    exports.push(Self::Declared { node, name: declared_name(g, declaration)? });
                }
                "export_decl" => {
                    for item in g.named(node, "export_item") {
                        let path_node = g.first(item, "export_path").ok_or_else(|| Malformed::at(item, "export without a path"))?;
                        let path: Vec<String> =
                            descendant_tokens(path_node).filter(|t| t.text != ".").map(|t| t.text.clone()).collect();
                        if path.is_empty() {
                            return Err(Malformed::at(item, "empty export path"));
                        }
                        let alias = g.first(item, "name").map(name_text).transpose()?.map(str::to_owned);
                        let builtin = descendant_tokens(item).any(|t| t.text == "builtin");
                        exports.push(Self::Item { node: item, path, builtin, alias });
                    }
                }
                _ => {}
            }
        }
        Ok(exports)
    }
}

/// One step after the root of a reference.
enum ReferenceStep {
    /// `. name`
    Member(String),
    /// An application, call, `without` or index: not part of a static name.
    Other,
}

fn reference_step<'a>(g: Grammar<'a>, part: &'a Value) -> Result<ReferenceStep, ShapeError<'a>> {
    let parts: Vec<&Value> = nodes(part).collect();
    let first_token = children(part).iter().find_map(|c| match c {
        Value::Token(t) => Some(t.text.as_str()),
        Value::Tree(_) => None,
    });
    if parts.iter().any(|p| g.is(p, "bracket_arguments")) {
        return Ok(ReferenceStep::Other);
    }
    if first_token == Some(".") && parts.len() == 1 && g.is(parts[0], "name") {
        return Ok(ReferenceStep::Member(first_text(parts[0]).unwrap_or_default().to_owned()));
    }
    if matches!(first_token, Some("(") | Some("without")) || (first_token == Some("[") && parts.len() == 1) {
        return Ok(ReferenceStep::Other);
    }
    Err(ShapeError { message: "unknown reference suffix", at: part })
}

/// Unwrap single-operand boolean and argument wrappers around a reference.
fn scalar<'a>(g: Grammar<'a>, mut value: &'a Value) -> &'a Value {
    loop {
        let rule = g.rule(value);
        let mut parts = nodes(value);
        if matches!(rule, "boolean_sequence" | "argument_boolean")
            && let (Some(only), None) = (parts.next(), parts.next())
        {
            value = only;
            continue;
        }
        if rule == "argument"
            && let Some(last) = parts.last()
        {
            value = last;
            continue;
        }
        return value;
    }
}

/// The reference's `static_names`: a plain dotted path, `Ok(None)` for other reference
/// shapes, and `Err` where the reference raises `CSTError`.
pub(super) fn static_names<'a>(g: Grammar<'a>, value: &'a Value) -> Result<Option<Vec<String>>, ShapeError<'a>> {
    if g.is(value, "callable_path") {
        let parts = children(value);
        let first_is_name = matches!(parts.first(), Some(first @ Value::Token(_)) if g.rule(first) == "NAME");
        if !first_is_name || parts.len() % 2 != 1 {
            return Ok(None);
        }
        let mut result = vec![first_text(&parts[0]).unwrap_or_default().to_owned()];
        for pair in parts[1..].chunks(2) {
            let dot = matches!(&pair[0], Value::Token(t) if t.text == ".");
            if !dot || !g.is(&pair[1], "name") {
                return Ok(None);
            }
            result.push(first_text(&pair[1]).unwrap_or_default().to_owned());
        }
        return Ok(Some(result));
    }
    let value = scalar(g, value);
    if g.is(value, "name") || g.is(value, "identifier") {
        return Ok(Some(vec![first_text(value).unwrap_or_default().to_owned()]));
    }
    if !g.is(value, "path") && !g.is(value, "postfix") {
        return Ok(None);
    }
    let mut parts = nodes(value);
    let Some(root) = parts.next() else {
        return Err(ShapeError { message: "missing reference receiver", at: value });
    };
    let mut names = Vec::new();
    let mut plain = g.is(root, "name");
    if plain {
        names.push(first_text(root).unwrap_or_default().to_owned());
    }
    for part in parts {
        match g.rule(part) {
            "pack_index" => plain = false,
            "postfix_part" => match reference_step(g, part)? {
                ReferenceStep::Member(name) => names.push(name),
                ReferenceStep::Other => plain = false,
            },
            _ => return Err(ShapeError { message: "unexpected reference syntax child", at: part }),
        }
    }
    Ok(plain.then_some(names))
}
