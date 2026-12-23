import sys;sys.path.insert(0,'/home/claude/scratch/history/tools')
from scan import *
def addr_notes(raw,out):
    h=raw[0]
    if h==0x82:return
    t=h>>4
    exp={0:57,1:57,2:57,3:57,6:29,7:29}.get(t)
    if h&0x0e: out.append('addr header junk %s'%raw.hex())
    if exp and len(raw)!=exp: out.append('addr len %d type %d %s'%(len(raw),t,raw.hex()))
    if t in(4,5): out.append('POINTER %s'%raw.hex())
def uns(n):
    return n.ch[0] if n.mt==6 and n.v==258 else n
def dup(d,items,label,out):
    r=[d[x.a:x.b] for x in items]
    if len(set(r))!=len(r):out.append('DUP '+label+' %d->%d'%(len(r),len(set(r))))
for f in sorted(glob.glob('/home/claude/wt/history/test_data/*.block')):
    d=load(f);out=[]
    try:
        n,e=parse(d)
        if e!=len(d):out.append('trailing')
        era=n.ch[0].v;blk=n.ch[1];hdr=blk.ch[0];name=os.path.basename(f)
        if era<2:
            hh=bh(bytes([0x82,era])+d[hdr.a:hdr.b])
            print(name,'byron',era,'consensus',d[hdr.ch[3].a:hdr.ch[3].a+12].hex(),'hash',hh);continue
        hb=hdr.ch[0];slot=hb.ch[1].v
        pv=(hb.ch[13].v,hb.ch[14].v) if len(hb.ch)==15 else ((hb.ch[9].ch[0].v,hb.ch[9].ch[1].v))
        prev=hb.ch[2]
        txs=blk.ch[1].ch;wits=blk.ch[2].ch
        for i,tx in enumerate(txs):
            ks=[tx.ch[j].v for j in range(0,len(tx.ch),2)]
            if len(set(ks))!=len(ks):out.append('dupkey body')
            if tx.indef:out.append('tx%d indef body'%i)
            for k in(0,13,14,18):
                x=get(tx,k)
                if x:
                    u=uns(x);dup(d,u.ch,'tx%d key%d'%(i,k),out)
            a=get(tx,0);r=get(tx,18)
            if a and r:
                sa={d[x.a:x.b] for x in uns(a).ch};sr={d[x.a:x.b] for x in uns(r).ch}
                if sa&sr:out.append('tx%d ref/input overlap'%i)
            outs=(get(tx,1).ch if get(tx,1) else [])+([get(tx,16)] if get(tx,16) else [])
            for o in outs:
                ad=(o.ch[0] if o.mt==4 else get(o,0));val=(o.ch[1] if o.mt==4 else get(o,1))
                addr_notes(ad.raw,out)
                if val.mt==4 and len(val.ch)>1:
                    ma=val.ch[1]
                    if not ma.ch:out.append('tx%d empty multiasset'%i)
                    pk=[ma.ch[j].raw for j in range(0,len(ma.ch),2)]
                    if len(set(pk))!=len(pk):out.append('tx%d dup policy'%i)
                    for j in range(1,len(ma.ch),2):
                        am=ma.ch[j]
                        if not am.ch:out.append('tx%d empty policy'%i)
                        an=[am.ch[q].raw for q in range(0,len(am.ch),2)]
                        if len(set(an))!=len(an):out.append('tx%d dup asset'%i)
                        if any(am.ch[q].v==0 for q in range(1,len(am.ch),2)):out.append('tx%d zero asset'%i)
            for c in (uns(get(tx,4)).ch if get(tx,4) else []):
                def hs(x):
                    if x.mt==2 and len(x.raw) not in(28,32,29) :out.append('tx%d cert%d odd bytes len %d'%(i,c.ch[0].v,len(x.raw)))
                    elif x.ch and x.mt!=2 and x.mt!=3:[hs(y) for y in x.ch]
                hs(c)
            if get(tx,6):out.append('tx%d update'%i)
            w=wits[i]
            for j in range(0,len(w.ch),2):
                k=w.ch[j].v;x=w.ch[j+1];u=uns(x)
                if u.mt==4:
                    if not u.ch:out.append('tx%d wit%d empty'%(i,k))
                    dup(d,u.ch,'tx%d wit%d'%(i,k),out)
                if k==5:
                    if u.mt==5:
                        kk=[d[u.ch[q].a:u.ch[q].b] for q in range(0,len(u.ch),2)]
                        if len(set(kk))!=len(kk):out.append('tx%d dup redeemer map key'%i)
                    else:
                        kk=[(q.ch[0].v,q.ch[1].v) for q in u.ch]
                        if len(set(kk))!=len(kk):out.append('tx%d dup redeemer list ptr'%i)
                        if era==7:out.append('tx%d conway list redeemers'%i)
        inv=[x.v for x in blk.ch[4].ch] if len(blk.ch)>4 else None
        if len(blk.ch)==4 and era>=5:out.append('4-element block')
        aux=blk.ch[3]
        if len(d)>0:
            def nm(x):
                c=1 if x.nonmin else 0
                return c+sum(nm(y) for y in (x.ch or []))
            q=nm(blk)
            if q:out.append('nonminimal heads %d'%q)
        print(name,'wrap',era,'slot',slot,'pv',pv,'hash',bh(d[hdr.a:hdr.b])[:16],'txs',len(txs),'invalid',inv,'prev',None if prev.mt==7 else prev.raw.hex()[:8],'|',sorted(set(out))[:12])
    except Exception as ex:print(os.path.basename(f),'ERR',repr(ex),out)
