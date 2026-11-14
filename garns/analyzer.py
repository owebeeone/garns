"""Analyze mainBuild and mainDeployment in one GARNS entry file."""
import json
from pathlib import Path

from .diagnostics import (DiagnosticArgumentParser, DiagnosticFormat, add_diagnostic_option,
                          emit, location, record)
from .frontend.loader import load
from .native_services import NativeServiceUnavailable, SnapshotPathError, _canonical_documents


def _analyze_snapshot(documents, entry):
    """Use the production frontend until native analysis parity is established."""
    from .frontend.analysis import analyze as analyze_frontend

    return analyze_frontend(documents, entry)


def analyze(documents, entry):
    """Analyze snapshots using the established canonical filesystem paths."""
    return _analyze_snapshot(_canonical_documents(documents), Path(entry).resolve())


def main(argv=None):
    parser = DiagnosticArgumentParser(description=__doc__)
    add_diagnostic_option(parser)
    parser.add_argument('entry', type=Path, nargs='?', default=Path('main.garns'))
    parser.add_argument('--json', action='store_true')
    parser.add_argument('--cache-dir', type=Path)
    parser.add_argument('--write-renamer-proposals', action='store_true',
                        help='write review proposals to new files; never overwrite existing files')
    args = parser.parse_args(argv)
    output_format = DiagnosticFormat(args.diagnostic_format)
    entry = args.entry.resolve()
    if not entry.is_file():
        emit([record('E_ANALYZE_ENTRY', 'analysis requires an entry file', entry)], output_format)
        return 2
    try:
        documents, errors = load([entry], args.cache_dir)
        if errors:
            emit([getattr(error, 'diagnostic', None) or record('E_INPUT', str(error))
                  for error in errors], output_format)
            return 2
        report = analyze(documents, entry)
        if args.write_renamer_proposals:
            from .renamers.writer import write_proposals
            try:
                report['written_renamer_proposals'] = write_proposals(
                    report['renamer_proposals'], documents)
            except (OSError, ValueError) as error:
                report['diagnostics'].append(dict(code='E_RENAMER_OUTPUT', message=str(error),
                    file=str(entry), line=1, column=1, related=[]))
                report['complete'] = report['passed'] = False
    except SnapshotPathError as error:
        emit([record("E_CST_FORMAT", str(error))], output_format)
        return 2
    except NativeServiceUnavailable as error:
        emit([record('E_NATIVE_UNAVAILABLE', str(error))], output_format)
        return 2
    except Exception as error:
        emit([record('E_INTERNAL', f'{type(error).__name__}: {error}')], output_format)
        return 2
    diagnostics = [record(d['code'], d['message'], d['file'], d['line'], d['column'],
                         related=[dict(location=location(n.get('file'), n.get('line'),
                                                        n.get('column')),
                                       message='declaration '+str(n.get('declaration', '')))
                                  for n in d['related']]) for d in report['diagnostics']]
    diagnostics.extend(group['diagnostic'] for group in report['reference_groups'])
    if not report['diagnostics'] and not report['complete']:
        diagnostics.extend(record('E_INCOMPLETE', 'unresolved compile-time obligation: '+
                                  o['parameter']+'.'+o['member'], o['file'], o['line'])
                           for o in report['dependent_obligations'])
    if args.json:
        print(json.dumps(report, indent=2))
    emit(diagnostics, output_format)
    if not args.json and output_format is DiagnosticFormat.HUMAN:
        errors = sum(d['severity'] == 'error' for d in diagnostics)
        warnings = sum(d['severity'] == 'warning' for d in diagnostics)
        print(f"{len(report['analysis_targets'])} targets; {report['files']} files; "
              f"{errors} errors; {warnings} warnings; complete={report['complete']}; "
              f"coverage_complete={report['coverage_complete']}")
    if report['diagnostics'] or (report['complete'] and not report['coverage_complete']):
        return 1
    return 0 if report['complete'] else 3
