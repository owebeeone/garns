"""Add source-backed value shapes and migration-only physical indexes to the static ledger."""
from __future__ import annotations

import ast
import hashlib
import json
import re
from pathlib import Path

from build_inventory import SOURCE, HERE, expression

DATA = json.loads((HERE / 'inventory.json').read_text())
MODELS = {model['id']: model for model in DATA['models']}


def field(name, normalized, location, *, optional=False, nullable=False):
    return {'name': name, 'type': normalized, 'optional': optional, 'nullable': nullable,
            'primary_key': False, 'generation': {}, 'default': None, 'options': {},
            'inherited': False, 'implicit': False, 'persisted': False, 'evidence': [location]}


def value_model(name, path, line, kind, fields, constraints=None):
    identity = 'osf.io:' + path + ':' + name
    model = {'id': identity, 'name': name, 'repository': 'osf.io', 'path': path, 'line': line,
             'kind': kind, 'storage': {'family': 'value', 'proxy': False, 'typed_shared_storage': False,
                                      'swapped': False, 'owner': identity,
                                      'authority': 'Public validator, enum or document constructor'},
             'abstract': False, 'bases': [], 'fields': fields, 'constraints': constraints or [],
             '_key': 'source-value:' + identity}
    for item in fields:
        item['origin'] = identity
    DATA['models'].append(model)
    MODELS[identity] = model
    return model


for enum in DATA['enums']:
    fields = [field(member['name'], {'family': 'enum-member', 'value': member['value']}, member['evidence'])
              for member in enum['members']]
    model = value_model(enum['name'] + 'Domain', enum['path'], enum['line'], 'enumeration', fields)
    model['enum_source'] = enum['id']
    model['constraints'].append({'id': 'enum-wire-values', 'kind': 'enum-wire-values',
                                'fields': [item['name'] for item in fields],
                                'semantics': {'values': {item['name']: item['type']['value'] for item in fields}},
                                'evidence': [{'repository': enum['repository'], 'path': enum['path'], 'line': enum['line']}]})


VALIDATOR_PATH = 'osf/models/validators.py'
validator_tree = ast.parse((SOURCE / VALIDATOR_PATH).read_text())
validator_class = next(node for node in validator_tree.body if isinstance(node, ast.ClassDef) and node.name == 'RegistrationResponsesValidator')
class_constants = {node.targets[0].id: node.value for node in validator_class.body if isinstance(node, ast.Assign) and isinstance(node.targets[0], ast.Name)}


def schema_dict(node):
    if isinstance(node, ast.Name) and node.id in class_constants:
        return schema_dict(class_constants[node.id])
    if isinstance(node, ast.Dict):
        return {key.value: value for key, value in zip(node.keys, node.values) if isinstance(key, ast.Constant)}
    return {}


def schema_value(node, fallback=None):
    try:
        return ast.literal_eval(node)
    except (TypeError, ValueError):
        return fallback


def add_schema(name, node):
    schema = schema_dict(node)
    location = {'repository': 'osf.io', 'path': VALIDATOR_PATH, 'line': node.lineno}
    props = schema_dict(schema.get('properties'))
    required = schema_value(schema.get('required'), [])
    fields = []
    constraints = []
    for prop, definition in props.items():
        nested = schema_dict(definition)
        family = schema_value(nested.get('type'))
        normalized = {'family': {'string': 'text', 'integer': 'integer', 'number': 'exact-number',
                                 'boolean': 'boolean'}.get(family, 'json-document'),
                      'json_schema': expression(definition)}
        if family == 'object':
            child = add_schema(name + '_' + prop, definition)
            normalized = {'family': 'value-reference', 'target': child['id']}
        item = field(prop, normalized, {'repository': 'osf.io', 'path': VALIDATOR_PATH,
                                       'line': definition.lineno}, optional=prop not in required)
        fields.append(item)
        for key in ('minLength', 'maxLength', 'format', 'regex', 'pattern', 'enum'):
            if key in nested:
                constraints.append({'id': prop + ':' + key, 'kind': 'json-schema-' + key,
                                    'fields': [prop], 'semantics': expression(nested[key]),
                                    'evidence': item['evidence'],
                                    'enforcement_locus': 'Draft7 validation when RegistrationResponsesValidator.validate is invoked; format has no explicit checker and regex is not the standard pattern keyword.'})
    for key in ('required', 'additionalProperties', 'minProperties', 'maxProperties'):
        if key in schema:
            constraints.append({'id': 'object:' + key, 'kind': 'json-schema-' + key,
                                'fields': list(props), 'semantics': expression(schema[key]),
                                'evidence': [location],
                                'enforcement_locus': 'Application validator, not a database field check.'})
    return value_model(name, VALIDATOR_PATH, node.lineno, 'validated-document-shape', fields, constraints)


file_reference = add_schema('RegistrationFileReference', class_constants['FILE_REFERENCE'])
location = {'repository': 'osf.io', 'path': VALIDATOR_PATH, 'line': 251}
folder_location = value_model('DefaultFolderStorageLocation', VALIDATOR_PATH, 251,
    'validated-document-shape', [field(name, {'family': 'json-document'}, location)
                                 for name in ('service', 'folder', 'object')],
    [{'id': 'configured-resource-key', 'kind': 'configured-key', 'fields': ['service', 'folder', 'object'],
      'semantics': {'default_resource_key': 'folder', 'configuration': 'addons.osfstorage.settings.WATERBUTLER_RESOURCE',
                    'extra_keys': 'allowed', 'values': 'presence checked; no scalar restriction in validate_location'},
      'evidence': [location, {'repository': 'osf.io', 'path': 'addons/osfstorage/settings/defaults.py', 'line': 23}]}])
metadata_location = {'repository': 'osf.io', 'path': 'osf/models/files.py', 'line': 863}
metadata = value_model('ObservedFileMetadata', 'osf/models/files.py', 863, 'known-document-facet',
    [field(name, {'family': family}, metadata_location, optional=True)
     for name, family in [('size', 'integer'), ('contentType', 'text'), ('modified', 'text'),
                          ('sha1', 'text'), ('sha256', 'text'), ('md5', 'text'), ('archive', 'json-document'),
                          ('vault', 'json-document')]])
metadata['storage']['extra_keys'] = 'Source update_metadata explicitly permits undefined structure; these are observed facets, not a closed schema.'

# Retain every fixed-key object, including nested contributor/hash structures in derived search data.
for constructor in DATA['derived_search_documents']:
    for obj in constructor['object_shapes']:
        fields = []
        for source_field in obj['fields']:
            value = source_field['value_expression']
            normalized = {'family': 'json-document', 'computed_expression': value}
            if value.get('kind') == 'literal':
                raw = value.get('value')
                normalized['family'] = ('boolean' if isinstance(raw, bool) else 'integer' if isinstance(raw, int) else
                                        'text' if isinstance(raw, str) else 'json-document')
            elif value.get('kind') == 'symbol' and '.' in value['name']:
                attr = value['name'].split('.')[-1]
                families = {candidate['type']['family'] for model in MODELS.values() for candidate in model['fields']
                            if candidate['name'] == attr and candidate.get('persisted') and candidate['type']['family'] != 'relationship'}
                if len(families) == 1:
                    normalized['family'] = families.pop()
            fields.append(field(source_field['name'], normalized, source_field['evidence'], optional=True))
        if fields:
            name = ''.join(part.title() for part in constructor['function'].split('_')) + 'Object' + str(obj['line'])
            model = value_model(name, constructor['path'], obj['line'], 'derived-document-shape', fields)
            model['storage']['constructor'] = constructor['id']
            model['storage']['dynamic_keys'] = constructor['dynamic_keys']

# Facts from the currently shipped migration-only indexes, without copying SQL statements.
sql_path = 'osf/migrations/0003_aggregated_runsql_calls.py'
sql_tree = ast.parse((SOURCE / sql_path).read_text())
current_by_table = {}
for model in DATA['models']:
    if model['repository'] != 'osf.io' or model['storage']['family'] != 'relational':
        continue
    table = 'osf_' + model['name'].lower()
    current_by_table[table] = model
for node in ast.walk(sql_tree):
    if not isinstance(node, ast.Constant) or not isinstance(node.value, str) or 'CREATE INDEX' not in node.value:
        continue
    for statement in node.value.split(';'):
        match = re.search(r'CREATE\s+(UNIQUE\s+)?INDEX\s+(\w+)\s+ON\s+(?:public\.)?(\w+)\s+USING\s+(\w+)\s+(.+)', statement, re.S)
        if not match:
            continue
        unique, name, table, method, rest = match.groups()
        owner = current_by_table.get(table)
        if not owner:
            continue
        columns_text, _, condition = rest.partition(' WHERE ')
        known_columns = {candidate.get('database_column', candidate['name']): candidate['name']
                         for candidate in owner['fields']}
        mentioned = [logical for physical, logical in known_columns.items()
                     if re.search(r'\b' + re.escape(physical) + r'\b', columns_text)]
        owner['constraints'].append({'id': 'migration-index:' + name, 'kind': 'index',
            'fields': mentioned,
            'semantics': {'name': name, 'unique': bool(unique), 'method': method,
                          'expression_columns': '->' in columns_text or 'lower(' in columns_text,
                          'json_keys': re.findall(r"->\s*'([^']+)'", columns_text),
                          'conditional': bool(condition),
                          'predicate_terms': [{'column': col, 'operator': op, 'value': val}
                                              for col, op, val in re.findall(r"(\w+)\)?(?:::\w+)?\s*(=|<>)\s*'?([\w.]+)'?", condition)],
                          'statement_sha256': hashlib.sha256(statement.strip().encode()).hexdigest()},
            'evidence': [{'repository': 'osf.io', 'path': sql_path, 'line': node.lineno}]})

DATA['known_document_bindings'] = [
    {'model': 'osf.io:osf/models/files.py:FileVersion', 'field': 'location',
     'shape': folder_location['id'], 'scope': 'Default configured required keys; arbitrary extra keys and provider variants remain allowed.'},
    {'model': 'osf.io:osf/models/files.py:FileVersion', 'field': 'metadata',
     'shape': metadata['id'], 'scope': 'Observed optional facets of explicitly open metadata.'},
    {'model': 'osf.io:osf/models/registrations.py:Registration', 'field': 'registration_responses',
     'shape': file_reference['id'], 'scope': 'File-reference answer branch; whole response map is schema-block dependent.'},
]
DATA['findings'] = [{'classification': 'confirmed validation limitation',
    'observation': 'FILE_REFERENCE uses a regex property and IRI format annotations while Draft7 validation is invoked without an explicit FormatChecker.',
    'evidence': [{'repository': 'osf.io', 'path': VALIDATOR_PATH, 'line': 287},
                 {'repository': 'osf.io', 'path': VALIDATOR_PATH, 'line': 321}],
    'impact': 'The declared regex is not the JSON Schema pattern keyword; format enforcement is not established by this invocation.',
    'suggested_improvement': 'Separately review validator keyword/format-checker behavior before promising URL validation.',
    'blocks_schema_inventory': False}]
# Framework-effective persisted value domains, distinguished from full-clean validators.
for model in DATA['models']:
    if model['storage']['family'] != 'relational':
        continue
    for item in model['fields']:
        constructor = item['type'].get('constructor', '')
        options = item.setdefault('options', {})
        element = item['type'].get('element', {})
        if item['type'].get('constructor') == 'ArrayField':
            element['storage_nullable'] = True
            element['validation_nullable'] = element.get('options', {}).get('null', {}).get('value', False)
            element['nullability_locus'] = {
                'storage': 'PostgreSQL array values permit SQL NULL elements independently of child Field.null.',
                'validation': 'ArrayField.clean delegates child null validation; this does not add an element NOT NULL database constraint.',
                'evidence': [
                    {'repository': 'django', 'path': 'tests/postgres_tests/test_array.py', 'line': 238},
                    {'repository': 'django', 'path': 'tests/postgres_tests/test_array.py', 'line': 967}]}
            item['evidence'].extend(element['nullability_locus']['evidence'])
        element_constructor = element.get('constructor')
        element_maximum = {'URLField': 200, 'EmailField': 254}.get(element_constructor)
        if element_maximum is not None and 'max_length' not in element.get('options', {}):
            element.setdefault('options', {})['max_length'] = {'kind': 'literal', 'value': element_maximum}
            framework_evidence = {'repository': 'django', 'path': 'django/db/models/fields/__init__.py',
                                  'line': 2567 if element_constructor == 'URLField' else 1849}
            element['framework_effective_options'] = {'max_length': element_maximum,
                                                      'evidence': framework_evidence}
            model['constraints'].append({'id': item['name'] + ':element-framework-max-length',
                'kind': 'element-storage-length', 'fields': [item['name']],
                'semantics': {'element_max_length': element_maximum,
                              'constructor': element_constructor,
                              'validators': 'URL/email syntax remains Django validation, not a database rule.'},
                'enforcement_locus': 'PostgreSQL varchar bound of the ArrayField element storage type.',
                'evidence': item['evidence'] + [framework_evidence]})
        if item['type'].get('constructor') == 'ArrayField':
            logical = {'text': 'Text', 'integer': 'Integer', 'boolean': 'Boolean',
                       'exact-number': 'ExactNumber'}.get(element['family'], element['family'])
            item['array_element_domain'] = {'storage_nullable': True, 'logical_type': logical,
                'validation_nullable': element['validation_nullable'],
                'validation_locus': 'Django ArrayField.clean/base-field validation, not PostgreSQL element admission.'}
            maximum = element.get('options', {}).get('max_length', {})
            if (element.get('constructor') not in {'TextField', 'EncryptedTextField'} and
                    maximum.get('kind') == 'literal'):
                item['array_element_domain']['max_length'] = maximum['value']
        default_length = {'URLField': 200, 'EmailField': 254, 'LowercaseEmailField': 254,
                          'SlugField': 50, 'FileField': 100, 'ImageField': 100}.get(constructor)
        if default_length is not None and 'max_length' not in options:
            options['max_length'] = {'kind': 'literal', 'value': default_length}
            model['constraints'].append({'id': item['name'] + ':framework-max-length', 'kind': 'length',
                'fields': [item['name']], 'semantics': options['max_length'], 'enforcement_locus': 'PostgreSQL varchar length from Django field constructor default.',
                'evidence': item['evidence'] + [{'repository': 'django', 'path': 'django/db/models/fields/files.py' if constructor in {'FileField', 'ImageField'} else 'django/db/models/fields/__init__.py', 'line': 1}]})
        if item['type']['family'] == 'integer' and item.get('persisted'):
            bits = 16 if 'Small' in constructor else 64 if 'Big' in constructor else 32
            model['constraints'].append({'id': item['name'] + ':backend-integer-range', 'kind': 'integer-range',
                'fields': [item['name']], 'semantics': {'minimum': 0 if constructor.startswith('Positive') else -(2 ** (bits - 1)), 'maximum': 2 ** (bits - 1) - 1},
                'enforcement_locus': 'PostgreSQL integer width and nonnegative field check.',
                'evidence': item['evidence'] + [{'repository': 'django', 'path': 'django/db/backends/postgresql/base.py', 'line': 94}]})
        for constraint in model['constraints']:
            if constraint['kind'] == 'length' and constraint['fields'] == [item['name']]:
                constraint['enforcement_locus'] = ('Django full_clean/form validation, not a PostgreSQL text length limit.' if constructor in {'TextField', 'EncryptedTextField'} else 'PostgreSQL varchar storage bound.')

# Public profile request schemas are validation branches, not closed DB JSON domains.
def from_json_schema(name, schema, path, pointer=''):
    location = {'repository': 'osf.io', 'path': path, 'line': 1, 'pointer': pointer or '/'}
    required = schema.get('required', [])
    items = []
    constraints = []
    for prop, declaration in schema.get('properties', {}).items():
        kind = declaration.get('type')
        normalized = {'family': {'string': 'text', 'integer': 'integer', 'number': 'exact-number', 'boolean': 'boolean'}.get(kind, 'json-document')}
        if kind == 'object':
            child = from_json_schema(name + '_' + prop, declaration, path, pointer + '/properties/' + prop)
            normalized = {'family': 'value-reference', 'target': child['id']}
        elif kind == 'array':
            element = declaration.get('items', {})
            if element.get('type') == 'object':
                child = from_json_schema(name + '_' + prop + 'Item', element, path, pointer + '/properties/' + prop + '/items')
                element_type = {'family': 'value-reference', 'target': child['id']}
            else:
                element_type = {'family': {'string': 'text', 'integer': 'integer', 'boolean': 'boolean'}.get(element.get('type'), 'json-document')}
            normalized = {'family': 'array', 'element': element_type}
        item_location = {**location, 'pointer': pointer + '/properties/' + prop}
        items.append(field(prop, normalized, item_location, optional=prop not in required))
        for key in ('minimum', 'maximum', 'minLength', 'maxLength', 'minItems', 'maxItems', 'format', 'enum', 'pattern'):
            if key in declaration:
                constraints.append({'id': prop + ':' + key, 'kind': 'json-schema-' + key, 'fields': [prop],
                    'semantics': {'kind': 'literal', 'value': declaration[key]}, 'evidence': [item_location],
                    'enforcement_locus': 'Explicit application JSON Schema validation, not an unconditional database check.'})
    for key in ('required', 'additionalProperties', 'dependencies', 'minProperties', 'maxProperties'):
        if key in schema:
            constraints.append({'id': 'object:' + key, 'kind': 'json-schema-' + key, 'fields': list(schema.get('properties', {})),
                'semantics': {'kind': 'literal', 'value': schema[key]}, 'evidence': [location],
                'enforcement_locus': 'Explicit application JSON Schema validation; dependencies preserve effective decoded JSON semantics.'})
    return value_model(name, path, 1, 'validated-document-shape', items, constraints)

profile_bindings = []
for schema_name, field_name in [('employment', 'jobs'), ('education', 'schools'), ('social', 'social')]:
    path = 'api/base/schemas/' + schema_name + '-schema.json'
    document = json.loads((SOURCE / path).read_text())
    shape = from_json_schema('Profile' + schema_name.title(), document.get('items', document), path, '/items' if 'items' in document else '')
    profile_bindings.append({'model': 'osf.io:osf/models/user.py:OSFUser', 'field': field_name,
        'shape': shape['id'], 'container': 'list' if document['type'] == 'array' else 'object',
        'scope': 'User serializer validation branch; raw persisted JSON can contain historical/unvalidated values.'})
metadata_tree = ast.parse((SOURCE / 'osf/models/metadata.py').read_text())
funding_node = next(node.value for node in ast.walk(metadata_tree) if isinstance(node, ast.Assign)
                    and any(isinstance(target, ast.Name) and target.id == 'FUNDER_INFO_JSONSCHEMA' for target in node.targets))
funding_schema = ast.literal_eval(funding_node)
funding = from_json_schema('FundingSource', funding_schema['items'], 'osf/models/metadata.py', '/FUNDER_INFO_JSONSCHEMA/items')
profile_bindings.append({'model': 'osf.io:osf/models/metadata.py:GuidMetadataRecord', 'field': 'funding_info', 'shape': funding['id'],
    'container': 'list', 'scope': 'JsonschemaValidator invoked by Django model validation, not a database JSON shape constraint.'})
DATA['known_document_bindings'].extend(profile_bindings)
DATA['findings'].append({'classification': 'confirmed source schema ambiguity',
    'observation': 'The education and employment schema dependency objects declare endYear twice; normal JSON decoding retains the last dependency only.',
    'evidence': [{'repository': 'osf.io', 'path': 'api/base/schemas/education-schema.json', 'line': 49}, {'repository': 'osf.io', 'path': 'api/base/schemas/employment-schema.json', 'line': 49}],
    'impact': 'Effective endYear dependency is startYear; the earlier ongoing dependency is shadowed. Inventory records the effective decoded constraint.',
    'suggested_improvement': 'Separately review duplicate dependency keys and intended validation behavior.', 'blocks_schema_inventory': False})

# Known producer objects within open user JSON fields; no live account data is read.
user_path = 'osf/models/user.py'
def user_object(name, line, declarations):
    location = {'repository': 'osf.io', 'path': user_path, 'line': line}
    return value_model(name, user_path, line, 'known-document-facet',
        [field(key, {'family': family}, location, optional=optional, nullable=nullable)
         for key, family, optional, nullable in declarations])
unclaimed = user_object('UnclaimedContributorRecord', 1802, [
    ('name', 'text', False, False), ('referrer_id', 'text', False, False), ('token', 'text', False, False),
    ('expires', 'timestamp', False, False), ('email', 'text', False, True),
    ('claimer_email', 'text', True, True), ('last_sent', 'timestamp', True, True)])
verification = user_object('EmailVerificationRecord', 1340, [
    ('email', 'text', False, False), ('confirmed', 'boolean', False, False),
    ('expiration', 'timestamp', False, False), ('external_identity', 'json-document', False, True)])
token = user_object('VerificationToken', 254, [('token', 'text', False, False), ('expires', 'timestamp', False, False)])
identity_token = user_object('ExternalIdentityToken', 287, [('access_token', 'text', False, False), ('refresh_token', 'text', True, True)])
for field_name, shape, container in [('unclaimed_records', unclaimed, 'object<Text, shape>'),
                                    ('email_verifications', verification, 'object<Text, shape>'),
                                    ('verification_key_v2', token, 'optional<shape>'),
                                    ('external_identity_tokens', identity_token, 'object<Text, object<Text, shape>>')]:
    DATA['known_document_bindings'].append({'model': 'osf.io:osf/models/user.py:OSFUser', 'field': field_name,
        'shape': shape['id'], 'container': container,
        'scope': 'Source-produced open JSON facet; dynamic provider extensions and historical values remain raw and explicit.'})
# Resolve known fixed/search constructor shapes through source expressions rather than opaque JSON.
search_models = [model for model in DATA['models'] if model['kind'] == 'derived-document-shape']
for model in search_models:
    for item in model['fields']:
        key = item['name']
        expr = item['type'].get('computed_expression', {})
        line = item['evidence'][0]['line']
        nested = next((candidate for candidate in search_models if candidate['line'] == expr.get('line') and candidate['id'] != model['id']), None)
        family = None
        if key in {'id', 'title', 'normalized_title', 'description', 'category', 'fullname', 'job', 'job_title', 'school', 'degree', 'language', 'resource_type_general'}:
            family = 'text'
        if key in {'url', 'parent_id', 'deep_url', 'guid_url', 'node_url', 'node_title', 'provider'}:
            family = 'text'
            item['nullable'] = True
        if key in {'public', 'published', 'is_registration', 'is_pending_registration', 'is_retracted', 'is_pending_retraction', 'is_pending_embargo'}:
            family = 'boolean'
        if key in {'date_created', 'registered_date', 'created', 'modified'}:
            family = 'timestamp'
            item['nullable'] = key == 'registered_date'
        if key == 'boost':
            family = 'integer'
        if family:
            item['type'] = {'family': family, 'computed_expression': expr}
        elif key in {'tags', 'affiliated_institutions', 'subjects', 'all_jobs', 'all_schools',
                      'funder_name', 'funder_identifier', 'funder_identifier_type', 'award_title', 'award_number', 'award_uri'}:
            item['type'] = {'family': 'array', 'element': {'family': 'text'}, 'computed_expression': expr}
        elif key in {'wikis', 'names', 'normalized_names'}:
            item['type'] = {'family': 'map', 'element': {'family': 'text'}, 'computed_expression': expr}
        elif key == 'embargo_end_date':
            item['type'] = {'family': 'union', 'members': [{'family': 'text'}, {'family': 'boolean'}], 'computed_expression': expr}
        elif key in {'contributors', 'members', 'managers'}:
            candidates = [candidate for candidate in search_models if model['line'] < candidate['line'] < model['line'] + 30 and {'fullname', 'url'} <= {part['name'] for part in candidate['fields']}]
            if candidates:
                index = 1 if key == 'managers' and len(candidates) > 1 else 0
                item['type'] = {'family': 'array', 'element': {'family': 'value-reference', 'target': candidates[index]['id']}, 'computed_expression': expr}

# Uniqueness admission is distinct from the index's unsupported physical realization.
for model in DATA['models']:
    for constraint in list(model['constraints']):
        if constraint['kind'] == 'index' and constraint.get('semantics', {}).get('unique'):
            model['constraints'].append({**constraint, 'id': constraint['id'].replace('migration-index:', 'migration-unique:'),
                'kind': 'unique', 'semantics': {**constraint['semantics'], 'condition': constraint['semantics']['predicate_terms']},
                'enforcement_locus': 'Database unique partial index; admission rule separated from physical index.'})
license_path = 'osf/models/licenses.py'
license_location = {'repository': 'osf.io', 'path': license_path, 'line': 16}
license_shape = value_model('SearchLicenseProjection', license_path, 16, 'derived-document-shape',
    [field(key, {'family': 'text'}, license_location, optional=True, nullable=key == 'year') for key in ('id', 'name', 'text', 'year')] +
    [field('copyright_holders', {'family': 'array', 'element': {'family': 'union', 'members': [{'family': 'text'}, {'family': 'null'}]}}, license_location, optional=True)])
for model in DATA['models']:
    if model['kind'] != 'derived-document-shape' or model['path'] != 'website/search/elastic_search.py':
        continue
    for item in model['fields']:
        if item['name'] == 'license':
            item['type'] = {'family': 'value-reference', 'target': license_shape['id']}
            item['nullable'] = False
        elif item['name'] == 'extra_search_terms':
            item['type'] = {'family': 'text', 'producer': 'website.search.util.clean_splitters'}
        elif model['name'].startswith('SerializeGuidMetadata') and item['name'] in {'title', 'description', 'language', 'resource_type_general'}:
            item['nullable'] = True
# Source-declared profiles and histories are intentionally not merged into one fabricated SQL state.
DATA['discovery']['reviewed_profile'] = {
    'application_roots': ['osf', 'addons', 'api', 'website', 'framework'],
    'configured_addons': 'api/base/settings/defaults.py:80-122 (19 shipped apps including addon base)',
    'unconfigured_shipped_models': 'Included as source definitions; no provider installation asserted.',
    'migration_boundary': 'All shipped Migration classes and normalized operations catalogued; historical dropped classes are ledger events, not current resources.',
    'source_dependency_boundary': '.source-dependencies excluded from application traversal and inventoried through explicit framework roots.',
    'review': ['TypedModel effective proxies and root field union', 'BannerImage outside model directories',
               'implicit M2M owner tables', 'Django inherited auth/contenttypes fields',
               'JSON subclass codecs before name heuristics', 'nullable Field options before Python annotations',
               'migration-only indexes and unique admission', 'public profile and funding schema branches']}

name_location = {'repository': 'osf.io', 'path': 'website/search/elastic_search.py', 'line': 629}
search_names = value_model('SearchUserNames', 'website/search/elastic_search.py', 629, 'derived-document-shape',
    [field(key, {'family': 'text'}, name_location) for key in ('fullname', 'given_name', 'family_name', 'middle_names', 'suffix')])
normalized_names = value_model('NormalizedSearchUserNames', 'website/search/elastic_search.py', 637, 'derived-document-shape',
    [field(key, {'family': 'text'}, name_location, optional=True) for key in ('fullname', 'given_name', 'family_name', 'middle_names', 'suffix')])
for model in DATA['models']:
    if model['kind'] != 'derived-document-shape':
        continue
    for item in model['fields']:
        if model['name'] == 'SerializeCollectionSubmissionObject550' and item['name'] in {'abstract', 'status'}:
            item['type'] = {'family': 'text'}
        elif model['name'] == 'SerializeCollectionSubmissionObject550' and item['name'] == 'contributors':
            shape = next(candidate for candidate in DATA['models'] if candidate['name'] == 'SerializeCollectionSubmissionContributorObject534')
            item['type'] = {'family': 'array', 'element': {'family': 'value-reference', 'target': shape['id']}}
        elif model['name'] == 'UpdateUserObject641' and item['name'] == 'normalized_user':
            item['type'] = {'family': 'text'}
        elif model['name'] == 'UpdateUserObject641' and item['name'] in {'names', 'normalized_names'}:
            shape = search_names if item['name'] == 'names' else normalized_names
            item['type'] = {'family': 'value-reference', 'target': shape['id']}
        elif model['name'] == 'UpdateUserObject641' and item['name'] == 'social':
            item['type'] = {'family': 'map', 'element': {'family': 'union', 'members': [{'family': 'text'}, {'family': 'array', 'element': {'family': 'text'}}]}}
        elif model['name'] == 'UpdateInstitutionObject721' and item['name'] == 'logo_path':
            item['type'] = {'family': 'text'}
            item['nullable'] = True

for model in DATA['models']:
    for constraint in model['constraints']:
        if constraint['kind'] == 'unique' and constraint.get('semantics', {}).get('options', {}).get('condition'):
            constraint['semantics']['condition'] = constraint['semantics']['options']['condition']
    discriminator = model['storage'].get('discriminator')
    if discriminator:
        model['constraints'].append({'id': 'typed-discriminator-view', 'kind': 'typed-discriminator-view',
            'fields': ['type'], 'semantics': discriminator, 'evidence': [discriminator['evidence']],
            'enforcement_locus': 'Django TypedModel proxy selection and save; this is a subtype view, not a new table.'})

# Final evidence closure covers every referenced declaration and migration without copying code.
paths = {(item['repository'], item['path']) for item in DATA['migration_authority']}
for model in DATA['models']:
    paths.add((model['repository'], model['path']))
    for feature in [*model['fields'], *model['constraints']]:
        paths.update((entry['repository'], entry['path']) for entry in feature.get('evidence', []))
paths.update((item['repository'], item['path']) for item in DATA['contracts'])
from build_inventory import ROOTS
DATA['source_files'] = []
for repository, relative in sorted(paths):
    path = ROOTS[repository] / relative
    if path.is_file():
        DATA['source_files'].append({'repository': repository, 'path': relative,
            'sha256': hashlib.sha256(path.read_bytes()).hexdigest()})
DATA['discovery']['complete'] = True
DATA['discovery']['completion_basis'] = 'Reviewed static closure of shipped current declarations, inherited framework contributions, implicit associations, known document constructors/validators, and separate migration authority; no claim of backend execution equivalence.'

(HERE / 'inventory.json').write_text(json.dumps(DATA, indent=2) + '\n')
print('enriched models', len(DATA['models']), 'fields', sum(len(m['fields']) for m in DATA['models']),
      'constraints', sum(len(m['constraints']) for m in DATA['models']))
