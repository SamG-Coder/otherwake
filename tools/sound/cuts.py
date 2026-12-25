"""Finds every spoken line in its take: python cuts.py <folder>. Writes cuts.json, and doubt.json with what does not fit."""
import json,glob,os,sys,re
root=sys.argv[1] if len(sys.argv)>1 else '.'
from cut import match
# Aldovic is read, not heard.
J=[j for j in json.load(open(f'{root}/speech.json',encoding='utf8')) if j['lines'][0]['who']!='aldovic']
F={os.path.basename(p)[:-4]:p for p in glob.glob(f'{root}/b/*/out/say/*.wav')}
from concurrent.futures import ProcessPoolExecutor
def one(j):
    k=j['out'][4:]
    return j['out'],(match(F[k],j['transcript']) if k in F else 'none')
# Takes with long pauses inside a line, measured by hand.
BY_HAND={'say/king-158':[[.1,10.95],[11.85,21.4]]}
def key(l):
    t=l['text'].replace('{rank}','#')
    return re.sub(r'\{(deaths|kills|opened|lasted)\}','#',t)
if __name__=='__main__':
    out=[];doubt=[];gone=0
    with ProcessPoolExecutor(6) as ex:R=dict(ex.map(one,J,chunksize=4))
    for j in J:
        r=R[j['out']]
        if j['out'] in BY_HAND and r!='none':r=(BY_HAND[j['out']],0)
        if r=='none':gone+=1;continue
        if r is None:doubt.append([j['out'],'fewer pieces than lines',len(j['lines'])]);continue
        for (a,b),l,row in zip(r[0],j['lines'],j['transcript']):
            want=row['end']-row['start']
            if not .55<(b-a)/want<1.45:doubt.append([j['out'],round(b-a,2),round(want,2),l['say'][:70]])
            out.append(dict(take=j['out'],a=a,b=b,who=l['who'],key=key(l),say=l['say'],face=l['face'],wave=l['wave'],order=l['order']))
    # What was recorded again replaces the first take.
    # choice.json, written by whoever listened: "best" takes win over later ones, "text" lines are only read.
    p=f'{root}/choice.json';C=json.load(open(p,encoding='utf8')) if os.path.exists(p) else {'best':[],'text':[]}
    out.sort(key=lambda l:l['take'] in C['best'])
    last={(l['who'],l['key'],l['say']):l for l in out if l['say'] not in C['text']};out=list(last.values())
    # In the order of the story; what is shouted in a fight lies together.
    g=lambda l:'fight' if l['face']=='shout' else 'answers' if l['wave']==2 else 'tale'
    rank={'fight':0,'tale':1,'answers':2}
    for l in out:l['group']=g(l)
    out.sort(key=lambda l:(rank[l['group']],l['order']))
    json.dump(out,open(f'{root}/cuts.json','w',encoding='utf8'),ensure_ascii=False)
    json.dump(doubt,open(f'{root}/doubt.json','w',encoding='utf8'),ensure_ascii=False,indent=0)
    print(len(out),'lines found,',gone,'takes not there yet,',len(doubt),'in doubt');[print(*d) for d in doubt[:25]]
