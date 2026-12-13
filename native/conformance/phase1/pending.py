"""Synthetic D-17 controls on the frozen resolver. Supply --oracle <garns_oracle_replay>.

These check the pending flag, failure kind or fallback target in both passes.
They do not grant new ledger exceptions or compare complete diagnostic records.
"""
import argparse
from copy import deepcopy
from pathlib import Path
from exits.check import probe_case, replay


def run(oracle, body, expected):
    names = "ABC"[:len(expected)]
    receivers = ["Outer", "Outer[true]", "Outer[false]"]
    queries = [f"public alias {k}={receiver}.Result" for k, receiver in zip(names, receivers)]
    program = f"module Empty {{}} module Outer[value Flag:Boolean] {{ {body} }} module Test {{" + ";".join(queries) + "}"
    case = probe_case(program)
    case["rule"] = "D-17"
    template, = case["script"]
    case["script"] = []
    for name in names:
        item = deepcopy(template)
        prefix = f"alias {name}="
        item["query"].update(alias=name, column=program.index(prefix) + len(prefix) + 1)
        case["script"].append(item)
    for order, observed in replay(oracle, case):
        for name, result, want in zip(names, observed, expected):
            record = result["result"]
            if "error" in record:
                good = not result["dependent"] and record["error"]["code"] == want
            elif want == "pending":
                good = result["dependent"] and bool(record["term"])
            else:
                good = (want == "Text" and not result["dependent"]
                        and record["term"].endswith('target=Nominal(symbol=Sym(path="Text",'
                                                    'kind=builtin_type,at=builtin),category=type))'))
            if not good:
                raise ValueError((order, name, want, result, body))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--oracle", type=Path, required=True)
    oracle = parser.parse_args().oracle
    for op in ["and", "or", "implies"]:
        for rhs, want in [('Empty.NoSuch==1', 'E_MEMBER'), ('1+"x"==0', 'E_CONSTANT_OPERAND_TYPE'),
                          ('false', 'pending')]:
            run(oracle, f"public concept Check[value N:Integer] = evaluate(Flag) {op} evaluate({rhs}) "
                "public alias Result=Check[1]", [want])
    checks = [
        ("evaluate(M.Missing==1)", "pending", "Text"),
        ("evaluate(Empty.NoSuch==1)", "E_MEMBER", "E_MEMBER"),
        ("evaluate(M.Missing==1) and evaluate(Empty.NoSuch==1)", "E_MEMBER", "E_MEMBER"),
    ]
    # Historical discrepancy. R15 requires validation of the final fixed
    # operand after a nonfixed failure. The old engine stops at false.
    # This records the old observation only. See the model's four-term law.
    checks.append(("evaluate(M.Missing==1) and evaluate(false) and evaluate(Empty.NoSuch==1)",
                   "pending", "Text"))
    for rhs, initial, bound in checks:
        run(oracle, "public module Pick[module X] {public alias Result=Text} "
            f"specialize[module M] module Pick[M] requires evaluate(Flag) and {rhs} "
            "{public alias Result=Integer} public alias Result=Pick[Empty].Result", [initial, bound, 'Text'])
    print("D-17 pending Boolean controls verified in 13 cold and warm scripts including one historical discrepancy.")


if __name__ == "__main__":
    main()
