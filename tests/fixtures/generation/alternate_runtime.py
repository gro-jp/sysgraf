#!/usr/bin/env python3
"""Container protocol fixture only; does not execute generated source."""
import io,json,pathlib,sys,tarfile
root=pathlib.Path(__file__).resolve().parent
args=sys.argv[1:]
with (root/'calls.jsonl').open('a') as out:out.write(json.dumps(args)+'\n')
if args[:2]==['image','inspect']:
 print(json.dumps([{'Id':'sha256:'+'a'*64,'Config':{'Labels':{'io.sysgraf.generator':'sample-v1','io.sysgraf.sample':'test-1'}}}]))
elif args and args[0]=='exec' and 'tar' in args:
 with tarfile.open(fileobj=io.BytesIO(sys.stdin.buffer.read())) as archive:
  assert all(item.isfile() for item in archive)
  (root/'archive.json').write_text(json.dumps({item.name:archive.extractfile(item).read().decode() for item in archive}))
elif args and args[0]=='exec' and 'sample-driver' in args:
 action=args[-1]
 if action=='inventory':print(json.dumps(['requested_behavior']))
 elif action=='acceptance':
  red=any(arg.endswith('-red') for arg in args)
  print(json.dumps({'passed':[] if red else ['requested_behavior'],'failed':['requested_behavior'] if red else []}))
  sys.exit(1 if red else 0)
