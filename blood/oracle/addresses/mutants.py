"""Mutation run for pkg/bech32 and pkg/addresses: edits one line at a time, runs that package's tests, restores the file.

python3 mutants.py [index,index,...]     needs `blood` on PATH and a clean tree; about 30 s a mutant.
Mutant 20 changes nothing on purpose: it must survive. Index 0-2 name constants that moved to pkg/quirks.
"""
import subprocess,os,sys
W=os.path.dirname(os.path.abspath(__file__))+'/../../'
env=dict(os.environ)
A='pkg/addresses/addresses.blood';V='pkg/addresses/varuint.blood';B='pkg/addresses/byron.blood';S='pkg/addresses/base58.blood';X='pkg/bech32/bech32.blood';C='pkg/bech32/cip14.blood'
M=[
(A,'STRICT_POINTER_VERSION: u64 = 9','STRICT_POINTER_VERSION: u64 = 10'),
(A,'NO_TRAILING_BYTES_VERSION: u64 = 7','NO_TRAILING_BYTES_VERSION: u64 = 8'),
(A,'NO_TRAILING_BYTES_VERSION: u64 = 7','NO_TRAILING_BYTES_VERSION: u64 = 6'),
(A,'header & 0x8e != 0','header & 0x86 != 0'),
(A,'header & 0xee != 0xe0','header & 0xe6 != 0xe0'),
(A,'if bytes[0] & 0xee == 0xe0','if bytes[0] & 0xfe == 0xe0'),
(A,'slot > std.u32.MAX ||','slot >= std.u32.MAX ||'),
(A,'|| cert_idx > std.u16.MAX','|| cert_idx > std.u32.MAX'),
(A,'if d.variant != .Bech32 {','if false {'),
(A,'if d.data.len() > 0 && d.data[0] == BYRON_HEADER {','if false {'),
(A,'0 => .Key(read_hash(bytes, mut at)?)','0 => .Script(read_hash(bytes, mut at)?)'),
(A,'.Script(h) => bech32_text(pallas.bech32.cip5.SCRIPT, h.bytes)\n        _','.Script(h) => bech32_text(pallas.bech32.cip5.STAKE_SHARED_VKH, h.bytes)\n        _'),
(V,'mut at, 5, 0xf0','mut at, 5, 0xe0'),
(V,'mut at, 3, 0xfc','mut at, 3, 0xf8'),
(V,'mut at, 3, 0xfc','mut at, 4, 0xfc'),
(V,'if value > std.u64.MAX >> 7','if value > std.u64.MAX >> 6'),
(V,'at - start > 1 && ','at - start > 2 && '),
(B,'if std.hash.crc32(payload) != crc','if false'),
(B,'if d.tag(data)? != 24','if d.tag(data)? > 99999'),
(B,'&& key <= p {','&& key < p {'),
(B,'2 => .NetworkTag(whole_magic(value)?)','2 => .NetworkTag(whole_magic(value)? | 0)'),
(B,'if d.at() - from != head_len(n) {','if false {'),
(B,'if d.at() - from != head_len(bytes.len()) + bytes.len() {','if false {'),
(B,'let magic = canonical_uint(mut d, value, std.u32.MAX.to_u64())?\n    expect_end(d, value)?','let magic = canonical_uint(mut d, value, std.u32.MAX.to_u64())?'),
(B,'let path = canonical_bytes(mut d, value)?\n    expect_end(d, value)?','let path = canonical_bytes(mut d, value)?'),
(B,'let payload = definite_bytes(mut d, data)?\n        let crc','let payload = d.bytes(data)?\n        let crc'),
(B,'let value = definite_bytes(mut d, data)?','let value = d.bytes(data)?'),
(B,'if value.len() > MAX_BASE58_LEN','if value.len() > MAX_BASE58_LEN + 1'),
(B,'if d.at() != at + 1 {','if false {'),
(B,'if key.len() != 64 {','if false {'),
(B,'&& (key == 1 || key == 2)','&& key == 1'),
(B,'if a.decode()?.attributes.network_tag().is_some() { .Testnet }','if a.decode()?.attributes.network_tag().is_some() { .Mainnet }'),
(S,'let zeros = leading(raw, \'1\')','let zeros: u64 = 0'),
(S,'let zeros = leading(data, 0)','let zeros: u64 = 0'),
(X,'if bits >= 5 || ','if '),
(X,' || (acc & spare_mask) != 0',''),
(X,'if upper && lower { fail .MixedCase }\n    let .Some','let .Some'),
(X,'MAX_HRP_LEN: u64 = 83','MAX_HRP_LEN: u64 = 84'),
(X,'MAX_HRP_LEN: u64 = 83','MAX_HRP_LEN: u64 = 82'),
(X,'c < 33 || c > 126','c < 32 || c > 127'),
(C,'message.push_bytes(policy_id)\n    message.push_bytes(asset_name)','message.push_bytes(asset_name)\n    message.push_bytes(policy_id)'),
(B,'&& (key == 1 || key == 2)','&& key == 2'),
(A,'at != bytes.len() && !pallas.quirks.address_may_have_trailing_bytes(decoder_version)','false'),
(A,'if pallas.quirks.pointer_may_overflow(decoder_version)','if pallas.quirks.address_may_have_trailing_bytes(decoder_version)'),
]
sel=range(len(M)) if len(sys.argv)<2 else [int(x) for x in sys.argv[1].split(',')]
for i in sel:
    f,a,b=M[i]; p=W+f; o=open(p).read()
    if o.count(a)<1: print(i,'NOT FOUND',a,flush=True); continue
    open(p,'w').write(o.replace(a,b,1))
    try:
        r=subprocess.run(['blood','test',os.path.dirname(f)],cwd=W,env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=400)
        t=(r.stdout+r.stderr).strip().split('\n')[-1]
        k='killed' if 'failed=0' not in t else ('REFUSED' if 'refused=0' not in t else 'SURVIVED')
        print(i,k,f.split('/')[-1],repr(b[:60]),t[-90:],flush=True)
    finally: open(p,'w').write(o)
