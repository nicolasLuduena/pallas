#!/usr/bin/env python3
"""Read-only access to Cardano mainnet and preprod. Cached on disk, one request at a time, every call logged.

Usage: chain.py [--net mainnet|preprod] COMMAND      (default preprod)
  tx HASH                 original tx bytes as hex; fails unless blake2b-256(body) == HASH
  block-txs HASH|NUM      JSON [{tx_hash, cbor}] for a block, every hash verified (Shelley onward)
  blocks SLOT HASH N      the N blocks after a point (N <= 50) as JSON lines from Ogmios; every tx has its original
                          `cbor`, hash verified. Use `blocks origin - N` for the start. Works for every era, Byron included.
                          Headers come as JSON only: original header bytes are not available.
  get /PATH               any Blockfrost GET (computed by Dolos: a hint, not proof)
  ogmios METHOD [JSON]    Ogmios queryLedgerState/*, queryNetwork/* or evaluateTransaction
"""
import asyncio, fcntl, hashlib, io, json, os, re, ssl, subprocess, sys, time
import cbor2
NET = "preprod"
if sys.argv[1:2] == ["--net"]:
    NET = sys.argv[2] if len(sys.argv) > 2 else ""
    if NET not in ("mainnet", "preprod"): sys.exit("--net must be mainnet or preprod")
    del sys.argv[1:3]
BF, OG = f"https://cardano-{NET}.blockfrost-m1.dmtr.host", f"https://cardano-{NET}-v7.ogmios-m1.dmtr.host"
PRE = "mainnet-" if NET == "mainnet" else ""
KEYS = os.environ.get("DMTR_KEYS", os.path.expanduser("~/.config/dmtr"))
if "PALLAS_ROOT" not in os.environ: sys.exit("set PALLAS_ROOT")
ROOT = os.environ["PALLAS_ROOT"] + "/refs/chain-cache"
os.makedirs(ROOT, exist_ok=True)

def curl(args, label):
    with open(ROOT + "/lock", "w") as lk:
        fcntl.flock(lk, fcntl.LOCK_EX)
        time.sleep(0.15)
        for attempt in range(4):
            r = subprocess.run(["curl", "-sS", "-m", "60", "-w", "\n%{http_code}", *args], capture_output=True, text=True)
            body, _, code = r.stdout.rpartition("\n")
            with open(ROOT + "/log", "a") as f: f.write(f"{int(time.time())} {code or 'ERR'} {NET} {label}\n")
            if code == "429": sys.exit("429: quota or rate limit reached; stop and report it to the lead")
            if code[:1] in ("2", "4"): return code, body
            time.sleep(2 ** attempt)
    sys.exit(f"request failed ({code or r.stderr.strip()[:200]}): {label}")

def get(path):
    if not re.fullmatch(r"/[A-Za-z0-9_/.?=&%-]*", path) or ".." in path: sys.exit("bad path")
    live = re.search(r"latest|mempool|/$", path)
    f = f"{ROOT}/{PRE}bf-{hashlib.sha256(path.encode()).hexdigest()[:32]}.json"
    if not live and os.path.exists(f): return json.load(open(f))
    code, body = curl(["-H", f"@{KEYS}/{PRE}blockfrost.hdr", BF + path], path)
    if code != "200": sys.exit(f"HTTP {code}: {body[:300]}")
    v = json.loads(body)
    if not live:
        tmp = f"{f}.{os.getpid()}"; json.dump(v, open(tmp, "w")); os.replace(tmp, f)
    return v

def verified(h, hexed):
    raw = bytes.fromhex(hexed); f = io.BytesIO(raw)
    if raw[0] >> 5 != 4: sys.exit("not a transaction array")
    f.read(1); a = f.tell(); cbor2.CBORDecoder(f).decode(); b = f.tell()
    if hashlib.blake2b(raw[a:b], digest_size=32).hexdigest() != h: sys.exit(f"HASH MISMATCH for {h}: do not use these bytes")
    return hexed

def stream(slot, h, n):
    if not 1 <= n <= 50: sys.exit("N must be 1 to 50: be targeted, no crawling")
    f = f"{ROOT}/{PRE}blocks-{slot}-{h[:16]}-{n}.jsonl"
    if os.path.exists(f): return open(f).read()
    import websockets
    point = "origin" if slot == "origin" else {"slot": int(slot), "id": h}
    key = open(f"{KEYS}/{PRE}ogmios.hdr").read().split(": ")[1].strip()
    async def go():
        ctx = ssl.create_default_context(); out = []
        async with websockets.connect(OG.replace("https", "wss"), additional_headers={"dmtr-api-key": key}, ssl=ctx, max_size=None, open_timeout=20, ping_interval=None) as w:
            async def rpc(m, p=None):
                await w.send(json.dumps({"jsonrpc": "2.0", "method": m, **({"params": p} if p else {})}))
                r = json.loads(await asyncio.wait_for(w.recv(), 30))
                if "error" in r: sys.exit(f"ogmios: {r['error']}")
                return r["result"]
            await rpc("findIntersection", {"points": [point]})
            while len(out) < n:
                r = await rpc("nextBlock")
                if r["direction"] == "forward":
                    for t in r["block"].get("transactions", []): verified(t["id"], t["cbor"])
                    out.append(json.dumps(r["block"]))
        return "\n".join(out) + "\n"
    with open(ROOT + "/lock", "w") as lk:
        fcntl.flock(lk, fcntl.LOCK_EX)
        text = asyncio.run(go())
        with open(ROOT + "/log", "a") as g: g.write(f"{int(time.time())} ws {NET} blocks {slot} {n}\n")
    open(f, "w").write(text); return text

def main(a):
    if len(a) == 2 and a[0] == "tx" and re.fullmatch(r"[0-9a-f]{64}", a[1]): print(verified(a[1], get(f"/txs/{a[1]}/cbor")["cbor"]))
    elif len(a) == 2 and a[0] == "block-txs" and re.fullmatch(r"[0-9a-f]{64}|\d+", a[1]):
        out, page = [], 1
        while True:
            r = get(f"/blocks/{a[1]}/txs/cbor?count=100&page={page}"); out += r
            if len(r) < 100: break
            page += 1
        for t in out: verified(t["tx_hash"], t["cbor"])
        print(json.dumps(out))
    elif len(a) == 4 and a[0] == "blocks" and re.fullmatch(r"origin|\d+", a[1]) and re.fullmatch(r"-|[0-9a-f]{64}", a[2]): sys.stdout.write(stream(a[1], a[2], int(a[3])))
    elif len(a) == 2 and a[0] == "get": print(json.dumps(get(a[1]), indent=1))
    elif len(a) in (2, 3) and a[0] == "ogmios" and re.fullmatch(r"query(LedgerState|Network)/[A-Za-z]+|evaluateTransaction", a[1]):
        q = {"jsonrpc": "2.0", "method": a[1], **({"params": json.loads(a[2])} if len(a) == 3 else {})}
        q = json.dumps(q); f = f"{ROOT}/q-{os.getpid()}.json"; open(f, "w").write(q)
        code, body = curl(["-H", f"@{KEYS}/{PRE}ogmios.hdr", "-H", "content-type: application/json", "--data-binary", "@" + f, OG], "ogmios " + a[1])
        os.remove(f); print(body)
    else: sys.exit(__doc__)
main(sys.argv[1:])
