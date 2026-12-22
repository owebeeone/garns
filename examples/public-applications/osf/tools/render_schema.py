"""Render independently named GARNS structures from reviewed public-source facts."""
from __future__ import annotations

import ast
import collections
import hashlib
import json
import re
import textwrap
from pathlib import Path

from validation_rules import REVIEWED_FILES, expression as validation_expression, scalar

HERE = Path(__file__).resolve().parents[1]
DATA = json.loads((HERE / 'inventory.json').read_text())
MODELS = {model['id']: model for model in DATA['models']}
KEYS = {model['_key']: model for model in DATA['models']}
NAMES = collections.Counter(model['name'] for model in MODELS.values())
TARGETS = {}
GROUPS = collections.defaultdict(list)
MAPPINGS = []
HOST_DEFAULTS = collections.defaultdict(dict)
DEFAULT_DECISIONS = {}
HOST_VALIDATORS = collections.defaultdict(dict)
TYPE_GAPS = {}
HOST_RELATIONS = collections.defaultdict(dict)
QUERIES = collections.defaultdict(dict)
BOUND_TYPES = {}


def identifier(value):
    result = re.sub('[^A-Za-z0-9_]', '_', value)
    return result if result[0].isalpha() or result[0] == '_' else 'V_' + result


def group(model):
    if model['kind'] == 'enumeration':
        return 'Domains'
    if model['storage']['family'] == 'value':
        return 'Structures'
    if model['storage']['family'] == 'document':
        return 'Metrics'
    if (model['path'].startswith('addons/') and model['path'].split('/')[1] != 'base'
            and not model['storage']['typed_shared_storage'] and model['name'] != 'Region'):
        return 'Addon' + model['path'].split('/')[1].title()
    return 'Core'


for model in MODELS.values():
    domain = group(model)
    declaration = identifier(model['name'])
    if NAMES[model['name']] > 1:
        prefix = model['path'].split('/')[1] if model['path'].startswith('addons/') else model['repository']
        declaration = identifier(prefix.title() + model['name'])
    own_resource = (model['storage']['family'] in {'relational', 'document'} and
                    not model['abstract'] and not model['storage']['proxy'] and
                    not model['storage']['swapped'] and
                    not any(base['symbol'].split('.')[-1] == 'InnerDoc' for base in model['bases']))
    TARGETS[model['id']] = {'file': 'schema-' + domain.lower() + '.garns',
                            'module': 'Osf' + domain, 'declaration': declaration,
                            'resource': declaration + 'Rows' if own_resource else None,
                            'domain': domain}
    GROUPS[domain].append(model)


def target_type(model_id, current, record=False):
    model = MODELS[model_id]
    target = TARGETS[model_id]
    if not record and model['storage']['typed_shared_storage']:
        owner = model['storage']['owner']
        model = MODELS[owner]
        target = TARGETS[owner]
    name = target['declaration'] if record else target['resource']
    if not name:
        return None
    if target['domain'] == current:
        return name
    if target['domain'] == 'Core':
        return 'Core.' + name
    if current == 'Core':
        raise ValueError('Core unexpectedly depends on ' + str(target))
    raise ValueError('Unexpected cross-addon reference ' + str(target))


def annotation_type(node, model, domain):
    if isinstance(node, ast.Constant) and node.value is None:
        return 'null'
    if isinstance(node, ast.BinOp) and isinstance(node.op, ast.BitOr):
        left = annotation_type(node.left, model, domain)
        right = annotation_type(node.right, model, domain)
        if left == 'null':
            return 'optional<' + right + '>'
        if right == 'null':
            return 'optional<' + left + '>'
        return '(' + left + ' | ' + right + ')'
    if isinstance(node, ast.Subscript):
        base = ast.unparse(node.value).split('.')[-1]
        argument = annotation_type(node.slice, model, domain)
        if base in {'list', 'set'}:
            return base + '<' + argument + '>'
        if base in {'Optional', 'optional'}:
            return 'optional<' + argument + '>'
    name = ast.unparse(node)
    builtin = {'str': 'Text', 'int': 'Integer', 'bool': 'Boolean', 'float': 'Float64',
               'datetime.datetime': 'T.Timestamp', 'datetime': 'T.Timestamp',
               'dict': 'object<Text, T.JsonValue>', 'None': 'null'}
    if name in builtin:
        return builtin[name]
    candidates = [candidate for candidate in MODELS.values() if candidate['name'] == name and
                  candidate['path'] == model['path']]
    if len(candidates) == 1:
        return target_type(candidates[0]['id'], domain, record=True)
    TYPE_GAPS[(model['id'], name)] = 'Unresolved document annotation ' + name
    return 'T.HostValue'


def unbounded_type(field, model, domain):
    normalized = field['type']
    family = normalized['family']
    constructor = normalized.get('constructor')
    if constructor == 'EncryptedTextField':
        return 'T.EncryptedText'
    if constructor == 'EncryptedJSONField':
        return 'T.EncryptedDocument'
    if constructor in {'LowercaseCharField', 'LowercaseEmailField'}:
        return 'T.LowercaseEmailText' if constructor == 'LowercaseEmailField' else 'T.LowercaseText'
    if constructor == 'YearmonthField':
        return 'T.YearMonth'
    if 'annotation' in normalized and model['storage']['family'] == 'document':
        return annotation_type(ast.parse(normalized['annotation'], mode='eval').body, model, domain)
    scalar = {'text': 'Text', 'integer': 'Integer', 'boolean': 'Boolean', 'floating': 'Float64',
              'timestamp': 'T.Timestamp', 'exact-number': 'ExactNumber', 'bytes': 'Bytes',
              'provider-file': 'T.StoredFileName', 'uuid': 'T.Uuid', 'ip-address': 'T.IpAddress',
              'time-zone': 'T.TimeZone'}
    if family == 'relationship':
        relation = field['relationship']
        target = relation.get('target')
        resource = target_type(target, domain) if target in MODELS else None
        if not resource:
            TYPE_GAPS[(model['id'], field['name'])] = 'Relationship target is not a concrete resource: ' + str(relation)
            return 'T.GenericReference'
        return 'identity<' + resource + '>'
    if family == 'value-reference':
        return target_type(normalized['target'], domain, record=True)
    if family == 'json-document':
        return 'T.DateTimeAwareDocument' if normalized.get('constructor') == 'DateTimeAwareJSONField' else 'T.JsonValue'
    if family == 'null':
        return 'null'
    if family == 'map':
        return 'object<Text, ' + field_type({'type': normalized['element']}, model, domain) + '>'
    if family == 'union':
        return ' | '.join(field_type({'type': member}, model, domain) for member in normalized['members'])
    if family == 'array':
        element = normalized['element']
        nullable = element.get('storage_nullable', element.get('options', {}).get('null', {}).get('value') is True)
        return 'list<' + effective_type({'type': element, 'nullable': nullable}, model, domain) + '>'
    if family in scalar:
        return scalar[family]
    if normalized.get('constructor') == 'OrderWrt':
        return 'Integer'
    TYPE_GAPS[(model['id'], field['name'])] = 'Custom field needs a source-specific carrier contract: ' + str(normalized)
    return 'T.HostValue'


def field_type(field, model, domain):
    result = unbounded_type(field, model, domain)
    normalized = field['type']
    constructor = normalized.get('constructor', '')
    options = field.get('options', normalized.get('options', {}))
    def option(key):
        value = options.get(key)
        try:
            return scalar(value)
        except ValueError:
            return None
    maximum = option('max_length')
    if maximum is not None and constructor not in {'TextField', 'EncryptedTextField'} and normalized['family'] in {'text', 'provider-file'}:
        name = 'Bounded' + identifier(result.replace('T.', '')) + str(maximum)
        BOUND_TYPES[name] = {'base': result.replace('T.', ''), 'requires': 'length(value) <= ' + str(maximum), 'locus': 'PostgreSQL varchar domain'}
        result = 'T.' + name
    if model['storage']['family'] == 'relational' and normalized['family'] == 'integer' and constructor not in {'annotation', 'SearchKeywordField'}:
        bits = 16 if 'Small' in constructor else 64 if 'Big' in constructor else 32
        minimum = 0 if constructor.startswith('Positive') else -(2 ** (bits - 1))
        maximum = 2 ** (bits - 1) - 1
        name = ('NonNegative' if minimum == 0 else 'Signed') + str(bits)
        BOUND_TYPES[name] = {'base': 'Integer', 'requires': 'value >= ' + str(minimum) + ' and value <= ' + str(maximum), 'locus': 'PostgreSQL integer state domain'}
        result = 'T.' + name
    if normalized['family'] == 'exact-number' and option('max_digits') is not None and option('decimal_places') is not None:
        precision, scale = option('max_digits'), option('decimal_places')
        name = 'Decimal' + str(precision) + 'Scale' + str(scale)
        BOUND_TYPES[name] = {'base': 'ExactNumber', 'requires': 'decimalState.valid(value, ' + str(precision) + ', ' + str(scale) + ')', 'locus': 'PostgreSQL numeric precision and scale after database quantization'}
        result = 'T.' + name
    return result


def effective_type(field, model, domain):
    result = field_type(field, model, domain)
    if field['nullable'] and not result.startswith('optional<'):
        return 'optional<' + result + '>'
    return result


def render_enum(model):
    target = TARGETS[model['id']]
    labels = [identifier(field['name']) for field in model['fields']]
    if not labels:
        MAPPINGS.append({'source': model['id'],
                         'target': {k: v for k, v in target.items() if k != 'domain'},
                         'fields': {},
                         'constraints': {constraint['id']: {'status': 'modeled',
                             'target': {'declaration': target['declaration'], 'clause': 'shape'},
                             'definition_role': 'Abstract enum foundation with no values; concrete domains are emitted separately.',
                             'evidence': constraint['evidence']} for constraint in model['constraints']},
                         'selected_instance': 'OsfApplication.domains', 'variant': 'abstract enum foundation'})
        return ['    public trait ' + target['declaration'] + ' {}']
    lines = ['    public enum ' + target['declaration'] + ' { ' + ', '.join(labels) + ' }']
    codec = 'wire_' + target['declaration']
    lines.extend(['    public signature ' + codec + 'Codec {',
                  '        function encode(value: ' + target['declaration'] + '): T.JsonValue',
                  '        function decode(value: T.JsonValue): ' + target['declaration'],
                  '    }', '    requires context ' + codec + ': ' + codec + 'Codec'])
    MAPPINGS.append({'source': model['id'], 'target': {k: v for k, v in target.items() if k != 'domain'},
                     'fields': {field['name']: {'status': 'modeled', 'target': identifier(field['name']), 'variant': identifier(field['name']),
                                                'source_value': field['type']['value'], 'codec': codec,
                                                'evidence': field['evidence']} for field in model['fields']},
                     'constraints': {constraint['id']: {'status': 'modeled', 'codec': codec, 'target': {'clause': 'enum'},
                                                         'evidence': constraint['evidence']}
                                     for constraint in model['constraints']},
                     'selected_instance': 'OsfApplication.domains', 'variant': 'value domain; no table'})
    return lines


def literal_default(value):
    if not value:
        return None
    if value['kind'] == 'literal':
        result = value['value']
        if result is None:
            return 'null'
        if isinstance(result, (str, int, float, bool)):
            return json.dumps(result)
    if value['kind'] == 'unary' and value.get('operator') in {'USub', 'UAdd'}:
        operand = value['value']
        if operand.get('kind') == 'literal' and type(operand.get('value')) in {int, float}:
            return json.dumps((-1 if value['operator'] == 'USub' else 1) * operand['value'])
    if value['kind'] == 'symbol' and value['name'] in {'dict', 'list', 'set'}:
        return {'dict': '{}', 'list': '[]', 'set': '{}'}[value['name']]
    if value['kind'] == 'factory':
        return literal_default(value['factory'])
    if value['kind'] == 'object' and not value['entries']:
        return '{}'
    if value['kind'] in {'list', 'tuple'} and not value['items']:
        return '[]'
    return None


def host_default(domain, fact, value_type):
    # These are reviewed source values, not guesses from the field's carrier type.
    constants = {
        'ACTIVE_STATUS': 1,
        'permissions.READ': 'read',
        'ARCHIVER_INITIATED': 'INITIATED',
        'CollectionSubmissionStates.IN_PROGRESS': 1,
        'SpamStatus.UNKNOWN': None,
        'SSOAvailability.HIDDEN.value': 'Hidden',
        'DefaultStates.INITIAL.value': 'initial',
        'ReviewStates.INITIAL.value': 'initial',
        'RegistrationModerationStates.INITIAL.db_name': 'initial',
        'Note.UNKNOWN': 2,
        'NotificationCampaignStatus.CREATED': 'created',
        'NotificationCampaignRecipientStatus.PENDING': 'pending',
        'ArtifactTypes.UNDEFINED': 0,
        'JobState.PENDING': 0,
        'UNAPPROVED': 'unapproved',
        'ApprovalStates.IN_PROGRESS.db_name': 'in_progress',
        'StuckRegistrationReportCadence.DAILY': 'daily',
        # OSF poetry.lock pins Celery 5.3.6; celery/states.py defines this literal.
        'states.PENDING': 'PENDING',
    }
    source_name = fact.get('name')
    key = json.dumps([fact, value_type], sort_keys=True)
    if source_name in constants:
        expression = json.dumps(constants[source_name])
        DEFAULT_DECISIONS[key] = {'source': fact, 'type': value_type,
                                 'expression': expression, 'kind': 'source constant'}
        return expression
    if source_name == 'get_default_frequency_choices':
        expression = '["none", "instantly", "daily", "weekly", "monthly"]'
        DEFAULT_DECISIONS[key] = {'source': fact, 'type': value_type,
                                 'expression': expression, 'kind': 'source constant'}
        return expression
    if source_name == 'get_default_field_names':
        fields = {
            'submission1': 'poster', 'submission2': 'talk',
            'submission1_plural': 'posters', 'submission2_plural': 'talks',
            'meeting_title_type': 'Posters & Talks', 'add_submission': 'poster or talk',
            'mail_subject': 'Presentation title', 'mail_message_body': 'Presentation abstract (if any)',
            'mail_attachment': 'Your presentation file (e.g., PowerPoint, PDF, etc.)',
            'homepage_link_text': 'Conference homepage',
        }
        expression = '{' + ', '.join(name + '=' + json.dumps(value) for name, value in fields.items()) + '}'
        DEFAULT_DECISIONS[key] = {'source': fact, 'type': value_type,
                                 'expression': expression, 'kind': 'source constant'}
        return expression
    utc_factory = (fact.get('kind') == 'factory' and
                   fact.get('factory', {}).get('result', {}).get('function') == 'utcnow')
    if 'trusted_clock' in fact or source_name == 'timezone.now' or utc_factory:
        name, mode, result_type = 'now', 'value', 'T.Timestamp'
        description = 'Current time supplied at each write/default evaluation, never a module-lifetime seed.'
    elif source_name in {'website_settings.WATERBUTLER_URL', 'website_settings.MFR_SERVER_URL',
                         'ENCRYPT_UPLOADS_DEFAULT', 'crontab_schedule_celery_timezone',
                         'get_default_mailing_lists'}:
        name, description = {
            'website_settings.WATERBUTLER_URL': ('configuredWaterbutlerUrl', 'Configured file-service endpoint.'),
            'website_settings.MFR_SERVER_URL': ('mfr_server_url', 'Configured file-rendering endpoint.'),
            'ENCRYPT_UPLOADS_DEFAULT': ('encrypt_uploads_by_default', 'Configured S3 encryption default; upstream fallback is true.'),
            'crontab_schedule_celery_timezone': ('celery_timezone', 'Validated scheduler timezone from configuration, falling back to UTC.'),
            'get_default_mailing_lists': ('mailing_list_defaults', 'Fresh document with the Open Science Framework Help key set to true.'),
        }[source_name]
        mode, result_type = 'value', value_type
    elif source_name in {'generate_object_id', 'generate_guid', 'generate_client_id',
                         'generate_client_secret', 'generate_token_id'}:
        name, mode, result_type = source_name, 'identity factory', value_type
        description = {
            'generate_object_id': 'Fresh BSON ObjectId, represented as text.',
            'generate_guid': 'Fresh five-character GUID checked against the blacklist and existing Guid rows.',
            'generate_client_id': 'Fresh UUID4 rendered as hexadecimal text.',
            'generate_client_secret': 'Fresh 40-character random client secret.',
            'generate_token_id': 'Fresh 70-character random token identifier.',
        }[source_name]
    elif source_name == 'get_default_id':
        name, mode, result_type = 'default_registration_provider', 'provider lookup', value_type
        description = 'Look up the configured registration provider; this is a database lookup, not an ID generator.'
    else:
        raise ValueError('Unreviewed OSF default: ' + json.dumps(fact, sort_keys=True))
    descriptor = HOST_DEFAULTS[domain].setdefault(name, {
        'type': result_type, 'kind': mode, 'description': description, 'source_defaults': []})
    if descriptor['type'] != result_type or descriptor['kind'] != mode:
        raise ValueError('Conflicting default contract: ' + name)
    if fact not in descriptor['source_defaults']:
        descriptor['source_defaults'].append(fact)
    expression = (name if mode == 'value' else
                  ('identities.' if mode == 'identity factory' else 'providers.') + name + '()')
    DEFAULT_DECISIONS[key] = {'source': fact, 'type': value_type,
                             'expression': expression, 'kind': mode}
    return expression


def validation_host(domain, model, constraint, value_type, name, description):
    fact = HOST_VALIDATORS[domain].setdefault(name, {
        'type': value_type, 'description': description, 'uses': []})
    if fact['type'] != value_type:
        raise ValueError('Conflicting application validator types: ' + name)
    fact['uses'].append({'source': model['id'], 'constraint': constraint['id']})
    return name


def validation_value_type(value_type):
    # Django runs field validators after required/blank handling. These helpers
    # describe the present value test; they do not replace Field.clean().
    if value_type.startswith('optional<'):
        value_type = value_type[len('optional<'):-1]
    carrier = BOUND_TYPES.get(value_type.removeprefix('T.'))
    if carrier:
        value_type = carrier['base']
    if value_type in {'LowercaseEmailText', 'LowercaseText', 'T.LowercaseEmailText',
                      'T.LowercaseText'}:
        value_type = 'Text'
    return value_type


def validation_contract(domain, model, constraint, value_type, lines):
    kind = constraint['kind']
    expression, reason = validation_expression(constraint, DATA['enums'])
    value_type = validation_value_type(value_type)
    name = identifier(TARGETS[model['id']]['declaration'] + '_' +
                      '_'.join(constraint['fields']) + '_' + kind.replace('-', '_'))
    if expression:
        if kind == 'domain' and value_type == 'Integer' and '"' in expression:
            return {'status': 'gap', 'reason': 'Source IntegerField declares textual choice values.',
                    'limitation': 'Preserve the integer carrier and report the source mismatch; do not invent a coercion.'}
        lines.append('    // Input check only; the source validation call site determines enforcement.')
        lines.append('    public predicate ' + name + '(value: ' + value_type + ') = ' + expression)
        return {'predicate': name, 'expression': expression,
                'enforcement_locus': 'Source input validation, not an unconditional stored-row rule.'}
    if reason:
        return {'status': 'gap', 'reason': reason,
                'limitation': 'No placeholder Boolean callback is counted as an implementation.'}
    if kind in {'unique', 'primary-key'}:
        return {'status': 'gap', 'reason': 'Abstract or shared-owner key needs its concrete resource binding.',
                'limitation': 'Uniqueness is a relation-level constraint, never a single-value validator.'}
    if kind == 'document-id-domain':
        return {'status': 'gap', 'reason': 'Deterministic document identity requires the complete component computation.',
                'limitation': 'The external document identity remains selected; its derivation is not implemented by a field validator.'}
    if kind in {'json-schema-format', 'json-schema-regex'}:
        return {'status': 'gap', 'reason': 'Source annotation does not establish an enforced format or regex check.',
                'limitation': 'A format checker or standard pattern constraint must be verified before strengthening validation.'}
    if kind == 'timezone-awareness':
        method = 'timestamp_has_offset'
        description = 'Check the timestamp representation includes its required timezone offset.'
    elif kind == 'validation':
        items = constraint['semantics'].get('items', [])
        if len(items) == 1 and items[0].get('kind') == 'symbol':
            method = identifier(items[0]['name'].replace('validators.', 'cron_').lstrip('_'))
        elif len(items) == 1 and items[0].get('function') == 'JsonschemaValidator':
            method = 'validate_funder_info'
        elif model['name'] == 'Comment' and constraint['fields'] == ['content']:
            method = 'validate_comment_content'
        else:
            return {'status': 'gap', 'reason': 'Application validator composition needs a reviewed adapter.',
                    'limitation': 'Source callables and arguments remain in the inventory.'}
        description = 'Application input check: ' + ', '.join(
            item.get('name', item.get('function', 'unknown')) for item in items) + '.'
    elif kind.startswith('json-schema-') or kind == 'configured-key':
        method = 'validate_' + TARGETS[model['id']]['declaration'] + '_document'
        value_type = 'T.JsonValue'
        description = 'Validate the complete raw document against the source schema, including unknown keys.'
    elif kind == 'element-validation':
        options = constraint['semantics']
        if set(options) <= {'max_length', 'null', 'blank'}:
            parts = []
            if 'max_length' in options:
                parts.append('length(item) <= ' + str(scalar(options['max_length'])))
            if options.get('blank', {}).get('value') is not True:
                parts.append('item != ""')
            condition = ' and '.join(parts) if parts else 'true'
            nullable = options.get('null', {}).get('value') is True
            condition = 'item ' + ('== null or (' if nullable else '!= null and (') + condition + ')'
            expression = 'every item in value { ' + condition + ' }'
            lines.append('    // Array input validation; storage can still contain NULL elements.')
            lines.append('    public predicate ' + name + '(value: ' + value_type + ') = ' + expression)
            return {'predicate': name, 'expression': expression,
                    'enforcement_locus': 'Django ArrayField child input validation; not a stored element constraint.'}
        return {'status': 'gap', 'reason': 'Array child validation needs a reviewed application adapter.',
                'limitation': 'The stored element carrier is modeled; source child validators remain in inventory.'}
    else:
        return {'status': 'gap', 'reason': 'No reviewed declarative realization for ' + kind + '.',
                'limitation': 'The source contract is retained without an invented host callback.'}
    method = validation_host(domain, model, constraint, value_type, method, description)
    # This is a real application boundary, not a fake implementation per constraint.
    return {'host_contract': method,
            'target': {'declaration': 'ApplicationValidation', 'clause': 'method', 'member': method},
            'enforcement_locus': 'Explicit source application validator adapter; no runtime implementation or automatic invocation is claimed.'}


def wrap(lines):
    result = []
    for line in lines:
        if len(line) <= 100:
            result.append(line)
        else:
            indent = len(line) - len(line.lstrip())
            if line.lstrip().startswith('//'):
                prefix = ' ' * indent + '// '
                result.extend(textwrap.wrap(line.lstrip()[2:].strip(), width=100,
                                            initial_indent=prefix, subsequent_indent=prefix,
                                            break_long_words=False, break_on_hyphens=False))
                continue
            # A line break inside a quoted default changes its value or invalidates syntax.
            pieces = re.findall(r'(?:[^\s"]|"(?:\\.|[^"\\])*")+', line.strip())
            current = ' ' * indent
            for piece in pieces:
                separator = '' if not current.strip() else ' '
                if len(current + separator + piece) > 100 and current.strip():
                    result.append(current)
                    current = ' ' * (indent + 4) + piece
                else:
                    current += separator + piece
            result.append(current)
    assert all(len(line) <= 100 for line in result), max(map(len, result))
    return '\n'.join(result) + '\n'


def render_model(model):
    if model['kind'] == 'enumeration':
        return render_enum(model)
    target = TARGETS[model['id']]
    domain = target['domain']
    name = target['declaration']
    resource = target['resource']
    fields_mapping = {}
    constraints_mapping = {}
    lines = ['    // ' + model['path'] + ':' + str(model['line']) + ' ' + model['kind'],
             '    public record ' + name + ' {']
    rendered = {}
    construction_only = set()
    for field in model['fields']:
        source_name = field['name']
        relation = field.get('relationship')
        location = field['evidence']
        if relation and relation['kind'] in {'ReverseRelation', 'ManyToManyField', 'GenericRelation', 'GenericForeignKey'}:
            kind = relation['kind']
            if kind == 'ReverseRelation':
                forward_model = MODELS[relation['target']]
                forward = next(item for item in forward_model['fields'] if item['name'] == relation['forward_field'])
                forward_target = TARGETS[forward_model['id']]
                if forward.get('relationship', {}).get('kind') == 'ManyToManyField':
                    query = forward_target['declaration'] + '_' + identifier(forward['name']) + '_reverse'
                    destination = {**{key: value for key, value in forward_target.items() if key != 'domain'},
                                   'declaration': query, 'clause': 'query_result', 'parameter': 'owner'}
                else:
                    destination = {**{key: value for key, value in forward_target.items() if key != 'domain'},
                                   'field': identifier(forward['name'])}
                fields_mapping[source_name] = {'status': 'modeled', 'target': destination,
                    'realization': 'Inverse navigation of the original forward relation; no stored inverse column.',
                    'evidence': location}
            elif kind == 'GenericForeignKey':
                args = relation.get('generic_key_fields', [])
                ct = field.get('options', {}).get('ct_field', {}).get('value', args[0].get('value', 'content_type') if args else 'content_type')
                oid = field.get('options', {}).get('fk_field', {}).get('value', args[1].get('value', 'object_id') if len(args) > 1 else 'object_id')
                backing = {item['name']: item for item in model['fields']}
                if ct in backing and oid in backing:
                    parameters = [effective_type(backing[key], model, domain) for key in (ct, oid)]
                    method = 'resolve_' + name + '_' + identifier(source_name)
                    HOST_RELATIONS[domain][method] = {'parameters': [('contentType', parameters[0]), ('objectId', parameters[1])],
                        'returns': 'optional<external resource>', 'semantics': 'Django GenericForeignKey lookup; None for a missing referenced object; invalid content-type or lookup errors propagate. No target SQL foreign key.'}
                    lines.append('        derived ' + identifier(source_name) + ': optional<external resource> = relations.' + method + '(' + identifier(ct) + ', ' + identifier(oid) + ')')
                    fields_mapping[source_name] = {'status': 'modeled', 'target': identifier(source_name),
                        'backing_fields': [ct, oid], 'host_contract': method,
                        'realization': 'Virtual runtime ContentType lookup, preserving missing-target absence; no fixed union or fabricated target foreign key.', 'evidence': location}
                    continue
                raise ValueError(('GenericForeignKey backing discovery', model['id'], source_name, ct, oid))
            elif kind == 'ManyToManyField':
                owner = model['storage'].get('owner', model['id'])
                association = relation.get('through_target') or relation.get('implicit_association') or owner + '#m2m:' + source_name
                query = name + '_' + identifier(source_name)
                association_model = MODELS.get(association)
                if association_model:
                    links = [item for item in association_model['fields'] if item.get('relationship', {}).get('kind') in {'ForeignKey', 'OneToOneField'}]
                    owner_links = [item for item in links if item['relationship']['target'] in {model['id'], owner}]
                    target_links = [item for item in links if item['relationship']['target'] == relation['target']]
                    through_fields = field.get('options', {}).get('through_fields', {}).get('items', [])
                    if through_fields:
                        owner_links = [item for item in links if item['name'] == through_fields[0].get('value')]
                        target_links = [item for item in links if item['name'] == through_fields[1].get('value')]
                    if not owner_links or not target_links:
                        raise ValueError(('Association columns', model['id'], source_name, association, links))
                    first = owner_links[0]
                    second = next((item for item in target_links if item is not first), target_links[-1])
                    table = target_type(association, domain)
                    owner_type = 'identity<' + target_type(owner, domain) + '>'
                    member_type = 'identity<' + target_type(relation['target'], domain) + '>'
                    QUERIES[domain][query] = ['    public query ' + query + '(owner: ' + owner_type + ') {',
                        '        from ' + table + ' as link where link.' + identifier(first['name']) + ' == owner',
                        '        show member = link.' + identifier(second['name']), '    }']
                    QUERIES[domain][query + '_reverse'] = ['    public query ' + query + '_reverse(owner: ' + member_type + ') {',
                        '        from ' + table + ' as link where link.' + identifier(second['name']) + ' == owner',
                        '        show member = link.' + identifier(first['name']), '    }']
                    binding = {'association': association, 'source_column': first['name'], 'target_column': second['name']}
                else:
                    member = target_type(relation['target'], domain) if relation.get('target') in MODELS else None
                    result = 'set<identity<' + member + '>>' if member else 'set<T.ResolvedExternalReference>'
                    method = 'abstract_' + name + '_' + identifier(source_name)
                    HOST_RELATIONS[domain][method] = {'parameters': [('owner', 'external resource')], 'returns': result,
                        'semantics': 'Abstract or swapped declaration navigation; concrete applications bind the separately inventoried owner-specific association.'}
                    QUERIES[domain][query] = ['    public query ' + query + '(owner: external resource) {',
                        '        show relations.' + method + '(owner)', '    }']
                    reverse_method = method + '_reverse'
                    HOST_RELATIONS[domain][reverse_method] = {'parameters': [('owner', 'external resource')], 'returns': 'set<T.ResolvedExternalReference>',
                        'semantics': 'Inverse of an abstract association definition; concrete owner resource selected by the host and concrete association binding.'}
                    QUERIES[domain][query + '_reverse'] = ['    public query ' + query + '_reverse(owner: external resource) {',
                        '        show relations.' + reverse_method + '(owner)', '    }']
                    binding = {'abstract_declaration': True,
                        'concrete_bindings': [candidate['id'] for candidate in MODELS.values()
                            if candidate['kind'] == 'implicit-association' and candidate['id'].endswith('#m2m:' + source_name) and
                                any(part['name'] == source_name and part.get('origin') == field.get('origin') for owner_model in MODELS.values() if candidate['id'].startswith(owner_model['id'] + '#m2m:') for part in owner_model['fields'])]}
                fields_mapping[source_name] = {'status': 'modeled',
                    'target': {'declaration': query, 'clause': 'query_result', 'parameter': 'owner'},
                    'navigation': binding, 'realization': 'Association read projection; no independent stored owner array.', 'evidence': location}
            else:
                query = name + '_' + identifier(source_name)
                member = target_type(relation['target'], domain) if relation.get('target') in MODELS else None
                result = 'set<identity<' + member + '>>' if member else 'optional<external resource>'
                owner_resource = target_type(model['id'], domain)
                owner_type = 'identity<' + owner_resource + '>' if owner_resource else 'external resource'
                method = 'generic_' + name + '_' + identifier(source_name)
                HOST_RELATIONS[domain][method] = {'parameters': [('owner', owner_type)], 'returns': result,
                    'source': model['id'], 'field': source_name,
                    'semantics': 'Virtual descriptor navigation with Django content-type and owner identity; GenericRelation manager add/remove/clear and cascade behavior remain host persistence contracts.'}
                QUERIES[domain][query] = ['    public query ' + query + '(owner: ' + owner_type + ') {',
                    '        show relations.' + method + '(owner)', '    }']
                fields_mapping[source_name] = {'status': 'modeled',
                    'target': {'declaration': query, 'clause': 'query_result', 'parameter': 'owner'},
                    'host_contract': method, 'evidence': location,
                    'realization': 'Virtual descriptor, not a persisted target foreign key.'}
            continue
        value_type = effective_type(field, model, domain)
        rendered[source_name] = value_type
        for constraint in model['constraints']:
            if constraint['kind'] == 'validation' and constraint['fields'] == [source_name]:
                callables = constraint['semantics'].get('items', [])
                labels = [item.get('name', item.get('function', 'source validator'))
                          for item in callables]
                lines.append('        // Input validation when invoked: ' + ', '.join(labels) + '.')
        modifier = ''
        if field['optional'] and model['storage']['family'] == 'value':
            modifier += ' optional'
        source_default = field.get('default')
        if (source_default == {'kind': 'literal', 'value': None} and not field['nullable']
                and model['id'] == 'osf.io:osf/models/cedar_metadata.py:CedarMetadataTemplate'
                and source_name in {'schema_name', 'cedar_id'}):
            construction_only.add(source_name)
        elif source_default is not None:
            default = literal_default(source_default)
            default = default if default is not None else host_default(domain, source_default, value_type)
            DEFAULT_DECISIONS.setdefault(json.dumps([source_default, value_type], sort_keys=True), {
                'source': source_default, 'type': value_type, 'expression': default,
                'kind': 'literal or empty-container factory',
            })
            modifier += ' default ' + default
        generation = field.get('generation', {})
        if generation.get('auto_now') or generation.get('auto_now_add') or generation.get('framework_clock'):
            value = host_default(domain, {'trusted_clock': generation}, value_type)
            events = 'create, update' if generation.get('auto_now') or generation.get('framework_clock') == 'modification' else 'create'
            modifier += ' assigned ' + value + ' on ' + events
        if relation and relation['kind'] in {'ForeignKey', 'OneToOneField'}:
            block = []
            inverse = relation.get('resolved_inverse')
            if inverse:
                block.append('inverse ' + identifier(inverse))
            deletion = relation.get('delete')
            if deletion and deletion.get('kind') == 'symbol':
                policy = {'CASCADE': 'cascade', 'SET_NULL': 'detach', 'PROTECT': 'restrict',
                          'RESTRICT': 'restrict'}.get(deletion['name'].split('.')[-1])
                if policy:
                    block.append('deletion ' + policy)
            if modifier:
                block.append(modifier.strip())
            declaration = '        identity ' + identifier(source_name) + ': ' + value_type
            if block:
                declaration += ' { ' + ' '.join(block) + ' }'
            lines.append(declaration)
        else:
            lines.append('        ' + identifier(source_name) + ': ' + value_type + modifier)
        fields_mapping.setdefault(source_name, {'status': 'modeled', 'field': source_name,
                                                'logical_type': value_type, 'evidence': location})
        if relation and (relation.get('delete') or {}).get('name', '').split('.')[-1] == 'DO_NOTHING':
            fields_mapping[source_name]['realization_gap'] = {'classification': 'provider/backend realization',
                'reason': 'Django collector DO_NOTHING and PostgreSQL NO ACTION/deferred integrity are retained in source metadata; grammar deletion cascade/restrict/detach does not encode that exact collector/backend split.'}
        if model['kind'] == 'derived-document-shape' and field['type']['family'] == 'json-document' and field['type'].get('computed_expression', {}).get('kind') not in {'literal', 'object', 'list'}:
            fields_mapping[source_name]['projection_contract'] = field['type']['computed_expression']
        if (model['id'], source_name) in TYPE_GAPS:
            fields_mapping[source_name] = {'status': 'gap', 'field': source_name,
                                           'reason': TYPE_GAPS[(model['id'], source_name)],
                                           'limitation': 'No precise admitted carrier has yet been established.',
                                           'evidence': location}
    if model['storage'].get('discriminator'):
        lines.append('        rule: type == ' + json.dumps(model['storage']['discriminator']['value']))
    lines.append('    }')
    resource_lines = []
    identity_fields = [field['name'] for field in model['fields'] if field['primary_key'] and field['name'] in rendered]
    identity_fields = identity_fields[:1]
    if resource:
        if model['storage']['family'] == 'document':
            resource_lines.append('        identity Text')
        elif identity_fields:
            identity_name = identity_fields[0]
            generated = any(field['generation'].get('auto_created') for field in model['fields'] if field['name'] == identity_name)
            resource_lines.append('        identity(' + identity_name + ') ' + ('generated' if generated else 'supplied'))
    for constraint in model['constraints']:
        key = constraint['id']
        kind = constraint['kind']
        names = constraint['fields']
        entry = {'status': 'modeled', 'evidence': constraint['evidence']}
        if kind == 'primary-key' and resource and names == identity_fields:
            entry['target'] = resource + '.identity'
            entry['rule'] = 'identity(' + ', '.join(names) + ')'
        elif kind == 'unique' and resource and names and all(name in rendered for name in names):
            semantics = constraint['semantics']
            if semantics.get('condition') and isinstance(semantics['condition'], list):
                terms = []
                for term in semantics['condition']:
                    raw = term['value']
                    val = raw if raw in {'true', 'false'} else json.dumps(raw)
                    terms.append('row.' + identifier(term['column']) + (' != ' if term['operator'] == '<>' else ' == ') + val)
                rule = 'unique(' + ', '.join(identifier(item) for item in names) + ') when ' + ' and '.join(terms)
                resource_lines.append('        ' + rule)
                entry['target'] = resource + '.unique'
                entry['rule'] = rule
                constraints_mapping[key] = entry
                continue
            condition = semantics.get('options', {}).get('condition')
            if condition and condition.get('kind') == 'call' and condition.get('function', '').split('.')[-1] == 'Q' and not condition.get('arguments'):
                terms = ['row.' + identifier(key) + ' == ' + literal_default(value)
                         for key, value in condition.get('options', {}).items()]
                if terms and all('__' not in key for key in condition['options']):
                    rule = 'unique(' + ', '.join(identifier(item) for item in names) + ') when ' + ' and '.join(terms)
                    resource_lines.append('        ' + rule)
                    entry['target'] = resource + '.unique'
                    entry['rule'] = rule
                    constraints_mapping[key] = entry
                    continue
            conditional = semantics.get('kind') == 'call' and any(name in semantics.get('options', {}) for name in ('condition', 'expressions', 'deferrable', 'include', 'opclasses'))
            if conditional:
                entry = {'status': 'gap', 'reason': 'Backend uniqueness has conditions or physical/deferred options retained in inventory.',
                         'limitation': 'No reviewed lowering for these backend uniqueness options is declared.',
                         'evidence': constraint['evidence']}
            else:
                rule = 'unique(' + ', '.join(identifier(name) for name in names) + ')'
                resource_lines.append('        ' + rule)
                entry['rule'] = rule
                entry['target'] = resource + '.unique'
        elif kind == 'index' or kind.startswith('storage-'):
            entry = {'status': 'gap', 'reason': 'Physical index, table, ordering or management option: ' + kind,
                     'limitation': 'The current grammar has no corresponding database index/ORM layout declaration.',
                     'evidence': constraint['evidence']}
        elif kind == 'relationship' and names:
            entry['field_contract'] = fields_mapping[names[0]]
            if fields_mapping[names[0]]['status'] == 'gap':
                entry = {**fields_mapping[names[0]], 'evidence': constraint['evidence']}
        elif kind == 'typed-discriminator-view':
            entry['target'] = name + '.rule'
            entry['enforcement_locus'] = 'Typed-model subtype view restriction.'
        elif kind == 'document-id-domain' and not names:
            entry['definition_role'] = 'Abstract overridable document identity component template; concrete documents enumerate their own components.'
            entry['target'] = {'clause': 'shape'}
        elif kind == 'custom-realization' and names:
            entry['codec'] = {'EncryptedTextField': 'T.textEncryptionCodec',
                              'EncryptedJSONField': 'T.documentEncryptionCodec',
                              'LowercaseCharField': 'T.lowercaseCodec',
                              'LowercaseEmailField': 'T.lowercaseEmailCodec'}.get(constraint['semantics'].get('constructor'))
        elif kind == 'default' and len(names) == 1 and names[0] in construction_only:
            entry.update(status='gap', reason=(
                'Django permits None during construction. The non-null storage column requires '
                'a supplied value before writing. The construction sentinel is outside the stored record.'))
        elif kind in {'default', 'generation'} and names and names[0] in rendered:
            entry['field_policy'] = names[0]
            entry['realization'] = 'Explicit field default, evaluated value, named identity factory or provider lookup; see default_decisions.'
        elif kind in {'json-schema-required', 'json-schema-additionalProperties',
                      'json-schema-minProperties', 'json-schema-maxProperties',
                      'json-schema-dependencies', 'configured-key'}:
            entry.update(validation_contract(domain, model, constraint, 'T.JsonValue', lines))
        elif kind in {'length', 'element-storage-length', 'nonnegative', 'precision', 'scale', 'integer-range'} and names and names[0] in rendered and ('T.Bounded' in rendered[names[0]] or 'T.Signed' in rendered[names[0]] or 'T.NonNegative' in rendered[names[0]] or 'T.Decimal' in rendered[names[0]]):
            entry['carrier'] = rendered[names[0]]
            entry['enforcement_locus'] = 'Persisted database value domain, bound directly to the field type.'
        elif names and names[0] in rendered:
            entry.update(validation_contract(domain, model, constraint, rendered[names[0]], lines))
        else:
            entry = {'status': 'gap', 'reason': 'Constraint concerns a descriptor, shared table or dynamic backend declaration rather than a rendered field.',
                     'limitation': 'Exact source facts retained; no unsupported runtime semantics are invented.',
                     'evidence': constraint['evidence']}
        if entry['status'] == 'modeled' and 'target' not in entry:
            if kind == 'relationship' and names:
                destination = fields_mapping[names[0]].get('target', identifier(names[0]))
                if isinstance(destination, str):
                    destination = name + '.' + destination
                elif isinstance(destination, dict) and 'field' in destination and 'clause' not in destination:
                    destination = {**destination, 'clause': destination['field']}
                entry['target'] = destination
            elif names and names[0] in rendered:
                entry['target'] = name + '.' + identifier(names[0])
            elif kind.startswith('json-schema-') or kind == 'configured-key':
                entry['target'] = {'declaration': name, 'clause': 'shape'}
            else:
                entry['target'] = {'declaration': name, 'clause': 'shape'}
        constraints_mapping[key] = entry
    if resource:
        lines.extend(['    public resource ' + resource + ' of ' + name + ' {', *resource_lines, '    }'])
    storage_owner = model['storage'].get('owner', model['id'])
    storage_target = TARGETS.get(storage_owner, target)
    selected = ('OsfApplication.core.' if storage_target['domain'] == 'Core' else
                'OsfApplication.' + storage_target['domain'][0].lower() + storage_target['domain'][1:] + '.')
    MAPPINGS.append({'source': model['id'], 'target': {k: v for k, v in target.items() if k != 'domain'},
                     'fields': fields_mapping, 'constraints': constraints_mapping,
                     'selection': {'status': 'default' if resource else 'abstract' if model['abstract'] else 'schema-only',
                         'assembly': 'OsfApplication', 'world': 'OsfPersistence',
                         'path': selected + str(storage_target['resource']) if storage_target['resource'] else None,
                         'reason': 'Canonical selected persistence' if resource else 'Definition, value shape, swapped declaration or shared-table subtype; no separate table.'},
                     'storage_owner': storage_owner,
                     'selected_instance': selected + str(storage_target['resource']) if storage_target['resource'] else None,
                     'variant': 'abstract definition' if model['abstract'] else 'swapped inactive source declaration' if model['storage']['swapped'] else
                                'typed shared-table view' if model['storage']['proxy'] else 'default configured persistence',
                     'source_storage': model['storage']})
    return lines


def emit_types():
    lines = ['// Shared logical value domains and explicitly bound codecs; no provider implementation.',
             'export module OsfTypes {',
             '    public primitive Timestamp { base Text }',
             '    public primitive CalendarDate { base Text }',
             '    public primitive ClockTime { base Text }',
             '    public primitive YearMonth { base Text }',
             '    public primitive Uuid { base Text }',
             '    public primitive IpAddress { base Text }',
             '    public primitive TimeZone { base Text }',
             '    public primitive StoredFileName { base Text }',
             '    public primitive HostValue {}',
             '    public record GenericReference { contentType: Integer objectId: Text | Integer }',
             '    public record ResolvedExternalReference {',
             '        referent: optional<external resource>',
             '        rule: referent != null',
             '    }',
             '    public value JsonValue = null | Boolean | ExactNumber | Text',
             '        | list<JsonValue> | object<Text, JsonValue>',
             '    public value RichJson = null | Boolean | ExactNumber | Text | Timestamp',
             '        | CalendarDate | ClockTime',
             '        | list<RichJson> | object<Text, RichJson>',
             '    public record EncodedDateTime { type: Text default "encoded_datetime" value: Text }',
             '    public record EncodedDate { type: Text default "encoded_date" value: Text }',
             '    public record EncodedTime { type: Text default "encoded_time" value: Text }',
             '    public record EncodedDecimal { type: Text default "encoded_decimal" value: Text }',
             '    public signature RichJsonCodec {',
             '        function encode(value: RichJson): JsonValue',
             '        function decode(value: JsonValue): RichJson',
             '    }',
             '    requires context richJsonCodec: RichJsonCodec',
             '    public signature TextCodec {',
             '        function encode(value: Text): Text',
             '        function decode(value: Text): Text',
             '    }',
             '    public signature JsonCodec {',
             '        function encode(value: JsonValue): JsonValue',
             '        function decode(value: JsonValue): JsonValue',
             '    }',
             '    requires context textEncryptionCodec: TextCodec',
             '    requires context documentEncryptionCodec: JsonCodec',
             '    requires context lowercaseCodec: TextCodec',
             '    requires context lowercaseEmailCodec: TextCodec',
             '    public format EncryptedText: Text { canonical textEncryptionCodec }',
             '    public format EncryptedDocument: JsonValue { canonical documentEncryptionCodec }',
             '    public format LowercaseText: Text { canonical lowercaseCodec }',
             '    public format LowercaseEmailText: Text { canonical lowercaseEmailCodec }',
             '    public format DateTimeAwareDocument: RichJson {',
             '        unique_text_keys preserve_unknown missing_distinct_from_null canonical richJsonCodec',
             '    }',
             '    public signature DecimalStateHost {',
             '        function valid(value: ExactNumber, precision: Integer, scale: Integer): Boolean',
             '    }', '    requires context decimalState: DecimalStateHost']
    for name, fact in sorted(BOUND_TYPES.items()):
        lines.append('    public intent ' + name + ': ' + fact['base'] + ' requires ' + fact['requires'])
    lines.extend([
        '    // One shared ObjectId factory contract for the application and its addons.',
        '    public signature ObjectIdentifiers {',
        '        function generate_object_id(): BoundedText24',
        '    }',
        '    public signature TimestampValidation {',
        '        function timestamp_has_offset(value: Timestamp): Boolean',
        '    }',
    ])
    lines.append('}')
    (HERE / 'schema-types.garns').write_text(wrap(lines))


def validation_interface(domain):
    lines = ['    // Adapters for actual source validators; these are not supplied implementations.',
             '    // Invoke at the source validation boundary, after required/blank handling.',
             '    public signature ApplicationValidation {']
    for name, fact in sorted(HOST_VALIDATORS[domain].items()):
        lines.append('        // ' + fact['description'])
        lines.append('        function ' + name + '(value: ' + fact['type'] + '): Boolean')
    return [*lines, '    }', '    requires context validation: ApplicationValidation']


def main():
    for domain, models in sorted(GROUPS.items()):
        body = []
        for model in models:
            body.extend(render_model(model))
        if domain == 'Structures':
            body.append('    public signature KnownDocumentHost {')
            projections = []
            for index, binding in enumerate(DATA.get('known_document_bindings', [])):
                shape = TARGETS[binding['shape']]['declaration']
                container = binding.get('container', 'shape')
                result = ('list<' + shape + '>' if container == 'list' else shape if container == 'object' else container.replace('shape', shape))
                method = 'decode_' + identifier(MODELS[binding['model']]['name'] + '_' + binding['field'])
                body.append('        function ' + method + '(raw: T.RichJson): optional<' + result + '>')
                query = 'decode_' + identifier(MODELS[binding['model']]['name'] + '_' + binding['field'])
                projections.extend(['    public query ' + query + '(raw: T.RichJson) {',
                                    '        show documents.' + method + '(raw)', '    }'])
                for entry in MAPPINGS:
                    if entry['source'] == binding['model'] and binding['field'] in entry['fields']:
                        entry['fields'][binding['field']].setdefault('known_shape_projections', []).append({
                            'file': 'schema-structures.garns', 'module': 'OsfStructures', 'declaration': query,
                            'shape': shape, 'source_scope': binding['scope']})
                binding['projection'] = {'file': 'schema-structures.garns', 'module': 'OsfStructures', 'declaration': query}
            body.extend(['    }', '    requires context documents: KnownDocumentHost', *projections])
        imports = ['import "schema-types.garns" as TypePackage select { OsfTypes as T }']
        parameters = ''
        if domain not in {'Core', 'Metrics', 'Structures', 'Domains'}:
            imports.append('import "schema-core.garns" as CorePackage')
            parameters = '[component Core: CorePackage.OsfCore]'
        lines = [*imports, '', 'export module Osf' + domain + parameters + ' {']
        if HOST_DEFAULTS[domain]:
            for name, fact in sorted(HOST_DEFAULTS[domain].items()):
                if fact['kind'] == 'value':
                    lines.append('    // ' + fact['description'])
                    lines.append('    requires value ' + name + ': ' + fact['type'])
            for mode, signature, context in [('identity factory', 'IdentityFactories', 'identities'),
                                             ('provider lookup', 'RegistrationProviders', 'providers')]:
                methods = {name: fact for name, fact in HOST_DEFAULTS[domain].items()
                           if fact['kind'] == mode}
                if methods:
                    if mode == 'identity factory' and set(methods) == {'generate_object_id'}:
                        lines.append('    requires context identities: T.ObjectIdentifiers')
                        continue
                    lines.append('    public signature ' + signature + ' {')
                    for name, fact in sorted(methods.items()):
                        lines.append('        // ' + fact['description'])
                        lines.append('        function ' + name + '(): ' + fact['type'])
                    lines.extend(['    }', '    requires context ' + context + ': ' + signature])
        if HOST_VALIDATORS[domain]:
            if set(HOST_VALIDATORS[domain]) == {'timestamp_has_offset'}:
                lines.append('    requires context validation: T.TimestampValidation')
            else:
                lines.extend(validation_interface(domain))
        local_relations = {name: fact for name, fact in HOST_RELATIONS[domain].items() if domain != 'Core' or name.startswith('resolve_')}
        if local_relations:
            lines.append('    public signature RelationsHost {')
            for name, fact in sorted(local_relations.items()):
                parameters = ', '.join(key + ': ' + value for key, value in fact['parameters'])
                lines.append('        function ' + name + '(' + parameters + '): ' + fact['returns'])
            lines.extend(['    }', '    requires context relations: RelationsHost'])
        lines.extend(body)
        if domain != 'Core':
            for query in QUERIES[domain].values():
                lines.extend(query)
        lines.append('}')
        path = HERE / ('schema-' + domain.lower() + '.garns')
        path.write_text(wrap(lines))
        print(path.name, path.stat().st_size, len(lines), len(models))
    navigation = ['import "schema-core.garns" as CorePackage',
                  'import "schema-types.garns" as TypePackage select { OsfTypes as T }',
                  'export module OsfCoreNavigation[component Core: CorePackage.OsfCore] {',
                  '    public signature RelationsHost {']
    for name, fact in sorted(HOST_RELATIONS['Core'].items()):
        if name.startswith('resolve_'):
            continue
        parameters = ', '.join(key + ': ' + value for key, value in fact['parameters'])
        navigation.append('        function ' + name + '(' + parameters + '): ' + fact['returns'])
    navigation.extend(['    }', '    requires context relations: RelationsHost'])
    for query in QUERIES['Core'].values():
        navigation.extend(query)
    navigation.append('}')
    core_names = {target['resource'] for target in TARGETS.values() if target['domain'] == 'Core' and target['resource']}
    qualified = []
    for line in navigation:
        for name in sorted(core_names, key=len, reverse=True):
            line = re.sub(r'(?<![A-Za-z0-9_.])' + re.escape(name) + r'(?![A-Za-z0-9_])', 'Core.' + name, line)
        qualified.append(line)
    (HERE / 'schema-core-navigation.garns').write_text(wrap(qualified))
    for entry in MAPPINGS:
        domain = TARGETS[entry['source']]['domain']
        if set(HOST_VALIDATORS[domain]) == {'timestamp_has_offset'}:
            for fact in entry['constraints'].values():
                if fact.get('host_contract') == 'timestamp_has_offset':
                    fact['target'] = {'file': 'schema-types.garns', 'module': 'OsfTypes',
                                      'declaration': 'TimestampValidation', 'clause': 'method',
                                      'member': 'timestamp_has_offset'}
        for section in ('fields', 'constraints'):
            for fact in entry[section].values():
                destination = fact.get('target')
                if isinstance(destination, dict) and destination.get('clause') == 'query_result':
                    owner_domain = destination.get('module', entry['target']['module'])
                    if owner_domain == 'OsfCore':
                        destination.update({'file': 'schema-core-navigation.garns', 'module': 'OsfCoreNavigation'})
    emit_types()
    imports = []
    for domain in sorted(GROUPS):
        imports.append('import "schema-' + domain.lower() + '.garns" as ' + domain + 'Package')
    imports.append('import "schema-core-navigation.garns" as CoreNavigationPackage')
    assembly = [*imports, '', 'world OsfPersistence {', '    public create CorePackage.OsfCore as core',
                '    public create CoreNavigationPackage.OsfCoreNavigation<core> as coreNavigation']
    for domain in sorted(GROUPS):
        if domain == 'Core':
            continue
        actual = '' if domain in {'Metrics', 'Structures', 'Domains'} else '<core>'
        instance = domain[0].lower() + domain[1:]
        assembly.append('    public create ' + domain + 'Package.Osf' + domain + actual + ' as ' + instance)
    assembly.extend(['}', 'export create OsfPersistence as OsfApplication'])
    (HERE / 'application.garns').write_text(wrap(assembly))
    mapping = {'schema': 'garns.public-mapping.v1', 'application': 'osf', 'models': MAPPINGS,
               'selected_assembly': {'file': 'application.garns', 'declaration': 'OsfApplication',
                                     'world': 'OsfPersistence',
                                     'dependency_rule': 'Every addon receives the same selected core module.'},
               'host_relations': dict(HOST_RELATIONS), 'host_defaults': dict(HOST_DEFAULTS), 'host_validators': dict(HOST_VALIDATORS),
               'default_decisions': list(DEFAULT_DECISIONS.values()),
               'reviewed_constant_sources': list(REVIEWED_FILES.values()),
               'external_constant_sources': [{
                   'url': 'https://github.com/celery/celery/blob/v5.3.6/celery/states.py#L120',
                   'version_evidence': 'OSF poetry.lock:356-357',
                   'symbol': 'states.PENDING', 'value': 'PENDING',
               }],
               'bound_carriers': BOUND_TYPES, 'known_type_gaps': [{'source': source, 'field_or_annotation': name, 'reason': reason}
                                   for (source, name), reason in TYPE_GAPS.items()]}
    (HERE / 'mapping.json').write_text(json.dumps(mapping, indent=2) + '\n')
    print('mapping', len(MAPPINGS), 'type gaps', len(TYPE_GAPS))


if __name__ == '__main__':
    main()
