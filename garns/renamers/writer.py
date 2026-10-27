"""Explicit, no-clobber proposal output. Imported inputs are never rewritten."""
from pathlib import Path
import os
import tempfile


def write_proposals(proposals, inputs):
    """Publish complete files atomically, refusing existing destinations, even symlinks.

    The caller supplies validated proposal records, not arbitrary source paths.
    Returns written paths. No accepted-map adoption or database work occurs here.
    """
    inputs = {Path(path).resolve() for path in inputs}
    outputs = set()
    for proposal in proposals:
        destination = Path(proposal['destination'])
        resolved = destination.resolve()
        if resolved in inputs or destination.exists() or destination.is_symlink():
            raise ValueError('proposal destination is an input or already exists: ' + str(destination))
        if resolved in outputs:
            raise ValueError('multiple proposals share a destination: ' + str(destination))
        if not proposal['writable']:
            raise ValueError('proposal has invalid naming context or graph: ' + str(destination))
        outputs.add(resolved)
    written = []
    for proposal in proposals:
        destination = Path(proposal['destination'])
        destination.parent.mkdir(parents=True, exist_ok=True)
        temporary = None
        try:
            with tempfile.NamedTemporaryFile(mode='w', encoding='utf-8', newline='\n',
                                             dir=destination.parent, delete=False) as stream:
                temporary = Path(stream.name)
                stream.write(proposal['text'])
                stream.flush()
                os.fsync(stream.fileno())
            # Atomic create-if-absent, unlike replace(), also protects racing writers.
            os.link(temporary, destination)
            written.append(str(destination))
        finally:
            if temporary is not None:
                temporary.unlink(missing_ok=True)
    return written
