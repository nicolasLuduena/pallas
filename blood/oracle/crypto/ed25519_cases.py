#!/usr/bin/env python3
"""Prints Ed25519 verification cases as `label message key signature`, hex, `-` for empty.

python3 oracle/crypto/ed25519_cases.py <wycheproof ed25519_test.json> [folder of the Rust pallas-crypto]
"""
import hashlib
import json
import random
import sys

from edwards import B, L, P, TORSION, add, enc, h, mul

random.seed(8032)
wycheproof, pallas = sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "../pallas-crypto"


def case(label, message, key, signature):
    print(label, message.hex() or "-", key.hex() or "-", signature.hex() or "-")


def b32(x):
    return x.to_bytes(32, "little")


def challenge(r, key, message):
    return int.from_bytes(hashlib.sha512(r + key + message).digest(), "little") % L


# 914 C2SP CCTV vectors and the 12 of ed25519-speccheck ("Taming the many EdDSAs").
for line in open(f"{pallas}/tests/data/ed25519_libsodium_verdicts.txt"):
    if not line.startswith("#"):
        label, message, key, signature, _ = line.split()
        print(label, message, key, signature)

for group in json.load(open(wycheproof))["testGroups"]:
    key = bytes.fromhex(group["publicKey"]["pk"])
    for t in group["tests"]:
        case(f"wycheproof-{t['tcId']}-{t['result']}", bytes.fromhex(t["msg"]), key, bytes.fromhex(t["sig"]))

# The cases inside pallas-crypto/src/key/ed25519.rs.
RFC_KEY = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a"
RFC_SIG = "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b"
REPRO = "70616c6c6173206564323535313920726570726f"
for name, *fields in [
    ("rfc8032", "", RFC_KEY, RFC_SIG),
    ("altered-s", "", RFC_KEY, RFC_SIG[:126] + "0a"),
    ("identity-key-and-r", REPRO, "01" + "00" * 31, "01" + "00" * 63),
    ("identity-r", REPRO, RFC_KEY, "01" + "00" * 31 + "24a865c766f6ef9110dfc32bde1b8e44c55b90e7328a71aedcaf8e4f00748d05"),
    (
        "small-order-key-sign-bit",
        "39a591f5321bbe07fd5a23dc2f39d025d74526615746727ceefd6e82ae65c06f",
        "ec" + "ff" * 31,
        "a9d55260f765261eb9b84e106f665e00b867287a761990d7135963ee0a7d59dca5bb704786be79fc476f91d3f3f89b03984d8068dcf1bb7dfc6637b45450ac04",
    ),
    ("off-curve-key", "", "02" + "00" * 31, RFC_SIG),
]:
    case(f"pallas-{name}", *(bytes.fromhex(f) for f in fields))


def signed(message, a=None, key_torsion=(0, 1), r_torsion=(0, 1)):
    a = a or random.randrange(1, L)
    key = b32(enc(add(mul(a, B), key_torsion)))
    r = random.randrange(1, L)
    big_r = b32(enc(add(mul(r, B), r_torsion)))
    k = challenge(big_r, key, message)
    return key, big_r, (r + k * a) % L, k


# Every encoding of a small-order point: seven y values (0 and 1 also as p and p + 1), both signs.
SMALL_Y = sorted({y for _, y in TORSION}) + [P, P + 1]
SMALL = [b32(y | sign << 255) for y in SMALL_Y for sign in (0, 1)]
assert len(SMALL) == 14
for i, key in enumerate(SMALL):
    for j, r in enumerate(SMALL):
        for s in (0, L):
            for m in (b"", b"small order"):
                case(f"small-key{i}-r{j}-s{'0' if s == 0 else 'L'}-m{len(m)}", m, key, r + b32(s))
# A normal key under a small-order R: s = ka makes R the identity.
for i, r in enumerate(SMALL):
    a = random.randrange(1, L)
    key = b32(enc(mul(a, B)))
    case(f"small-r{i}", b"r", key, r + b32(challenge(r, key, b"r") * a % L))
# Mixed-order keys and R. The cofactorless equation holds only when R's torsion is -k times the key's.
for i, kt in enumerate(TORSION):
    for j, rt in enumerate(TORSION):
        for n in range(3):
            m = f"torsion {i} {j} {n}".encode()
            key, r, s, k = signed(m, None, kt, rt)
            holds = add(mul(k, kt), rt) == (0, 1)
            case(f"torsion-key{i}-r{j}-{n}-{'cofactorless' if holds else 'cofactored'}", m, key, r + b32(s))
        while True:
            m = f"torsion {i} {j} ".encode() + random.randbytes(4)
            key, r, s, k = signed(m, 5, kt, rt)
            if add(mul(k, kt), rt) == (0, 1):
                case(f"torsion-key{i}-r{j}-cofactorless", m, key, r + b32(s))
                break
            if i == 0 or mul(8, rt) != (0, 1) or all(add(mul(n, kt), rt) != (0, 1) for n in range(8)):
                break  # no k can make it hold
# Malleability: S plus every multiple of L that fits 256 bits.
for n in range(3):
    key, r, s, _ = signed(b"malleable")
    k = 0
    while s + k * L < 2**256:
        case(f"s-plus-{k}L-{n}", b"malleable", key, r + b32(s + k * L))
        k += 1
# Scalars with S exactly at the boundaries, on a key and R chosen so the equation holds.
for name, s in [("0", 0), ("1", 1), ("L-1", L - 1), ("L", L), ("L+1", L + 1), ("2^252", 2**252), ("2^253-1", 2**253 - 1), ("2^253", 2**253), ("2^255", 2**255), ("2^256-1", 2**256 - 1)]:
    # R = sB - kA with A the identity, encoded canonically and as p + 1.
    for form in (1, P + 1):
        case(f"s-is-{name}-identity-key{form == 1}", b"edge", b32(form), b32(enc(mul(s % L, B))) + b32(s))
    key = b32(enc(mul(77, B)))
    case(f"s-is-{name}-wrong", b"edge", key, b32(enc(mul(5, B))) + b32(s))
# Every single-bit change of a valid case.
message = b"one bit"
key, r, s, _ = signed(message)
sig = r + b32(s)
case("flip-none", message, key, sig)
for what, data in (("m", message), ("k", key), ("s", sig)):
    for bit in range(8 * len(data)):
        x = bytearray(data)
        x[bit // 8] ^= 1 << bit % 8
        x = bytes(x)
        case(f"flip-{what}{bit}", *((x, key, sig) if what == "m" else (message, x, sig) if what == "k" else (message, key, x)))
# Keys and R whose y is p or more, or off the curve.
for y in range(P, 2**255):
    for sign in (0, 1):
        odd = b32(y | sign << 255)
        case(f"noncanonical-key-{y - P}-{sign}", message, odd, sig)
        case(f"noncanonical-r-{y - P}-{sign}", message, key, odd + b32(s))
# Valid signatures over messages of every length around the SHA-512 blocks.
for n in list(range(0, 8)) + list(range(60, 70)) + list(range(108, 132)) + [191, 192, 255, 256, 1023]:
    m = random.randbytes(n)
    key, r, s, _ = signed(m)
    case(f"valid-{n}", m, key, r + b32(s))
for n in range(60):
    case(f"random-{n}", random.randbytes(n), random.randbytes(32), random.randbytes(64))
# Wrong lengths.
for n in list(range(0, 64)) + [65, 96, 128]:
    case(f"signature-length-{n}", message, key, (sig * 2)[:n])
for n in list(range(0, 32)) + [33, 64]:
    case(f"key-length-{n}", message, (key * 2)[:n], sig)
