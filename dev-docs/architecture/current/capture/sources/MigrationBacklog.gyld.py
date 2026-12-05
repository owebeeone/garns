"""sources/MigrationBacklog: scoped records; follow typed links for supporting context."""
from garns_state_types import Artifact

class MigrationBacklog(Artifact):
    """
    D-31 backlog with dated amendments and historical inventories. Do not revive retired routes from old headline text.
    """
    original_path = 'dev-docs/RustResolver-MigrationBacklog.md'
    evidence_root = '/Volumes/projects/limbo/garns-wz-resolver-unification/garns'
    path = '/Volumes/projects/limbo/garns-wz-resolver-unification/garns/dev-docs/RustResolver-MigrationBacklog.md'
    sha256 = 'a18bb9234024ac5296b759380a5703d171b8a155a87592c02c56ee313463c67e'
    source_status = 'retained source; apply explicit supersession; not a fresh conformance result'

