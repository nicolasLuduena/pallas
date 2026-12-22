#!/usr/bin/env python3
"""Prints published BIP32-Ed25519 vectors in one format, for pkg/crypto/vectors/bip32_published.txt.

python3 oracle/crypto/bip32_published.py <cardano-crypto checkout> <CIPs checkout>

  master label entropy password scalar||prefix||chain-code
  path   label entropy password path scalar||prefix public-key chain-code
  tree   label scalar||prefix||chain-code path scalar||prefix public-key chain-code message signature
"""
import glob
import hashlib
import re
import sys

haskell, cips = sys.argv[1:3]
words = re.findall(r'"([a-z]+)"', open(f"{haskell}/src/Crypto/Encoding/BIP39/English.hs").read())
words = [w for w in words if len(w) >= 3]
assert len(words) == 2048, len(words)


def entropy(phrase):
    bits = "".join(f"{words.index(w):011b}" for w in phrase.split())
    n = len(bits) * 32 // 33
    data = int(bits[:n], 2).to_bytes(n // 8, "big")
    assert f"{hashlib.sha256(data).digest()[0]:08b}"[: len(bits) - n] == bits[n:], "bad checksum"
    return data.hex()


print("# From oracle/crypto/bip32_published.py: CIP-3 (Icarus.md), CIP-105 (test-vectors/), and the goldens of")
print("# IntersectMBO/cardano-crypto ac2e12a4, tests/goldens/cardano/crypto/wallet. `-` is empty.")

text = open(f"{cips}/CIP-0003/Icarus.md").read()
blocks = [b.strip() for b in re.findall(r"  ```\n(.*?)\n  ```", text, re.S)]
assert len(blocks) == 5
print("master cip3-no-passphrase", entropy(blocks[0]), "-", blocks[1])
assert blocks[3] == "foo (as utf8 bytes)"
print("master cip3-passphrase", entropy(blocks[2]), b"foo".hex(), blocks[4])

count = 0
for file in sorted(glob.glob(f"{cips}/CIP-0105/test-vectors/*.md")):
    text = open(file).read()
    phrase = re.search(r"Mnemonic:\*\* `(.*?)`", text)[1]
    account = int(re.search(r"Account index:\*\* `(.*?)`", text)[1], 16)
    # Headings vary; the Bech32 prefixes do not.
    key = lambda prefix: re.search(rf"Hex: `([0-9a-f]+)`\n\nBech32: `{prefix}1", text)[1]
    for role, name in ((3, "drep"), (4, "cc_cold"), (5, "cc_hot")):
        xsk, xvk = key(f"{name}_xsk"), key(f"{name}_xvk")
        # The CIP prints the 64-byte key and, in the same field, its chain code.
        assert (len(xsk), len(xvk)) == (192, 128) and xsk[128:] == xvk[64:]
        path = f"{0x80000000 + 1852}/{0x80000000 + 1815}/{account}/{role}/0"
        print("path", f"{file.split('/')[-1][:-3]}-{name}", entropy(phrase), "-", path, xsk[:128], xvk[:64], xvk[64:])
        count += 1
assert count == 12

goldens = []
for file in sorted(glob.glob(f"{haskell}/tests/goldens/cardano/crypto/wallet/BIP39-*")):
    for block in re.split(r"# Test Vector \d+\n", open(file).read())[1:]:
        g = dict(re.findall(r'^(\w+) = "(.*)"$', block, re.M))
        g["path"] = re.search(r"path = \[(.*?)\]", block, re.S)[1].replace(",", " ").split()
        g["id"] = file.split("/")[-1]
        goldens.append(g)
# The root does not depend on the derivation scheme, so scheme 1 entries supply it too.
roots = {(g["words"], g["master_key_generation"]): g for g in goldens if not g["path"]}
trees = masters = 0
for n, g in enumerate(goldens):
    assert g["passphrase"] == ""  # the keys are stored unencrypted
    if g["master_key_generation"] == "pbkdf" and not g["path"]:
        x = g["xPriv"]
        print("master", f"{g['id']}-{n}", entropy(g["words"]), "-", x[:128] + x[192:])
        masters += 1
    if g["derivation_scheme"].endswith("2") or not g["path"]:
        root = roots.get((g["words"], g["master_key_generation"]))
        assert root, g
        r, x = root["xPriv"], g["xPriv"]
        assert x[128:] == g["xPub"]
        print("tree", f"{g['id']}-{n}", r[:128] + r[192:], "/".join(g["path"]) or "-", x[:128], x[128:192], x[192:], g["data_to_sign"].encode().hex(), g["signature"])
        trees += 1
print(masters, "masters,", trees, "trees", file=sys.stderr)
