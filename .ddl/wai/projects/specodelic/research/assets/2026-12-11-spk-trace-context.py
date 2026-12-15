import json,re,collections as C
R=json.load(open('clean.json')); files={r['file'] for r in R}
agent=re.compile(r'^(Complete assignment thoroughly|You are (the|an?|a) |Implement (ticket|\w+ ticket)|RESUME|RETRY|EXECUTE|Resume ticket|Your previous run|You were killed|---\s*tags|<|#|Use the installed|\[)',re.I)
kw=re.compile(r'\b(spec|specs|specification|requirement|intent|scenario|behaviou?r|feature)\b',re.I)
deictic=re.compile(r"^(ok|okay|yes|yep|sure|go ahead|do it|lets do|a|b|c|1|2|3|both|all|fix all|continue|agreed)\b|\b(this|that|these|those|it|them|all this|the above|the other|same|previous|last one)\b",re.I)
rows=[]
def text_of(c): return c if isinstance(c,str) else ''.join(b.get('text','') for b in (c or []) if isinstance(b,dict) and b.get('type')=='text')
for f in files:
    turns=[]  # (role,text,ts)
    for line in open(f,errors='replace'):
        try: d=json.loads(line)
        except: continue
        m=d.get('message') or {}; p=d.get('payload') or {}
        if m.get('role') in('user','assistant'): 
            t=text_of(m.get('content'))
            if t.strip(): turns.append((m['role'],t,d.get('timestamp')))
        elif d.get('type')=='event_msg' and p.get('type')=='user_message': turns.append(('user',p.get('message',''),d.get('timestamp')))
        elif d.get('type')=='event_msg' and p.get('type')=='agent_message': turns.append(('assistant',p.get('message',''),d.get('timestamp')))
    for i,(role,t,ts) in enumerate(turns):
        if role!='user' or agent.match(t.strip()) or len(t)>4000 or not kw.search(t): continue
        prev=next((x[1] for x in reversed(turns[:i]) if x[0]=='assistant'),None)
        humans_before=sum(1 for x in turns[:i] if x[0]=='user')
        refs=re.findall(r'@[~./\w-]+|https?://\S+',t)
        rows.append(dict(t=t.strip(),prev=prev,turn=humans_before,deictic=bool(deictic.search(t)),
            prev_q=bool(prev and re.search(r'\?\s*$|\b(option|which|want me|should I|shall I|do you want)\b',prev[-600:],re.I)),
            prev_len=len(prev.split()) if prev else 0, refs=refs, ts=ts, f=f))
json.dump(rows,open('ctx.json','w'))
n=len(rows); P=lambda k:f"{sum(r[k] for r in rows)}/{n} ({100*sum(r[k] for r in rows)//n}%)"
print('human spec-intent prompts',n)
print(' first turn of session      ',sum(r['turn']==0 for r in rows))
print(' deictic/anaphoric          ',P('deictic'))
print(' answers an agent question  ',P('prev_q'))
print(' references artifact @/url  ',sum(bool(r['refs']) for r in rows))
pl=sorted(r['prev_len'] for r in rows if r['prev_len']); print(' preceding agent msg words median',pl[len(pl)//2],'p90',pl[int(.9*len(pl))])
dep=[r for r in rows if r['deictic'] or r['prev_q'] or (r['turn']>0 and len(r['t'].split())<15)]
print(' context-dependent (any)    ',f"{len(dep)}/{n} ({100*len(dep)//n}%)")
