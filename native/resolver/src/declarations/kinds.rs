//! Closed vocabularies of the core: declaration kinds, visibility, modifiers and formal
//! categories. `as_str` gives the Python reference's spelling; it is used for messages
//! and by the parity adapter, never for decisions.

macro_rules! vocabulary {
    ($(#[$doc:meta])* $name:ident { $($variant:ident = $text:literal,)* }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum $name {
            $($variant,)*
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant,)*];

            pub fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $text,)*
                }
            }

            /// The value spelled `text`, if any.
            pub fn parse(text: &str) -> Option<Self> {
                match text {
                    $($text => Some(Self::$variant),)*
                    _ => None,
                }
            }
        }
    };
}

vocabulary! {
    /// What a symbol declares.
    Kind {
        Module = "module",
        Concept = "concept",
        Instance = "instance",
        NameAlias = "name_alias",
        World = "world",
        Build = "build",
        Deployment = "deployment",
        Renamer = "renamer",
        Primitive = "primitive",
        Type = "type",
        Intent = "intent",
        Enum = "enum",
        ValueType = "value_type",
        Format = "format",
        Record = "record",
        ProjectionRow = "projection_row",
        Trait = "trait",
        Context = "context",
        Target = "target",
        Policy = "policy",
        Predicate = "predicate",
        Source = "source",
        View = "view",
        Function = "function",
        Derived = "derived",
        Member = "member",
        Signature = "signature",
        Operation = "operation",
        Query = "query",
        Question = "question",
        Recipe = "recipe",
        Profile = "profile",
        Workflow = "workflow",
        Coordination = "coordination",
        RepresentationCatalogue = "representation_catalogue",
        Field = "field",
        Host = "host",
        DerivedOperation = "derived_operation",
        Method = "method",
        ContextAlias = "context_alias",
        Shared = "shared",
        Catalogue = "catalogue",
        Store = "store",
        Projection = "projection",
        Replica = "replica",
        Value = "value",
        Null = "null",
        Task = "task",
        Parameter = "parameter",
        Local = "local",
        Package = "package",
        EnumVariant = "enum_variant",
        BuiltinType = "builtin_type",
        ResourceKind = "resource_kind",
        ConstraintConstructor = "constraint_constructor",
        RoleConstraint = "role_constraint",
        BuiltinFunction = "builtin_function",
        Order = "order",
        Fields = "fields",
    }
}

vocabulary! {
    Visibility {
        Public = "public",
        Protected = "protected",
        Private = "private",
    }
}

vocabulary! {
    /// A declaration modifier: the four written in source, and the marks collection
    /// adds (`contextual` views, `associated` signature targets).
    Modifier {
        Final = "final",
        Replaceable = "replaceable",
        Override = "override",
        Extern = "extern",
        Contextual = "contextual",
        Associated = "associated",
    }
}

vocabulary! {
    /// The tag of a tagged template formal (`type T`, `value N`, ...).
    ParameterKind {
        Type = "type",
        Intent = "intent",
        Target = "target",
        Policy = "policy",
        Component = "component",
        Value = "value",
        Record = "record",
        Role = "role",
        Projection = "projection",
        Order = "order",
        Fields = "fields",
        Assignments = "assignments",
    }
}

impl Modifier {
    /// A modifier keyword as written in source (`declaration_modifier`).
    pub fn written(text: &str) -> Option<Self> {
        Self::parse(text).filter(|m| matches!(m, Self::Final | Self::Replaceable | Self::Override | Self::Extern))
    }
}

/// A set of modifiers.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Modifiers(u8);

impl Modifiers {
    pub const NONE: Self = Self(0);

    pub fn with(self, modifier: Modifier) -> Self {
        Self(self.0 | 1 << modifier as u8)
    }

    pub fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub fn contains(self, modifier: Modifier) -> bool {
        self.0 & 1 << modifier as u8 != 0
    }

    pub fn iter(self) -> impl Iterator<Item = Modifier> {
        Modifier::ALL.iter().copied().filter(move |&m| self.contains(m))
    }
}

/// The category of a template formal as written.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FormalCategory {
    /// `type T`, `value N`, ...
    Tagged(ParameterKind),
    /// `module M`.
    Module,
    /// `module F[...]`: a module family, with formals of its own.
    Family,
    /// `...Xs`.
    Pack,
}

impl FormalCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Tagged(kind) => kind.as_str(),
            Self::Module => "module",
            Self::Family => "family",
            Self::Pack => "pack",
        }
    }
}
