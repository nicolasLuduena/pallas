#!/usr/bin/env python3
"""Writes pkg/crypto/vectors/curve25519.txt: textbook big-integer edwards25519, affine formulas.

Run from the blood/ folder: python3 oracle/crypto/curve25519.py
"""
import random

P = 2**255 - 19
L = 2**252 + 27742317777372353535851937790883648493
D = -121665 * pow(121666, -1, P) % P
SQRT_M1 = pow(2, (P - 1) // 4, P)
random.seed(25519)


def recover_x(y, sign):
    x2 = (y * y - 1) * pow(D * y * y + 1, -1, P) % P
    x = pow(x2, (P + 3) // 8, P)
    if (x * x - x2) % P:
        x = x * SQRT_M1 % P
    if (x * x - x2) % P:
        return None
    return -x % P if x & 1 != sign else x


def add(p, q):
    (x1, y1), (x2, y2) = p, q
    k = D * x1 * x2 * y1 * y2 % P
    return (
        (x1 * y2 + y1 * x2) * pow(1 + k, -1, P) % P,
        (y1 * y2 + x1 * x2) * pow(1 - k, -1, P) % P,
    )


def mul(k, p):
    r = (0, 1)
    while k:
        if k & 1:
            r = add(r, p)
        p = add(p, p)
        k >>= 1
    return r


def enc(p):
    return p[1] | (p[0] & 1) << 255


def h(x, n=32):
    return x.to_bytes(n, "little").hex()


by = 4 * pow(5, -1, P) % P
B = (recover_x(by, 0), by)
assert mul(L, B) == (0, 1)

# The torsion subgroup, from a point that is not in the prime-order one.
y = 2
while True:
    x = recover_x(y, 0)
    if x is not None:
        t8 = mul(L, (x, y))
        if mul(4, t8) != (0, 1):
            break
    y += 1
TORSION = [mul(i, t8) for i in range(8)]
assert len(set(TORSION)) == 8 and mul(8, t8) == (0, 1)

EDGE256 = [0, 1, 2, 19, 38, P - 1, P, P + 1, 2 * P - 1, 2 * P, 2 * P + 1, 2**255 - 1, 2**255, 2**256 - 1, 2**256 - 38]
EDGE256 += [2**64 - 1, 2**128 - 1, 2**192 - 1, 2**256 - 2**64]


def raw():
    return random.choice(EDGE256) if random.random() < 0.3 else random.getrandbits(256)


out = []


def row(op, *fields):
    out.append(" ".join([op, *fields]))


pairs = [(a, b) for a in EDGE256 for b in EDGE256] + [(raw(), raw()) for _ in range(200)]
for a, b in pairs:
    row("fe", h(a), h(b), h((a + b) % P), h((a - b) % P), h(a * b % P))
for a in EDGE256 + [raw() for _ in range(40)]:
    inverse = pow(a, -1, P) if a % P else 0
    row("fe1", h(a), h(a * a % P), h(inverse), h(-a % P), str(a % P & 1))
for _ in range(60):
    u, v = raw(), raw()
    if v % P == 0:
        continue
    ratio = u * pow(v, -1, P) % P
    row("sqrt", h(u), h(v), str(int(ratio == 0 or pow(ratio, (P - 1) // 2, P) == 1)))

WIDE = [0, 1, L - 1, L, L + 1, 2 * L, 2**252, 2**256 - 1, 2**512 - 1, (2**512 // L) * L, (2**512 // L) * L - 1]
WIDE += [k * L + e for k in (2**255, 2**259 - 1, 2**128) for e in (-1, 0, 1)]
for x in WIDE + [random.getrandbits(512) for _ in range(100)]:
    row("wide", h(x, 64), h(x % L))
SCALARS = [0, 1, 2, 15, 16, 17, 31, 32, 2**252 - 1, 2**252, L - 2, L - 1]


def scalar():
    return random.choice(SCALARS) if random.random() < 0.3 else random.randrange(L)


for _ in range(80):
    a, b, c = scalar(), scalar(), scalar()
    row("muladd", h(a), h(b), h(c), h((a * b + c) % L), h(-a % L))
for x in [0, 1, L - 1, L, L + 1, 2 * L, 2**252, 2**253, 2**255, 2**256 - 1, L - 2**64, L + 2**64, L - 2**128, L + 2**192]:
    row("canon", h(x), str(int(x < L)))


def point():
    base = mul(random.randrange(L), B)
    if random.random() < 0.4:
        base = add(base, random.choice(TORSION))
    return base if random.random() < 0.9 else random.choice(TORSION)


for p in [(0, 1), B] + TORSION:
    for q in [(0, 1), B] + TORSION:
        row("add", h(enc(p)), h(enc(q)), h(enc(add(p, q))), h(enc(add(p, (-q[0] % P, q[1])))))
for _ in range(40):
    p, q = point(), point()
    row("add", h(enc(p)), h(enc(q)), h(enc(add(p, q))), h(enc(add(p, (-q[0] % P, q[1])))))
for p in TORSION:
    row("small", h(enc(p)), "1")
for t in TORSION:
    row("small", h(enc(add(B, t))), "0")
KS = [0, 1, 2, 8, 15, 16, 17, 255, L - 1, L, L + 1, 8 * L, 2**255 - 1, 2**255, 2**256 - 1]
for k in KS:
    for p in [B, add(B, t8), t8]:
        row("mul", h(k), h(enc(p)), h(enc(mul(k, p))))
for _ in range(20):
    k, p = random.getrandbits(256), point()
    row("mul", h(k), h(enc(p)), h(enc(mul(k, p))))
for a in SCALARS:
    for b in SCALARS[::3]:
        p = point()
        row("dbl", h(a), h(enc(p)), h(b), h(enc(add(mul(a, p), mul(b, B)))))
for _ in range(30):
    a, b, p = scalar(), scalar(), point()
    row("dbl", h(a), h(enc(p)), h(b), h(enc(add(mul(a, p), mul(b, B)))))
# Encodings: every y near 0 and near p (both sides, both signs), then random ones.
ys = list(range(12)) + list(range(P - 8, 2**255)) + [random.getrandbits(255) for _ in range(40)]
for y in ys:
    for sign in (0, 1):
        x = recover_x(y % P, sign)
        # libsodium decodes x = 0 whatever the sign bit; recover_x returns -0 = 0 then.
        result = "-" if x is None else h(enc((x, y % P)))
        row("dec", h(y | sign << 255), result, str(int(y < P)))

with open("pkg/crypto/vectors/curve25519.txt", "w") as f:
    f.write("# From oracle/crypto/curve25519.py. Little-endian hex; the first word names the check.\n")
    f.write("\n".join(out) + "\n")
print(len(out), "vectors")
