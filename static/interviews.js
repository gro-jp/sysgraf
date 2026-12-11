import {locale,languages} from './i18n.js';
const $=selector=>document.querySelector(selector);
const el=(tag,text='',className='')=>{const node=document.createElement(tag);node.textContent=text;node.className=className;return node;};
export async function create(ctx){
  let active=ctx.projectId!=='demo',session=null,busy=false,pollToken=0,items=[],rendered='';
  const selected=ctx.storageGet('sysgraf.interview');
  function mode(){
    if(active){
      $('#chat-panel').classList.remove('has-discussion');
      $('#chat-panel').dataset.scopeMode='project';
      $('#assistant-scope-title').textContent=ctx.t('story_mode');
      $('#chat-context').textContent=ctx.t('assistant_interview_scope');
      $('#scope-mismatch').hidden=true;
    }
    $('#story-mode').setAttribute('aria-pressed',String(active));$('#refine-mode').setAttribute('aria-pressed',String(!active));
    $('#suggestions').hidden=active;
    $('#refine-scope-controls').hidden=active;
    $('.assistant-intro p').textContent=ctx.t(active?'interview_intro':'assistant_intro');
    $('label[for="chat-input"]').textContent=ctx.t(active?(session?.status==='question'?'your_answer':'your_story'):'your_change');
    $('#send-chat').textContent=ctx.t(active?(session?.status==='question'?'send_answer':'start_interview'):'generate');
    $('#chat-input').dataset.i18nPlaceholder=active?'story_placeholder':'chat_placeholder';
    $('#chat-input').placeholder=ctx.t($('#chat-input').dataset.i18nPlaceholder);
    const waiting=busy||session?.status==='thinking';
    $('#send-chat').disabled=active&&(waiting||['ready','applied'].includes(session?.status));
    $('#chat-input').disabled=active&&(waiting||['ready','applied'].includes(session?.status));
  }
  async function refresh(){
    const data=await ctx.api('/api/interviews');items=data.interviews;renderList();
  }
  function renderList(){
    const list=$('#use-cases');list.replaceChildren();
    for(const item of items){
      const button=el('button','','story-item');button.type='button';button.dataset.storyId=item.id;
      button.setAttribute('aria-pressed',String(session?.id===item.id));
      button.append(el('span',Array.from(item.story).slice(0,90).join('')),el('small',ctx.t(`interview_${item.status}`)));
      button.addEventListener('click',()=>open(item.id).catch(error=>ctx.toast(error.message)));list.append(button);
    }
    if(!items.length)list.append(el('p',ctx.t('no_use_cases'),'story-empty'));
  }
  function renderSession(){
    mode();if(!active)return;
    const key=`${session?.id}:${session?.version}:${locale}`;if(rendered===key)return;rendered=key;
    const root=$('#chat-messages');root.replaceChildren();
    if(!session){root.append(el('div',ctx.t('interview_intro'),'message'));return;}
    root.append(el('div',session.story,'message user'));
    for(const record of session.answers){root.append(el('div',ctx.label(record.question.text),'message'),el('div',record.answer,'message user'));}
    if(session.status==='thinking')root.append(el('div',ctx.t('interview_thinking'),'message pending'));
    if(session.status==='question'){
      const block=el('section','','interview-question-block');
      const heading=el('h3',ctx.label(session.question.text));heading.id='interview-question';
      const options=el('div','','interview-options');options.id='interview-options';options.setAttribute('role','group');options.setAttribute('aria-labelledby','interview-question');
      for(const choice of session.question.options){
        const button=el('button','','interview-option');button.type='button';button.dataset.recommended=String(choice.recommended);
        if(choice.recommended)button.append(el('span',ctx.t('recommended'),'recommended-badge'));
        const columns=el('span','','interview-choice-columns');
        for(const lang of languages()){
          const column=el('span');column.lang=lang;
          column.append(el('strong',choice.label[lang]),el('small',choice.reason[lang]));columns.append(column);
        }
        button.append(columns);button.disabled=busy;
        button.addEventListener('click',()=>submitAnswer({option:choice.id,answer:''}).catch(error=>ctx.toast(error.message)));
        options.append(button);
      }
      block.append(heading,options,el('p',ctx.t('answer_freely'),'answer-hint'));root.append(block);
    }
    if(['ready','applied'].includes(session.status)){
      root.append(el('div',ctx.label(session.summary),'message'));
      if(session.status==='ready'){
        const model=el('button',ctx.t('review_model'),'primary');model.type='button';model.id='review-interview';
        model.addEventListener('click',()=>{ctx.closeChat();$('#apply-proposal').focus();});root.append(model);
        const review=el('button',ctx.t('preview_source'),'text-button');review.type='button';
        review.addEventListener('click',()=>ctx.reviewSource(session).catch(error=>ctx.toast(error.message)));root.append(review);
      }
      root.append(el('div',ctx.t(session.status==='applied'?'interview_applied':'interview_review'),'message'));
    }
    if(session.status==='failed'){
      root.append(el('div',ctx.t(session.error)+(session.detail?'\n'+session.detail:''),'message error'));
      const retry=el('button',ctx.t('retry_interview'),'primary');retry.type='button';retry.id='interview-retry';
      retry.addEventListener('click',async()=>{retry.disabled=true;try{accept(await ctx.api(`/api/interviews/${session.id}/retry`,{version:session.version,...await ctx.engines.input()}));poll();}catch(error){ctx.toast(error.message);retry.disabled=false;}});root.append(retry);
    }
  }
  function accept(value){
    session=value;if(active)ctx.engines.start('interview:'+session.id);ctx.storageSet('sysgraf.interview',session.id);rendered='';renderSession();renderList();
    if(session.status==='ready'&&session.model){
      ctx.preview(session.model,{...session,kind:'interview'});
    }
  }
  async function poll(){
    const token=++pollToken;
    try{
      while(session?.status==='thinking'&&token===pollToken){
        await new Promise(resolve=>setTimeout(resolve,750));
        const value=await ctx.api(`/api/interviews/${session.id}`);if(token!==pollToken)return;accept(value);
      }
      await refresh();
    }catch(error){ctx.toast(error.message);}
  }
  async function open(id){
    ++pollToken;active=true;const record=await ctx.api(`/api/interviews/${encodeURIComponent(id)}`);await ctx.engines.restore('interview:'+id,record.engine);await ctx.openChat('interview');accept(record);poll();
  }
  async function newStory(){
    if(ctx.state.proposal)return ctx.toast(ctx.t('pending_proposal'));
    ++pollToken;active=true;session=null;rendered='';ctx.storageSet('sysgraf.interview',null);$('#chat-input').value='';await ctx.engines.reset();await ctx.openChat('interview');renderSession();$('#assistant-engine').focus({preventScroll:true});
  }
  async function submitAnswer(value){
    if(busy||!session||session.status!=='question')return;
    busy=true;mode();$('#interview-options')?.querySelectorAll('button').forEach(button=>button.disabled=true);
    try{accept(await ctx.api(`/api/interviews/${session.id}/answer`,{version:session.version,...value,...await ctx.engines.input()}));$('#chat-input').value='';poll();}
    finally{busy=false;rendered='';renderSession();}
  }
  async function send(event){
    event.preventDefault();if(busy)return;
    const text=$('#chat-input').value.trim();if(!text)return;
    if(session?.status==='question')return submitAnswer({answer:text,option:null}).catch(error=>ctx.toast(error.message));
    if(session)return;
    if(ctx.state.proposal)return ctx.toast(ctx.t('pending_proposal'));
    busy=true;mode();
    try{accept(await ctx.api('/api/interviews',{story:text,locale,...await ctx.engines.input()}));$('#chat-input').value='';poll();}
    catch(error){ctx.toast(error.message);}
    finally{busy=false;rendered='';renderSession();}
  }
  $('#new-story').addEventListener('click',newStory);$('#start-story').addEventListener('click',newStory);
  $('#story-mode').addEventListener('click',async()=>{try{active=true;if(session)await ctx.engines.restore('interview:'+session.id,session.engine);else await ctx.engines.reset();rendered='';renderSession();}catch(error){ctx.toast(error.message);}});
  $('#refine-mode').addEventListener('click',()=>{active=false;$('#chat-messages').replaceChildren();mode();});
  await refresh();
  if(selected){try{const saved=await ctx.api(`/api/interviews/${selected}`);if(saved.status==='applied'){accept(saved);}else{await open(selected);}}catch{ctx.storageSet('sysgraf.interview',null);}}
  else{renderSession();}
  return {get active(){return active;},send,open,newStory,localize(){rendered='';renderList();renderSession();},async applied(){if(session){session=await ctx.api(`/api/interviews/${session.id}`);rendered='';renderSession();}await refresh();}};
}
