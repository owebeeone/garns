"""Compile only this probe's inert Gyld records, with explicit source pin."""
import hashlib
import json
from pathlib import Path
import sys

sys.path.insert(0, "/Volumes/projects/limbo/gyld-wz/gyld/src")
from gyld.authoring import capture
from gyld.model import encode_snapshot, fingerprint

here = Path(__file__).parent
for file, root, prefix in (("findings.gyld.py", "TautSharedGraphProbe", "gyld"),
                           ("parity.gyld.py", "ParityAudit", "parity-gyld")):
    source = (here / file).read_text()
    annotations = {"format": "gyld.authoring.v1", "source_pins": {"probe": fingerprint(source)}, "declarations": {}}
    if file == "findings.gyld.py":
        annotations["declarations"]["probe:Cites"] = {
            "owner": {"sort": "occurrence", "accepts": "probe:Subject"},
            "roles": {"targets": {"sort": "occurrence"}}, "mode": "observed",
        }
    snapshot = capture(
        {"probe": source}, entry="probe", root=root,
        lineage="garns-taut-shared-graph-probe" if prefix == "gyld" else "garns-taut-shared-graph-parity", revision="1",
        context={"semantics": "GY-IC@0.2", "scope": "synthetic feasibility evidence only", "authority": "owner-authorised probe; no architecture approval"},
        annotations=annotations)
    encoded = encode_snapshot(snapshot)
    (here / (prefix + ".snapshot.json")).write_bytes(encoded)
    (here / (prefix + "-validation.json")).write_text(json.dumps({
        "result": "compiled", "source_sha256": hashlib.sha256(source.encode()).hexdigest(),
        "snapshot_sha256": hashlib.sha256(encoded).hexdigest(),
        "interpretation": "structural compilation, not design approval or semantic completeness",
    }, indent=2) + "\n")
    print(file, "compiled")
