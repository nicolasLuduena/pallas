import sys;sys.path.insert(0,'/home/claude/scratch/history/tools')
from scan import *
sys.setrecursionlimit(5000)
def kinds(n,d):
    return {0:'uint',1:'nint',2:'bytes',3:'text',4:'arr',5:'map',6:'tag',7:'simple'}[n.mt]+('*' if n.indef else '')
for f in sorted(glob.glob('/home/claude/wt/history/test_data/*.tx')):
    d=load(f);name=os.path.basename(f)
    if 'dijkstra' in name:continue
    try:
        n,e=parse(d)
        if n.mt==4 and n.ch and n.ch[0].mt in(4,) : print(name,'byron',len(d));continue
        b=n.ch[0];w=n.ch[1]
        out=[]
        for j in range(0,len(b.ch),2):
            k=b.ch[j].v;x=b.ch[j+1]
            t=''
            if x.mt==6:t='tag%d'%x.v
            if k in(0,13,14,18):
                u=x.ch[0] if x.mt==6 else x
                r=[d[q.a:q.b] for q in u.ch]
                if len(r)!=len(set(r)):t+=' DUP'
            out.append('%s%s%s'%(k,kinds(x,d) if x.indef else '',(':'+t) if t else ''))
        ws=[]
        for j in range(0,len(w.ch),2):
            x=w.ch[j+1];u=x.ch[0] if x.mt==6 else x
            r=[d[q.a:q.b] for q in (u.ch or [])]
            ws.append('%s%s%d%s'%(w.ch[j].v,kinds(x,d),len(u.ch or []),' DUP' if u.mt==4 and len(r)!=len(set(r)) else ''))
        inv=None
        if len(n.ch)==4:inv=n.ch[2].v
        a=get(b,0);r=get(b,18);ov=False
        if a and r:
            un=lambda z:z.ch[0] if z.mt==6 else z
            ov=bool({d[q.a:q.b] for q in un(a).ch}&{d[q.a:q.b] for q in un(r).ch})
        print(name,hashlib.blake2b(d[b.a:b.b],digest_size=32).hexdigest()[:16],len(d),'els',len(n.ch),'valid',{21:True,20:False}.get(inv),'overlap' if ov else '','body',out,'wits',ws)
    except Exception as ex:print(name,'ERR',repr(ex))
