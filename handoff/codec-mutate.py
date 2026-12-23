import subprocess,os,sys
os.environ['PATH']=os.path.expanduser('~/.local/blood')+':'+os.environ['PATH']
R='/home/claude/scratch/codec/mut/blood/'
M=[
('core','if n > max {','if n > max + 1 {'),
('core','if found != number {','if false {'),
('core','if d.at() != data.len() { fail','if false { fail'),
('core','cbor.Kind.Null {','cbor.Kind.Null | .Undefined {'),
('core','max_depth: 65_536','max_depth: 64'),
('core','max_items: std.u64.MAX','max_items: 1_048_576'),
('core','if n < std.i32.MIN.to_i64() ||','if'),
('fields','.Some(n) => a.read >= n','.Some(n) => a.read > n'),
('fields','if !a.at_end(d, data)? { fail','if false { fail'),
('fields','if a.len is .None { fail start','if false { fail start'),
('fields','if m.seen & bit != 0','if false'),
('fields','if key < 64 {','if key < 3 {'),
('fields','if m.read >= n','if m.read > n'),
('utils','if a.negative { b.n.cmp(a.n) }','if a.negative { a.n.cmp(b.n) }'),
('utils','if x.n > std.i64.MAX.to_u64()','if x.n >= std.i64.MAX.to_u64()'),
('utils','while i > 0 {\n        i -= 1\n        if xs[i].0 == k { return .Some(xs[i].1) }\n    }','for j in 0..i { if xs[j].0 == k { return .Some(xs[j].1) } }'),
('utils','decode_full(d.definite_bytes(data)?)?','decode(d.definite_bytes(data)?)?'),
('utils','decode_full(d.definite_bytes(data)?)?','decode_full(d.bytes(data)?)?'),
('utils','if x.form.tagged { e.tag(258) }','e.tag(258)'),
('utils','indefinite: len is .None } }','indefinite: false } }'),
('utils','            0x18 => .U8(n.to_u8())','            0x18 if n > 23 => .U8(n.to_u8())'),
('utils','    x.raw = []\n    f(mut x.inner)?','    f(mut x.inner)?'),
('utils','    x.raw = []\n    x.inner = move inner','    x.inner = move inner'),
('utils','if n == 0 { fail start.error("expected a non-zero','if false { fail start.error("expected a non-zero'),
('utils','.Some(0) => ZeroOrOneArray { inner: .None }','.Some(0) | .None => ZeroOrOneArray { inner: .None }'),
('utils','else if n <= 0xffff {','else if n < 0xffff {'),
('tree','if parents.len() + 1 >= max_depth','if parents.len() >= max_depth'),
('tree','if !(counts is .Equal) { return counts }',''),
('tree','S.child_count(a) == S.child_count(b) && ',''),
('tree','if i > 0 { visit(.Between, node)? }','visit(.Between, node)?'),
('tree','16_384','16_383'),
('derive','if key < 64','if key < 64'),
('derive','present)::<','present)::<'),
]
base=subprocess.run
def test():
    r=subprocess.run(['blood','test','pkg/codec'],cwd=R,capture_output=True,text=True)
    return r.returncode,(r.stdout+r.stderr).strip().split('\n')[-1]
print('baseline',test(),flush=True)
for f,a,b in M:
    if a==b: continue
    p=R+'pkg/codec/'+f+'.blood'; s=open(p).read()
    if s.count(a)<1: print('NOMATCH',f,a); continue
    open(p,'w').write(s.replace(a,b,1))
    rc,l=test(); open(p,'w').write(s)
    print('SURVIVED' if rc==0 else 'killed',f,repr(a[:60]),'->',repr(b[:40]),l[:110],flush=True)
