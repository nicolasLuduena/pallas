#!/usr/bin/env python3
"""Packs the Plutus conformance suite into one file.

usage: python3 -I gen_conformance.py <plutus checkout> <output file>

Each case is a header line and three blobs:

    case <path> <outcome> <cpu> <mem> <len of .uplc> <len of .uplc.expected> <len of hex of .flat>

<outcome> is `ok`, `eval` (evaluation failure) or `parse` (parse/decode error); costs are 0 unless
it is `ok`. The blobs follow in that order, each ended by a newline that is not counted. A case
without a .flat file has length -1 and an empty blob.
"""
import os, re, sys

root, out = sys.argv[1] + "/plutus-conformance/test-cases/uplc/evaluation", sys.argv[2]
OUTCOMES = {b"parse/decode error": "parse", b"evaluation failure": "eval"}
cases = []
for d, _, files in os.walk(root):
    for f in files:
        if f.endswith(".uplc"):
            assert f[:-5] == os.path.basename(d)
            cases.append(os.path.relpath(os.path.join(d, f[:-5]), root))
cases.sort()
with open(out, "wb") as o:
    for c in cases:
        base = os.path.join(root, c)
        read = lambda ext: open(base + ext, "rb").read()
        name = os.path.dirname(c)
        uplc, expected, budget = read(".uplc"), read(".uplc.expected"), read(".budget.expected")
        outcome = OUTCOMES.get(expected.strip(), "ok")
        cpu = mem = 0
        if outcome == "ok":
            m = re.fullmatch(rb"\(\{cpu:\s*(\d+)\s*\|\s*mem:\s*(\d+)\}\)\s*", budget)
            assert m, (c, budget)
            cpu, mem = int(m[1]), int(m[2])
        else:
            assert OUTCOMES[budget.strip()] == outcome, c
            expected = b""
        flat, n = b"", -1
        if os.path.exists(base + ".flat"):
            flat = read(".flat").hex().encode()
            n = len(flat)
        o.write(f"case {name} {outcome} {cpu} {mem} {len(uplc)} {len(expected)} {n}\n".encode())
        o.write(uplc + b"\n" + expected + b"\n" + flat + b"\n")
print(len(cases), "cases")
