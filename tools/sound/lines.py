import re,json,collections
G='D:/Isekai/crates/core/src/game/'
rd=lambda f:open(G+f,encoding='utf8').read()
un=lambda t:t.replace('\\"','"').replace("\\'","'").replace('\\\\','\\')
L=collections.OrderedDict()
def add(who,text,face='',wave=1):
    t=un(text).strip()
    if len(t)<2 or (who,t) in L:return
    L[(who,t)]={'who':who,'text':t,'face':face,'wave':wave}
for l in rd('script.txt').splitlines():
    s=l.strip()
    if not s or s[0] in '#=?-~!':continue
    s=re.sub(r'^\[.*?\]\s*','',s)
    if ': ' in s:
        w,t=s.split(': ',1);m=re.match(r'(\w+)(?: \((\w+)\))?',w);add(m[1],t,m[2] or '')
lit=r'"((?:[^"\\]|\\.)*)"'
sent=lambda t:re.search(r'[.!?]("|\\")?$',t)
# Aldovic in play
SK={'others.rs','past.rs'}
for f in ['aldovic/mod.rs','fate.rs','places.rs','resonance.rs','story.rs','mod.rs','hero.rs','shots.rs','past.rs','others.rs']:
    for n,l in enumerate(rd(f).splitlines(),1):
        if re.search(r'\.(say|say_once|shout)\(',l) and 'fn ' not in l:
            for m in re.findall(lit,l):
                if sent(m):add('aldovic',m)
for m in re.findall(r'^\s*(?:say|won|over): '+lit,rd('fate.rs'),re.M):add('aldovic',m)
ls=lambda f,a,b=None:'\n'.join(rd(f).splitlines()[a-1:(b or a)])
for f,a,b in [('aldovic/mod.rs',231,234),('aldovic/mod.rs',273,273),('aldovic/mod.rs',277,277),('aldovic/mod.rs',356,356),('resonance.rs',202,202),('story.rs',1843,1846),('fate.rs',1774,1774),('others.rs',921,924),('places.rs',455,458),('shots.rs',627,627)]:
    for m in re.findall(lit,ls(f,a,b)):
        if sent(m):add('aldovic',m)
add('aldovic','Too early, though. All the stones went dark. I think one of them sighed.')
add('aldovic','Bound, and already making itself at home.')
D=rd('data.rs')
for m in re.findall(r'\bcall: '+lit,D):add('aldovic',m,'shout')
for m in re.findall(r'lore: \[(.*?)\]',D,re.S):
    for x in re.findall(lit,m):add('aldovic',x)
def o(w,a,b=None):
    for m in re.findall(lit,ls('others.rs',a,b)):
        if (sent(m) or m.isupper()) and (w=='sword')==m.isupper():add(w,m,'shout' if w!='collector' else '')
for w,a in [('souta',423),('sword',905),('noriko',906),('souta',936),('noriko',937),('idris',938),('souta',939),('noriko',940),('sword',945),('souta',998),('souta',1109),('sword',1158),('souta',1152),('souta',1155),('souta',1179),('souta',1204),('souta',1301),('souta',1351),('souta',1353),('sword',1431),('noriko',1432),('sword',1438),('noriko',1440),('collector',1574),('collector',1580),('collector',1592),('collector',1594)]:o(w,a)
o('noriko',1113,1116);o('sword',1113,1116)
S=rd('shop.rs').splitlines()
who=None
for l in S[40:66]:
    if '"forge"' in l:who='dagna'
    elif '"brew"' in l:who='sylwen'
    elif '_ => Words' in l:who='mikka'
    if who and not 'title' in l:
        for m in re.findall(lit,l):
            if sent(m):add(who,m)
R=rd('aldovic/lore.rs')
for m in re.findall(lit,R):
    if ' / ' in m:add('aldovic',m,'poem',2)
    elif sent(m) and len(m)>12 and m[0].isupper():add('aldovic',m,'',2)
for f in ['aldovic/extra.rs','aldovic/mind.rs','aldovic/words.rs']:
    for l in rd(f).splitlines():
        if l.strip().startswith('//') or 'assert' in l:continue
        for m in re.findall(lit,l):
            if sent(m) and len(m)>22 and m.lstrip('\\"')[:1].isupper() and '{' not in m:add('aldovic',m,'',2)
# Aldovic is read, not heard.
out=[l for l in L.values() if l['who']!='aldovic'];json.dump(out,open('lines.json','w',encoding='utf8'),ensure_ascii=False,indent=0)
for w in (1,2):
    x=[l for l in out if l['wave']==w];print(w,len(x),sum(len(l['text']) for l in x),round(sum(len(l['text']) for l in x)/14/60),'min')
print(collections.Counter(l['who'] for l in out))
for l in out:
    if re.search(r'\b(Press|press|Tab|LMB|RMB|Shift|Click|click)\b|\b[QHFRTVM]\b|\{|\\|\d',l['text']):print(l['who'],l['wave'],'|',l['text'])
