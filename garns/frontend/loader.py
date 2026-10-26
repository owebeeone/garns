"""Use the supported parser CLI and follow explicit import paths, with content-addressed cache."""
from pathlib import Path
import hashlib
import json
import subprocess
import sys

PARSER = Path(__file__).resolve().parents[1] / 'parser.py'


def load(paths, cache=None):
    pending = []
    for path in paths:
        path = Path(path).resolve()
        if path.is_dir():
            matches = sorted(path.rglob('*.garns'))
            if not matches:
                return {}, [f'{path}: no *.garns files']
            pending.extend((p, None) for p in matches)
        else:
            pending.append((path, None))
    documents, errors = {}, []
    fingerprint = hashlib.sha256(PARSER.read_bytes() +
                                 PARSER.with_name('grammar.lark').read_bytes()).hexdigest()
    while pending:
        path, origin = pending.pop(0)
        path = path.resolve()
        if path in documents:
            continue
        try:
            raw = path.read_bytes()
            key = hashlib.sha256(raw + fingerprint.encode()).hexdigest()
            saved = Path(cache) / (key + '.json') if cache else None
            if saved and saved.exists():
                doc = json.loads(saved.read_text())
            else:
                result = subprocess.run([sys.executable, str(PARSER), '--dump-tree', str(path)],
                                        capture_output=True, timeout=35)
                if result.returncode:
                    errors.append(result.stderr.decode().strip())
                    documents[path] = None
                    continue
                doc = json.loads(result.stdout)
                if saved:
                    saved.parent.mkdir(parents=True, exist_ok=True)
                    saved.write_text(json.dumps(doc))
            assert doc['source_sha256'] == hashlib.sha256(raw).hexdigest()
            doc['file'] = str(path)
            documents[path] = doc
            for node in doc['root']['children']:
                if node.get('node') == 'import_decl':
                    value = next(n['text'] for n in node['children'] if n.get('token') == 'STRING')
                    pending.append((path.parent / json.loads(value), (path, node['span'])))
        except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
            if origin:
                importer, span = origin
                errors.append(f'{importer}:{span["line"]}:{span["column"]}: '
                              f'E_IMPORT_LOAD: {path}: {exc}')
            else:
                errors.append(f'{path}:1:1: input/budget error: {exc}')
            documents[path] = None
    return {p: d for p, d in documents.items() if d}, errors
