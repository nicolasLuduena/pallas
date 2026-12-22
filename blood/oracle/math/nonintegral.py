#!/usr/bin/env python3
"""A model of the ledger's `Cardano.Ledger.NonIntegral` over `Data.Fixed`, transcribed from the
Haskell function by function. No GHC is needed: Python's `//` floors like Haskell's `div`, and
integers are unbounded in both. Precedence and evaluation order follow the source, because the
rounding of each intermediate shows in the last digits.

    nonintegral.py check < rows      compare with the node's own rows (x a b, then five results)
    nonintegral.py rows > ../../pkg/math/vectors/ledger-model.tsv
                                     write op, precision, a, b, result, all raw integers, for
                                     signed and edge operands
"""
import random
import sys

R = 10**34
MAX_N = 1000


def mul(a, b):  # instance Num (Fixed a): MkFixed (div (a * b) resolution)
    return (a * b) // R


def div(a, b):  # instance Fractional (Fixed a): MkFixed (div (a * resolution) b)
    return (a * R) // b


def eps():  # eps = 1 / 10 ^ 24
    return div(R, 10**24 * R)


EPS = eps()


def ipow_(x, n):  # ipow'
    if n == 0:
        return R
    d, m = divmod(n, 2)
    if m == 0:
        y = ipow_(x, d)
        return mul(y, y)
    return mul(x, ipow_(x, n - 1))


def ipow(x, n):
    return div(R, ipow_(x, -n)) if n < 0 else ipow_(x, n)


def scale_exp(x):  # scaleExp
    n = -((-x) // R)  # ceiling
    return n, div(x, n * R)


def taylor_exp(x):  # taylorExp 1000 1 x 1 1 1
    n, last, acc, divisor = 1, R, R, R
    while True:
        next_x = div(mul(last, x), divisor)
        if MAX_N == n or abs(next_x) < EPS:
            return acc
        n, last, acc, divisor = n + 1, next_x, acc + next_x, divisor + R


def exp(x):  # exp'
    if x < 0:
        return div(R, exp(-x))
    n, x_ = scale_exp(x) if x else (0, 0)  # 0 / 0 is never forced: ipow' _ 0 = 1
    return ipow(taylor_exp(x_), n)


EXP1 = exp(R)


def find_e(e, x):  # findE: bound, then contract
    lo, hi, l, u = div(R, e), e, -1, 1
    while not (lo <= x <= hi):
        lo, hi, l, u = mul(lo, lo), mul(hi, hi), 2 * l, 2 * u
    while l + 1 != u:
        mid = l + (u - l) // 2
        if x < ipow(e, mid):
            u = mid
        else:
            l = mid
    return l


def lncf(x):  # cf 1000 0 eps Nothing 1 0 0 1 as [1, 2 ..]
    a2, b2, a1, b1, last, n = R, 0, 0, R, None, 0
    while True:
        k = 1 if n == 0 else (n + 1) // 2  # as = x : map (* x) (logAs 1)
        an = x if n == 0 else mul(k * k * R, x)
        bn = (n + 1) * R
        a = mul(bn, a1) + mul(an, a2)
        b = mul(bn, b1) + mul(an, b2)
        xn = div(a, b)
        if n == MAX_N or (last is not None and abs(last - xn) < EPS):
            return xn
        a2, b2, a1, b1, last, n = a1, b1, a, b, xn, n + 1


def ln(x):  # ln'
    assert x > 0
    n = find_e(EXP1, x)
    return n * R + lncf(div(x, ipow(EXP1, n)) - R)


def power(a, b):  # (***)
    if b == 0:
        return R
    if a == 0:
        return 0
    if a == R:
        return R
    return exp(mul(b, ln(a)))


def taylor_exp_cmp(bound, cmp, x):  # taylorExpCmp
    n, err, acc, divisor = 0, x, R, R
    while n != MAX_N:
        divisor_ = divisor + R
        next_x = err
        err_ = div(mul(err, x), divisor_)
        acc_ = acc + next_x
        error_term = abs(mul(err_, bound))
        if cmp >= acc_ + error_term:
            return "ABOVE", n + 1
        if cmp < acc_ - error_term:
            return "BELOW", n + 1
        n, err, acc, divisor = n + 1, err_, acc_, divisor_
    return "MAX_REACHED", n


def show(x):
    q, r = divmod(abs(x), R)
    return f"{'-' if x < 0 else ''}{q}.{r:034d}"


def check():
    c = R - div(R, 10 * R)
    ln_c = ln(c)
    rows = 0
    for line in sys.stdin:
        x, a, b, *want = line.split()
        x, a, b = int(x), int(a), int(b)
        if want[0] == "ERROR":
            assert a == R
            continue
        name, n = taylor_exp_cmp(3 * R, div(R, R - a), -mul(b, ln_c))
        got = [show(exp(x)), show(-ln(a)), show(R - power(c, b)), name, str(n)]
        assert got == want, (line, got)
        rows += 1
    print(f"{rows} rows equal the node")


def set_precision(p):
    """The ledger only uses 34. `Data.Fixed` gives the meaning of the others."""
    global R, EPS, EXP1
    R = 10**p
    EPS = eps()
    EXP1 = exp(R)


EDGES = [0, 1, 2, 3, R // 3, R // 3 + 1, R // 2 - 1, R // 2, R // 2 + 1, R - 1, R, R + 1, 3 * R // 2,
         2 * R - 1, 2 * R, EXP1 - 1, EXP1, EXP1 + 1, 3 * R, 10 * R, 78 * R + R // 3, 100 * R + 1]


def row(op, a, b, result):
    if callable(result):
        try:
            result = result()
        except ZeroDivisionError:  # Haskell throws DivideByZero in the same places
            result = "DIV0"
    print(op, len(str(R)) - 1, a, b, result, sep="\t")


def rows():
    for p in (3, 12, 24, 40):
        set_precision(p)
        edges = [0, 1, R // 3, R - 1, R, R + 1, EXP1, 5 * R // 2, 30 * R]
        for a in edges:
            row("exp", a, 0, lambda: exp(a))
            row("exp", -a, 0, lambda: exp(-a))
            if a:
                row("ln", a, 0, lambda: ln(a))
            for b in edges:
                row("mul", -a, b, mul(-a, b))
                if b:
                    row("div", -a, b, div(-a, b))
                row("pow", a, -b, lambda: power(a, -b))
    set_precision(34)
    rng = random.Random(1852)
    signed = sorted({s * v for v in EDGES for s in (1, -1)})
    pairs = [(a, b) for a in signed for b in signed]
    for _ in range(2000):
        a, b = (rng.choice((1, -1)) * rng.getrandbits(rng.randint(1, 200)) for _ in range(2))
        pairs.append((a, b))
    for a, b in pairs:
        row("mul", a, b, mul(a, b))
        if b:
            row("div", a, b, div(a, b))
    small = signed + [rng.choice((1, -1)) * rng.getrandbits(rng.randint(1, 119)) for _ in range(400)]
    for x in small:
        row("exp", x, 0, exp(x))
        if x > 0:
            row("ln", x, 0, ln(x))
    for x in [rng.getrandbits(rng.randint(120, 400)) for _ in range(100)]:
        row("ln", x, 0, ln(x))
    for a in signed:
        for b in signed:
            if a >= 0:
                row("pow", a, b, power(a, b))
    for _ in range(400):
        a, b = rng.getrandbits(rng.randint(100, 118)) + 1, rng.choice((1, -1)) * rng.getrandbits(rng.randint(100, 116))
        row("pow", a, b, power(a, b))
    for bound in (3, 1, -3, 0):
        for x in small:
            near = exp(x) + rng.randint(-3, 3) if abs(x) < 50 * R else R
            for cmp in (near, near + near // 10**9, near - near // 10**9, -near):
                name, n = taylor_exp_cmp(bound * R, cmp, x)
                row(f"cmp{bound}", x, cmp, f"{name} {n}")


if __name__ == "__main__":
    {"check": check, "rows": rows}[sys.argv[1]]()
