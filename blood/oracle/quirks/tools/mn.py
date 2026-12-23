import subprocess,json,sys
def run(*a):
    r=subprocess.run(['python3','/home/claude/refs/chain.py','--net','mainnet',*a],capture_output=True,text=True)
    if r.returncode: return None
    return r.stdout
def get(p):
    r=run('get',p);return json.loads(r) if r else None
def tx(h):return bytes.fromhex(run('tx',h).strip())
