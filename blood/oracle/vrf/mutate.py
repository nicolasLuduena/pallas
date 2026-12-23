"""Applies one small bug at a time to pallas_kes and pallas_vrf and reports whether a test notices.

usage: mutate.py COPY/blood/     where COPY also has test_data and pallas-crypto beside blood/

Run it on a throwaway copy: it edits the source in place. "elligator exceptional point" survives
because it changes nothing: the wrong point has small order and clearing the cofactor removes it.
"""
import subprocess,os,sys
M=os.path.join(sys.argv[1],'')
K='pkg/kes/kes.blood'; V='pkg/vrf/vrf.blood'; G='pkg/vrf/elligator.blood'; R='pkg/vrf/praos.blood'
muts=[
(K,"    std.mem.volatile_zero(mut used)\n","","spent seed not zeroed"),
(K,"pub fn SumSig.verify(sig: SumSig, period: u32, pk: PublicKey, message: [u8]) fails { Error } {\n    check_period(period, sig.depth)?","pub fn SumSig.verify(sig: SumSig, period: u32, pk: PublicKey, message: [u8]) fails { Error } {","sum period unchecked"),
(K,"message: [u8]) -> PublicKey fails { Error } {\n    check_period(period, sig.depth)?","message: [u8]) -> PublicKey fails { Error } {","compact period unchecked"),
(K,"if left.hash_pair(right) != node { fail .InvalidHashComparison }","if i == sig.depth && left.hash_pair(right) != node { fail .InvalidHashComparison }","only root hash compared"),
(K,"    std.mem.volatile_zero(mut seed)\n    for i in 1","    for i in 1","seed not zeroed by keygen"),
(K,"if !pallas.crypto.ed25519.PublicKey.new(pk.bytes).verify(message, sig)","if std.crypto.ed25519_verify_bytes(pk.bytes, message, sig.bytes) != .Valid","std verifier"),
(K,"if !pallas.crypto.ed25519.PublicKey.new(pk.bytes).verify(message, sig)","if !pallas.crypto.ed25519.PublicKey.new(pk.bytes).verify_byron(message, sig)","byron verifier"),
(K,"        check_period(std.bytes.load_u32_be(bytes, bytes.len() - PERIOD_SIZE), depth)?\n","","stored period unchecked"),
(K,"if in_right(sk.period(), i) { 32 } else { 64 }","if in_right(sk.period(), i) { 64 } else { 32 }","wrong compact sibling"),
(V,"    if y.is_small_order() { fail .InvalidPublicKey }\n","","small-order key allowed"),
(V,"    if !pallas.crypto.curve25519.is_canonical_y(k.bytes) { fail .InvalidPublicKey }\n","","non-canonical key allowed"),
(V,"    if !pallas.crypto.curve25519.is_canonical_y(enc) { fail .InvalidProof }\n","","non-canonical gamma allowed"),
(V,"    let .Some(s) = pallas.crypto.curve25519.Scalar.from_canonical(take32(proof, s_at)) else { fail .InvalidProof }","    let s = pallas.crypto.curve25519.Scalar.reduce(take32(proof, s_at))","s reduced as before 2023"),
(V,".add(gamma.mul(minus_c.to_bytes()))",".sub(gamma.mul(c.to_bytes()))","V as the draft has it"),
(V,"double_base_mul_vartime(minus_c, y, s)","double_base_mul_vartime(c, y.neg(), s)","U as the draft has it"),
(V,"if !std.slice.eq(u, p.bytes[32..64]) || !std.slice.eq(v, p.bytes[64..96])","if !std.slice.eq(u, p.bytes[32..64])","V unchecked in draft 13"),
(V,"if !std.slice.eq(u, p.bytes[32..64]) || !std.slice.eq(v, p.bytes[64..96])","if !std.slice.eq(v, p.bytes[64..96])","U unchecked in draft 13"),
(V,"st.update(gamma.mul_cofactor().compress())\n    Output","st.update(gamma.compress())\n    Output","cofactor not cleared"),
(G,"with_sign(y, second ^ 1)","with_sign(y, second)","elligator sign"),
(G,"let bit = fe_small((low[31] >> 7).to_u64() * 19)","let bit = fe_small(0)","bit 255 dropped"),
(G,"pallas.crypto.curve25519.Fe.select(inv.is_zero(), one, ey)","ey","elligator exceptional point"),
(R,"    if !std.slice.eq(out.bytes, declared) { fail .VerificationFailed }\n","","declared output unchecked"),
(R,".Nonce => 0, .Leader => 1",".Nonce => 1, .Leader => 0","TPraos seeds swapped"),
(R,"hash_tagged(o.bytes, 'L')","hash_tagged(o.bytes, 'N')","leader tag"),
(R,"    if epoch_nonce is .Some(nonce) { h.input(nonce.bytes) }","    h.input((epoch_nonce ?? pallas.crypto.Hash32 { bytes: [0; 32] }).bytes)","neutral nonce as zeros"),
]
env=dict(os.environ,PATH=os.path.expanduser('~/.local/blood')+':'+os.environ['PATH'])
for f,a,b,name in muts:
    s=open(M+f).read()
    if s.count(a)!=1: print('BAD',s.count(a),name,flush=True); continue
    open(M+f,'w').write(s.replace(a,b))
    r=subprocess.run(['blood','test','pkg/kes' if f==K else 'pkg/vrf'],cwd=M,env=env,capture_output=True,text=True)
    last=(r.stdout+r.stderr).strip().split('\n')
    fails=[l for l in last if l.startswith('pallas.') or 'refused' in l][:3]
    print('killed  ' if r.returncode else 'SURVIVED',name,'|',last[-1][:110],'|',[x[:70] for x in fails][:2],flush=True)
    open(M+f,'w').write(s)
