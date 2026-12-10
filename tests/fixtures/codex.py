#!/usr/bin/env python3
"""Deterministic CLI-boundary fixture, never used by production by default."""
import json, sys
prompt = sys.stdin.read()
if 'sections' in json.load(open('response.schema.json')).get('properties', {}):
    batch = json.loads(prompt.splitlines()[-1])
    text = {'en': 'Specification details', 'ja': '仕様の詳細'}
    content = {'en': '<script>unsafe()</script> ![image](https://invalid.example)\nA source-based specification.', 'ja': '保存されたモデルに基づく仕様です。'}
    result = {'title': text, 'summary': text, 'sections': [{'id': 'details', 'kind': 'requirements', 'status': 'source_based' if batch['required'] else 'proposed', 'title': text, 'content': content, 'sources': batch['required']}]}
    if batch.get('name', {}).get('en') == 'Specification pagination fixture':
        result['sections'] = [{**result['sections'][0], 'id': f'section-{i}', 'title': {'en': f'Section {i}', 'ja': f'セクション{i}'}} for i in range(1, 36)]
    json.dump(result, open('response.json', 'w'))
    sys.exit(0)

if prompt.startswith('SYSGRAF_INTERVIEW'):
    if 'diagnostic-aware retry fixture' in json.loads(prompt.split('INTERVIEW_JSON:\n', 1)[1])['story']:
        import subprocess
        from pathlib import Path
        subprocess.run([sys.executable, str(Path(__file__).with_name('interview_retry_codex.py'))], input=prompt, text=True, check=True)
        sys.exit(0)
    from interview_codex import respond
    respond(prompt)
    sys.exit(0)
scoped = prompt.startswith('SYSGRAF_SCOPED_PROPOSAL')
if scoped and '\nExplain without changing the model\n\nSCOPED KCL CONTEXT:' in prompt:
    json.dump({'summary': 'The existing model already expresses this decision.', 'changes': []}, open('response.json', 'w'))
    sys.exit(0)
files = json.loads(prompt.split('SCOPED KCL CONTEXT:\n', 1)[1])['files'] if scoped else json.loads(prompt.split('CURRENT KCL FILES:\n', 1)[1])
addition = '''
model: Project {
    nodes: {passkey: {
        kind: "command"
        name: {en: "Verify passkey", ja: "パスキーを検証"}
        description: {en: "Verify a WebAuthn assertion.", ja: "WebAuthn のアサーションを検証する。"}
        context: "identity"
        intent: "sign_in"
        x: 810
        y: 570
        properties: {protocol: "WebAuthn"}
    }
    }
    links: {verify_passkey: {from: "identity_service", to: "passkey", label: {en: "verifies", ja: "検証"}}}
}
'''
source = files['identity.k'] + addition
summary = 'Adds a passkey-verification command and its relationship.'
if scoped:
    changes = [{'file': 'identity.k', 'source': source}]
    if 'multi-file passkey' in prompt:
        changes = [{'file': 'identity.k', 'source': files['identity.k'] + '\n# coordinated passkey flow'}, {'file': 'passkeys.k', 'source': addition}]
    response = {'changes': changes, 'summary': summary}
else:
    response = {'kcl': source, 'summary': summary}
with open('response.json', 'w') as f:
    json.dump(response, f)
