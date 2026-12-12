"""Synthetic R7, R12 and R20 observations on the frozen resolver.

The old answers establish source reachability. They cannot establish the cost
of the separate kernel model or decide expected results for a new engine.
"""
import argparse
from pathlib import Path
from exits.check import probe_case, replay


def program(depth, index, deltas, amount):
    lists = [f"value L{i}:list[Integer]" for i in range(depth + 1)]
    inputs = ["[1]"] * len(lists)
    lists.extend(f"value D{i}:Integer" for i in range(deltas))
    inputs.extend([str(amount)] * deltas)
    layers = ["alias Layer0[value i:Integer]=L0[i]"]
    for level in range(1, depth + 1):
        variable = f"index{level}"
        passed = variable if not deltas else f"{variable}+D{(level - 1) % deltas}"
        layers.append(f"alias Layer{level}[value {variable}:Integer]="
                      f"Bag[Layer{level-1}[{passed}],L{level}[{variable}]]")
    return (
        f"module Bag[...Xs] {{}} module Outer[{','.join(lists)}] {{ {' '.join(layers)} "
        "public module Pick[value N:Integer] {public alias Result=Text} "
        f"specialize[value N:Integer] module Pick[N] requires supports(Layer{depth}[N]) "
        f"{{public alias Result=Integer}} public alias Result=Pick[{index}].Result }} "
        f"module Test {{alias A=Outer[{','.join(inputs)}].Result}}"
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--oracle", type=Path, required=True)
    oracle = parser.parse_args().oracle
    scripts = 0
    for depth in (1, 3, 5):
        for deltas in sorted({0, 1, depth}):
            for index, amount in [(0, 0), (2, 0)] + ([(0, 2)] if deltas else []):
                source = program(depth, index, deltas, amount)
                case = probe_case(source)
                case["rule"] = "R7"
                expected = "Text" if index or amount else "Integer"
                target = (f'target=Nominal(symbol=Sym(path="{expected}",'
                          'kind=builtin_type,at=builtin),category=type))')
                for order, (obs,) in replay(oracle, case):
                    if obs["dependent"] or not obs["result"].get("term", "").endswith(target):
                        raise ValueError((source, order, expected, obs))
                scripts += 1
    print(f"R7 nested alias controls verified in {scripts} cold and warm scripts.")


if __name__ == "__main__":
    main()
