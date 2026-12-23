import sys,glob,json,os,hashlib,collections;sys.path.insert(0,'/home/claude/scratch/history/tools')
from mn import *
import cbor2
g=lambda x:getattr(x,'value',x)
raw=tx('369826b2f60b443d27966d222fa5bedc6b900326b77a09f15473d77f5ef2871c');b=cbor2.loads(raw)[0]
print('odd address:',[(i,len(o[0]),o[0].hex()) for i,o in enumerate(b[1]) if len(o[0])==78], len(raw))
txs={}
for f in glob.glob('/home/claude/refs/chain-cache/*'):
    n=os.path.basename(f)
    if n.endswith('.jsonl'):
        net='mainnet' if n.startswith('mainnet') else 'preprod'
        for l in open(f):
            x=json.loads(l)
            for t in x.get('transactions') or []:
                if isinstance(t,dict) and 'cbor' in t: txs[t['id']]=(net,x.get('slot'),x.get('era'),t['cbor'])
    elif 'bf-' in n:
        net='mainnet' if n.startswith('mainnet') else 'preprod'
        try:v=json.load(open(f))
        except Exception:continue
        if isinstance(v,list) and v and isinstance(v[0],dict) and 'cbor' in v[0] and 'tx_hash' in v[0]:
            for t in v: txs.setdefault(t['tx_hash'],(net,None,None,t['cbor']))
c=collections.Counter((n,e) for n,s,e,_ in txs.values());print(len(txs),c)
for h,(net,s,e,x) in txs.items():
    try:t=cbor2.loads(bytes.fromhex(x))
    except Exception:continue
    if not isinstance(t,list) or not t or not isinstance(t[0],dict):continue
    b,w=t[0],t[1];tag=[]
    red=w.get(5)
    if red:
        if 3 in b and 8 not in b: tag.append('upper-only')
        if not isinstance(red,dict) and len({(r[0],r[1]) for r in g(red)})<len(g(red)): tag.append('DUP redeemer')
    cs=[k[0] for k in g(b.get(4,[]))]
    if set(cs)&{7,8} and red: tag.append(f'cert78 {cs} wit {sorted(w)}')
    if 18 in b and {tuple(i) for i in g(b[0])}&{tuple(i) for i in g(b[18])}: tag.append('OVERLAP inputs/ref')
    for o in b.get(1,[]):
        a=o[0] if isinstance(o,(list,tuple)) else o[0]
        if red and a[0]>>4==8: tag.append('byron output+script')
        if a[0]>>4 in(4,5): tag.append('POINTER '+a.hex())
        if a[0]>>4<8 and len(a) not in(57,29) and a[0]>>4 not in(4,5): tag.append(f'LEN {len(a)}')
    if len({tuple(i) for i in g(b[0])})<len(g(b[0])): tag.append('DUP input')
    if t[-2] is False if len(t)==4 else False: tag.append('invalid')
    if tag: print(net,s,e,h,sorted(set(tag)))
print('-----')
for h,(net,s,e,x) in txs.items():
    try:t=cbor2.loads(bytes.fromhex(x))
    except Exception:continue
    if not isinstance(t,list) or not isinstance(t[0],dict):continue
    b,w=t[0],t[1]
    if not w.get(5) or 3 not in b or 8 in b or b[3]>133660800:continue
    par={i[0].hex() for i in g(b[0])}|{i[0].hex() for i in g(b.get(18,[]))}
    r=w[5];u=[(q[0],q[1],tuple(q[3])) for q in g(r)]
    print(net,b[3],h[:12],'parents',len(par),'have',sum(p in txs for p in par),'scripts',[(k,len(w[k])) for k in(3,6,7) if k in w],u,'valid',t[2])
