# Hand-picked mutants of pkg/primitives and whether its tests kill them. Edits the sources in place
# and puts them back; run it on a clean tree, from anywhere: python3 mutate.py [log file]
import subprocess, os, sys
R=os.path.abspath(os.path.join(os.path.dirname(__file__),'../..'))+'/'; P=R+'pkg/primitives/'
M=[
('rational.blood','.bit_len() + 65','.bit_len() + 0'),
('rational.blood','if denominator.is_zero()','if false'),
('rational.blood','steps == MAX_REDUCE_STEPS','steps == 60'),
('rational.blood','if m.is_neg() {','if false {'),
('rational.blood','n.bit_len() <= 64','n.bit_len() <= 63'),
('framework.blood','n > std.i64.MAX.to_u64()','n >= std.i64.MAX.to_u64()'),
('framework.blood','let index: u16 = a.next','let index: u32 = a.next'),
('framework.blood','bytes.len() < size','bytes.len() + 1 < size'),
('framework.blood','ip.len() == 16','ip.len() >= 16'),
('big_int.blood','data.len() <= CHUNK_SIZE','data.len() < CHUNK_SIZE'),
('big_int.blood','if bytes.len() > 8 { return .None }','if bytes.len() > 9 { return .None }'),
('big_int.blood','if negative { by_size.reverse() }','if false { by_size.reverse() }'),
('plutus_data.blood','x.tag <= 127 {','x.tag <= 126 {'),
('plutus_data.blood','x.tag - 1280 + 7','x.tag - 1280 + 6'),
('plutus_data.blood','tag <= 1400 {\n        return','tag <= 1401 {\n        return'),
('plutus_data.blood','if x.pair is .Some(pair) { pair.close(mut d, data)? }','if x.pair is .Some(pair) && false { pair.close(mut d, data)? }'),
('plutus_data.blood','len > CHUNK_SIZE { return false }','len >= CHUNK_SIZE { return false }'),
('plutus_data.blood','(tag == 2 || tag == 3) && d.at()','(tag == 2) && d.at()'),
('plutus_data.blood','if builder.shell is .Map(_) && builder.children.len() % 2 == 1','if false'),
('plutus_data.blood','pairs * 2)','pairs)'),
('plutus_data.blood','        .Map(_) => 1\n        .Array(_) => 2','        .Map(_) => 2\n        .Array(_) => 1'),
('metadatum.blood','b.len() <= 64','b.len() < 64'),
('metadatum.blood','limited && s.len() <= 64','limited && s.len() <= 65'),
('metadatum.blood','.Int(_) => 2\n        .Bytes(_) => 3','.Int(_) => 3\n        .Bytes(_) => 2'),
('metadatum.blood','if builder.shell is .Map(_) && builder.children.len() % 2 == 1','if false'),
('native_script.blood','a.next<i64>(mut d, data)?, [])','a.next<u64>(mut d, data)?.to_i64(), [])'),
('native_script.blood','builder.fields.close(mut d, data)?','builder.fields.skip_rest(mut d, data)?'),
('native_script.blood','.InvalidBefore(_) | .InvalidHereafter(_) }','.InvalidBefore(_) }'),
('native_script.blood','.ScriptAny(_) => y is .ScriptAny(_)','.ScriptAny(_) => true'),
('json.blood','bits.push_u64_be(if i.negative { std.u64.MAX } else { 0 })','bits.push_u64_be(0)'),
('json.blood','push_slot(mut out, slot, "after")','push_slot(mut out, slot, "before")'),
('byron/wire.blood','if d.at() - start.at() != 66','if false'),
('byron/wire.blood','if xs.is_empty() {','if false {'),
('byron/wire.blood','x.entries[i - 1].0 >= x.entries[i].0','x.entries[i - 1].0 > x.entries[i].0'),
('byron/wire.blood','if map_len(mut d, data)? != 0','if map_len(mut d, data)? > 1'),
('byron/wire.blood','data[d.at()] == 0x7f','false'),
('byron/tx.blood','if amount > MAX_LOVELACE','if amount >= MAX_LOVELACE'),
('byron/tx.blood','if crc != std','if false && crc != std'),
('byron/tx.blood','let key = sized(mut d, data, 32)?','let key: ByteVec = next(mut d, data)?'),
('byron/ssc.blood','if variant == 3 { 2 } else { 3 }','if variant >= 3 { 2 } else { 3 }'),
('byron/ssc.blood','e.tag(x.tag)','e.tag(258)'),
('byron/update.blood','if n > PORTION_DENOMINATOR','if n >= PORTION_DENOMINATOR'),
('byron/update.blood','if n.is_negative()','if false'),
('byron/update.blood','installers[i - 1].0 >= system','installers[i - 1].0 > system'),
('byron/update.blood','let vote = d.bool(data)?','let vote = d.bool(data)? || true'),
('byron/update.blood','let min_thd = portion(mut d, data)?','let min_thd = d.u64(data)?'),
('byron/block.blood','magic > std.i32.MAX.to_i64()','magic >= std.i32.MAX.to_i64()'),
('byron/block.blood','let extra = loose_attributes(mut d, data)?','let extra: Attributes = next(mut d, data)?'),
('byron/block.blood','let upd_proof = hash32(mut d, data)?\n        BlockProof { tx_proof: move tx_proof, ssc_proof: move ssc_proof, dlg_proof, upd_proof }','let upd_proof = hash32(mut d, data)?\n        BlockProof { tx_proof: move tx_proof, ssc_proof: move ssc_proof, dlg_proof: upd_proof, upd_proof: dlg_proof }'),
]
env=dict(os.environ,PATH=os.path.expanduser('~')+'/.local/blood:'+os.environ['PATH'])
out=open(sys.argv[1],'w') if len(sys.argv)>1 else sys.stdout
for f,a,b in M:
    s=open(P+f).read()
    if s.count(a)<1: print('MISSING',f,a,file=out,flush=True); continue
    open(P+f,'w').write(s.replace(a,b,1))
    try:
        t='pkg/primitives/byron' if f.startswith('byron') else 'pkg/primitives'
        r=subprocess.run(['blood','test',t],cwd=R,env=env,capture_output=True,text=True,timeout=1500)
        last=[l for l in (r.stdout+r.stderr).splitlines() if l.startswith('listed') or l.startswith('ok listed')][-1:]
        print('KILLED ' if r.returncode else 'SURVIVED',f,'|',a[:60].replace('\n',' '),'->',b[:50].replace('\n',' '),'|',last,file=out,flush=True)
    except Exception as e: print('ERR',f,a[:40],e,file=out,flush=True)
    finally: open(P+f,'w').write(s)
print('done',file=out,flush=True)
