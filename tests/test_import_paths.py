"""Import filename spelling is independent of host path conventions."""
import json
from pathlib import Path
import tempfile
import unittest

from garns import parser as syntax
from garns._snapshot import snapshots, load


class ImportPathTests(unittest.TestCase):
    def link(self, source):
        path = Path('/virtual/main.garns')
        document = syntax.parse_document(source, str(path))
        return snapshots({path: document}).check()

    def test_linker_rejects_backslashes_before_missing_import_lookup(self):
        for literal in (json.dumps('lib\\types.garns'), r'"lib\u005ctypes.garns"'):
            for source in (f'import {literal} as Types', f'deployment D {{import {literal} as Types}}'):
                with self.subTest(source=source):
                    diagnostics = self.link(source)['diagnostics']
                    self.assertEqual([d['code'] for d in diagnostics], ['E_IMPORT_PATH'])
                    self.assertIn('forward slashes', diagnostics[0]['message'])
                    self.assertGreaterEqual(diagnostics[0]['line'], 1)
                    self.assertGreaterEqual(diagnostics[0]['column'], 1)

    def test_loader_rejects_invalid_import_without_trying_to_load_it(self):
        with tempfile.TemporaryDirectory() as directory:
            main = Path(directory) / 'main.garns'
            main.write_text('import "lib\\\\types.garns" as Types', encoding='utf-8')
            report = load([main]).check()
            self.assertEqual(report['files'], 1)
            self.assertEqual([d['code'] for d in report['diagnostics']], ['E_IMPORT_PATH'])
            self.assertEqual(Path(report['diagnostics'][0]['file']), main.resolve())

    def test_forward_slash_relative_import_keeps_its_existing_meaning(self):
        with tempfile.TemporaryDirectory() as directory:
            app = Path(directory) / 'app'
            lib = Path(directory) / 'lib'
            app.mkdir()
            lib.mkdir()
            main = app / 'main.garns'
            target = lib / 'types.garns'
            main.write_text('import "../lib/types.garns" as Types select {Item}', encoding='utf-8')
            target.write_text('export module Item {}', encoding='utf-8')
            docs = load([main])
            self.assertEqual(docs.check()['files'], 2)
            self.assertEqual(docs.check()['diagnostics'], [])
            self.assertEqual(set(docs.analyze(str(main.resolve()))['input_files']),
                             {str(main.resolve()), str(target.resolve())})
