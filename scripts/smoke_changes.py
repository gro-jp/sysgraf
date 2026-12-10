#!/usr/bin/env python3
"""Exercise packaged CLI and actual filesystem exchange in an isolated smoke project."""
import json
import subprocess
import sys

binary, url = sys.argv[1:]

def call(name, arguments):
    result = subprocess.run(
        [binary, '--url', url, name, '--stdin'],
        input=json.dumps(arguments), text=True, capture_output=True, check=True,
    )
    return json.loads(result.stdout)

project = call('project_create', {'name': 'Atomic publication smoke'})['id']
before = call('workspace_get', {'project': project})
changes = {'one.k': 'model: Project {}\n# preserve one', 'two.k': 'model: Project {}\n# preserve two'}
args = {'project': project, 'revision': before['revision'], 'changes': changes}
preview = call('model_changes_preview', args)
assert preview['model'] == before['model']
assert call('workspace_get', {'project': project})['revision'] == before['revision']
saved = call('model_changes_save', args)
assert all(saved['files'][name] == source for name, source in changes.items())
scope = call('scope_preview', {'project': project, 'kind': 'module', 'id': 'one.k', 'revision': saved['revision']})
assert scope['scope']['editable'] == ['one.k']
assert 'schema.k' in scope['scope']['read_only']
assert call('history_get', {'project': project, 'revision': before['revision']}) == before['files']
restored = call('model_changes_save', {'project': project, 'revision': saved['revision'], 'changes': {'one.k': None, 'two.k': None}})
assert restored['files'] == before['files']
print('Packaged CLI: coordinated preview, atomic save, history, deletion, and isolated scope indexing passed.')
