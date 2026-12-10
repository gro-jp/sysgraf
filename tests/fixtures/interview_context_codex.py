#!/usr/bin/env python3
"""Assert source retrieval happens before the existing one-question interview."""
import json
import sys
from interview_codex import respond

prompt = sys.stdin.read()
bundle = json.loads(prompt.split('PROJECT_CONTEXT_JSON:\n', 1)[1].split('\n\nINTERVIEW_JSON:', 1)[0])
assert 'UNRELATED_SOURCE_SENTINEL' not in prompt
assert len(prompt) < 50000
session = json.loads(prompt.split('INTERVIEW_JSON:\n', 1)[1])
if not bundle['manifest']['contexts'] or session['story'] == 'repeat context':
    if not bundle['manifest']['contexts']:
        assert set(bundle['files']) == {'schema.k'}
    result = {'kind': 'context', 'context_ids': ['missing' if session['story'] == 'unknown context' else 'sales'], 'question': {'en': '', 'ja': ''},
              'options': [], 'source': '', 'summary': {'en': '', 'ja': ''}}
    with open('response.json', 'w') as output:
        json.dump(result, output)
else:
    assert bundle['manifest']['contexts'] == ['sales']
    assert 'sales.k' in bundle['files']
    assert 'SALES_SOURCE_SENTINEL' in bundle['files']['sales.k']
    assert 'unrelated.k' in bundle['manifest']['omitted']
    respond(prompt)

    if session['answers']:
        with open('response.json') as response_file:
            result = json.load(response_file)
        model = json.loads(result['source'].removeprefix('model: Project '))
        result['source'] = ''
        result['changes'] = [
            {'file': 'booking_context.k', 'source': 'model: Project ' + json.dumps({'contexts': model['contexts']})},
            {'file': 'booking_nodes.k', 'source': 'model: Project ' + json.dumps({'nodes': model['nodes']})},
            {'file': 'sales.k', 'source': bundle['files']['sales.k'] + '\n# Story reuses this boundary.\n'},
            {'file': 'retired_sales.k', 'source': None},
        ]
        if session['story'] == 'forbidden source':
            result['changes'] = [{'file': 'good.k', 'source': 'model: Project {}'}, {'file': 'unrelated.k', 'source': '# forbidden replacement'}]
        if session['story'] == 'invalid candidate':
            result['changes'] = [{'file': 'good.k', 'source': 'model: Project {}'}, {'file': 'broken.k', 'source': 'model: Project {nodes: {'}]
        with open('response.json', 'w') as response_file:
            json.dump(result, response_file)
