import json,re
L=json.load(open('lines.json',encoding='utf8'));C=json.load(open('cast/cast.json',encoding='utf8'))
OV={ # what is said where the page shows a key, a name or a number
"You're low. Press Q and I'll patch what I can.":"You're low. Let me patch what I can.",
"You're low, and I'm still catching my breath. Drink something red. H.":"You're low, and I'm still catching my breath. Drink something red.",
"Press F, and I'll ask it to be gentle.":"Go on, and I'll ask it to be gentle.",
"There's something left of it. Stand close and press F, if you'd like it on our side.":"There's something left of it. Stand close, if you'd like it on our side.",
"We're in step. V, whenever you like.":"We're in step. Whenever you like.",
"Hold on. We're breathing at the same time. Press V before one of us notices.":"Hold on. We're breathing at the same time. Quick, before one of us notices.",
"The moss soaks up everything. Press R and let me think. The world slows down, and I'll show you where it's thin.":"The moss soaks up everything. Let me think. The world slows down, and I'll show you where it's thin.",
"There's something left of it. It isn't angry any more. Stand next to it and press F. I'll hold the door.":"There's something left of it. It isn't angry any more. Stand next to it. I'll hold the door.",
"Oh. That one's been eating the others. Press R and let me think. I'll show you where it's open.":"Oh. That one's been eating the others. Let me think. I'll show you where it's open.",
"You've got points to spend. Press Tab for the System. Ask me if you're unsure, I have opinions and a spreadsheet.":"You've got points to spend. Ask me if you're unsure, I have opinions and a spreadsheet.",
"Nothing in that slot yet. Press T and tell me what you'd like it to do.":"Nothing in that slot yet. Tell me what you'd like it to do.",
"Not enough mana for {name}. It comes back on its own, and hitting things helps.":"Not enough mana. It comes back on its own, and hitting things helps.",
"Nobody to call yet. When something strong falls, stand next to what's left and press F.":"Nobody to call yet. When something strong falls, stand next to what's left.",
"I'm back! I'm back. Don't ever let anybody put a price tag on me again. Press V, {name}. Together, now!":"I'm back! I'm back. Don't ever let anybody put a price tag on me again. Together, now!",
"No walking needed for this one. Press T and tell me about the spell.":"No walking needed for this one. Tell me about the spell.",
"Pick a direction you don't like and press 1.":"Pick a direction you don't like, and let it have it.",
"Nowhere to be. Press Tab, spend your points, feel powerful.":"Nowhere to be. Spend your points, feel powerful.",
"That one can't be dodged. Get behind my ward! Press Q!":"That one can't be dodged. Get behind my ward!",
"Rank {rank}. I've known people who needed ten years for that. I've also known people who needed one afternoon and a funeral.":"I've known people who needed ten years for that. I've also known people who needed one afternoon and a funeral.",
"DEATHS SO FAR: {deaths}. THE PARCEL IS NOT INCLUDED. I WOULD PREFER THAT IT STAYED THAT WAY.":"The parcel is not included. I would prefer that it stayed that way.",
"{kills} MONSTERS. I HAVE COUNTED YOURS AS WELL. MOST OF THEM WERE SMALL.":"I have counted yours as well. Most of them were small.",
"Parcels opened: {opened}. It was four, last time. Either you're getting bolder, or I'm telling it wrong.":"It was four, last time. Either you're getting bolder, or I'm telling it wrong.",
"YOU LASTED {lasted} SECONDS.":None,
"{name}. Very nice. Stamp, stamp, and one more for luck.":"Very nice. Stamp, stamp, and one more for luck.",
"{name}. Two of those would have been a problem. Class?":"Two of those would have been a problem. Class?",
"{name}. It's the mask. It's the actual mask.":"It's the mask. It's the actual mask.",
"And {name}? Whoever's behind that door, they made something they couldn't stop. Be quick about it. But be kind.":"And you? Whoever's behind that door, they made something they couldn't stop. Be quick about it. But be kind.",
"Do you know what I like about you, {name}? You ask before you touch things.":"Do you know what I like about you? You ask before you touch things.",
"Number 4,021,999. Skill: other.":"Number four million, twenty-one thousand, nine hundred and ninety-nine. Skill: other.",
"Number 4,022,000. That's me. I was standing right behind you.":"Number four million and twenty-two thousand. That's me. I was standing right behind you.",
}
KEY=re.compile(r'\b(Press|press|Tab|Shift|Space|mouse button|988)\b|\b[QHFRTVMCE]\b')
def spoken(l):
    t=l['text']
    if t in OV:return OV[t]
    if l['wave']==2 and KEY.search(t):return None
    t=re.sub(r',? ?\{name\}','',t).replace('*','').replace(' / ',' ')
    if '{' in t or '\\' in t:return None
    if l['who']=='sword':t='. '.join(p[:1]+p[1:].lower() for p in t.split('. '));t=re.sub(r'\bi\b','I',t);t=re.sub(r'([!?] )(\w)',lambda m:m[1]+m[2].upper(),t).replace('noriko','Noriko')
    return re.sub(r'\s+',' ',t).strip()
RATE=dict(king=8.5,elder=11,sword=11,collector=12,farmer=11,weaver=12,souta=16,mikka=16,sylwen=12.5)
HOW={'aldovic':'An intimate, warm, witty companion speaking close to the listener. Gentle comic timing, sincere, relaxed, clearly articulated.',
'temp':'Exhausted, deadpan office clerk, apologetic.','maren':'Dry, level, tired but quietly caring.','dagna':'Loud, blunt and earthy with a smile underneath.','sylwen':'Calm, airy and precise.','mikka':'Fast, cheeky saleswoman, bright.','tobb':'Easy-going, chatty gate guard.','pip':'An adult performer: bright, eager, playful, bold as a knight in a story.','bram':'Hearty, comfortable innkeeper.','farmer':'Slow old countryman.','weaver':'Soft and dreamy.','elder':'Very old, gentle, creaky.','potter':'Mild and worried.','souta':'An adult performer: nervous, hurried, over-apologetic, good-hearted.','noriko':'Polite, flustered, good-humoured.','sword':'Bellowing, pompous and theatrical, as if every sentence were carved in stone.','idris':'Soft, wry, weary and kind.','collector':'Quiet, smooth, exact, courteous and menacing.','king':'Ancient, very slow, deep, sad, half asleep.'}
R=[]
for l in L:
    s=spoken(l)
    if s:R.append(dict(l,say=s))
jobs=[];cur=[];
def flush():
    global cur
    if not cur:return
    t=0.3;rows=[]
    for l in cur:
        d=round(max(0.8,len(l['say'])/RATE.get(l['who'],14)+0.3*len(re.findall(r'[.!?…]+ ',l['say']))+0.2),2)
        tx=(f"[{l['face']}] " if l['face'] else '')+l['say'];rows.append({'start':round(t,2),'end':round(t+d,2),'text':tx});l['at']=[round(t,2),round(t+d,2)];t+=d+1.0
    n=len(jobs);w=cur[0]['who']
    jobs.append({'out':f'say/{w}-{n:03d}','voice_id':C[w]['voice_id'],'seconds':round(min(60,t),1),'wave':cur[0]['wave'],
     'caption':{'description':HOW[w]+' Separate lines from a fantasy game, with about one second of complete silence between them. Natural acting, dry close studio recording, no music, no effects.','language':'English'},'transcript':rows,'lines':cur});cur=[]
order=sorted(range(len(R)),key=lambda i:(R[i]['wave'],R[i]['who'],R[i]['face']=='shout',i))
tot=0
for i in order:
    l=R[i];d=len(l['say'])/RATE.get(l['who'],14)+1.5
    if cur and (tot+d>24 or cur[0]['who']!=l['who'] or cur[0]['wave']!=l['wave'] or (cur[0]['face']=='shout')!=(l['face']=='shout')):flush();tot=0
    cur.append(l);tot+=d
flush();json.dump(jobs,open('speech.json','w',encoding='utf8'),ensure_ascii=False)
for w in (1,2):print('wave',w,sum(j['wave']==w for j in jobs),'takes',round(sum(j['seconds'] for j in jobs if j['wave']==w)/60),'min')
print(len(R),'of',len(L))
A=[j for j in jobs if j['wave']==1]
# one take of everybody first
seen=set();first=[]
for j in A:
    w=j['voice_id']
    if w not in seen:seen.add(w);first.append(j)
clean=lambda js:[{k:v for k,v in j.items() if k not in('lines','wave')} for j in js]
json.dump(clean(first),open('v0.json','w',encoding='utf8'),ensure_ascii=False);print(len(first))
