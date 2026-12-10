#!/usr/bin/env python3
"""Deterministic CLI-boundary fixture, never used by production by default."""
import json, sys
prompt = sys.stdin.read()
if prompt.startswith('SYSGRAF_INTERVIEW'):
    from interview_codex import respond
    respond(prompt)
    sys.exit(0)
files = json.loads(prompt.split('CURRENT KCL FILES:\n', 1)[1])
source = files['identity.k'] + '''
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
with open('response.json', 'w') as f:
    json.dump({'kcl': source, 'summary': 'Adds a passkey-verification command and its relationship.'}, f)
