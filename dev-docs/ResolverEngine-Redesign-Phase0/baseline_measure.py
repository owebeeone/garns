"""Baseline counts for plan section 1.2 (S1-S14) and the related counts of 1.3 and 1.4.

Usage:  python3 -I baseline_measure.py <resolver-root> [<tests-dir>...]

<resolver-root> is a directory that contains `src/` (for the baseline, an export of
`native/resolver` at c9255ad: `git archive c9255ad native/resolver | tar -x -C DIR`, then
pass DIR/native/resolver). Optional test directories are scanned for the 1.4 counts.
The engine is src/templates/** plus src/packs.rs, src/intern.rs and src/stack.rs.
Each output row is: id | measure | value. See baseline.md for what each row means.
Text scanning only: comments and string literals are blanked before code patterns are
matched, so no syntax tree is needed.
"""
import os
import re
import sys


def blank(src):
    """Replace comments, strings and char literals by spaces (newlines kept)."""
    out, i, n = [], 0, len(src)

    def spaces(s):
        return "".join(ch if ch == "\n" else " " for ch in s)

    while i < n:
        c = src[i]
        if src.startswith("//", i):
            j = src.find("\n", i)
            j = n if j < 0 else j
            out.append(" " * (j - i))
            i = j
            continue
        if src.startswith("/*", i):
            depth, j = 1, i + 2
            while j < n and depth:
                if src.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                elif src.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            out.append(spaces(src[i:j]))
            i = j
            continue
        m = re.match(r'b?r(#*)"', src[i:i + 12]) if c in "br" else None
        if m and (i == 0 or not (src[i - 1].isalnum() or src[i - 1] == "_")):
            end = src.find('"' + m.group(1), i + m.end())
            end = n if end < 0 else end
            j = end + 1 + len(m.group(1))
            out.append(spaces(src[i:j]))
            i = j
            continue
        if c == '"':
            j = i + 1
            while j < n and src[j] != '"':
                j += 2 if src[j] == "\\" else 1
            out.append(spaces(src[i:j + 1]))
            i = j + 1
            continue
        if c == "'":
            m = re.match(r"'(\\.[^']*|[^\\'])'", src[i:i + 12])
            if m:
                out.append(" " * m.end())
                i += m.end()
                continue
        out.append(c)
        i += 1
    return "".join(out)


def match_brace(b, i):
    depth = 0
    for k in range(i, len(b)):
        if b[k] == "{":
            depth += 1
        elif b[k] == "}":
            depth -= 1
            if depth == 0:
                return k
    return len(b) - 1


def functions(b):
    """(name, first_line, last_line, signature_text) of every fn with a body."""
    res = []
    for m in re.finditer(r"\bfn\s+([A-Za-z_]\w*)", b):
        i, depth, body = m.end(), 0, None
        while i < len(b):
            ch = b[i]
            if ch in "([":
                depth += 1
            elif ch in ")]":
                depth -= 1
            elif ch == "{" and depth == 0:
                body = i
                break
            elif ch == ";" and depth == 0:
                break
            i += 1
        if body is None:
            continue
        close = match_brace(b, body)
        res.append((m.group(1), b.count("\n", 0, m.start()) + 1,
                    b.count("\n", 0, close) + 1, b[m.start():body]))
    return res


def test_regions(b):
    """Line ranges of #[test] / #[cfg(test)] items."""
    regions = []
    for m in re.finditer(r"#\[(cfg\(test\)|test)\]", b):
        j = m.end()
        while True:
            mm = re.match(r"\s*#\[[^\]]*\]", b[j:])
            if not mm:
                break
            j += mm.end()
        k, depth = j, 0
        while k < len(b):
            ch = b[k]
            if ch in "([":
                depth += 1
            elif ch in ")]":
                depth -= 1
            elif (ch == "{" or ch == ";") and depth == 0:
                break
            k += 1
        close = match_brace(b, k) if k < len(b) and b[k] == "{" else k
        regions.append((b.count("\n", 0, m.start()) + 1, b.count("\n", 0, close) + 1))
    return regions


def variants(b, name):
    m = re.search(r"\benum\s+" + name + r"\s*\{", b)
    body = b[m.end():match_brace(b, m.end() - 1)]
    depth, parts, cur = 0, [], ""
    for ch in body:
        depth += ch in "(<{["
        depth -= ch in ")>}]"
        if ch == "," and depth == 0:
            parts.append(cur)
            cur = ""
        else:
            cur += ch
    parts.append(cur)
    return len([p for p in parts if p.strip()])


def struct_fields(b, name):
    m = re.search(r"\bstruct\s+" + name + r"(?:<[^>]*>)?\s*\{", b)
    body = b[m.end():match_brace(b, m.end() - 1)]
    return len(re.findall(r"^\s*(?:pub(?:\([^)]*\))?\s+)?[a-z_]\w*\s*:(?!:)", body, re.M))


def rs_files(root):
    found = []
    for d, _, fs in os.walk(root):
        found += [os.path.join(d, f) for f in fs if f.endswith(".rs")]
    return sorted(found)


class Tree:
    def __init__(self, root):
        self.src = os.path.join(root, "src")
        self.files = {}
        for p in rs_files(self.src):
            rel = os.path.relpath(p, self.src)
            with open(p, encoding="utf-8") as f:
                raw = f.read()
            self.files[rel] = (raw, blank(raw))
        self.engine = [r for r in self.files if r.startswith("templates/")
                       or r in ("packs.rs", "intern.rs", "stack.rs")]

    def raw(self, rel):
        return self.files[rel][0]

    def code(self, rel):
        return self.files[rel][1]

    def lines(self, rel):
        return self.raw(rel).count("\n")

    def count(self, pattern, rels=None, use_code=True, flags=0):
        total, in_files = 0, 0
        for r in rels if rels is not None else self.engine:
            n = len(re.findall(pattern, self.code(r) if use_code else self.raw(r), flags))
            total += n
            in_files += n > 0
        return total, in_files


def row(ident, measure, value):
    print(f"{ident} | {measure} | {value}")


def main(root, test_dirs):
    t = Tree(root)
    rs = "templates/retained_selection.rs"
    su = "templates/retained_selection/source_uses"
    eng_lines = sum(t.lines(r) for r in t.engine)
    row("engine", "files / physical lines (templates/** + packs, intern, stack)",
        f"{len(t.engine)} / {eng_lines}")

    # S1
    row("S1", "host.borrow sites (borrow + borrow_mut)", t.count(r"host\.borrow")[0])
    # S2
    evict = t.code(rs)
    row("S2", "distinct maps evicted on re-entry (retained_selection.rs)",
        len(set(re.findall(r"self\.(retained_concepts|retained_concept_inputs|retained_selections|"
                           r"retained_failure_proofs|retained_interface_proofs|selection_decisions|"
                           r"selected)\s*\.remove\(", evict))))
    row("S2", "Runtime::new sites in the engine", t.count(r"Runtime::new\(")[0])
    # S3
    n_let = sum(len(re.findall(r"let\s+Output::", t.code(r))) for r in t.engine)
    n_unr = 0
    for r in t.engine:
        for m in re.finditer(r"let\s+Output::[^;]*?else\s*\{\s*unreachable!\(\)", t.code(r), re.S):
            n_unr += 1
    row("S3", "Operation / Source / Output variants",
        f"{variants(t.code(rs), 'Operation')} / "
        f"{variants(t.code('templates/retained_selection/source_task.rs'), 'Source')} / "
        f"{variants(t.code(rs), 'Output')}")
    row("S3", "let Output:: destructurings / of them ending in unreachable!()", f"{n_let} / {n_unr}")
    row("S3", "unreachable!( in the engine", t.count(r"unreachable!\(")[0])
    # S4
    closed = sum(1 for r in t.engine for ln in t.raw(r).split("\n")
                 if "FailureCause::Ordinary(" in ln and "closed" in ln)
    row("S4", "lines with FailureCause::Ordinary( and closed", closed)
    rules = t.code("templates/rules.rs")
    classifiers = ["permits_rejection", "captured_admission_rejects", "always_hard",
                   "admission_failure_facet", "reads_shape", "index_failure_facets",
                   "untyped_empty_list", "pack_element_error_code", "primary_requirement_failure",
                   "family_signature_non_match", "structural_member_non_match",
                   "structural_constraint_non_match", "specialization_pattern_failure"]
    present = [c for c in classifiers if re.search(r"\bfn\s+" + c + r"\b", rules)]
    external = 0
    for c in present:
        for r in t.engine:
            if r != "templates/rules.rs":
                external += len(re.findall(r"\b" + c + r"\s*\(", t.code(r)))
    row("S4", "classifier functions in rules.rs (named list) / external call sites",
        f"{len(present)} / {external}")
    direct = 0
    pats = [r'"E_ALIAS_LIMIT"\s*\|\s*"E_CONCEPT_LIMIT"\s*\|\s*"E_INTERNAL"',
            r'"E_ALIAS_CYCLE"\s*\|\s*"E_CONCEPT_CYCLE"', r'code\s*==\s*"E_',
            r'code\.contains\("UNSUPPORTED"\)']
    for r in t.engine:
        if r != "templates/rules.rs" and "/parity" not in r:
            direct += sum(len(re.findall(p, t.raw(r))) for p in pats)
    row("S4", "direct code-string tests outside rules.rs and the parity harness", direct)
    parity = sum(len(re.findall(r'"E_ALIAS_LIMIT"\s*\|\s*"E_CONCEPT_LIMIT"|"E_ALIAS_CYCLE"\s*\|\s*"E_CONCEPT_CYCLE"',
                                t.raw(r))) for r in t.engine if "/parity" in r)
    row("S4", "direct code-string tests in the parity harness", parity)
    row("S4", "message-text comparisons (rules.rs UNTYPED_EMPTY_LIST)",
        len(re.findall(r"\(code,\s*message\)\s*==\s*UNTYPED_EMPTY_LIST", rules)))
    # S5
    row("S5", "hand-assembled sites: no mechanical count; proxy = call sites of failure_evidence( "
        "outside zip_failures.rs", sum(len(re.findall(r"\bfailure_evidence(?:_at)?\s*\(", t.code(r)))
                                      for r in t.engine if r != "templates/zip_failures.rs"))
    # S6
    row("S6", "copies of the cause sum type (FailureCause, CheckCause, CachedCause defined)",
        sum(1 for n in ("FailureCause", "CheckCause", "CachedCause")
            if any(re.search(r"\benum\s+" + n + r"\b", t.code(r)) for r in t.engine)))
    # S7
    proj = ["templates/guard_projection.rs", "templates/guard_pack_projection.rs",
            "templates/retained_projection.rs"]
    row("S7", "rebasing lines (guard_projection + guard_pack_projection + retained_projection)",
        sum(t.lines(r) for r in proj))
    row("S7", "ProjectionSeed fields", struct_fields(t.code("templates/guard_projection.rs"), "ProjectionSeed"))
    # S8
    plain = [r for r in t.engine if re.search(r"Answer<TermId>", t.code(r))
             and re.search(r"UseAnswer|UseId|UseFailure", t.code(r))]
    both = [r for r in t.engine if re.search(r"EvidenceId", t.code(r)) and re.search(r"RecipeId", t.code(r))]
    row("S8", "files naming both Answer<TermId> and UseAnswer|UseId|UseFailure / lines",
        f"{len(plain)} / {sum(t.lines(r) for r in plain)}")
    row("S8", "files naming both EvidenceId and RecipeId / lines",
        f"{len(both)} / {sum(t.lines(r) for r in both)}")
    # S9
    sb = "templates/source_binding.rs"
    fns = re.findall(r"^\s*(pub\(super\)\s+)?(?:async\s+)?fn\s+(source_binding_\w+)", t.code(sb), re.M)
    row("S9", "source_binding_* functions (total / pub(super))",
        f"{len(fns)} / {sum(1 for p, _ in fns if p)}")
    row("S9", "source_binding.rs lines", t.lines(sb))
    msgs = ["formal slot was not scheduled", "binder operand was not scheduled",
            "pack operand was not scheduled", "recovery operand was not scheduled",
            "retained capture lost its use", "candidate default was not scheduled",
            "structural compatibility must be requested from the scheduler",
            "causal dependencies must be requested from the current scheduler"]
    row("S9", "E_INTERNAL protocol-error messages present (of the 8 named)",
        sum(1 for m in msgs if any(m in t.raw(r) for r in t.engine)))
    # S10
    q = []
    for r in t.engine:
        for name, a, z, sig in functions(t.code(r)):
            if "TaskContext" in sig:
                q.append((r, name, z - a + 1, sig))
    with_key = sum(1 for x in q if re.search(r"key\s*:\s*Key", x[3]))
    with_depth = sum(1 for x in q if re.search(r"depth\s*:\s*usize", x[3]))
    row("S10", "query-layer functions (signature names TaskContext) / lines / take key: Key / take depth: usize",
        f"{len(q)} / {sum(x[2] for x in q)} / {with_key} / {with_depth}")
    nd = nf = 0
    for r in t.engine:
        for _name, _a, _z, sig in functions(t.code(r)):
            nf += 1
            nd += bool(re.search(r"\b_?depth\s*:\s*usize", sig))
    row("S10", "engine function bodies / those with a depth parameter", f"{nf} / {nd}")
    for w in ("reusable", "execution_complete", "contextual_failure", "failure_at_callsite"):
        row("S10", f"substring occurrences of {w} (raw text)", t.count(w, use_code=False)[0])
    # S11
    ptr = r"as \*const [A-Za-z0-9_:<>]+ as usize"
    row("S11", "pointer-cast keys (as *const T as usize)", t.count(ptr)[0])
    row("S11", "pointer-cast keys excluding stack.rs (a stack-address probe, not a key)",
        t.count(ptr, [r for r in t.engine if r != "stack.rs"])[0])
    row("S11", "Arc::ptr_eq sites in the engine", t.count(r"Arc::ptr_eq")[0])
    # S12
    row("S12", "Session fields", struct_fields(t.code("templates/resolve.rs"), "Session"))
    row("S12", "impl Session blocks / files", t.count(r"impl(<[^>]*>)?\s+Session\b"))
    row("S12", "files with a top-level use super::*;", t.count(r"(?m)^use super::\*;")[1])
    row("S12", "GuardProofs fields", struct_fields(t.code("templates/guard_proofs.rs"), "GuardProofs"))
    row("S12", "guard_proofs. accesses on one line / files", t.count(r"guard_proofs[ \t]*\."))
    # S13
    par = [r for r in t.engine if r == "templates/parity.rs" or r.startswith("templates/parity/")]
    row("S13", "parity harness files / lines", f"{len(par)} / {sum(t.lines(r) for r in par)}")
    audit = {f: len(re.findall(r"route_audit\s*\.\s*" + f + r"\s*\.\s*(?:entry|insert)\(",
                               "\n".join(t.code(r) for r in t.files)))
             for f in ("root", "in_task", "scheduler", "helpers")}
    row("S13", "RouteAudit field write sites (entry/insert) root / in_task / scheduler / helpers",
        " / ".join(str(audit[f]) for f in ("root", "in_task", "scheduler", "helpers")))
    row("S13", "Counters fields", struct_fields(t.code("templates/model.rs"), "Counters"))
    sites = reads = fields = 0
    seen = set()
    for r in t.files:
        if r.startswith(("declarations/", "templates/parity")) or r == "prototype.rs":
            continue
        b = t.code(r)
        regs = test_regions(b)
        for m in re.finditer(r"\bcounters\s*\.\s*([a-z_]\w*)", b):
            if any(x <= b.count("\n", 0, m.start()) + 1 <= y for x, y in regs):
                continue
            sites += 1
            seen.add(m.group(1))
            rest = b[m.end():m.end() + 12]
            if not re.match(r"\s*(\+=|=[^=]|\.max\()", rest):
                reads += 1
    row("S13", "counters.<field> sites in production code / sites that are not an update (read candidates)",
        f"{sites} / {reads}")
    row("S13", "identifiers containing retained (distinct, comments and strings included)",
        len({w for r in t.engine for w in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", t.raw(r))
             if "retained" in w.lower()}))
    row("S13", "files with retained in the path / lines",
        f"{sum(1 for r in t.engine if 'retained' in r)} / "
        f"{sum(t.lines(r) for r in t.engine if 'retained' in r)}")
    dead = {"retained_expression_plan.rs": [(328, 332), (346, 353), (423, 472), (487, 501), (507, 523),
                                            (527, 547), (549, 565), (578, 605), (607, 702)],
            "retained_eligibility.rs": [(62, 67), (70, 79), (86, 130), (133, 138), (140, 164),
                                        (203, 243), (246, 263), (267, 287), (291, 303), (307, 329),
                                        (331, 397)],
            "constructor_uses.rs": [(22, 41)], "retained_value_eval.rs": [(49, 66)]}
    total = sum(z - a + 1 for v in dead.values() for a, z in v)
    total += t.lines("templates/retained_selection/scalar_task.rs")
    row("S13", "unreachable lines (ranges fixed by static reading, section1-citations S13, plus scalar_task.rs)", total)
    # S14
    big = [r for r in t.engine + ["prototype.rs"] if t.lines(r) > 1000]
    row("S14", "files over 1000 physical lines (engine + prototype.rs)", len(big))
    over, over_lines, longest = 0, 0, (0, "")
    for r in t.engine:
        b = t.code(r)
        if os.path.basename(r) == "tests.rs":
            continue
        regs = test_regions(b)
        for name, a, z, _sig in functions(b):
            if any(x <= a <= y for x, y in regs):
                continue
            n = z - a + 1
            if n > 120:
                over += 1
                over_lines += n
            if n > longest[0]:
                longest = (n, f"{r}::{name}")
    row("S14", "non-test functions over 120 lines / their lines / share of engine",
        f"{over} / {over_lines} / {100.0 * over_lines / eng_lines:.1f}%")
    row("S14", "longest non-test function", f"{longest[1]} {longest[0]}")
    # 1.3 and 1.4
    lit = '"E_SCHEDULER_UNSUPPORTED"'
    in_engine = sum(t.raw(r).count(lit) for r in t.engine if os.path.basename(r) != "tests.rs")
    row("1.3", "E_SCHEDULER_UNSUPPORTED literals in the engine (non-test) / in src/application.rs",
        f"{in_engine} / {t.raw('application.rs').count(lit)}")
    for d in test_dirs:
        cnt = rb = 0
        cf = rf = 0
        for p in rs_files(d):
            with open(p, encoding="utf-8") as f:
                s = f.read()
            a, b2 = len(re.findall(r"counters\.", s)), len(re.findall(r"route_audit", s))
            cnt, rb, cf, rf = cnt + a, rb + b2, cf + (a > 0), rf + (b2 > 0)
        row("1.4", f"counters. occurrences / files in {os.path.basename(d.rstrip('/'))}", f"{cnt} / {cf}")
        row("1.4", f"route_audit occurrences / files in {os.path.basename(d.rstrip('/'))}", f"{rb} / {rf}")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    main(sys.argv[1], sys.argv[2:])
