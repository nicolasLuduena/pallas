import subprocess,json
def get(p):
    r=subprocess.run(['python3','/home/claude/refs/chain.py','get',p],capture_output=True,text=True)
    if r.returncode: raise SystemExit(p+' '+r.stderr.strip()[:200])
    return json.loads(r.stdout)
def tx(h):
    import cbor2
    r=subprocess.run(['python3','/home/claude/refs/chain.py','tx',h],capture_output=True,text=True)
    if r.returncode: raise SystemExit(h+' '+r.stderr.strip()[:200])
    return bytes.fromhex(r.stdout.strip())
