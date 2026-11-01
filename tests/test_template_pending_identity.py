"""Authored open-member identity proof, independent of observer snapshots."""
import unittest

from tools.template_pending_identity import builtin, projection


class PendingIdentityTests(unittest.TestCase):
    def request(self, argument="7"):
        source = ("module Pick[value N:Integer] {} module Outer[value Flag:Boolean] {"
                  "public module Pick[value N:Integer] {public alias Result=Integer} "
                  f"public alias Result=Pick[{argument}].Result}} "
                  "module Test {public alias Open=Outer.Result}")
        return {"alias": "Open", "files": [{"source": source, "stable": "<virtual>/pending.garns"}]}

    def test_owned_family_and_alias_offsets_are_independent_of_homonyms(self):
        request = self.request()
        source, file = request["files"][0]["source"], request["files"][0]["stable"]
        result = projection(request)
        family = f"{file}:{source.index('module Pick', 1)}:module:Pick"
        alias = f"{file}:{source.index('alias Result=Pick')}:name_alias:Result"
        self.assertEqual({"resolved_identity": {"member": "Result", "receiver": {"pending_application": {
            "family": [family, [], False, [], [], None], "segments": [{"known": [
                {"constant": {"kind": "integer", "value": "7"}, "type": builtin("Integer")}]}]}}},
            "authored_identity": [alias, [], False, [], [], None]}, result)

    def test_builtin_and_boolean_arguments_remain_distinct(self):
        for text, expected in [("Integer", builtin("Integer")),
                               ("true", {"constant": {"kind": "boolean", "value": True}, "type": builtin("Boolean")})]:
            result = projection(self.request(text))
            self.assertEqual([expected], result["resolved_identity"]["receiver"]["pending_application"]["segments"][0]["known"])

    def test_bound_outer_and_nonliteral_arguments_are_outside_this_proof(self):
        for old, new in [("Outer.Result", "Outer[true].Result"), ("Pick[7]", "Pick[Missing]"),
                         ("Pick[7]", "Pick[1+2]"), ("Pick[7]", "Pick[1,2]")]:
            request = self.request()
            request["files"][0]["source"] = request["files"][0]["source"].replace(old, new)
            with self.subTest(new=new), self.assertRaises(ValueError):
                projection(request)


if __name__ == "__main__":
    unittest.main()
