import sys;sys.path.insert(0,'/home/claude/scratch/history/tools')
from mn import *
import glob,os
D='/home/claude/scratch/history/'
def full(p):return os.path.basename(glob.glob(D+p+'*.tx')[0])[:-3]
rows=[('705e920db5336e33369d0935a0e2d0353638b6f6580d26357f90c77d56f980d8','pointer 4495800 11 0'),
('ac595cf732f5f0a418b326d418ac50cf57e36897d695191b7ec4870f671cd07a','pointer 20095460 2 0'),
('0b7d85a451495722fd790837de7718ff36096c267cc8f9a31f6f39d0249f155d','pointer 53004562 9 0'),
('b4afeef774018ac51b2e363e24d4c35154b92d61e7e5dd3bd4fee0216755f997','pointer 78312587 5 0'),
('0ad3f184b3b5708ed823e5fe6808201d6935eac777d4547f2cba2e9b3707857d','pointer 156960568 15 0'),
('369826b2f60b443d27966d222fa5bedc6b900326b77a09f15473d77f5ef2871c','address of 78 bytes'),
('b2a591ac219ce6dcca5847e0248015209c7cb0436aa6bd6863d0c1f152a60bc5','v3 cost model of 297 values'),
(full('c9628b37'),'closed upper bound')]
rows+=[(full(p),'parent of c9628b37') for p in('06a129b5','3a25470e','85be767c','abadfe51')]
o='# mainnet: slot, block hash, transaction hash, what it is here, transaction bytes\n'
for h,n in rows:
    m=get('/txs/'+h);o+='\t'.join([str(m['slot']),m['block'],h,n,tx(h).hex()])+'\n';print(m['slot'],h[:8],n,len(o))
open(sys.argv[1]+'mainnet.tsv','w').write(o)
