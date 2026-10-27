"""Statically survey public OSF sources; never imports or executes application code."""
from __future__ import annotations

import ast
import copy
import hashlib
import json
import re
import subprocess
from collections import Counter, defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
WORKSPACE = HERE.parents[3]
SOURCE = WORKSPACE / 'scratch/public-applications/osf.io'
DEPENDENCIES = SOURCE / '.source-dependencies'
EXCLUDED = {'tests', 'migrations', 'osf_tests', 'api_tests', 'admin_tests', 'scripts',
            '.source-dependencies', '__pycache__', 'node_modules', '.git'}
DEPENDENCY_ROOTS = {
    'django': ['django/contrib/auth', 'django/contrib/contenttypes', 'django/contrib/admin',
               'django/contrib/sessions', 'django/db/models'],
    'extensions': ['django_extensions/db/models.py'],
    'guardian': ['guardian/models'],
    'typedmodels': ['typedmodels/models.py'],
    'celerybeat': ['django_celery_beat/models.py'],
    'celeryresults': ['django_celery_results/models.py'],
    'waffle': ['waffle/models.py'],
    'metrics': ['elasticsearch_metrics/imps/elastic8.py'],
    'elasticsearch': [],
}
ROOTS = {'osf.io': SOURCE, **{name: DEPENDENCIES / name for name in DEPENDENCY_ROOTS}}
REGISTRY = {}
MODULES = {}
ALIASES = {}
FILES = {}
MODELS = {}
DOCUMENT_BASES = {'Document', 'InnerDoc', 'BaseDjelmeRecord', 'SimpleRecord', 'TimeseriesRecord',
                  'EventRecord', 'CountedUsageRecord', 'CyclicReport'}
RELATIONS = {'ForeignKey', 'OneToOneField', 'ManyToManyField', 'GenericForeignKey', 'GenericRelation'}


def expression(node):
    if node is None:
        return None
    if isinstance(node, ast.Constant):
        if isinstance(node.value, bytes):
            return {'kind': 'bytes-literal', 'hex': node.value.hex()}
        return {'kind': 'literal', 'value': node.value}
    if isinstance(node, (ast.Name, ast.Attribute)):
        return {'kind': 'symbol', 'name': ast.unparse(node)}
    if isinstance(node, (ast.List, ast.Tuple, ast.Set)):
        return {'kind': type(node).__name__.lower(), 'items': [expression(x) for x in node.elts]}
    if isinstance(node, ast.Dict):
        return {'kind': 'object', 'entries': [{'key': expression(k), 'value': expression(v)}
                                            for k, v in zip(node.keys, node.values)]}
    if isinstance(node, ast.Call):
        return {'kind': 'call', 'function': ast.unparse(node.func),
                'arguments': [expression(x) for x in node.args],
                'options': {str(x.arg): expression(x.value) for x in node.keywords}}
    if isinstance(node, ast.Lambda):
        return {'kind': 'callable', 'parameters': [x.arg for x in node.args.args],
                'result': expression(node.body)}
    if isinstance(node, ast.UnaryOp):
        return {'kind': 'unary', 'operator': type(node.op).__name__, 'value': expression(node.operand)}
    if isinstance(node, ast.BinOp):
        return {'kind': 'binary', 'operator': type(node.op).__name__,
                'left': expression(node.left), 'right': expression(node.right)}
    if isinstance(node, ast.Compare):
        return {'kind': 'comparison', 'left': expression(node.left),
                'operators': [type(x).__name__ for x in node.ops],
                'right': [expression(x) for x in node.comparators]}
    return {'kind': 'dynamic-expression', 'syntax_kind': type(node).__name__,
            'symbols': sorted({ast.unparse(x) for x in ast.walk(node)
                               if isinstance(x, ast.Name)})}


def literal(node, default=None):
    try:
        return ast.literal_eval(node)
    except (ValueError, TypeError, SyntaxError):
        return default


def evidence(item, node=None):
    node = node or item['node']
    return {'repository': item['repo'], 'path': item['path'], 'line': node.lineno}


def source_files():
    for path in sorted(SOURCE.rglob('*.py')):
        if not any(part in EXCLUDED for part in path.relative_to(SOURCE).parts):
            yield 'osf.io', SOURCE, path
    for repo, starts in DEPENDENCY_ROOTS.items():
        root = ROOTS[repo]
        for start in starts:
            item = root / start
            candidates = [item] if item.is_file() else sorted(item.rglob('*.py'))
            for path in candidates:
                if not any(part in EXCLUDED for part in path.relative_to(root).parts):
                    yield repo, root, path


def register():
    for repo, root, path in source_files():
        relative = path.relative_to(root).as_posix()
        module = relative[:-3].replace('/', '.')
        if module.endswith('.__init__'):
            module = module[:-9]
        try:
            tree = ast.parse(path.read_text())
        except (SyntaxError, UnicodeDecodeError) as error:
            raise RuntimeError(f'Cannot statically survey {path}: {error}') from error
        record = {'repo': repo, 'path': relative, 'module': module, 'node': tree,
                  'is_package': path.name == '__init__.py'}
        FILES[(repo, relative)] = record
        MODULES[module] = record
        aliases = {}
        for node in tree.body:
            if isinstance(node, ast.ImportFrom):
                parent = module if record['is_package'] else module.rsplit('.', 1)[0]
                if node.level:
                    prefix = '.'.join(parent.split('.')[:len(parent.split('.')) - node.level + 1])
                    imported = '.'.join(x for x in [prefix, node.module] if x)
                else:
                    imported = node.module or ''
                for alias in node.names:
                    aliases[alias.asname or alias.name] = imported + '.' + alias.name
            elif isinstance(node, ast.Import):
                for alias in node.names:
                    aliases[alias.asname or alias.name.split('.')[0]] = (
                        alias.name if alias.asname else alias.name.split('.')[0])
            elif isinstance(node, ast.ClassDef):
                key = module + '.' + node.name
                item = {**record, 'node': node, 'name': node.name, 'key': key,
                        'id': repo + ':' + relative + ':' + node.name}
                REGISTRY[key] = item
        ALIASES[module] = aliases


def resolve(name, module, seen=None):
    seen = set() if seen is None else seen
    pair = (name, module)
    if pair in seen:
        return None
    seen.add(pair)
    local = module + '.' + name
    if local in REGISTRY:
        return local
    if name in REGISTRY:
        return name
    first, *suffix = name.split('.')
    alias = ALIASES.get(module, {}).get(first)
    if alias:
        full = '.'.join([alias] + suffix)
        if full in REGISTRY:
            return full
        parent, _, child = full.rpartition('.')
        if parent in MODULES:
            return resolve(child, parent, seen)
    if name.endswith('.AUTH_USER_MODEL') or name in {'AUTH_USER_MODEL', 'auth.User', 'user_model_label'}:
        return 'osf.models.user.OSFUser'
    if name == 'contenttypes.ContentType':
        return 'django.contrib.contenttypes.models.ContentType'
    if name.startswith('osf.') and name.count('.') == 1:
        local_name = name.split('.')[1]
        exact = resolve(local_name, 'osf.models', seen)
        if exact:
            return exact
        matches = [key for key, value in REGISTRY.items()
                   if value['name'].lower() == local_name.lower() and
                   (key.startswith('osf.models.') or key.startswith('addons.osfstorage.'))]
        return matches[0] if len(matches) == 1 else None
    return None


def meta_values(item):
    result = {}
    for member in item['node'].body:
        if isinstance(member, ast.ClassDef) and member.name in {'Meta', 'Index'}:
            for assignment in member.body:
                if isinstance(assignment, ast.Assign):
                    for target in assignment.targets:
                        if isinstance(target, ast.Name):
                            result[target.id] = assignment.value
    return result


def discover_models():
    for _ in range(len(REGISTRY)):
        changed = False
        for key, item in REGISTRY.items():
            if key in MODELS:
                continue
            bases = [ast.unparse(x) for x in item['node'].bases]
            resolved = [resolve(base, item['module']) for base in bases]
            relational = any(base in {'models.Model', 'Model'} for base in bases) or any(
                base in MODELS and MODELS[base]['storage_family'] == 'relational' for base in resolved)
            document = any(base.split('.')[-1] in DOCUMENT_BASES for base in bases) or any(
                base in MODELS and MODELS[base]['storage_family'] == 'document' for base in resolved)
            if not (relational or document):
                continue
            # Django ORM's own Model infrastructure is not an application table.
            if key == 'django.db.models.base.Model':
                continue
            meta = meta_values(item)
            MODELS[key] = {**item, 'base_names': bases, 'resolved_bases': resolved,
                           'storage_family': 'relational' if relational else 'document',
                           'meta': meta, 'abstract': literal(meta.get('abstract'), False),
                           'proxy': literal(meta.get('proxy'), False)}
            changed = True
        if not changed:
            break
    # The swapped standard User is source-visible but never a second installed user table.
    for key, model in MODELS.items():
        model['swapped'] = key == 'django.contrib.auth.models.User'


def field_call(node):
    if not isinstance(node, (ast.Assign, ast.AnnAssign)) or not isinstance(node.value, ast.Call):
        return None
    kind = ast.unparse(node.value.func).split('.')[-1]
    if kind.endswith('Field') or kind in RELATIONS or kind in {
        'Keyword', 'Text', 'Date', 'Integer', 'Long', 'Boolean', 'Object', 'Nested', 'Float',
        'Double', 'Short', 'Byte', 'Ip', 'mapped_field'}:
        return kind
    return None


def declaration_name(node):
    target = node.target if isinstance(node, ast.AnnAssign) else node.targets[0]
    return target.id if isinstance(target, ast.Name) else None


def normalize_type(kind, annotation=None):
    if annotation:
        text = ast.unparse(annotation)
        if text in {'str', 'int', 'bool', 'float', 'datetime', 'datetime.datetime'}:
            return {'family': {'str': 'text', 'int': 'integer', 'bool': 'boolean',
                               'float': 'floating', 'datetime': 'timestamp',
                               'datetime.datetime': 'timestamp'}[text], 'annotation': text}
        return {'family': 'annotated', 'annotation': text}
    if kind in RELATIONS:
        return {'family': 'relationship', 'constructor': kind}
    if any(x in kind for x in ('Integer', 'AutoField', 'BigAuto', 'SmallAuto')) or kind in {'Long', 'Short', 'Byte', 'OrderWrt'}:
        family = 'integer'
    elif 'Boolean' in kind:
        family = 'boolean'
    elif 'JSON' in kind or kind in {'Object', 'Nested'}:
        family = 'json-document'
    elif any(x in kind for x in ('DateTime', 'Date', 'TimeField', 'Yearmonth')):
        family = 'timestamp'
    elif any(x in kind for x in ('Decimal',)):
        family = 'exact-number'
    elif any(x in kind for x in ('Float', 'Double')):
        family = 'floating'
    elif 'Array' in kind:
        family = 'array'
    elif 'Binary' in kind:
        family = 'bytes'
    elif 'File' in kind or 'Image' in kind:
        family = 'provider-file'
    elif 'UUID' in kind:
        family = 'uuid'
    elif 'IPAddress' in kind:
        family = 'ip-address'
    elif 'TimeZone' in kind:
        family = 'time-zone'
    elif kind in {'CharField', 'TextField', 'URLField', 'EmailField', 'AutoSlugField',
                  'LowercaseCharField', 'LowercaseEmailField', 'EncryptedTextField', 'Keyword', 'Text'}:
        family = 'text'
    else:
        family = 'custom-field'
    result = {'family': family, 'constructor': kind}
    if 'Encrypted' in kind:
        result['realization'] = 'application encryption at rest'
    if kind.startswith('Lowercase'):
        result['normalization'] = 'lowercase'
    return result


def target_model(node, item):
    if node is None:
        return None, None
    if isinstance(node, ast.Constant) and isinstance(node.value, str):
        name = node.value
        if name == 'self':
            return item['key'], name
        if name == 'auth.User':
            return 'osf.models.user.OSFUser', name
        if name.count('.') == 1:
            app, cls = name.split('.')
            if app == 'osf':
                return resolve(name, item['module']) or resolve(cls, 'osf.models'), name
            if app.startswith('addons_'):
                return resolve(cls, 'addons.' + app[7:] + '.models'), name
        return resolve(name, item['module']) or resolve(name, 'osf.models'), name
    name = ast.unparse(node)
    return resolve(name, item['module']), name


def own_fields(item):
    result = {}
    for node in item['node'].body:
        kind = field_call(node)
        if not kind and not (item['storage_family'] == 'document' and isinstance(node, ast.AnnAssign)):
            continue
        name = declaration_name(node)
        if not name:
            continue
        call = node.value if isinstance(node.value, ast.Call) else None
        options = {x.arg: x.value for x in call.keywords} if call else {}
        annotation = node.annotation if isinstance(node, ast.AnnAssign) else None
        if annotation and 'ClassVar' in ast.unparse(annotation):
            continue
        fact = {'name': name, 'type': normalize_type(kind or 'annotation', annotation if item['storage_family'] == 'document' else None),
                'nullable': literal(options.get('null'), False),
                'optional': literal(options.get('blank'), False),
                'primary_key': literal(options.get('primary_key'), False),
                'generation': {'auto_created': literal(options.get('auto_created'), False),
                               'auto_now': literal(options.get('auto_now'), False),
                               'auto_now_add': literal(options.get('auto_now_add'), False)},
                'default': expression(options.get('default')),
                'options': {k: expression(v) for k, v in options.items()},
                'evidence': [evidence(item, node)], 'origin': item['id'],
                'inherited': False, 'implicit': False, 'persisted': kind not in {'GenericForeignKey', 'GenericRelation'}}
        if annotation:
            fact['python_annotation'] = expression(annotation)
        if 'default_factory' in options:
            fact['default'] = {'kind': 'factory', 'factory': expression(options['default_factory'])}
        elif item['storage_family'] == 'document' and isinstance(node, ast.AnnAssign) and node.value is not None and call is None:
            fact['default'] = expression(node.value)
        fact['database_column'] = literal(options.get('db_column'),
                                         name + '_id' if kind in {'ForeignKey', 'OneToOneField'} else name)
        if kind in RELATIONS:
            arg = call.args[0] if call.args else options.get('to')
            resolved, declared = target_model(arg, item)
            fact['relationship'] = {'kind': kind, 'target_symbol': declared,
                                    'target': MODELS[resolved]['id'] if resolved in MODELS else None,
                                    'target_key': resolved,
                                    'inverse': expression(options.get('related_name')),
                                    'query_inverse': expression(options.get('related_query_name')),
                                    'delete': expression(options.get('on_delete')),
                                    'through': expression(options.get('through')),
                                    'symmetrical': literal(options.get('symmetrical'), declared == 'self'),
                                    'db_constraint': literal(options.get('db_constraint'), True)}
            if kind in {'GenericForeignKey', 'GenericRelation'}:
                fact['relationship']['generic_key_fields'] = [expression(x) for x in call.args]
            if kind == 'ManyToManyField':
                fact['persisted'] = False
                through_key, _ = target_model(options.get('through'), item)
                fact['relationship']['through_target'] = (
                    MODELS[through_key]['id'] if through_key in MODELS else None)
        if call and call.args:
            fact['constructor_arguments'] = [expression(x) for x in call.args]
        if kind == 'ArrayField':
            element = call.args[0] if call.args else options.get('base_field')
            if isinstance(element, ast.Call):
                fact['type']['element'] = normalize_type(ast.unparse(element.func).split('.')[-1])
                fact['type']['element']['options'] = {kw.arg: expression(kw.value) for kw in element.keywords}
        if annotation and item['storage_family'] == 'document':
            fact['nullable'] = 'None' in ast.unparse(annotation)
            fact['optional'] = fact['nullable'] or node.value is not None
        if kind in {'CreationDateTimeField', 'ModificationDateTimeField'}:
            fact['generation']['framework_clock'] = 'creation' if kind == 'CreationDateTimeField' else 'modification'
            fact['evidence'].append({'repository': 'extensions',
                                    'path': 'django_extensions/db/fields/__init__.py',
                                    'line': 421 if kind == 'CreationDateTimeField' else 448})
        result[name] = fact
    return result


def expanded_fields(key, active=None):
    active = set() if active is None else active
    if key in active:
        return {}
    item = MODELS[key]
    result = {}
    for base in reversed(item['resolved_bases']):
        if base in MODELS:
            for name, field in expanded_fields(base, active | {key}).items():
                result[name] = {**copy.deepcopy(field), 'inherited': True}
    result.update(own_fields(item))
    for member in item['node'].body:
        if isinstance(member, ast.Assign) and isinstance(member.value, ast.Constant) and member.value.value is None:
            for target in member.targets:
                if isinstance(target, ast.Name) and target.id in result:
                    result.pop(target.id)
    if item['storage_family'] == 'relational' and not item['abstract'] and not any(
            field['primary_key'] for field in result.values()):
        result['id'] = {'name': 'id', 'type': {'family': 'integer', 'constructor': 'AutoField'},
                        'nullable': False, 'optional': False, 'primary_key': True,
                        'generation': {'auto_created': True}, 'default': None,
                        'options': {}, 'origin': 'django:django/db/models/options.py:Options',
                        'inherited': False, 'implicit': True, 'persisted': True,
                        'evidence': [{'repository': 'django', 'path': 'django/db/models/options.py',
                                      'line': 330, 'rule': 'Django adds an auto primary key absent explicit/inherited PK.'}]}
    if item['storage_family'] == 'relational' and not item['abstract']:
        for base in item['resolved_bases']:
            if base not in MODELS or MODELS[base]['abstract'] or item['proxy'] or is_typed(item):
                continue
            name = MODELS[base]['name'].lower() + '_ptr'
            if name not in result:
                result[name] = {'name': name, 'type': {'family': 'relationship', 'constructor': 'OneToOneField'},
                                'nullable': False, 'optional': False, 'primary_key': True,
                                'generation': {'auto_created': True}, 'default': None, 'options': {},
                                'relationship': {'kind': 'OneToOneField', 'target': MODELS[base]['id'],
                                                 'target_key': base, 'target_symbol': MODELS[base]['name'],
                                                 'inverse': None, 'delete': {'kind': 'symbol', 'name': 'CASCADE'},
                                                 'parent_link': True},
                                'origin': item['id'], 'inherited': False, 'implicit': True,
                                'persisted': True, 'evidence': [{'repository': 'django',
                                  'path': 'django/db/models/base.py', 'line': 279,
                                  'rule': 'Django multi-table parent link'}]}
    if 'order_with_respect_to' in item['meta'] and '_order' not in result:
        result['_order'] = {'name': '_order', 'type': {'family': 'integer', 'constructor': 'OrderWrt'},
                            'nullable': False, 'optional': False, 'primary_key': False,
                            'generation': {'auto_created': True}, 'default': None, 'options': {},
                            'origin': item['id'], 'inherited': False, 'implicit': True,
                            'persisted': True, 'evidence': [evidence(item, item['meta']['order_with_respect_to'])]}
    return result


def is_typed(item):
    pending = list(item['resolved_bases'])
    seen = set()
    while pending:
        base = pending.pop()
        if base in seen:
            continue
        seen.add(base)
        if base == 'typedmodels.models.TypedModel':
            return True
        if base in MODELS:
            pending.extend(MODELS[base]['resolved_bases'])
    return False


def constraints(item, fields):
    result = []
    def add(kind, names, semantics, location):
        result.append({'id': f'{kind}:{len(result)}', 'kind': kind, 'fields': names,
                       'semantics': semantics, 'evidence': [location]})
    for field in fields.values():
        if field['primary_key']:
            add('primary-key', [field['name']], {'unique': True, 'present': True}, field['evidence'][0])
        options = field.get('options', {})
        if field.get('default') is not None:
            add('default', [field['name']], field['default'], field['evidence'][0])
        if any(field.get('generation', {}).values()):
            add('generation', [field['name']], field['generation'], field['evidence'][0])
        if field.get('relationship'):
            add('relationship', [field['name']], field['relationship'], field['evidence'][0])
        if field['type'].get('realization') or field['type'].get('normalization'):
            add('custom-realization', [field['name']], field['type'], field['evidence'][0])
        if field['type'].get('constructor') == 'NonNaiveDateTimeField':
            add('timezone-awareness', [field['name']], {'requirement': 'timezone offset required'}, field['evidence'][0])
        if field['type'].get('element', {}).get('options'):
            add('element-validation', [field['name']], field['type']['element']['options'], field['evidence'][0])
        if literal_value(options.get('unique')) is True:
            add('unique', [field['name']], {'nulls': 'backend-default'}, field['evidence'][0])
        if literal_value(options.get('db_index')) is True:
            add('index', [field['name']], {'kind': 'field-index'}, field['evidence'][0])
        for option, kind in [('max_length', 'length'), ('max_digits', 'precision'),
                             ('decimal_places', 'scale'), ('choices', 'domain'), ('validators', 'validation')]:
            if option in options:
                add(kind, [field['name']], options[option], field['evidence'][0])
        if field['type'].get('constructor', '').startswith('Positive'):
            add('nonnegative', [field['name']], {'minimum': 0}, field['evidence'][0])
        if field.get('relationship') and field['relationship']['kind'] == 'OneToOneField':
            add('unique', [field['name']], {'relationship': 'one-to-one'}, field['evidence'][0])
    for name, value in item['meta'].items():
        if name in {'unique_together', 'index_together'}:
            groups = literal(value)
            if groups:
                if isinstance(groups[0], str):
                    groups = [groups]
                for group in groups:
                    add('unique' if name == 'unique_together' else 'index', list(group),
                        {'origin': name}, evidence(item, value))
            else:
                add('dynamic-meta-' + name, [], expression(value), evidence(item, value))
        elif name in {'constraints', 'indexes'}:
            entries = value.elts if isinstance(value, (ast.List, ast.Tuple)) else [value]
            for entry in entries:
                opts = {x.arg: x.value for x in entry.keywords} if isinstance(entry, ast.Call) else {}
                kind = ast.unparse(entry.func).split('.')[-1] if isinstance(entry, ast.Call) else name
                names = literal(opts.get('fields'), [])
                add('unique' if kind == 'UniqueConstraint' else 'check' if kind == 'CheckConstraint' else 'index',
                    names, expression(entry), evidence(item, entry))
        elif name in {'order_with_respect_to', 'ordering', 'db_table', 'managed', 'swappable',
                      'default_related_name', 'db_tablespace', 'required_db_vendor'}:
            add('storage-' + name, [], expression(value), evidence(item, value))
    for member in item['node'].body:
        if isinstance(member, (ast.Assign, ast.AnnAssign)) and declaration_name(member) == 'UNIQUE_TOGETHER_FIELDS':
            add('document-id-domain', list(literal(member.value, [])),
                {'identity_derivation': 'django-elasticsearch-metrics deterministic document identity',
                 'declared_components': expression(member.value)}, evidence(item, member))
    return result


def literal_value(value):
    return value.get('value') if isinstance(value, dict) and value.get('kind') == 'literal' else None


def repository_fact(repo, root):
    revision = subprocess.check_output(['git', '-C', str(root), 'rev-parse', 'HEAD'], text=True).strip()
    url = subprocess.check_output(['git', '-C', str(root), 'remote', 'get-url', 'origin'], text=True).strip()
    license_paths = [path.name for path in root.iterdir() if path.is_file() and
                     path.name.lower().startswith(('license', 'copying'))]
    return {'id': repo, 'url': url, 'revision': revision,
            'licenses': [{'path': name, 'sha256': hashlib.sha256((root / name).read_bytes()).hexdigest()}
                         for name in sorted(license_paths)]}


def snake_identifier(value):
    return re.sub('[^A-Za-z0-9_]', '_', value)


def typed_owner(key):
    item = MODELS[key]
    candidates = [base for base in item['resolved_bases']
                  if base in MODELS and not MODELS[base]['abstract'] and is_typed(MODELS[base])]
    return typed_owner(candidates[0]) if candidates else key


def implicit_associations(output):
    by_key = {model['_key']: model for model in output}
    additions = []
    seen = set()
    for model in output:
        if model['storage']['family'] != 'relational' or model['abstract'] or model['storage']['swapped']:
            continue
        for field in model['fields']:
            relation = field.get('relationship')
            if not relation or relation['kind'] != 'ManyToManyField' or relation['through']:
                continue
            owner = typed_owner(model['_key']) if model['storage']['typed_shared_storage'] else model['_key']
            pair = (owner, field['name'])
            if pair in seen:
                continue
            seen.add(pair)
            target = relation['target_key']
            if target not in by_key:
                continue
            target_model = by_key[target]
            owner_model = by_key[owner]
            from_name = owner_model['name'].lower()
            to_name = target_model['name'].lower()
            if owner == target:
                from_name = 'from_' + from_name
                to_name = 'to_' + to_name
            identity = owner_model['id'] + '#m2m:' + field['name']
            location = field['evidence'][0]
            fields = [{'name': 'id', 'type': {'family': 'integer', 'constructor': 'AutoField'},
                       'nullable': False, 'optional': False, 'primary_key': True,
                       'generation': {'auto_created': True}, 'default': None, 'options': {},
                       'origin': identity, 'inherited': False, 'implicit': True,
                       'persisted': True, 'evidence': [location]}]
            for name, related in [(from_name, owner_model), (to_name, target_model)]:
                fields.append({'name': name, 'type': {'family': 'relationship', 'constructor': 'ForeignKey'},
                               'nullable': False, 'optional': False, 'primary_key': False,
                               'generation': {}, 'default': None, 'options': {},
                               'origin': identity, 'inherited': False, 'implicit': True,
                               'persisted': True, 'evidence': [location],
                               'relationship': {'kind': 'ForeignKey', 'target': related['id'],
                                                'target_key': related['_key'], 'inverse': None,
                                                'delete': {'kind': 'symbol', 'name': 'CASCADE'}}})
            additions.append({'id': identity, 'name': model['name'] + '_' + field['name'],
                              'repository': owner_model['repository'], 'path': owner_model['path'],
                              'line': location['line'], 'kind': 'implicit-association',
                              'storage': {'family': 'relational', 'proxy': False,
                                          'typed_shared_storage': False, 'swapped': False,
                                          'authority': 'Django create_many_to_many_intermediary_model'},
                              'abstract': False, 'bases': [], 'fields': fields,
                              'constraints': [
                                  {'id': 'primary-key:0', 'kind': 'primary-key', 'fields': ['id'],
                                   'semantics': {'implicit': True}, 'evidence': [location]},
                                  {'id': 'unique:1', 'kind': 'unique', 'fields': [from_name, to_name],
                                   'semantics': {'unconditional': True, 'framework_join_pair': True},
                                   'evidence': [location]}],
                              '_key': owner + '#m2m:' + field['name']})
            field['relationship']['implicit_association'] = identity
    return additions


def add_inverse_facts(output):
    by_id = {model['id']: model for model in output}
    pending = []
    for model in output:
        if model['abstract'] or model['kind'] == 'implicit-association':
            continue
        for field in model['fields']:
            rel = field.get('relationship')
            if not rel or rel.get('kind') not in {'ForeignKey', 'OneToOneField', 'ManyToManyField'}:
                continue
            target = by_id.get(rel.get('target'))
            if not target:
                continue
            declared = literal_value(rel.get('inverse'))
            if declared == '+' or (isinstance(declared, str) and declared.endswith('+')):
                rel['inverse_suppressed'] = True
                continue
            app_label = 'addons_' + model['path'].split('/')[1] if model['path'].startswith('addons/') else 'osf'
            if model['repository'] != 'osf.io':
                app_label = model['path'].split('/')[2] if model['path'].startswith('django/contrib/') else model['path'].split('/')[0]
            inverse = declared or model['name'].lower() + ('' if rel['kind'] == 'OneToOneField' else '_set')
            inverse = inverse.replace('%(app_label)s', app_label).replace('%(class)s', model['name'].lower())
            rel['resolved_inverse'] = inverse
            pending.append((target, {'name': inverse, 'type': {'family': 'relationship', 'constructor': 'ReverseRelation'},
                                    'nullable': rel['kind'] == 'OneToOneField', 'optional': True,
                                    'primary_key': False, 'generation': {}, 'default': None, 'options': {},
                                    'origin': model['id'] + ':' + field['name'], 'inherited': False,
                                    'implicit': True, 'persisted': False, 'evidence': field['evidence'],
                                    'relationship': {'kind': 'ReverseRelation', 'target': model['id'],
                                                     'target_key': model['_key'],
                                                     'forward_field': field['name'],
                                                     'cardinality': 'one' if rel['kind'] == 'OneToOneField' else 'many',
                                                     'inverse': {'kind': 'literal', 'value': field['name']}}}))
    for target, field in pending:
        if not any(existing['name'] == field['name'] for existing in target['fields']):
            target['fields'].append(field)
        else:
            # Some polymorphic classes intentionally share a reverse descriptor name.
            existing = next(existing for existing in target['fields'] if existing['name'] == field['name'])
            existing.setdefault('additional_reverse_origins', []).append(field['origin'])


def contracts_inventory():
    result = []
    persistent_actions = {'filter', 'exclude', 'get', 'create', 'get_or_create', 'update_or_create',
                          'save', 'delete', 'update', 'bulk_create', 'bulk_update', 'select_for_update',
                          'index', 'search', 'aggregate', 'refresh_from_db', 'execute', 'commit'}
    def visit(item, members, owner=None):
        for node in members:
            if isinstance(node, ast.ClassDef):
                visit(item, node.body, node.name)
            elif isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
                calls = [ast.unparse(child.func) for child in ast.walk(node) if isinstance(child, ast.Call)]
                decorators = [ast.unparse(child.func if isinstance(child, ast.Call) else child)
                              for child in node.decorator_list]
                job = any('task' in name.lower() for name in decorators)
                class_model = item['module'] + '.' + str(owner) in MODELS
                relevant = sorted({name for name in calls if name.split('.')[-1] in persistent_actions and
                                   (class_model or '.objects.' in name or name.startswith(('client(', 'self.search', 'cls.search')) or
                                    item['module'].startswith(('website.search', 'osf.metrics')))})
                provider = item['module'].startswith('addons.') and any(
                    token in node.name for token in ('waterbutler', 'serialize', 'storage', 'authorize', 'credentials', 'archive', 'file_tree'))
                if not (relevant or job or provider):
                    continue
                args = [*node.args.posonlyargs, *node.args.args, *node.args.kwonlyargs]
                result.append({'id': item['repo'] + ':' + item['path'] + ':' +
                               '.'.join(x for x in [owner, node.name] if x),
                               'kind': 'job' if job else 'provider' if provider else
                               'mutation' if any(name.split('.')[-1] in {'save', 'delete', 'update', 'create', 'bulk_create', 'commit', 'index'}
                                                 for name in relevant) else 'query',
                               'repository': item['repo'], 'path': item['path'], 'line': node.lineno,
                               'signature': {'name': node.name, 'owner': owner,
                                             'parameters': [{'name': arg.arg, 'annotation': expression(arg.annotation)} for arg in args],
                                             'varargs': node.args.vararg.arg if node.args.vararg else None,
                                             'kwargs': node.args.kwarg.arg if node.args.kwarg else None,
                                             'defaults': [expression(x) for x in node.args.defaults],
                                             'keyword_defaults': [expression(x) for x in node.args.kw_defaults]},
                               'roles': {'persistence_operations': relevant, 'decorators': decorators,
                                         'provider_boundary': provider, 'model_method': class_model},
                               'implementation_boundary': 'Host retains guards, transactions, signals, remote effects and errors.'})
    for item in FILES.values():
        visit(item, item['node'].body)
    return result


def migration_inventory():
    result = []
    files = []
    for repo, root in ROOTS.items():
        if repo == 'elasticsearch':
            continue
        starts = [root / 'osf', root / 'addons'] if repo == 'osf.io' else [root]
        for start in starts:
            for path in sorted(start.rglob('migrations/*.py')):
                if '/tests/' in str(path) or '/.source-dependencies/' in str(path.relative_to(root)):
                    continue
                tree = ast.parse(path.read_text())
                if not any(isinstance(node, ast.ClassDef) and node.name == 'Migration' for node in tree.body):
                    continue
                relative = path.relative_to(root).as_posix()
                operations = []
                for node in ast.walk(tree):
                    if not isinstance(node, ast.Call):
                        continue
                    function = ast.unparse(node.func)
                    if not function.startswith('migrations.'):
                        continue
                    opts = {kw.arg: kw.value for kw in node.keywords}
                    operations.append({'operation': function.split('.')[-1], 'line': node.lineno,
                                       'model': literal(opts.get('model_name'), literal(opts.get('name'))),
                                       'field': literal(opts.get('name')) if 'model_name' in opts else None,
                                       'facts': {name: expression(value) for name, value in opts.items()
                                                 if name in {'name', 'model_name', 'fields', 'field', 'options', 'constraint', 'index', 'bases'}}})
                result.append({'repository': repo, 'path': relative,
                               'sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
                               'operations': operations,
                               'authority': 'Shipped migration graph, not executed or replayed.'})
                files.append((repo, relative))
    return result


def enum_inventory():
    result = []
    for item in FILES.values():
        for node in ast.walk(item['node']):
            if not isinstance(node, ast.ClassDef):
                continue
            bases = [ast.unparse(base) for base in node.bases]
            if not any(base.split('.')[-1] in {'Enum', 'IntEnum', 'IntFlag', 'TextChoices', 'IntegerChoices', 'Choices'}
                       for base in bases):
                continue
            members = []
            for member in node.body:
                if isinstance(member, (ast.Assign, ast.AnnAssign)):
                    name = declaration_name(member)
                    if name and not name.startswith('_'):
                        members.append({'name': name, 'value': expression(member.value),
                                        'evidence': evidence(item, member)})
            result.append({'id': item['repo'] + ':' + item['path'] + ':' + node.name,
                           'name': node.name, 'repository': item['repo'], 'path': item['path'],
                           'line': node.lineno, 'bases': bases, 'members': members})
    return result


def dictionary_shapes():
    """Retain known public search document construction keys and nested object shapes."""
    result = []
    item = FILES.get(('osf.io', 'website/search/elastic_search.py'))
    if not item:
        return result
    for function in item['node'].body:
        if not isinstance(function, ast.FunctionDef) or not function.name.startswith(('serialize_', 'update_file', 'update_user', 'update_institution')):
            continue
        dictionaries = [node for node in ast.walk(function) if isinstance(node, ast.Dict)]
        if not dictionaries:
            continue
        def shape(node):
            output = []
            for key, value in zip(node.keys, node.values):
                name = literal(key)
                if isinstance(name, str):
                    fact = {'name': name, 'value_expression': expression(value),
                            'evidence': evidence(item, key)}
                    if isinstance(value, ast.Dict):
                        fact['nested_shape'] = shape(value)
                    elif isinstance(value, (ast.ListComp, ast.GeneratorExp)) and isinstance(value.elt, ast.Dict):
                        fact['element_shape'] = shape(value.elt)
                    output.append(fact)
            return output
        result.append({'id': item['repo'] + ':' + item['path'] + ':' + function.name + '#document-shapes',
                       'repository': item['repo'], 'path': item['path'], 'line': function.lineno,
                       'function': function.name,
                       'object_shapes': [{'line': node.lineno, 'fields': shape(node)} for node in dictionaries],
                       'dynamic_keys': [{'line': node.lineno, 'key_expression': expression(node.slice)}
                                        for node in ast.walk(function) if isinstance(node, ast.Subscript) and
                                        isinstance(node.ctx, ast.Store)],
                       'storage': 'Elasticsearch derived search document',
                       'mapping_limit': 'Expressions identify provenance; application transformations remain host contracts.'})
    return result


def main():
    register()
    discover_models()
    output = []
    for key, item in sorted(MODELS.items()):
        fields = expanded_fields(key)
        owner = typed_owner(key) if is_typed(item) else key
        storage = {'family': item['storage_family'], 'proxy': item['proxy'] or owner != key,
                   'typed_shared_storage': is_typed(item), 'swapped': item['swapped'],
                   'owner': MODELS[owner]['id'],
                   'authority': 'Django migrations' if item['storage_family'] == 'relational' else 'Elasticsearch document mapping'}
        output.append({'id': item['id'], 'name': item['name'], 'repository': item['repo'],
                       'path': item['path'], 'line': item['node'].lineno,
                       'kind': 'abstract-model' if item['abstract'] else 'document' if item['storage_family'] == 'document' else 'model',
                       'storage': storage, 'abstract': item['abstract'],
                       'bases': [{'symbol': name, 'resolved': MODELS[target]['id'] if target in MODELS else None}
                                 for name, target in zip(item['base_names'], item['resolved_bases'])],
                       'fields': list(fields.values()), 'constraints': constraints(item, fields),
                       '_key': key})
    by_identity = {model['id']: model for model in output}
    for model in list(output):
        owner_id = model['storage']['owner']
        if not model['storage']['typed_shared_storage'] or owner_id == model['id']:
            continue
        owner = by_identity[owner_id]
        for field in model['fields']:
            if field['persisted'] and not any(existing['name'] == field['name'] for existing in owner['fields']):
                contributed = copy.deepcopy(field)
                contributed['contributed_by_typed_subclass'] = model['id']
                owner['fields'].append(contributed)
        owner['constraints'] = constraints(MODELS[owner['_key']], {field['name']: field for field in owner['fields']})
        model['storage']['discriminator'] = {
            'field': 'type', 'value': 'osf.' + model['name'].lower(),
            'evidence': {'repository': 'typedmodels', 'path': 'typedmodels/models.py', 'line': 164}}
    output.extend(implicit_associations(output))
    add_inverse_facts(output)
    migrations = migration_inventory()
    contracts = contracts_inventory()
    enums = enum_inventory()
    documents = dictionary_shapes()
    data = {'schema': 'garns.public-inventory.v1', 'application': 'osf',
            'source_repositories': [repository_fact(repo, root) for repo, root in ROOTS.items()],
            'discovery': {'roots': ['all shipped osf.io Python modules', *DEPENDENCY_ROOTS.keys()],
                          'method': 'Python AST model inheritance/import graph and declarative field inspection; no upstream execution.',
                          'exclusions': sorted(EXCLUDED),
                          'files_parsed': len(FILES), 'classes_inspected': len(REGISTRY)},
            'models': output, 'contracts': contracts, 'enums': enums,
            'derived_search_documents': documents,
            'migration_authority': migrations,
            'external_dependencies': [
                {'repository': name, 'source_roots': paths,
                 'role': 'Persisted declarations or inherited fields used by configured OSF apps.',
                 'execution': 'Reference-only; no application/framework imports, installs or migrations run.'}
                for name, paths in DEPENDENCY_ROOTS.items()],
            'survey_limitations': [
                'Static source inventory; migrations are catalogued, not replayed against PostgreSQL.',
                'Typed-model subclasses share owner storage. Logical subtype records do not denote separate tables.',
                'Known JSON/search object keys are retained separately; dynamic payloads remain explicit mapping gaps.',
                'Application/framework query and mutation bodies remain host contracts, not GARNS implementations.']}
    (HERE / 'inventory.json').write_text(json.dumps(data, indent=2) + '\n')
    print('models', len(output), 'fields', sum(len(m['fields']) for m in output),
          'constraints', sum(len(m['constraints']) for m in output))
    print('families', Counter(m['storage']['family'] for m in output))


if __name__ == '__main__':
    main()
