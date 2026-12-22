"""Textbook big-integer edwards25519 with affine formulas, slow and obvious on purpose."""

P = 2**255 - 19
L = 2**252 + 27742317777372353535851937790883648493
D = -121665 * pow(121666, -1, P) % P
SQRT_M1 = pow(2, (P - 1) // 4, P)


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
