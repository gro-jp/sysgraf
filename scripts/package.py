#!/usr/bin/env python3
"""Bundle a locally built server and validator, preserving dependency licenses."""
import json, os, re, shutil, subprocess, sys, tarfile
from pathlib import Path
root=Path(__file__).resolve().parents[1]
version,platform=sys.argv[1:]
if not re.fullmatch(r'v\d{1,2}\.\d{1,2}\.\d{1,2}',version):
    raise SystemExit('Invalid release version')
name=f'sysgraf-{version}-{platform}'
stage=root/'dist'/name
if stage.exists():shutil.rmtree(stage)
stage.mkdir(parents=True)
for directory in ['static','models','docs','generators']:
    shutil.copytree(root/directory,stage/directory,
                    ignore=shutil.ignore_patterns('target','.sysgraf','.tools','.git','node_modules','__pycache__'))
for file in ['README.md','CHANGELOG.md','CONTRIBUTING.md','SECURITY.md','AGENTS.md','intent.md','LICENSE','LICENSE-MIT','LICENSE-APACHE','THIRD_PARTY_NOTICES.md','start.sh','Start SysGraf.command']:
    shutil.copy2(root/file,stage/file)
for binary in ['sysgraf','sgf','sgf-model']:
    shutil.copy2(root/'target/release'/binary,stage/binary)
licenses=stage/'dependency-licenses'
licenses.mkdir()
def copy_licenses(folder,name):
    output=licenses/name.replace('/','_')
    output.mkdir(exist_ok=True)
    for path in folder.rglob('*'):
        if path.is_file() and re.match(r'(?i)^(license|licence|copying|notice|copyright)([._-].*)?$',path.name):
            target=output/path.relative_to(folder)
            target.parent.mkdir(parents=True,exist_ok=True)
            shutil.copy2(path,target)
metadata=json.loads(subprocess.check_output(['cargo','metadata','--locked','--format-version','1'],cwd=root,text=True))
records=[]
for package in metadata['packages']:
    if package['name']=='sysgraf':continue
    records.append({k:package.get(k) for k in ['name','version','license','repository']})
    copy_licenses(Path(package['manifest_path']).parent,package['name']+'-'+package['version'])
(licenses/'rust-dependencies.json').write_text(json.dumps(records,indent=2))
archive=root/'dist'/(name+'.tar.gz')
with tarfile.open(archive,'w:gz') as tar:tar.add(stage,arcname=name)
print(archive)
