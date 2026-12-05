# Taut shared-reference proposal

[Read the generated draft specification](Specification.md).

The authored authority is [the Gyld root](specification.gyld.py), its imported
subjects, and the explicit scope/provenance in `authority.gyld.py`. The owner
selected Taut records for the resolved payload and requested this specification.
The detailed wire/API choices are still draft recommendations, not implementation
approval. AST adoption and the separate Python freeze release remain open.

This companion does not overwrite Draft Architecture One revision 2 or any review
identity. Incorporation into that architecture requires an explicit later revision.

Reproduce the pinned structural checks and check the generated view from this folder:

```sh
PYTHONPATH=/Volumes/projects/limbo/gyld-wz/gyld/src python3 -B verify.py
```

`verify.py --write` regenerates the readable view and receipt from the same pinned
Gyld inputs. It does not update source/evidence pins or implement a codec.
