"""Switch admission regression view. Keep the 31 captured scripts unpromoted."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

from assessment import actuals, audit, location
from review import CASES, HERE, require, rows
from switch import forwarded_store

# Ordered owner, receiving formal (callable for excess), authored declaration
# when present, then capture and expansion pairs. Coordinates are one based.
NOTES = """
32 A 3.9 3.30 2.21
34 A 4.9 2.21 4.20
36 A 6.13 4.25 3.13
38 A 9.9 10.20 5.25 3.9
38 B 9.9 11.20 5.25 3.9 7.28 7.62
38 C 9.9 12.20 6.26 4.9
38 D 9.9 13.20 6.26 4.9 8.29 8.64
53,54 Direct 4.9 4.29 2.21
53,54 Captured 4.9 4.60 2.21 3.24 3.58
343 A 1.75 1.36 1.1
375 A 1.69 1.31 1.80
377 A 1.85 1.105 1.114
411 A 1.102 1.17 1.113 1.55 1.67
419 A 7.1 5.23 4.1
567,568,590 Other 7.13 10.24 5.24
595,596 V0 10.9 5.16 10.20
595,596 X1 12.9 8.19 1.1
607,608 Bad 6.9 7.20 1.13
607,608 TypedBad 6.9 8.20 2.29
607,608 CapturedBad 17.9 22.20 1.13 16.25 16.80
640 A 1.81 1.132
641 A 1.103 1.154
646 A 1.62 1.119
677 A 1.72 1.105
678 A 1.94 1.127
679 A 1.96 1.129
681 A 1.90 1.123
684 A 1.51 1.22
909 A 2.1 2.22 1.13
914 A 3.1 3.22 1.13
914 B 3.1 3.51 1.13 2.16 2.53
934 C 8.1 8.96 7.13 6.1
935 B 7.1 7.61 5.13 3.1 6.16 6.51
935 C 7.1 7.101 5.13 4.1 6.16 6.51
955 C 5.1 5.111 4.14 2.1
122,123 Captured 3.1 1.14 3.12
122,123 Local 5.1 1.14 5.20
494,495 C 9.9 10.20 7.22
505,506 Payload 84.9 94.20 2.15
609 Bad 2.9 2.36 1.13
609 BoundBad 2.9 2.36 1.13
855 Wrong 1.64 1.120 1.18
"""


def projected():
    audit()
    cases = forwarded_store()
    index = list(rows(HERE / "reviews.tsv"))
    primary = actuals()
    seen = set()
    for row in NOTES.strip().splitlines():
        ids, alias, *notes = row.split()
        for i in map(int, ids.split(",")):
            name = index[i - 2]["path"]
            key = i, alias
            require(key not in seen, key)
            seen.add(key)
            if name not in cases:
                require(key in primary and index[i - 2]["decision"] == "GAP", name)
                cases[name] = json.loads((CASES / name).read_bytes())
            case = cases[name]
            doc, = case["documents"]
            require((case["status"] == "captured") == (key in primary), key)
            related = []
            for note in notes:
                line, column = map(int, note.split("."))
                require(doc["text"].splitlines()[line - 1][column - 1].strip(), note)
                related.append(dict(file=doc["path"], line=line, column=column))
            matched = False
            for step in case["script"]:
                if step["query"]["alias"] != alias:
                    continue
                error = step["expected"]["result"]["error"]
                require(not error["related"] and error["file"] == doc["path"], key)
                if key in primary:
                    code, anchor = primary[key]
                    _, line, column = location(doc, anchor)
                    error.update(line=line, column=column)
                else:
                    # Already reviewed scalar sites retain their exact positions.
                    code = "E_CONSTANT_OPERAND_TYPE"
                require(error["code"] == code, key)
                error.update(related=related)
                matched = True
            require(matched, key)
    require(primary.keys() <= seen and len(seen) == 55 and len(cases) == 866, "coverage")
    return cases


def replay(binary, cases, label="835 reviewed plus 31 diagnostic regression scripts"):
    with tempfile.TemporaryDirectory() as root:
        for name, data in cases.items():
            path = Path(root) / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(json.dumps(data), encoding="utf-8")
        log = subprocess.check_output([binary, "directory", root], text=True, timeout=300)
        seen = set()
        for line in log.splitlines():
            name, sep, rest = line.partition(" positions=")
            name = Path(name).as_posix()
            require(sep and name not in seen and rest.endswith(" failed=0"), line)
            require(rest.startswith(f"{len(cases[name]['script'])} orders="), line)
            seen.add(name)
        require(seen == cases.keys(), "incomplete replay")
    print(f"{label} passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--runner", type=Path)
    args = parser.parse_args()
    cases = projected()
    if args.runner:
        replay(args.runner.resolve(), cases)
