import sys,re;sys.path.insert(0,'/home/claude/scratch/history/tools')
from scan import *
h=open('/home/claude/refs/dolos/crates/cardano/src/hacks.rs').read()
rows={m.group(1):int(m.group(2)) for m in re.finditer(r'"([0-9a-f]{64})#0" => (\d+)',h)}
seen=set()
for f in glob.glob('/home/claude/refs/dolos/crates/cardano/test_data/mainnet/update_proposal_blocks/*.cbor')+glob.glob('/home/claude/wt/history/test_data/*.block'):
    if any(x in f for x in('dijkstra','preprod-','preview-')):continue
    d=load(f);n,_=parse(d)
    if n.ch[0].v<2 or n.ch[0].v>6:
        if n.ch[0].v==1:
            import hashlib
            hh=bh(bytes([0x82,1])+d[n.ch[1].ch[0].a:n.ch[1].ch[0].b])
            if hh in rows:print('byron row',hh,rows[hh],os.path.basename(f))
        continue
    slot=n.ch[1].ch[0].ch[0].ch[1].v
    for tx in n.ch[1].ch[1].ch:
        u=get(tx,6)
        if u:
            t=bh(d[tx.a:tx.b]);p=u.ch[0].ch[1]
            print(t,slot,'submitted',208+(slot-4492800)//432000,'target',u.ch[1].v,'dolos',rows.get(t),'keys',[p.ch[j].v for j in range(0,len(p.ch),2)],os.path.basename(f)[:14])
