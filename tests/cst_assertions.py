"""Walk public GARNS documents without constructing other tree types."""


def _walk(node):
    yield node
    for child in node.get('children', ()):
        yield from _walk(child)


def find_nodes(node, name):
    return (item for item in _walk(node) if item.get('node') == name)


def find_tokens(node, name):
    return (item for item in _walk(node) if item.get('token') == name)
