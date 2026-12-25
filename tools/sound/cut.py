import json,wave,array,math,glob,os,sys
def load(p):
    w=wave.open(p);n=w.getnframes();a=array.array('h',w.readframes(n));return a,w.getframerate(),w.getnchannels()
def env(p,step=.02):
    a,r,c=load(p);st=int(r*step)*c
    return [20*math.log10(max(1,max(map(abs,a[i:i+st:3]or[0])))/32768) for i in range(0,len(a),st)]
def segs(p,gap=.45,step=.02):
    e=env(p,step);top=max(e);th=max(top-38,-52);on=[x>th for x in e];S=[];i=0
    while i<len(on):
        if on[i]:
            j=k=i
            while k<len(on) and (k-j)*step<gap:
                if on[k]:j=k
                k+=1
            if (j-i+1)*step>=.06:S.append([round(i*step,2),round((j+1)*step,2)])
            i=k
        else:i+=1
    return S
def match(p,rows):
    """Lays the pieces of sound on the lines, in order, so that the lengths fit best."""
    S=segs(p,.32);n=len(rows);m=len(S)
    if m<n:S=segs(p,.2);m=len(S)
    if m<n:return None
    INF=1e9;D=[[INF]*(m+1) for _ in range(n+1)];B=[[0]*(m+1) for _ in range(n+1)];D[0][0]=0
    for i in range(1,n+1):
        want=rows[i-1]['end']-rows[i-1]['start'];mid=(rows[i-1]['end']+rows[i-1]['start'])/2
        for j in range(i,m+1):
            for k in range(i-1,j):
                if D[i-1][k]>=INF:continue
                a,b=S[k][0],S[j-1][1];gaps=[S[x+1][0]-S[x][1] for x in range(k,j-1)]
                before=S[k][0]-S[k-1][1] if k else 1
                c=D[i-1][k]+abs(math.log(max(.1,b-a)/want))*2+abs((a+b)/2-mid)*.6+sum(max(0,g-.5) for g in gaps)*2+max(0,.8-before)*3
                if c<D[i][j]:D[i][j]=c;B[i][j]=k
    j=m;out=[]
    for i in range(n,0,-1):k=B[i][j];out.append([S[k][0],S[j-1][1]]);j=k
    return out[::-1],round(D[n][m]/n,2)
if __name__=='__main__':
    J={j['out']:j for j in json.load(open('speech.json',encoding='utf8'))}
    for p in sorted(glob.glob('b/v*/out/say/*.wav')):
        k='say/'+os.path.basename(p)[:-4];r=match(p,J[k]['transcript']);print(k,len(J[k]['transcript']),r and r[1],r and [f"{a}-{b}({x['start']}-{x['end']})" for (a,b),x in zip(r[0],J[k]['transcript'])][:6])
