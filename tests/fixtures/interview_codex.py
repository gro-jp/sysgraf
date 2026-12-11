#!/usr/bin/env python3
"""Deterministic guided-interview boundary fixture."""
import json,sys

def respond(prompt):
    for rule in ("complete new records", "DomainNode", "partial augmentations"):
        assert rule in prompt, f"Missing KCL authoring guidance: {rule}"
    session=json.loads(prompt.split('INTERVIEW_JSON:\n',1)[1])
    if session['answers'] and 'decision traceability' in session['story']:
        records=session['decisions']
        assert len(records)==len(session['answers'])
        assert records[0]['id']==f"ADR-{session['id']}-0001"
        assert records[0]['selected']['option_id']=='staff'
        assert records[0]['alternatives'][0]['recommended'] is True
    if not session['answers']:
        result={'kind':'question','question':{'en':'Who may book an appointment?','ja':'誰が予約できますか？'},'options':[
            {'id':'patients','label':{'en':'Patients','ja':'患者'},'reason':{'en':'Keeps ownership clear.','ja':'責任の範囲が明確になります。'},'recommended':True},
            {'id':'staff','label':{'en':'Staff','ja':'職員'},'reason':{'en':'Supports assisted booking.','ja':'代理予約に対応します。'},'recommended':False}],
            'source':'','summary':{'en':'','ja':''}}
    else:
        model={'contexts':{'booking':{'en':'Booking','ja':'予約'}},'nodes':{'booking_customer':{'kind':'principal','name':{'en':'Customer','ja':'顧客'},'description':{'en':'Books an appointment.','ja':'予約を行います。'},'context':'booking','intent':'','x':40,'y':60,'properties':{}}},'links':{}}
        if 'decision traceability' in session['story']:
            model['nodes']['booking_goal']={'kind':'intent','name':{'en':'Arrange a booking','ja':'予約を手配する'},'description':{'en':'Arrange a visit with staff assistance.','ja':'職員の支援で来院予約を手配する。'},'context':'booking','intent':'','x':320,'y':60,'properties':{}}
            model['behaviors']={'booking_access':{'name':{'en':'Staff can arrange a booking','ja':'職員が予約を手配できる'},'description':{'en':'Expectation from the recorded choice.','ja':'記録された選択に基づく期待。'},'context':'booking','intent':'booking_goal','nodes':['booking_customer'],'decision_ids':[session['decisions'][0]['id']],'level':'acceptance','given':[{'en':'An authorized staff member is signed in.','ja':'権限のある職員がログインしている。'}],'when':{'en':'Staff requests a booking.','ja':'職員が予約を要求する。'},'then':[{'en':'Staff may arrange the booking.','ja':'職員が予約を手配できる。'}]}}
        result={'kind':'proposal','question':{'en':'','ja':''},'options':[],'source':'model: Project '+json.dumps(model,ensure_ascii=False),'summary':{'en':'Models appointment ownership.','ja':'予約の責任範囲をモデル化しました。'}}
    if session['answers'] and 'multi-module' in session['story']:
        result['source']=''
        result['changes']=[{'file':'booking_context.k','source':'model: Project '+json.dumps({'contexts':model['contexts']})}, {'file':'booking_nodes.k','source':'model: Project '+json.dumps({'nodes':model['nodes']})}]
    result['context_ids']=[]
    with open('response.json','w') as output:json.dump(result,output)

if __name__=='__main__':respond(sys.stdin.read())
