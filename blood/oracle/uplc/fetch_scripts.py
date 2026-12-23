#!/usr/bin/env python3
"""Collects the distinct Plutus scripts of a few blocks, for vectors/chain-scripts.tsv.

usage: python3 fetch_scripts.py <chain.py, a wrapper around Blockfrost that checks hashes> <mainnet|preprod> <block height>...
       python3 fetch_scripts.py files <block file>...

One line per script: network, language, protocol version, slot, transaction or file, where the script
was, its hash, its bytes. `chain.py` checks each transaction against its hash.

The committed file came from mainnet blocks 6700004 7900000 7900001 7900002 7900005 8100005 8600000 8600001 8600003
8600004 9500001 10850003 10850005 11000003 11300007 11500002 12500007 13000003 13900001 14300000 14360004 14364001,
preprod block 2750021, and test_data/alonzo{5,6,8,9,12,14,23,27}.block and babbage{4,9}.block.
"""
import cbor2, hashlib, json, os, subprocess, sys

FORKS = {"mainnet": [(39916800, 5), (43372800, 6), (72316800, 7), (84844800, 8), (133660800, 9), (146620800, 10),
                     (192844800, 11)]}
# Preprod changed version at these epochs. An epoch has 432000 slots after the first four.
FORKS["preprod"] = [(86400 + (e - 4) * 432000, v) for e, v in [(7, 6), (12, 7), (163, 9), (181, 10), (294, 11)]]
seen = set()

def emit(net, slot, src, kind, lang, script):
    h = hashlib.blake2b(bytes([lang]) + script, digest_size=28).hexdigest()
    pv = max((v for s, v in FORKS[net] if slot >= s), default=0)
    if (lang, pv, h) in seen or lang > 3: return
    seen.add((lang, pv, h))
    print(net, lang, pv, slot, src, kind, h, script.hex(), sep="\t")

def scan(net, slot, src, body, wit):
    for key, lang in ((3, 1), (6, 2), (7, 3)):
        for s in wit.get(key) or []: emit(net, slot, src, "witness", lang, bytes(s))
    for o in list(body.get(1, [])) + ([body[16]] if 16 in body else []):
        if hasattr(o, "get") and 3 in o:
            lang, script = cbor2.loads(o[3].value)
            if lang > 0: emit(net, slot, src, "reference", lang, bytes(script))

if sys.argv[1] == "files":
    for f in sys.argv[2:]:
        era, block = cbor2.loads(bytes.fromhex(open(f).read().strip()))
        for body, wit in zip(block[1], block[2]):
            scan("mainnet", block[0][0][1], os.path.basename(f), body, wit)
else:
    def run(*a): return json.loads(subprocess.run(["python3", sys.argv[1], "--net", sys.argv[2], *a],
                                                  capture_output=True, text=True, check=True).stdout)
    for height in sys.argv[3:]:
        slot = run("get", f"/blocks/{height}")["slot"]
        for t in run("block-txs", height):
            tx = cbor2.loads(bytes.fromhex(t["cbor"]))
            scan(sys.argv[2], slot, t["tx_hash"], tx[0], tx[1])
