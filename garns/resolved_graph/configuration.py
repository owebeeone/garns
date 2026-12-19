"""JSON projection of one checked world's resource layout and scalar settings.

This is a configuration consumer, not a graph interchange format. A record link
uses its bound path within the world. Language checks belong to the native session.
"""
import json


def write_configuration(graph, output):
    """Write one document to a text stream after the whole projection succeeds."""
    if graph.state != 'complete':
        raise ValueError('Configuration requires a complete graph')
    world, = graph.worlds()
    settings = []
    for formal, value in world.bindings:
        if type(getattr(value, 'value', None)) not in (bool, int, str):
            raise ValueError('Configuration supports scalar world settings only')
        settings.append({'name': formal.name, 'value': value.value})
    resources = []
    for resource in world.resources():
        row = resource.row_type
        if row is None:
            raise ValueError('Configuration requires resource row types')
        resources.append({
            'path': resource.path,
            'record': row.path,
            'identity': resource.identity_paths,
            'fields': [{'name': field.name, 'type': field.declared_type.path}
                       for field in resource.fields()],
        })
    result = {'world': world.path, 'settings': settings, 'resources': resources}
    output.write(json.dumps(result, ensure_ascii=False, indent=2) + '\n')


def write_application(documents, entry, output):
    """Resolve a native CST snapshot before touching the output stream."""
    write_configuration(documents.resolve(entry), output)
