import sys;sys.path.insert(0,'/home/claude/scratch/history/tools')
from mn import *
B={208:2,236:3,251:4,290:5,298:6,365:7,394:8,507:9,537:10,644:11}
sizes={}
for e,v in B.items():
    if e==208: s,h=4492794,None; continue
    l=get(f'/epochs/{e-1}/blocks?order=desc&count=3')
    h=l[-1];m=get('/blocks/'+h)
    out=[json.loads(x) for x in run('blocks',str(m['slot']),h,'5').splitlines()]
    start=4492800+(e-208)*432000
    print(e,v,start,[(b['slot']-start,b['era'],'%d.%d'%(b['protocol']['version']['major'],b['protocol']['version'].get('minor',0)),len(b.get('transactions',[]))) for b in out],flush=True)
    sizes[e]=[(b['slot'],b['id'],[t['id'] for t in b.get('transactions',[])][:3]) for b in out]
json.dump(sizes,open('/home/claude/scratch/history/forks.json','w'))
