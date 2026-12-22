"""Writes pkg/vrf/vectors/{verify,hash,elligator}.txt from the C code of the Cardano node.

usage: generate.py DIR_WITH_node.so_AND_old.so OUTPUT_DIR      (build.sh makes the libraries)

node.so is cardano-base's cbits; old.so is libsodium 66f017f1, the fork without the later checks.
Every verdict in the files is node.so's. For draft-03 the last field also has old.so's.
"""
import ctypes, hashlib, sys

LIB, OUT = sys.argv[1], sys.argv[2]
node = ctypes.CDLL(LIB + "/node.so")
old = ctypes.CDLL(LIB + "/old.so")
ull = ctypes.c_ulonglong

P = 2**255 - 19
L = 2**252 + 27742317777372353535851937790883648493
D = -121665 * pow(121666, P - 2, P) % P
I = pow(2, (P - 1) // 4, P)


class Rng:
    def __init__(self, tag):
        self.tag, self.n = tag, 0

    def bytes(self, k):
        out = b""
        while len(out) < k:
            out += hashlib.sha512(f"{self.tag}/{self.n}".encode()).digest()
            self.n += 1
        return out[:k]

    def below(self, m):
        return int.from_bytes(self.bytes(48), "little") % m


# --- edwards25519, affine and slow -------------------------------------------------------------
def add(p, q):
    (x1, y1), (x2, y2) = p, q
    k = D * x1 * x2 * y1 * y2 % P
    return ((x1 * y2 + x2 * y1) * pow(1 + k, P - 2, P) % P, (y1 * y2 + x1 * x2) * pow(1 - k, P - 2, P) % P)


def mul(k, p):
    r = (0, 1)
    while k:
        if k & 1:
            r = add(r, p)
        p, k = add(p, p), k >> 1
    return r


def enc(p):
    return (p[1] | (p[0] & 1) << 255).to_bytes(32, "little")


def dec(b):
    n = int.from_bytes(b, "little")
    y, sign = (n & (2**255 - 1)) % P, n >> 255
    u, v = (y * y - 1) % P, (D * y * y + 1) % P
    x = u * pow(v, 3, P) * pow(u * pow(v, 7, P), (P - 5) // 8, P) % P
    if v * x * x % P != u:
        x = x * I % P
    if v * x * x % P != u:
        return None
    return (P - x if x & 1 != sign else x, y)


B = dec((4 * pow(5, P - 2, P) % P).to_bytes(32, "little"))


def torsion():
    """The eight points of small order."""
    y = 2
    while True:
        p = dec(y.to_bytes(32, "little"))
        if p and mul(4, mul(L, p)) != (0, 1):
            t = mul(L, p)
            return [mul(i, t) for i in range(8)]
        y += 1


T = torsion()
assert len(set(T)) == 8 and mul(8, T[1]) == (0, 1)


# --- the C code --------------------------------------------------------------------------------
def buf(n):
    return ctypes.create_string_buffer(n)


def c_verify(fn, pk, pi, alpha):
    out = buf(64)
    return out.raw if fn(out, pk, pi, alpha, ull(len(alpha))) == 0 else None


def verify(draft, pk, pi, alpha):
    fn = node.crypto_vrf_ietfdraft03_verify if draft == 3 else node.crypto_vrf_ietfdraft13_verify_batchcompat
    return c_verify(fn, pk, pi, alpha)


def to_hash(draft, pi):
    fn = node.crypto_vrf_ietfdraft03_proof_to_hash if draft == 3 else node.crypto_vrf_ietfdraft13_proof_to_hash_batchcompat
    out = buf(64)
    return out.raw if fn(out, pi) == 0 else None


def keypair(seed):
    pk, sk = buf(32), buf(64)
    node.crypto_vrf_seed_keypair(pk, sk, seed)
    return pk.raw, sk.raw


def prove(draft, sk, alpha):
    pi = buf(80 if draft == 3 else 128)
    fn = node.crypto_vrf_ietfdraft03_prove if draft == 3 else node.crypto_vrf_ietfdraft13_prove_batchcompat
    assert fn(pi, sk, alpha, ull(len(alpha))) == 0
    return pi.raw


DST = b"ECVRF_edwards25519_XMD:SHA-512_ELL2_NU_\x04"


def curve_point(draft, pk, alpha):
    out = buf(32)
    if draft == 3:
        r = bytearray(hashlib.sha512(b"\x04\x01" + pk + alpha).digest()[:32])
        r[31] &= 0x7F
        node.cardano_ge25519_from_uniform(out, bytes(r))
    else:
        msg = pk + alpha
        node.cardano_crypto_core_ed25519_from_string(out, DST, msg, ctypes.c_size_t(len(msg)), 2)
    return out.raw


def forge(draft, x, ty, tg, alpha, rng, want):
    """A proof for the key xB + ty with gamma xH + tg, whose challenge c satisfies want(c).

    U and V are what cardano-base would recompute if [L - c] killed both small-order parts.
    """
    pk = enc(add(mul(x, B), ty))
    h_enc = curve_point(draft, pk, alpha)
    h = dec(h_enc)
    gamma = enc(add(mul(x, h), tg))
    while True:
        k = rng.below(L)
        u, v = enc(mul(k, B)), enc(mul(k, h))
        head = b"\x04\x02" + (pk if draft == 13 else b"")
        c = hashlib.sha512(head + h_enc + gamma + u + v + (b"\0" if draft == 13 else b"")).digest()[:16]
        if want(int.from_bytes(c, "little")):
            s = ((k + int.from_bytes(c, "little") * x) % L).to_bytes(32, "little")
            return pk, gamma + (c if draft == 3 else u + v) + s


def flip(b, bit):
    b = bytearray(b)
    b[bit // 8] ^= 1 << (bit % 8)
    return bytes(b)


def patch(b, at, new):
    return b[:at] + new + b[at + len(new):]


cases = []


def case(draft, label, pk, alpha, pi):
    cases.append((draft, label, pk, alpha, pi))


# Encodings of y that is p or more, with either sign bit.
NONCANONICAL = [(n | s << 255).to_bytes(32, "little") for n in range(P, 2**255) for s in (0, 1)]

for draft in (3, 13):
    rng = Rng(f"vrf{draft}")
    s_at = 48 if draft == 3 else 96
    for i, n in enumerate([0, 1, 31, 32, 33, 40, 61, 62, 93, 94, 95, 96, 111, 112, 127, 128, 129, 200, 256, 300] * 2):
        seed, alpha = rng.bytes(32), rng.bytes(n)
        pk, sk = keypair(seed)
        case(draft, f"valid-{i}", pk, alpha, prove(draft, sk, alpha))

    pk, sk = keypair(rng.bytes(32))
    alpha = rng.bytes(40)
    pi = prove(draft, sk, alpha)
    for byte in range(len(pi)):
        case(draft, f"flip-proof-{byte}", pk, alpha, flip(pi, 8 * byte + rng.below(8)))
    for byte in range(32):
        case(draft, f"flip-key-{byte}", flip(pk, 8 * byte + rng.below(8)), alpha, pi)
    for byte in range(0, 40, 5):
        case(draft, f"flip-alpha-{byte}", pk, flip(alpha, 8 * byte), pi)
    case(draft, "short-alpha", pk, alpha[:-1], pi)
    case(draft, "long-alpha", pk, alpha + b"\0", pi)
    case(draft, "other-key", keypair(rng.bytes(32))[0], alpha, pi)

    # The same scalar mod L, written with every multiple of L that still fits.
    s = int.from_bytes(pi[s_at:s_at + 32], "little")
    for m in range(1, 16):
        if s + m * L < 2**256:
            case(draft, f"s-plus-{m}L", pk, alpha, patch(pi, s_at, (s + m * L).to_bytes(32, "little")))
    for name, v in (("zero", 0), ("L-1", L - 1), ("L", L), ("2^252", 2**252), ("max", 2**256 - 1)):
        case(draft, f"s-{name}", pk, alpha, patch(pi, s_at, v.to_bytes(32, "little")))

    for i, bad in enumerate(NONCANONICAL):
        case(draft, f"gamma-noncanonical-{i}", pk, alpha, patch(pi, 0, bad))
        case(draft, f"key-noncanonical-{i}", bad, alpha, pi)
    for i, t in enumerate(T):
        case(draft, f"gamma-small-{i}", pk, alpha, patch(pi, 0, enc(t)))
        case(draft, f"gamma-small-{i}-other-sign", pk, alpha, patch(pi, 0, flip(enc(t), 255)))
        case(draft, f"key-small-{i}", enc(t), alpha, pi)
    for y in range(2, 14):
        b = y.to_bytes(32, "little")
        case(draft, f"gamma-y{y}", pk, alpha, patch(pi, 0, b))
        case(draft, f"key-y{y}", b, alpha, pi)

    # Keys of small order with a proof that satisfies every other check: x = 0.
    for i, t in enumerate(T):
        fpk, fpi = forge(draft, 0, t, (0, 1), alpha, rng, lambda c: (L - c) % 8 == 0)
        case(draft, f"key-small-{i}-forged", fpk, alpha, fpi)
        case(draft, f"key-small-{i}-forged-other-sign", flip(fpk, 255), alpha, fpi)

    # Small-order parts in the key, in gamma, or both. L = 5 mod 8, so cardano-base's [L - c]
    # removes them when c = 5 mod 8, while subtracting [c], as the draft says, needs c = 0.
    x = rng.below(L)
    for i in range(1, 8):
        for name, ty, tg in (("gamma", T[0], T[i]), ("key", T[i], T[0]), ("both", T[i], T[(3 * i) % 8])):
            for r in (0, 1, 4, 5):
                fpk, fpi = forge(draft, x, ty, tg, alpha, rng, lambda c: c % 8 == r)
                case(draft, f"torsion-{name}-{i}-c{r}", fpk, alpha, fpi)

with open(OUT + "/verify.txt", "w") as f:
    f.write("# draft label key alpha proof output-or-reject old-libsodium-verdict; '-' is empty or not applicable\n")
    accepted = differ = 0
    for draft, label, pk, alpha, pi in cases:
        got = verify(draft, pk, pi, alpha)
        before = "-"
        if draft == 3:
            o = c_verify(old.crypto_vrf_ietfdraft03_verify, pk, pi, alpha)
            assert o is None or got is None or o == got
            before = "accept" if o else "reject"
            if (o is None) != (got is None):
                differ += 1
                print("old", before, "node", "accept" if got else "reject", label)
        accepted += got is not None
        f.write(f"{draft} {label} {pk.hex()} {alpha.hex() or '-'} {pi.hex()} {got.hex() if got else 'reject'} {before}\n")
print(len(cases), "verify cases,", accepted, "accepted,", differ, "differ between the two libraries")

with open(OUT + "/hash.txt", "w") as f:
    f.write("# draft label proof output-or-reject: proof_to_hash, which does not verify\n")
    for draft, label, _, _, pi in cases:
        if label.startswith(("flip-proof", "gamma", "s-", "torsion-gamma")):
            got = to_hash(draft, pi)
            f.write(f"{draft} {label} {pi.hex()} {got.hex() if got else 'reject'}\n")

with open(OUT + "/elligator.txt", "w") as f:
    f.write("# uniform r point | string message point\n")
    rng = Rng("elligator")
    edge = [0, 1, 2, 3, 4, 5, (P - 1) // 2, (P + 1) // 2, P - 2, P - 1, P, P + 1, 2**255 - 1, I, P - I]
    for r in [n.to_bytes(32, "little") for n in edge] + [bytes([*(b := rng.bytes(32))[:31], b[31] & 0x7F]) for _ in range(200)]:
        out = buf(32)
        node.cardano_ge25519_from_uniform(out, r)
        f.write(f"uniform {r.hex()} {out.raw.hex()}\n")
    for i in range(200):
        msg = rng.bytes(32 + i)
        out = buf(32)
        node.cardano_crypto_core_ed25519_from_string(out, DST, msg, ctypes.c_size_t(len(msg)), 2)
        f.write(f"string {msg.hex()} {out.raw.hex()}\n")

with open(OUT + "/prove.txt", "w") as f:
    f.write("# draft secret-key alpha proof\n")
    for draft in (3, 13):
        rng = Rng(f"prove{draft}")
        for n in (0, 1, 32, 111, 112, 128, 500):
            for _ in range(3):
                sk, alpha = keypair(rng.bytes(32))[1], rng.bytes(n)
                f.write(f"{draft} {sk.hex()} {alpha.hex() or '-'} {prove(draft, sk, alpha).hex()}\n")
