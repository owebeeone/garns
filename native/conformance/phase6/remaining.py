"""Verify 93 independent semantic predictions and optionally replay current Rust."""
import argparse
from copy import deepcopy
import json
from pathlib import Path
from admissions import projected, replay
from assessment import audit, nominal
from review import CASES, require
from semantic_depth import limits
from semantic_graphs import application, graph
from semantic_queries import components, concepts, requirements, templates
from semantic_terms import Source, compare


def verify(i, group, data):
    docs = data["documents"]
    source = Source(docs[0])
    script = data["script"]
    if group == "MODEL":
        nominal(i, data)
        return
    if i <= 18:
        answers = application(i, source, script)
    elif i <= 183:
        answers = concepts(i, source)
    elif i <= 266:
        answers = requirements(source)
    elif i <= 452:
        answers = graph(i, source, docs)
    elif group == "TRACE":
        answers = limits(i, source, data["session"]["max_depth"])
    elif i <= 683:
        answers = components(i, source)
    else:
        answers = templates(i, source)
    compare(script, answers)


def predictions():
    cases = {}
    for line, path, group, _, _ in audit():
        if group == "CORRECT":
            continue
        data = json.loads((CASES / path).read_bytes())
        try:
            verify(int(line), group, data)
        except (ValueError, KeyError, IndexError) as e:
            raise ValueError(f"reviews.tsv {line} {path}: {e}") from e
        cases[path] = data
    require(len(cases) == 93, "Switch coverage")
    return cases


def neighbors(cases):
    """Independent boundary controls in scratch storage, preserving order masks."""
    controls = {}
    for line, path, group, _, _ in audit():
        if group != "TRACE":
            continue
        i = int(line)
        copy = deepcopy(cases[path])
        copy["session"]["max_depth"] -= 1
        budget = copy["session"]["max_depth"]
        answers = limits(i, Source(copy["documents"][0]), budget)
        for step in copy["script"]:
            if step["query"]["alias"] == "A":
                step["expected"]["result"]["error"].update(answers["A"])
        verify(i, group, copy)
        controls[path] = copy
    require(len(controls) == 8, "depth controls")
    return controls


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--runner", type=Path)
    args = parser.parse_args()
    cases = predictions()
    controls = neighbors(cases)
    print("93 matching source predictions")
    if args.runner:
        binary = args.runner.resolve()
        prior = projected()
        require(not prior.keys() & cases.keys(), "overlap")
        replay(binary, prior | cases, "959 Switch scripts")
        replay(binary, controls, "8 neighboring depth controls")
