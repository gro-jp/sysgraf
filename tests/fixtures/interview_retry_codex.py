#!/usr/bin/env python3
"""Reproduce a metadata-conflicting generation and require diagnostic-aware retry."""
import json,sys
prompt=sys.stdin.read();session=json.loads(prompt.split('INTERVIEW_JSON:\n',1)[1]);text=lambda en,ja:{'en':en,'ja':ja}
reply={'kind':'question','context_ids':[],'changes':[],'question':text('Reject blank titles?','空のタイトルを拒否しますか？'),'options':[{'id':'reject','label':text('Reject','拒否'),'reason':text('Keep meaningful titles','意味のあるタイトルを保持'),'recommended':True},{'id':'allow','label':text('Allow','許可'),'reason':text('Permit placeholders','仮の項目を許可'),'recommended':False}],'source':'','summary':text('','')}
if session['answers']:
    diagnostic=session.get('previous_failure')
    model={'description':text('Wrong generated description','誤った生成説明')}
    if diagnostic:
        if diagnostic['error']=='invalid_kcl':
            assert 'Keep this project description' in diagnostic['detail']
        else:
            assert diagnostic['error']=='codex_failed'
            assert diagnostic['detail']==''
            assert 'DO_NOT_SEND_PROVIDER_STDERR' not in prompt
        assert 'Do not redeclare project-level version, name or description' in prompt
        assert session['answers'][0]['option']=='reject'
        if 'clarify repair' in session['story'] and len(session['answers'])==1:
            reply['question']=text('Trim surrounding whitespace?','前後の空白を除去しますか？')
            reply['options']=[{'id':'trim','label':text('Trim','除去'),'reason':text('Keep clean titles','整ったタイトルを保持'),'recommended':True},{'id':'preserve','label':text('Preserve','保持'),'reason':text('Keep literal input','入力をそのまま保持'),'recommended':False}]
            json.dump(reply,open('response.json','w'));sys.exit(0)
        model={'contexts':{'tasks':text('Tasks','タスク')}}
    reply.update(kind='proposal',question=text('',''),options=[],source='model: Project '+json.dumps(model,ensure_ascii=False),summary=text('Use the recorded decision and preserve project metadata.','記録された決定を使い、プロジェクトのメタデータを保持する。'))
json.dump(reply,open('response.json','w'))
