"""Adjudicate three scheduler_variadics rows over the immutable historical table.

Run with --replay for the full current view. The original review.py command
continues to reproduce the historical 831-case selection.
"""
import argparse
import json
from review import CASES, HERE, replay, require, reviewed, rows


def position(file, column):
    return dict(file=file, line=1, column=column)


def adjudicated():
    table = HERE / "reviews.tsv"
    cases = reviewed(table)  # verifies frozen file identities before projection
    historical = list(rows(table))
    for line, order, suffix in [
        (884, ["A", "Good"], "source_cycles_and_limits_leave_a_reusable_session__1"),
        (886, list("ABCDEF"), "written_module_families_auto_apply_but_captured_families_do_not__0"),
        (887, list("FEDCBA"), "written_module_families_auto_apply_but_captured_families_do_not__1"),
    ]:
        row = historical[line - 2]
        name = f"captured/scheduler_variadics/{suffix}.json"
        require(row["path"] == name and row["decision"] == "GAP" and name not in cases, name)
        data = json.loads((CASES / name).read_bytes())
        steps = data["script"]
        require([step["query"]["alias"] for step in steps] == order, name)
        obs = {alias: step["expected"] for alias, step in zip(order, steps)}
        if line == 884:
            require(data["session"]["max_depth"] == 5, name)
            # A's RHS starts at zero. At depth five the first forbidden
            # body is F's RHS, the G token after "alias F = ".
            column = data["documents"][0]["text"].index("G; public alias G") + 1
            error = obs["A"]["result"]["error"]
            require(column == 132 and error["code"] == "E_ALIAS_LIMIT"
                    and error["related"] == [] and all(error[k] == v
                        for k, v in position("/p/main.garns", column).items()), name)
            require(obs["Good"]["result"]["term"] ==
                    'Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type)', name)
            rule = "LIMIT"
        else:
            # Written/defaulted families auto-apply. Captured M stays a
            # family and fails admission to Take.X. Only D's error changes.
            require(obs["A"] == obs["B"] == obs["F"] and obs["E"]["class"] == obs["A"]["class"]
                    and obs["A"]["result"]["term"] in obs["E"]["result"]["term"], name)
            require('path="M"' in obs["A"]["result"]["term"] and
                    'path="N"' in obs["C"]["result"]["term"] and
                    'path="Integer"' in obs["C"]["result"]["term"] and
                    obs["A"]["class"] != obs["C"]["class"], name)
            error = obs["D"]["result"]["error"]
            require(error["code"] == "E_ARGUMENT_KIND" and error["column"] == 219
                    and error["related"] == [], name)
            file = "main.garns"
            error.update(position(file, 348), related=[position(file, c)
                         for c in (229, 330, 93, 1, 184, 219)],
                         message="Captured family M requires explicit application M[] before capture.")
            rule = "D-23"
        cases[name] = dict(data, status="reviewed", rule=rule)
    require(len(cases) == 834, "unexpected reviewed view")
    print("Current view 834 reviewed, 152 gaps including 27 superseded captures")
    return cases


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--replay", action="store_true")
    options = parser.parse_args()
    cases = adjudicated()
    if options.replay:
        replay(cases)
