import sys;sys.path.insert(0,'/home/claude/scratch/history/tools')
from bf import *
rows=[
('21fe6efb3b877051577feed395bbce496b9d5c85406a902f480c0b76fe374d87','pointer 10612742 0 0'),
('392e0b42f0b4eadfb6d095e863145e1bcd694fe20063d7368734bfd889fbc6fd','pointer 70549345 1 0'),
('b52f02288e3ce8c7e57455522f4edd09c12797749e2db32098ecbe980b645d45','v3 cost model of 297 values'),
('ccb27f6b0d58c25ae33fd821b62c387f5230dae930afd07489fa3df56ae56522','hard fork to 10'),
('79fb4bac13dfc272a53357309f70bc8c60f1950137b24585b850147251ff2554','hard fork to 11'),
('664464e3bead3c8915a65f6fd0a169d54452f0bc83816b3e732e47fd0288a0db','parent of 3c54488c'),
('3c54488ca2468f242cd05fd45977477160b3a14aa543a74c47f82e30156ab6ae','v3 deposit, register'),
('2d29ea197a47f2968936d645d17caa87353d7ee300463d70866a92af3f9c2cea','v3 deposit, unregister'),
('ed61b9f9e96cf67d3988947ab3e9f32812efe479f9afb181a253acd4f87ac4e1','parent of 3c5a20a7'),
('3c5a20a7cec97ba7c9f4a1250f1aa7f1f38be5c62c5d3ee59ed033d0a59114a2','v3 deposit, register with vote'),
]
o='# preprod (magic 1): slot, block hash, transaction hash, what it is here, transaction bytes\n'
for h,n in rows:
    m=get('/txs/'+h);o+='\t'.join([str(m['slot']),m['block'],h,n,tx(h).hex()])+'\n'
open(sys.argv[1],'w').write(o);print(len(o))
