#!/usr/bin/env python3
"""Deterministic runtime protocol fixture; never executes generated source."""
import io,json,os,pathlib,sys,tarfile,time
root=pathlib.Path(os.environ.get('SYSGRAF_GENERATOR_TRACE',pathlib.Path(__file__).resolve().parent))
root.mkdir(parents=True,exist_ok=True)
args=sys.argv[1:]
with (root/'calls.jsonl').open('a') as f:f.write(json.dumps(args)+'\n')
mode=(root/'mode').read_text().strip() if (root/'mode').exists() else 'normal'
if args[:2]==['image','inspect']:
 identity = 'b' if mode=='moved_tag' and args[2]=='test-image' else 'a'
 print(json.dumps([{'Id':'sha256:'+identity*64,'Config':{'Labels':{'io.sysgraf.generator':'rust-harm-v1','io.sysgraf.rust':'1.95.0' if mode=='old_image' else '1.100.1'}}}]))
 sys.exit(0)
if args and args[0]=='rm':sys.exit(1 if mode=='cleanup_failure' else 0)
if args and args[0]=='exec' and 'tar' in args:
 data=sys.stdin.buffer.read()
 with tarfile.open(fileobj=io.BytesIO(data)) as archive:
  (root/'archive.json').write_text(json.dumps([{'path':m.name,'regular':m.isfile()} for m in archive]))
 sys.exit(0)
if args and args[0]=='exec' and 'cargo' in args:
 if 'clean' in args:sys.exit(0)
 if '--no-run' in args:
  if mode in ['compile_once','compile_always','repair_both']:
   count_path=root/'build_count'
   count=int(count_path.read_text()) if count_path.exists() else 0
   count_path.write_text(str(count+1))
   if count==0 or mode=='compile_always':
    print('error[E0106]: missing lifetime specifier',file=sys.stderr);sys.exit(101)
  if mode=='timeout':time.sleep(10)
  if mode=='flood':print('x'*(2*1024*1024))
  sys.exit(0)
 names=['rejects_blank_title','renders_task_form','stores_trimmed_title_and_escapes_html']
 if '--list' in args:
  print('\n'.join(name+': test' for name in names));print('\n3 tests, 0 benchmarks');sys.exit(0)
 if '--all-targets' in args:sys.exit(0)
 red=any(value.endswith('-red') for value in args)
 if not red and mode in ['repair_both','green_always']:
  count_path=root/'green_count'
  count=int(count_path.read_text()) if count_path.exists() else 0
  count_path.write_text(str(count+1))
  red=count==0 or mode=='green_always'

 print('running 3 tests')
 for name in names:print('test '+name+' ... '+('FAILED' if red else 'ok'))
 if red:print('\nfailures:\n\nfailures:\n    rejects_blank_title\n')
 print('test result: '+('FAILED. 0 passed; 3 failed;' if red else 'ok. 3 passed; 0 failed;')+' 0 ignored; 0 measured; 0 filtered out; finished in 0.01s')
 sys.exit(101 if red else 0)
sys.exit(0)
