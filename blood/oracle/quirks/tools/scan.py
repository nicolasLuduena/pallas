import sys,hashlib,glob,os
sys.setrecursionlimit(200000)
class N:
    __slots__=('mt','v','ch','a','b','indef','nonmin','raw')
def parse(d,i=0):
    n=N();n.a=i;ib=d[i];mt=ib>>5;ai=ib&31;i+=1;n.indef=False;n.nonmin=False;n.ch=None
    if ai<24:v=ai
    elif ai<28:
        l=1<<(ai-24);v=int.from_bytes(d[i:i+l],'big');i+=l
        n.nonmin=(l==1 and v<24) or (l>1 and v<(1<<(4*l)))
    elif ai==31:v=None;n.indef=True
    else:raise ValueError('ai')
    n.mt=mt;n.v=v
    if mt in(2,3):
        if n.indef:
            n.ch=[]
            while d[i]!=0xff:
                c,i=parse(d,i);n.ch.append(c)
            i+=1;n.raw=b''.join(c.raw for c in n.ch)
        else:n.raw=d[i:i+v];i+=v
    elif mt in(4,5):
        n.ch=[];k=(v*(2 if mt==5 else 1)) if v is not None else None
        while (k is None and d[i]!=0xff) or (k is not None and len(n.ch)<k):
            c,i=parse(d,i);n.ch.append(c)
        if k is None:i+=1
    elif mt==6:
        c,i=parse(d,i);n.ch=[c]
    n.b=i
    return n,i
def get(m,k):
    r=[m.ch[j+1] for j in range(0,len(m.ch),2) if m.ch[j].mt==0 and m.ch[j].v==k]
    return r[-1] if r else None
def bh(b):return hashlib.blake2b(b,digest_size=32).hexdigest()
def load(f):
    s=open(f,'rb').read()
    try:return bytes.fromhex(s.decode().strip())
    except Exception:return s
