# independent: extended coordinates, own torsion derivation from doubling formulas
import hashlib,random,sys
p=2**255-19;L=2**252+27742317777372353535851937790883648493
d=(-121665*pow(121666,p-2,p))%p;I=pow(2,(p-1)//4,p)
R=random.Random(20261223)
def xrec(y,sgn):
    u=(y*y-1)%p;v=(d*y*y+1)%p
    x=u*pow(v,3,p)*pow(u*pow(v,7,p)%p,(p-5)//8,p)%p
    if (v*x*x-u)%p: x=x*I%p
    if (v*x*x-u)%p: return None
    return p-x if (x&1)!=sgn and x else x
def E(x,y): return (x,y,1,x*y%p)
def add(P,Q):
    a=(P[1]-P[0])*(Q[1]-Q[0])%p;b=(P[1]+P[0])*(Q[1]+Q[0])%p;c=2*d*P[3]*Q[3]%p;D=2*P[2]*Q[2]%p
    e,f,g,h=b-a,D-c,D+c,b+a
    return (e*f%p,g*h%p,f*g%p,e*h%p)
O=(0,1,1,0)
def mul(k,P):
    r=O
    for b in bin(k)[2:] if k else '': 
        r=add(r,r)
        if b=='1': r=add(r,P)
    return r
def aff(P):
    z=pow(P[2],p-2,p);return P[0]*z%p,P[1]*z%p
def enc(P):
    x,y=aff(P);return (y|(x&1)<<255).to_bytes(32,'little')
B=E(xrec(4*pow(5,p-2,p)%p,0),4*pow(5,p-2,p)%p)
# order-8 point
while 1:
    y=R.randrange(p);x=xrec(y,R.randrange(2))
    if x is None: continue
    T=mul(L,E(x,y))
    if enc(mul(4,T))!=enc(O): break
Ts=[mul(i,T) for i in range(8)]
# all encodings of small points, including noncanonical y and x=0 with sign
smalls=[]
for y in list({aff(t)[1] for t in Ts})+[p,p+1]:
    for s in (0,1): smalls.append((y|s<<255).to_bytes(32,'little'))
def dec(b):
    n=int.from_bytes(b,'little');x=xrec((n&(2**255-1))%p,n>>255)
    if x is None: return None
    return E(x if (x&1)==(n>>255) or x==0 else p-x,(n&(2**255-1))%p)
H=lambda r,k,m:int.from_bytes(hashlib.sha512(r+k+m).digest(),'little')
b32=lambda n:n.to_bytes(32,'little')
def out(l,m,k,r,s): print(l,m.hex() or '-',k.hex(),(r+b32(s)).hex())
N=int(sys.argv[1])
for i in range(N):
    m=R.randbytes(R.choice([0,1,31,47,48,63,64,65,111,112,200,R.randrange(700)]))
    kind=i%8
    if kind==0: # small key any encoding; S any < 2^256 sampled; R exactly right
        k=R.choice(smalls);A=dec(k);s=R.choice([R.randrange(L),L+R.randrange(L//2),R.randrange(2**253),2**253+R.randrange(2**255),L-1,L,L+1,2**252,2**253-1,2**253,0,1,2*L-1 if 2*L-1<2**253 else 0])
        ok=0
        for t in range(8): # guess hA then grind
            r=enc(add(mul(s%L,B),Ts[t]))
            h=H(r,k,m)%L
            if enc(add(mul(s%L,B),mul(h,add((-A[0]%p,A[1],1,-A[3]%p),O))))==r: ok=1;break
        out(f'a{i}-smallkey-ok{ok}',m,k,r,s)
    elif kind==1: # small R encodings, normal or mixed key
        a=R.randrange(1,L);k=enc(add(mul(a,B),R.choice([O,O]+Ts)));r=R.choice(smalls);s=H(r,k,m)*a%L
        out(f'a{i}-smallR',m,k,r,s+R.choice([0,0,L]))
    elif kind in(2,3): # mixed order key and R with matching torsion ground out by message
        a=R.randrange(1,L);kt=R.randrange(8);k=enc(add(mul(a,B),Ts[kt]));n=R.randrange(1,L);rt=R.randrange(8)
        r=enc(add(mul(n,B),Ts[rt]));mm=m
        for _ in range(40):
            h=H(r,k,mm)%L
            if (h*kt+rt)%8==0: break
            mm=m+R.randbytes(3)
        s=(n+h*a)%L
        out(f'a{i}-torsion{kt}{rt}-{(h*kt+rt)%8}',mm,k,r,s+R.choice([0,0,0,L]))
    elif kind==4: # unreduced-h trap: holds for h unreduced only
        a=R.randrange(1,L);kt=R.randrange(1,8);k=enc(add(mul(a,B),Ts[kt]));n=R.randrange(1,L);rt=R.randrange(8)
        r=enc(add(mul(n,B),Ts[rt]));mm=m
        for _ in range(60):
            h=H(r,k,mm)
            if (h*kt+rt)%8==0 and (h%L*kt+rt)%8: break
            mm=m+R.randbytes(3)
        out(f'a{i}-hfull',mm,k,r,(n+h*a)%L)
    elif kind==5: # S + jL whole range
        a=R.randrange(1,L);k=enc(mul(a,B));n=R.randrange(1,L);r=enc(mul(n,B));s=(n+H(r,k,m)*a)%L
        j=R.randrange(17)
        while s+j*L>=2**256:j-=1
        out(f'a{i}-plus{j}L',m,k,r,s+j*L)
    elif kind==6: # structured corruption of a valid one
        a=R.randrange(1,L);k=enc(mul(a,B));n=R.randrange(1,L);r=enc(mul(n,B));s=(n+H(r,k,m)*a)%L
        w=R.randrange(5)
        if w==0: r=bytes([*r[:31],r[31]^128])
        if w==1: k=bytes([*k[:31],k[31]^128])
        if w==2: s=(-s)%L
        if w==3: r=enc(mul(L-n,B))
        out(f'a{i}-corrupt{w}',m,k,r,s)
    else: # near-p and near-0 y for key and R, random S
        y=R.choice([R.randrange(40),p-1-R.randrange(40),p+R.randrange(19)])|R.randrange(2)<<255
        k=b32(y);A=dec(k);
        r=R.choice([b32(R.choice([R.randrange(40),p+R.randrange(19)])|R.randrange(2)<<255),enc(mul(R.randrange(L),B))])
        out(f'a{i}-edgey',m,k,r,R.randrange(L))
