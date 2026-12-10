#!/usr/bin/env python3
"""Deterministic guided-interview boundary fixture."""
import json,sys

def respond(prompt):
    session=json.loads(prompt.split('INTERVIEW_JSON:\n',1)[1])
    if not session['answers']:
        result={'kind':'question','question':{'en':'Who may book an appointment?','ja':'誰が予約できますか？'},'options':[
            {'id':'patients','label':{'en':'Patients','ja':'患者'},'reason':{'en':'Keeps ownership clear.','ja':'責任の範囲が明確になります。'},'recommended':True},
            {'id':'staff','label':{'en':'Staff','ja':'職員'},'reason':{'en':'Supports assisted booking.','ja':'代理予約に対応します。'},'recommended':False}],
            'source':'','summary':{'en':'','ja':''}}
    else:
        model={'contexts':{'booking':{'en':'Booking','ja':'予約'}},'nodes':{'booking_customer':{'kind':'principal','name':{'en':'Customer','ja':'顧客'},'description':{'en':'Books an appointment.','ja':'予約を行います。'},'context':'booking','intent':'','x':40,'y':60,'properties':{}}},'links':{}}
        result={'kind':'proposal','question':{'en':'','ja':''},'options':[],'source':'model: Project '+json.dumps(model,ensure_ascii=False),'summary':{'en':'Models appointment ownership.','ja':'予約の責任範囲をモデル化しました。'}}
    if session['answers'] and 'multi-module' in session['story']:
        result['source']=''
        result['changes']=[{'file':'booking_context.k','source':'model: Project '+json.dumps({'contexts':model['contexts']})}, {'file':'booking_nodes.k','source':'model: Project '+json.dumps({'nodes':model['nodes']})}]
    result['context_ids']=[]
    with open('response.json','w') as output:json.dump(result,output)

if __name__=='__main__':respond(sys.stdin.read())
