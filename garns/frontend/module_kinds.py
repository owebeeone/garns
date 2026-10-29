"""Closed categories for the candidate module model; spellings enter at the CST boundary."""
from enum import Enum


class Visibility(Enum):
    PUBLIC = 'public'
    PROTECTED = 'protected'
    PRIVATE = 'private'


class StructureRole(Enum):
    INSTANTIATION = 'instantiation'
    DECLARATION = 'declaration'
    LEXICAL_SCOPE = 'lexical_scope'
    BOUND = 'bound'
    COMPONENT = 'component'


class DeclarationModifier(Enum):
    FINAL = 'final'
    REPLACEABLE = 'replaceable'
    OVERRIDE = 'override'
    EXTERN = 'extern'


class ModuleKind(Enum):
    MODULE = 'module'
    WORLD = 'world'
    BUILD = 'build'
    DEPLOYMENT = 'deployment'


class SymbolKind(Enum):
    PARAMETER = 'parameter'
    TEMPLATE = 'template'


class ParameterKind(Enum):
    TYPE = 'type'
    INTENT = 'intent'
    TARGET = 'target'
    POLICY = 'policy'
    MODULE = 'module'
    MODULE_FAMILY = 'module_family'
    COMPONENT = 'component'
    VALUE = 'value'
    RECORD = 'record'
    ROLE = 'role'
    PROJECTION = 'projection'
    ORDER = 'order'
    FIELDS = 'fields'
    ASSIGNMENTS = 'assignments'


class ProvenanceKind(Enum):
    DECLARATION = 'declaration'
    SPECIALIZATION = 'specialization'
    FORMAL = 'formal'
    CREATION = 'creation'
    BINDING = 'binding'
    REFERENCE = 'reference'


class MemberKind(Enum):
    CONCEPT = 'concept_decl'
    PRIMITIVE = 'primitive_decl'
    TYPE_ALIAS = 'alias_decl'
    NAME_ALIAS = 'name_alias_decl'
    ALIAS_TEMPLATE = 'alias_template_decl'
    INTENT = 'intent_decl'
    ENUM = 'enum_decl'
    VALUE = 'value_decl'
    FORMAT = 'format_decl'
    RECORD = 'record_decl'
    RESOURCE = 'resource_decl'
    SOURCE = 'source_decl'
    VIEW = 'view_decl'
    TRAIT = 'trait_decl'
    CONTEXT = 'context_decl'
    POLICY = 'policy_decl'
    PREDICATE = 'predicate_decl'
    CONTEXTUAL = 'contextual_decl'
    DERIVED = 'derived_decl'
    MEMBER = 'member_decl'
    SIGNATURE = 'signature_decl'
    RECIPE = 'recipe_decl'
    PROFILE = 'profile_decl'
    OPERATION = 'operation_decl'
    QUERY = 'query_decl'
    QUESTION = 'question_decl'
    WORKFLOW = 'workflow_decl'
    COORDINATION = 'coordination_decl'
    REPRESENTATIONS = 'representation_catalogue'
    FIELD = 'field_decl'
    RELATIONSHIP = 'relationship_decl'
    USE_FIELD = 'use_field'
    SIGNATURE_MEMBER = 'signature_member'
    HOST_REQUIREMENT = 'host_requirement'
    CONTEXT_USE = 'context_use'
    SHARED_INHERIT = 'shared_inherit'
    ADOPT = 'adopt_decl'
    MODULE_REQUIREMENT = 'module_requirement'
    IMPORT = 'import_decl'
    EXPORT = 'export_decl'
    CREATE = 'create_decl'
    PARAMETER = 'parameter'
    ENUM_VARIANT = 'enum_name'
    RULE = 'rule_decl'
    CHANGE_HANDLER = 'change_handler'
    PROFILE_MEMBER = 'profile_member'
    CONFORMANCE = 'conformance'
    IDENTITY = 'identity_clause'
    UNIQUE = 'unique_clause'
    WORLD_PROPERTY = 'world_property'
    BUILD_PROPERTY = 'build_property'
    DEPLOYMENT_PROPERTY = 'deployment_property'
    CATALOGUE = 'catalogue_decl'
    STORE = 'store_decl'
    PROJECTION = 'projection_decl'
    REPLICA = 'replica_decl'
