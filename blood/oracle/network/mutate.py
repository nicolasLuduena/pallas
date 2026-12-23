import subprocess,sys,glob,time,re,os
# Mutation runner for pkg/network. Copy `blood/` somewhere (cp -a blood/. COPY/) and run
#   python3 mutate.py ORIGINAL_BLOOD_DIR COPY_BLOOD_DIR [MUTATION_NUMBER...]
# It only writes to the copy. NOMATCH means the pattern no longer occurs in the source.
O,R=(d.rstrip('/')+'/' for d in sys.argv[1:3])
N='pkg/network/'
M=[
('multiplexer','HEADER_LEN + payload.len()\n    if queued','payload.len()\n    if queued'),
('multiplexer','if queued > c.max_queue','if queued > c.max_queue + 1'),
('multiplexer','if h.payload_len == 0 { fail .ShortSegment }',''),
('multiplexer','if seen > limit { fail','if seen > limit + 1 { fail'),
('multiplexer','if found.is_none() {\n','if true {\n'),
('multiplexer','if d.at() != item.len() { fail d.error("message ends inside its CBOR item") }',''),
('multiplexer','c.drained = have\n        c.queued = 0','c.queued = 0'),
('multiplexer','    c.awaiting = .None\n',''),
('multiplexer','    c.scanner = pallas.codec.scan.Scanner.new()\n',''),
('multiplexer','if c.at * 2 >= c.buf.len()','if true'),
('multiplexer','d.stray = .Some(h.protocol)\n            break','break'),
('multiplexer','c.drained - std.num.min(n, c.drained)','c.drained'),
('plexer','if is_late && !p.demux.has_message(index) { fail .Timeout }',''),
('plexer','if p.segment_by is .Some(t) && now >= t { fail .SegmentTimeout }',''),
('plexer','if p.is_sending() && (p.write_by is .Some(t) && now >= t) { fail .SegmentTimeout }',''),
('plexer','    if !wrote { wrote = p.write_some()? }\n',''),
('plexer','        for b in p.beats { wake = earlier(wake, b.heart.due()) }\n',''),
('plexer','p.first_served = i + 1','p.first_served = 0'),
('plexer','!p.is_beat(i)','true'),
('plexer','if n == 0 && (timeout_ns.is_none() || std.tasks.scope_cancelled()) { fail .Cancelled }',''),
('plexer','let writes_only = p.ended || p.demux.stray().is_some()','let writes_only = p.ended'),
('plexer','        if p.is_sending() { return }\n',''),
('plexer','completed > 0 || by.is_none()','by.is_none()'),
('plexer','    let _ = try std.sys.Net.shutdown_write(fd)\n',''),
('plexer','seen_late = stop is .Some(t) && now >= t','seen_late = false'),
('session','if s.agency() != role { fail .AgencyIsTheirs }',''),
('session','if s.agency() == role { fail .AgencyIsOurs }',''),
('session','    s.time_limit = .None\n    s.armed','    s.armed'),
('session','if waits && s.timed {','if waits {'),
('session','s.time_limit = .Some(.None)\n','\n'),
('keepalive','if h.state != .Server(cookie) { fail .KeepAliveCookieMismatch }',''),
('keepalive','h.next_at = std.u64.saturating_add(now, h.interval_ns)','h.next_at = now'),
('keepalive','            h.by = .Some(std.u64.saturating_add(now, CLIENT_TIME_LIMIT))\n',''),
('keepalive','h.cookie = std.u16.wrapping_add(cookie, 1)','h.cookie = cookie'),
('handshake','if !c.proposed.contains(version) { fail .InvalidInbound }',''),
('handshake','if last is .Some(l) && v.0 <= l','if last is .Some(l) && v.0 < l'),
('handshake','if !D.knows(v.0) { continue }',''),
('handshake','    check_order<D>(t)?\n',''),
('handshake','check_order<D>(table) catch { e => fail .InvalidCbor(e) }',''),
('handshake','                return .Queried\n',''),
('handshake_n2n','if version < 13 { 2 } else { 1 }','2'),
('handshake_n2n','x.peras_support.is_some() != (version >= PERAS)','false'),
('handshake_n2n','.Some(a && (proposed.peras_support ?? false))','.Some(a)'),
('handshake_n2c','if x.query.is_some() != flagged {','if false {'),
('peersharing','if peers.len() > asked { fail .RequestedAmountMismatch }',''),
('chainsync','if kind > 1 {','if kind > 2 {'),
('blockfetch','if c.recv_while_streaming(mut p)?.is_some() { fail .InvalidInbound }','let _ = c.recv_while_streaming(mut p)?'),
('blockfetch','if blocks.is_empty() { return s.send_no_blocks(mut p)? }',''),
('facades','p.set_segment_time_limit(DEFAULT_HANDSHAKE_TIMEOUT)',''),
('facades','            p.set_segment_time_limit(pallas.network.multiplexer.SEGMENT_TIME_LIMIT)\n',''),
('facades','s.session.set_next_time_limit(.Some(deadline_ns))',''),
('facades','        p.answer_keepalive() catch { e => fail .HandshakeProtocol(.Plexer(e)) }\n',''),
('facades','    plexer.start_keepalive(DEFAULT_KEEP_ALIVE_INTERVAL, (random >> 48).to_u16())\n',''),
('facades','        listen(mut blockfetch.session, mut p)?\n',''),
('localmsgsubmission','if peers',''),
('chainsync_buffer','while b.points.len() > min_depth','while b.points.len() >= min_depth && b.points.len() > 0'),
('chainsync','MIN_MUST_REPLY_TIME_LIMIT +','MAX_MUST_REPLY_TIME_LIMIT +'),
('wire','if b.len() != 32','if b.len() > 32'),
]
env=dict(os.environ,PATH=os.path.expanduser('~/.local/blood')+':'+os.environ['PATH'])
T=[t[len(R):] for t in sorted(glob.glob(R+N+'*_tests.blood'))]
sel=[int(x) for x in sys.argv[3:]] or range(len(M))
for i in sel:
    f,a,b=M[i]
    p=N+f+'.blood'
    s=open(O+p).read()
    if s.count(a)<1: print(i,'NOMATCH',f,a[:60],flush=True); continue
    open(R+p,'w').write(s.replace(a,b,1))
    t=time.time()
    try:
        r=subprocess.run(['blood','test',*T,'--timeout','60'],cwd=R,env=env,capture_output=True,text=True,timeout=240)
        out=r.stdout+r.stderr
        m=re.findall(r'listed=.*',out)
        fails=re.findall(r'^(pallas\S.*?) \(depth 0, Direct\) (?:native|unprepared)\n\s+fail',out,re.M)
        st='REFUSED' if ('refused=0' not in (m[-1] if m else '')) else ('KILLED' if 'failed=0' not in m[-1] else 'SURVIVED')
        print(i,st,f,repr(a[:70]),int(time.time()-t),'s',fails[:2] if st!='REFUSED' else re.findall(r'rejected[^\n]*',out)[:1],flush=True)
    except subprocess.TimeoutExpired:
        print(i,'KILLED(timeout)',f,repr(a[:70]),flush=True)
    open(R+p,'w').write(s)
