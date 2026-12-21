"""Audit Switch's 124 matching gaps. Preserve original statuses and evidence."""
import argparse
from collections import Counter
from hashlib import sha256
import json
from review import CASES, CONF, HERE, require, rows
from switch import forwarded_store

GAPS = CONF.parents[1] / "dev-docs/architecture/proposals/native-migration/phase5/relationships/Switch-Gaps.tsv"
INTEGER = 'Nominal(symbol=Sym(path="Integer",kind=builtin_type,at=builtin),category=type)'


def location(doc, marked):
    prefix, token = marked.split("|")
    source = doc["text"]
    require(token and source.count(prefix + token) == 1, marked)
    before = source[:source.index(prefix + token) + len(prefix)]
    return doc["path"], before.count("\n") + 1, len(before.rsplit("\n", 1)[-1]) + 1


def actuals():
    result = {}
    def add(ids, code, **anchors):
        for i in ids:
            for alias, anchor in anchors.items():
                require((i, alias) not in result, (i, alias))
                result[i, alias] = ("E_" + code, anchor)

    add([32], "CONSTRAINT", A="Uses[|5]")
    add([34], "CONSTRAINT", A="Uses[|N]")
    add([36], "CONSTRAINT", A="Need[|Holder[M]]")
    add([38], "CONSTRAINT", A="TypeNeed[|WrongKind]", B="ForwardType[|WrongKind]",
        C="ValueNeed[|WrongType]", D="ForwardValue[|WrongType]")
    add([53, 54], "CONSTRAINT", Direct="Uses[|5]", Captured="Forward[|5]")
    add([343], "ARGUMENT_KIND", A="Pair[M.Missing, |Known]")
    add([375], "ARGUMENT_KIND", A="Target[|M]")
    add([377], "ARGUMENT_KIND", A="F[|M]")
    add([411], "ARITY", A="Forward[M, |M]")
    add([419], "ARGUMENT_KIND", A="Pair[Sel[Boolean, M], |Box]")
    add([567, 568, 590], "ARGUMENT_KIND", Other="Use[|Integer]")
    add([595, 596], "ARGUMENT_KIND", V0="Box[|K]", X1="PV[|Tuple[K]]")
    add([607, 608], "CONSTANT_OPERAND_TYPE", Bad='Need[|"bad",Xs...]',
        TypedBad='Typed[Integer,|"bad",Xs...]', CapturedBad='Captured[|"bad"]')
    add([640, 641, 646], "CONSTRAINT", A="Need[first,|second]")
    add([677, 678, 679, 681], "CONSTRAINT", A="Need[|provider]")
    add([684], "ARGUMENT_KIND", A="Need[|Outer.Inner]")
    add([909], "PACK_ELEMENT_UNTYPED", A="Pack[|[]]")
    add([914], "CONSTANT_OPERAND_TYPE", A="Uses[|true]", B="Forward[|true]")
    add([934], "CONSTRAINT", C="Need[|Empty]")
    add([935], "CONSTRAINT", B="Forward[|Wrong]", C="Forward[|Hidden]")
    add([955], "CONSTRAINT", C="Exact[|Carrier[Integer, 2]]")
    return result


def differences(i, data):
    doc, = data["documents"]
    targets = {a: v for (n, a), v in actuals().items() if n == i}
    seen = {}
    for step in data["script"]:
        alias = step["query"]["alias"]
        if alias not in targets:
            continue
        code, anchor = targets[alias]
        e = step["expected"]["result"]["error"]
        old = e["file"], e["line"], e["column"]
        new = location(doc, anchor)
        require(e["code"] == code and e["related"] == [] and old[0] == new[0], (i, alias))
        delta = f"{alias} {code} {old[1]}.{old[2]}->{new[1]}.{new[2]}"
        require(seen.setdefault(alias, delta) == delta, delta)
    require(seen.keys() == targets.keys() and seen, i)
    return ", ".join(seen[a] for a in targets)


def nominal(i, data):
    """Independent model only for simple Data declaration and scalar queries."""
    doc, = data["documents"]
    requests = {
        331: "Data Row Integer Integer Integer", 333: "Data Row Integer Row",
        334: "Data Row", 427: "Row Integer", 428: "Row Integer",
        423: "User Integer", 424: "User Integer", 435: "A Integer B Integer",
        448: "Row", 449: "Row",
    }.get(i, "User Integer Integer").split()
    ids = {}
    for name, step in zip(requests, data["script"], strict=True):
        if name == "Integer":
            term = INTEGER
        else:
            kind = "module" if name == "Data" else "record"
            path = name if kind == "module" else "Data." + name
            file, line, column = location(doc, "|" + kind + " " + name + " ")
            term = (f'Nominal(symbol=Sym(path="{path}",kind={kind},'
                    f'at=Pos(file={json.dumps(file)},line={line},column={column})),category={kind})')
        expected = {"class": ids.setdefault(name, len(ids)), "dependent": False,
                    "equivalent_to": [], "result": {"term": term}}
        require(step["expected"] == expected, (i, expected, step))


def fallback(i, data):
    doc, = data["documents"]
    registered = "specialize" in doc["text"]
    missing = "MissingLocal" in doc["text"]
    for step in data["script"]:
        alias = step["query"]["alias"]
        view = step["expected"]
        if alias == "Expected":
            require(view["result"] == {"term": INTEGER}, i)
            continue
        require(alias in {"Yes", "No", "Open"}, i)
        code, pos = "E_TEMPLATE_REQUIREMENT", "Pick|[0].Result"
        if alias != "No":
            if missing:
                code, pos = "E_NAME", "evaluate(|MissingLocal)"
            elif registered:
                code = "E_NO_SPECIALIZATION"
        e = view["result"]["error"]
        require(e["code"] == code and not e["related"] and
                (e["file"], e["line"], e["column"]) == location(doc, pos), (i, e))


def audit():
    for path, digest in [
        (GAPS, "646007f8f0636437f06671cca01963e03c465f4833fcac6a3eb8faa38e5a1c30"),
        (HERE / "reviews.tsv", "13087e8c01f62c07bd6336312292306fd53b9bd3e9c6f5006e1a19991f21161e"),
    ]:
        require(sha256(path.read_bytes()).hexdigest() == digest, path)
    prior = forwarded_store()
    index = list(rows(HERE / "reviews.tsv"))
    gaps = {int(r["reviews.tsv line"]): r["case"] for r in rows(GAPS)
            if r["Switch disposition"].startswith("open ")}
    require(len(gaps) == len(set(gaps.values())) == 124, "Switch population")
    require(not prior.keys() & set(gaps.values()), "already closed")
    report = []
    for i, path in gaps.items():
        row = index[i - 2]
        require(row["path"] == path and row["decision"] == "GAP", i)
        data = json.loads((CASES / path).read_bytes())
        action, evidence = decision(i)
        observations = "-"
        if action == "CORRECT":
            observations = differences(i, data)
        elif action == "MODEL":
            nominal(i, data)
        elif action == "FALLBACK":
            fallback(i, data)
        report.append((str(i), path, action, evidence, observations))
    require({int(r[0]) for r in report if r[2] == "CORRECT"} == {i for i, _ in actuals()}, "anchors")
    return report


def replay_log(report, lines):
    wanted = {r[1] for r in report}
    seen = set()
    for line in lines:
        path = line.split(" positions=", 1)[0]
        if path in wanted:
            case = json.loads((CASES / path).read_bytes())
            count = len(case["script"])
            order = "Independent"
            if case["order"] == "oracle_order_dependent":
                passes = [f"{sequence}:{temperature}"
                          for sequence in ("recorded", "reverse", "one_session_per_query")
                          for temperature in ("cold", "warm")]
                mask = sum(1 << passes.index(entry) for entry in case["agreeing"])
                order = f"OracleOrderDependent {{ agreeing: Passes({mask}) }}"
            require(path not in seen and line == f"{path} positions={count} orders={order} failed=0", line)
            seen.add(path)
    require(wanted == seen, wanted - seen)


# Each line is one resolution argument. The pinned prior ledger gives the input-specific detail.
GROUPS = """
3 4 6 7 8 17 18|OPEN|Identity and UnchangedVariadic give one world per creation and distinct child sites. No explicit contract for synthetic consumer Apply with no formals.
9 10 12 13|OPEN|Application 258 checks whole consumer failure. A script stopping at app cannot prove success for an unrequested invalid field or alias. Specify query demand separately.
11 14 15|OPEN|The requested target or field actually reads Missing so E_NAME is credible. Consumer Apply and intermediate success still need a demand rule.
32 34 53 54|CORRECT|D-22 and R1. Integer cannot supply nominal Small even when its predicate holds. Anchor the argument to Uses or the capture feeding it.
36 38|CORRECT|D-21 and R3. Holder.T is fixed Text independently of M. WrongKind and WrongType violate the required kind and value type. Keep distinct forwarding routes.
132 133|TEST|Concept resources 429. Bare support checks a family without forcing its missing body. Explicit empty and scalar demand lack N. Supporting false tests validity.
162 163|TEST|Concept resources 369. Nested modes are unsupported scalar operands. Boolean equality fails operand typing on both inputs.
164 165 917|TEST|Concepts 311 and Templates 246. Validate explicit mode before R15 short circuit. Skip computations only after shape validation. An open left input can change demand.
182 183|TEST|Concepts 39. Bare evaluation uses default 1 so positive. At 2 the specialization returns false while support remains true.
255 256 259 260 263 264 265 266|FALLBACK|Requirements 448 and D-19. False entry stops first. Otherwise 0 filters the positive guard if present. A reached independent local error persists even on open entry. Registration changes exhaustion.
331 333 334|MODEL|Library 6 and 97 plus AliasEquivalence. Resolve each requested lexical declaration in Data including forward Row. Alias references use the target here. No inference about later publication.
332|TEST|Library 50. Sole selected export Common supplies T to Use so both point to Integer. Root counts corroborate linkage only.
335|TEST|Library 28. Private Bad is owned and fails on Missing while unrelated builtin references still resolve.
343 375 377 419|CORRECT|D-17 and R1. A module in a fixed type position stays wrong despite pending or failing siblings. Retain actual and type slot.
411|CORRECT|D-16 and LanguageD3. The second input exceeds the unary signature. Trace through Xs to the original second M. No corresponding second formal exists.
423 424 427 428 429 432 433 434 435 444 445 446 448 449 453 454 455 456 457 458 459 460 461 462|MODEL|Graph 23, 73, 206, 255. Select Data record by name and declaration site. Equal Integer uses share the builtin. Ignore unrelated declarations and fields outside requested positions.
426 438|TEST|Graph 146 and 719. Unknown identifier fails at its defining use. Imported failure stays in shared.garns. The field demand is distinct from its record name.
447|TEST|Graph 693 and AliasEquivalence. Distinct selected formal declarations on lines 3 and 4 retain separate references to the same Box family.
450 452|OPEN|Integer supplies a type to list. No proof of intrinsic signature metadata or no selected declaration from argument kind alone.
451|TEST|T-L034 and AliasEquivalence. Keep Named as authored and Integer as its transparent target in this unconstrained definition.
503 504|TRACE|DepthPolicy. Walk includes exactly one contributing Leaf at 1. Need forces D0 through D12. B yields 1. Trace active charges to prove A stops at D5 or D12.
567 568 590|CORRECT|R1. Use expects a module. Integer is a type independently of any Len selection inside the specialization.
595 596|CORRECT|D-17 and R1. Box requires a type before division matters. PV requires a value rather than the constructed Tuple module.
607 608|CORRECT|D-17 and D-23. Fixed Integer slots already reject text before a pending tail. CapturedBad needs the first literal through Xs. Contextual empty list and Auto remain separate checks.
640 641 646 677 678 679 681|CORRECT|D-21 and T-C07. Required public Item is absent, private or incompatible with Text. Point to the supplying component and explain its surface failure.
650 657 672 675 682 683|TEST|Components 306, 371, 420, 498. An unbound lexical T survives family and pack capture and prevents creation. A symbolic path can defer without allocating. Concrete Text and Integer bind separately.
653 654|TEST|Components 65 and RULE-MOD-003/004. Neither Integer nor an instance is a definition. Reject at creation and keep Good usable.
659 660 661|TEST|Components 90. Module cannot consume world or own build. Build cannot own ordinary module. Reject at child creation before publication.
662|TEST|Components 117. Box creates Box again along its ancestry. Reject the repeating child even though owner identity would change.
665|TEST|Components 160 and Privacy. The private member fails the candidate support probe. Primary Integer remains available.
684|CORRECT|R1 and Components 360. Inner denotes a definition and cannot fill a component slot without creation.
726 727 728 729|TRACE|DepthPolicy and LIMIT. Loop increases without a base. Direct and Extra default entry have different active parents. Trace to justify constraint versus increment location.
766 767|TRACE|DepthPolicy. Step needs 40 transitions. A source iteration is not one depth unit. Trace the active queries to justify exhaustion before the base.
909|CORRECT|LanguageD7 and PackDiagnostics. No expected type exists at capture. Preserve the element location and add origin and formal notes.
914|CORRECT|D-23. Boolean true fails the Integer slot in either route. Direct location already retained. Forwarded value requires capture and forwarding notes.
929|TEST|Templates expression_support_probes. Validity does not execute division. Mixed operand kinds fail. Computing division here is unsupported.
933|TEST|Templates 730. Selected and qualified spellings designate the single exported Box. Same Integer argument gives the same Item.
934 935|CORRECT|D-21 and D-23. Missing public or incompatible Item fails at its actual. Separate signature failure in 934 B keeps T-L060 treatment.
936 937|TEST|Templates 511. Public projection wraps the module and excludes Hidden. Select a specialized family before projecting its surface.
939|TEST|Templates 688. Empty nested application adds no bindings. Enclosing Text remains in force as Integer does on direct access.
955|CORRECT|Templates 150. Exact fixes N to 1. The carrier with 2 conflicts despite equal value types. Retain Carrier and contract provenance.
962|TEST|Templates 313. Integer conflicts with Text via the provider. An empty inner list can instead be refined by the Integer sibling.
"""


def decision(i):
    matches = []
    for line in GROUPS.strip().splitlines():
        ids, action, evidence = line.split("|")
        if str(i) in ids.split():
            matches.append((action, evidence))
    result, = matches
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--log", help="stdout of resolver_slice full")
    args = parser.parse_args()
    report = audit()
    table = "line\tcase\tdisposition\tbasis\talias code old->proposed (line.column)\n"
    table += "".join("\t".join(row) + "\n" for row in report)
    require(table == (HERE / "assessment.tsv").read_text(encoding="utf-8"), "assessment drift")
    if args.log:
        with open(args.log, encoding="utf-8") as stream:
            replay_log(report, stream.read().splitlines())
        print("124 matching replay rows")
    print(Counter(r[2] for r in report))
