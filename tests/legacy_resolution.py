"""Existing private resolver fixtures retained during the consumer migration."""
from pathlib import Path
import unittest

from garns.frontend import Resolver
from garns import parser as syntax


class FrontendTests(unittest.TestCase):
    def resolve(self, sources):
        if isinstance(sources, str):
            sources = {'test.garns': sources}
        docs = {}
        for file, source in sources.items():
            path = Path('/virtual') / file
            docs[path] = syntax.parse_document(source, str(path))
        resolver = Resolver(docs)
        report = resolver.run()
        return resolver, report

    def accepted(self, source):
        resolver, report = self.resolve(source)
        self.assertEqual(report['diagnostics'], [], report['diagnostics'])
        return resolver, report

    def rejected(self, source, code, message=None):
        _, report = self.resolve(source)
        matches = [d for d in report['diagnostics'] if d['code'] == code]
        self.assertTrue(matches, report['diagnostics'])
        self.assertTrue(all(d['line'] >= 1 and d['column'] >= 1 for d in matches))
        if message:
            self.assertTrue(any(message in d['message'] for d in matches), matches)
        return matches
