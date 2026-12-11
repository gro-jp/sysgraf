#!/usr/bin/env python3
"""Synthetic CLI protocol fixture: no credentials, network or project writes."""
import json
import sys

is_agy = '--input-format' in sys.argv
raw = sys.stdin.read()
if is_agy:
    message = json.loads(raw)
    assert message['event'] == 'user'
    prompt = message['message']['content']
else:
    prompt = raw
engine = 'agy' if is_agy else 'claude'
if 'INTERVIEW_JSON:\n' in prompt:
    import runpy
    from pathlib import Path
    runpy.run_path(str(Path(__file__).with_name('interview_codex.py')))['respond'](prompt)
    answer = json.loads(Path('response.json').read_text())
else:
    assert 'SYSGRAF_SCOPED_PROPOSAL' in prompt
    answer = {'summary': f'Response from {engine}', 'changes': []}
if is_agy:
    print(json.dumps({'event': 'result', 'result': {'status': 'SUCCESS', 'structured_output': answer}}))
else:
    print(json.dumps({'type': 'result', 'subtype': 'success', 'is_error': False, 'structured_output': answer}))
