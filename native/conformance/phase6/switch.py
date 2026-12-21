"""Switch diagnostic view. Preserve the historical and three-case replays.

Run with --replay to exercise the extended view using the original runner.
The directory follows the scheduler project numbering, independent of the
native migration's Retirement phase.
"""
import argparse
import json

from review import CASES, HERE, replay, require, rows
from variadic import adjudicated


def forwarded_store():
    cases = adjudicated()
    name = "captured/template_sources/expansion_elements_do_not_receive_scalar_auto_application__0.json"
    row = list(rows(HERE / "reviews.tsv"))[927 - 2]
    require(row["path"] == name and row["decision"] == "GAP" and name not in cases, name)
    data = json.loads((CASES / name).read_bytes())
    document, = data["documents"]
    file = document["path"]
    require(file == "/p/main.garns" and data["order"] == "independent", name)
    script = data["script"]
    require([s["query"]["alias"] for s in script] == ["Direct", "Good", "Bad"], name)
    direct, good, bad = [s["expected"] for s in script]
    term = direct["result"]["term"]
    require(direct["class"] == good["class"] and term in good["result"]["term"]
            and 'selected=Sym(path="Uses"' in term and 'selected=Sym(path="Store"' in term
            and 'arguments=[Nominal(symbol=Sym(path="Integer"' in term, name)
    lines = document["text"].splitlines()

    def position(line, column, spelling):
        require(lines[line - 1].startswith(spelling, column - 1), spelling)
        return dict(file=file, line=line, column=column)

    error = bad["result"]["error"]
    forwarding = position(3, 51, "[Xs...]")
    require(error["code"] == "E_ARGUMENT_KIND" and error["related"] == []
            and all(error[k] == v for k, v in forwarding.items()), name)
    error.update(position(4, 122, "Store].Result"),
                 related=[position(4, 1, "module Test"), position(4, 102, "alias Bad"),
                          position(2, 13, "module M"), position(1, 1, "module Store"),
                          position(3, 16, "...Xs"), forwarding],
                 message="Captured family Store requires explicit application Store[] before capture.")
    cases[name] = dict(data, status="reviewed", rule="D-23")
    require(len(cases) == 835, "Switch case count")
    print("Switch view 835 reviewed, 151 gaps including 27 superseded captures")
    return cases


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--replay", action="store_true")
    args = parser.parse_args()
    cases = forwarded_store()
    if args.replay:
        replay(cases)
