#!/usr/bin/env python3
"""Deterministic provider fixture for the sample profile protocol."""
import json,sys
prompt=sys.stdin.read()
schema=json.load(open('response.schema.json'))
marker='REVIEWED_SPECIFICATION:\n' if 'cases' in schema['properties'] else 'GENERATION_INPUT:\n'
context=json.loads(prompt.split(marker,1)[1])
assert context['profile']['id']=='sample-v1'
assert context['scaffold']['module']=='app/model.alt'
text={'en':'Sample behavior','ja':'サンプルの動作'}
if 'cases' in schema['properties']:
 result={'summary':text,'files':[{'path':'app/model.alt','content':'stub'},{'path':'checks/behavior.case','content':'assert requested behavior'}],
         'cases':[{'name':'requested_behavior','sections':['behavior'],'expectation':text}]}
else:
 result={'summary':text,'files':[{'path':'app/model.alt','content':'implementation'}]}
json.dump(result,open('response.json','w'))
