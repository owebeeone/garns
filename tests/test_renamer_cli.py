"""Analyzer proposal output through the real import loader and CLI."""
from contextlib import redirect_stdout, redirect_stderr
import io
import json
from pathlib import Path
import tempfile
import unittest

from garns.analyzer import main
from garns._reports import validate_report


class RenamerCLITests(unittest.TestCase):
    def test_read_only_default_explicit_write_and_no_clobber(self):
        with tempfile.TemporaryDirectory() as directory:
            directory = Path(directory).resolve()
            entry = directory/'main.garns'
            config = directory/'names.garns'
            entry.write_text('world App {public record R {id:Integer} '
                             'public resource Rows of R {identity(id) supplied}} '
                             'deployment mainDeployment {create App as app world app '
                             'store main=backend("sqlite","3.46") '
                             'import "names.garns" as P select {Names}}')
            config.write_text('export renamer Names {proposal "out.garns"}')

            def run(write=False):
                out, err = io.StringIO(), io.StringIO()
                with redirect_stdout(out), redirect_stderr(err):
                    code = main([str(entry), '--json', *(
                        ['--write-renamer-proposals'] if write else [])])
                self.assertNotIn('E_INTERNAL', err.getvalue())
                return code, validate_report(json.loads(out.getvalue()), "analysis")

            code, report = run()
            self.assertEqual(code, 1)  # Unmapped entries remain diagnostics.
            self.assertFalse((directory/'out.garns').exists())
            code, report = run(True)
            self.assertEqual(code, 1)
            self.assertEqual(report['written_renamer_proposals'], [str(directory/'out.garns')])
            saved = (directory/'out.garns').read_text()
            self.assertIn('state proposed', saved)
            self.assertIn('state unmapped', saved)
            self.assertIn('mainDeployment.app.Rows.id', saved)
            code, report = run(True)
            self.assertEqual(code, 1)
            self.assertIn('E_RENAMER_OUTPUT', {d['code'] for d in report['diagnostics']})
            self.assertEqual((directory/'out.garns').read_text(), saved)
            self.assertEqual(config.read_text(), 'export renamer Names {proposal "out.garns"}')


if __name__ == '__main__':
    unittest.main()
