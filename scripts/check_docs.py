#!/usr/bin/env python3
"""Fail on broken repository-relative documentation links."""
from pathlib import Path
import re
import sys
root=Path(__file__).resolve().parents[1]
errors=[]
for path in [*root.glob('*.md'),*root.joinpath('docs').rglob('*.md')]:
    for target in re.findall(r'\]\(([^)]+)\)',path.read_text()):
        target=target.split('#',1)[0]
        if not target or '://' in target or target.startswith('mailto:'):
            continue
        if not (path.parent/target).exists():
            errors.append(f'{path.relative_to(root)}: {target}')
if errors:
    print('\n'.join(errors),file=sys.stderr)
    sys.exit(1)
print('Documentation links are valid.')
