"""Shared diagnostic records and human/JSON Lines output; parser-only dependencies."""

from __future__ import annotations

import argparse
from enum import Enum
import json
import sys

SCHEMA = "garns.diagnostic.v1"


class DiagnosticFormat(Enum):
    HUMAN = "human"
    JSONL = "jsonl"


class DiagnosticSeverity(Enum):
    ERROR = "error"
    WARNING = "warning"


def location(file, line=None, column=None, end_line=None, end_column=None):
    if file is None:
        return None
    return dict(
        file=str(file),
        line=line,
        column=column,
        end_line=end_line,
        end_column=end_column,
    )


def record(
    code,
    message,
    file=None,
    line=None,
    column=None,
    *,
    severity=DiagnosticSeverity.ERROR,
    related=(),
    candidates=(),
    provenance=None,
    source=None,
):
    if not isinstance(severity, DiagnosticSeverity):
        raise TypeError("diagnostic severity must be an enum")
    return dict(
        schema=SCHEMA,
        severity=severity.value,
        code=code,
        message=message,
        location=location(file, line, column),
        related=list(related),
        candidates=list(candidates),
        provenance=provenance,
        source=source,
    )


def site_text(site):
    if site is None:
        return "<command line>"
    text = site["file"]
    if site.get("line") is not None:
        text += ":" + str(site["line"])
        if site.get("column") is not None:
            text += ":" + str(site["column"])
    return text


def human(record):
    lines = [
        f"{site_text(record['location'])}: {record['severity']} "
        f"{record['code']}: {record['message']}"
    ]
    source = record.get("source")
    if source:
        lines.extend((source["text"], " " * max(0, source["column"] - 1) + "^"))
    for index, candidate in enumerate(record.get("candidates", ()), 1):
        lines.append(
            f"  candidate {index}: {candidate['label']} at "
            f"{site_text(candidate['location'])}"
        )
        category = candidate.get("substitution_kind") or candidate["rejection_kind"]
        lines.append(
            f"    rejected ({category.replace('_', ' ')}): {candidate['reason']}"
        )
        if candidate["failure_location"] != candidate["location"]:
            lines.append("    failure at " + site_text(candidate["failure_location"]))
        for note in candidate.get("related", ()):
            lines.append(f"    {note['message']} at {site_text(note['location'])}")
    for note in record.get("related", ()):
        lines.append(f"  {site_text(note['location'])}: {note['message']}")
    graph = record.get("provenance")
    if graph:
        lines.append("  creation and binding provenance:")
        by_id = {node["id"]: node for node in graph["nodes"]}
        seen = set()
        starts = [graph["root"]] + [
            n["id"] for n in graph["nodes"] if n["id"] != graph["root"]
        ]
        for start in starts:
            if start in seen:
                continue
            pending = [(start, 0)]
            while pending:
                identity, depth = pending.pop()
                node = by_id[identity]
                prefix = "    " + "  " * depth
                repeated = " (already shown)" if identity in seen else ""
                lines.append(
                    f"{prefix}{node['kind']}: {node['label']} at {site_text(node['location'])}{repeated}"
                )
                if identity not in seen:
                    seen.add(identity)
                    pending.extend(
                        (cause, depth + 1) for cause in reversed(node["causes"])
                    )
    return "\n".join(lines)


def render(records, format=DiagnosticFormat.HUMAN):
    if not isinstance(format, DiagnosticFormat):
        raise TypeError("diagnostic format must be an enum")
    if format is DiagnosticFormat.JSONL:
        return "\n".join(json.dumps(item, ensure_ascii=False) for item in records)
    return "\n".join(human(item) for item in records)


def emit(records, format=DiagnosticFormat.HUMAN, *, stream=None):
    if not isinstance(format, DiagnosticFormat):
        raise TypeError("diagnostic format must be an enum")
    target = sys.stderr if stream is None else stream
    for item in records:
        text = (
            json.dumps(item, ensure_ascii=False)
            if format is DiagnosticFormat.JSONL
            else human(item)
        )
        print(text, file=target)


class DiagnosticArgumentParser(argparse.ArgumentParser):
    """Usage errors obey an explicitly requested machine diagnostic format too."""

    def parse_args(self, args=None, namespace=None):
        self.raw_arguments = list(sys.argv[1:] if args is None else args)
        return super().parse_args(self.raw_arguments, namespace)

    def error(self, message):
        arguments = getattr(self, "raw_arguments", ())
        machine = "--diagnostic-format=jsonl" in arguments or any(
            a == "--diagnostic-format"
            and i + 1 < len(arguments)
            and arguments[i + 1] == "jsonl"
            for i, a in enumerate(arguments)
        )
        if machine:
            emit([record("E_CLI", message)], DiagnosticFormat.JSONL)
            self.exit(2)
        super().error(message)


def add_diagnostic_option(parser):
    parser.add_argument(
        "--diagnostic-format",
        choices=[f.value for f in DiagnosticFormat],
        default=DiagnosticFormat.HUMAN.value,
        help="diagnostic output: human (default) or JSON Lines on stderr",
    )
