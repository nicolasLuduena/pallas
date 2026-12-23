"""A second, independent reading of the reference codecs, to judge the oracle's mutations by.

Follows the Codec.hs modules of ouroboros-network (9ab0317), the CDDL of cardano-blueprint (0460c5a)
for headers, points, transactions and ids, and the CDDL of CIP-137, on the primitives of the cborg library: `decodeListLen`, `decodeBytes` and
`decodeString` take definite lengths only, integers may be of any width, and a message must end where
its array ends.

Reads the oracle's output and appends a column: `ok`, or why the reference refuses the bytes.
"""

import sys

sys.setrecursionlimit(10_000)


class No(Exception):
    pass


class D:
    def __init__(self, b):
        self.b, self.i = b, 0

    def head(self):
        if self.i >= len(self.b):
            raise No("end")
        first = self.b[self.i]
        major, info = first >> 5, first & 31
        if info < 24:
            self.i += 1
            return major, info, info
        if info < 28:
            width = 1 << (info - 24)
            arg = self.b[self.i + 1 : self.i + 1 + width]
            if len(arg) < width:
                raise No("end")
            self.i += 1 + width
            return major, info, int.from_bytes(arg, "big")
        if info == 31 and major in (2, 3, 4, 5, 7):
            self.i += 1
            return major, 31, None
        raise No("malformed")

    def expect(self, major, what, indefinite=False):
        m, info, arg = self.head()
        if m != major or (arg is None) != indefinite:
            raise No(what)
        return arg

    def uint(self, bits=64):
        n = self.expect(0, "integer")
        if n >> bits:
            raise No("range")
        return n

    def array(self, want=None):
        n = self.expect(4, "definite-array")
        if want is not None and n != want:
            raise No("array-length")
        return n

    def string(self, major):
        n = self.expect(major, "definite-string")
        if self.i + n > len(self.b):
            raise No("end")
        self.i += n
        s = self.b[self.i - n : self.i]
        if major == 3:
            try:
                s.decode()
            except UnicodeDecodeError:
                raise No("utf8")
        return s

    def bytes(self, size=None):
        s = self.string(2)
        if size is not None and len(s) != size:
            raise No("string-size")
        return s

    def bool(self):
        m, info, _ = self.head()
        if m != 7 or info not in (20, 21):
            raise No("bool")
        return info == 21

    def wrapped(self):
        if self.expect(6, "tag") != 24:
            raise No("tag")
        self.bytes()

    def peek(self):
        if self.i >= len(self.b):
            raise No("end")
        return self.b[self.i]

    def any(self):
        """`decodeTerm`: one well-formed item."""
        m, info, arg = self.head()
        if m in (2, 3) and arg is not None:
            if self.i + arg > len(self.b):
                raise No("end")
            s = self.b[self.i : self.i + arg]
            self.i += arg
            if m == 3:
                try:
                    s.decode()
                except UnicodeDecodeError:
                    raise No("utf8")
        elif m in (2, 3):
            while self.peek() != 0xFF:
                self.string(m)
            self.i += 1
        elif m in (4, 5) and arg is not None:
            for _ in range(arg * (m - 3)):
                self.any()
        elif m in (4, 5):
            n = 0
            while self.peek() != 0xFF:
                self.any()
                n += 1
            self.i += 1
            if m == 5 and n % 2:
                raise No("malformed")
        elif m == 6:
            self.any()
        elif m == 7:
            if info == 31:
                raise No("break")
            if info == 24 and arg < 32:
                raise No("malformed")

    def items(self, f, indefinite_only=False):
        """`decodeListLenOrIndef` and the sequence after it."""
        m, info, arg = self.head()
        if m != 4 or (indefinite_only and arg is not None):
            raise No("indefinite-list" if m == 4 else "list")
        if arg is None:
            n = 0
            while self.peek() != 0xFF:
                f()
                n += 1
            self.i += 1
            return n
        for _ in range(arg):
            f()
        return arg


def open_(d):
    n = d.array()
    return n, d.uint()


def pick(d, table):
    key = open_(d)
    if key not in table:
        raise No("label-or-length")
    for step in table[key]:
        step()


def handshake(known, d):
    """The reference orders the versions it knows and skips the others. `known` are ours, which go
    further back than its own."""

    def table():
        n = d.expect(5, "definite-map")
        last = -1
        for _ in range(n):
            v = d.uint() if d.peek() >> 5 == 0 else d.any()
            d.any()
            if v in known:
                if v <= last:
                    raise No("unordered")
                last = v

    def reason():
        def versions():
            for _ in range(d.array()):
                d.uint()

        pick(d, {(2, 0): [versions], (3, 1): [d.uint, lambda: d.string(3)], (3, 2): [d.uint, lambda: d.string(3)]})

    pick(d, {(2, 0): [table], (3, 1): [d.uint, d.any], (2, 2): [reason], (2, 3): [table]})


def point(d):
    n = d.array()
    if n == 2:
        d.uint()
        d.bytes()
    elif n:
        raise No("array-length")


def tip(d):
    d.array(2)
    point(d)
    d.uint()


def chainsync(content):
    def run(d):
        p, t = lambda: point(d), lambda: tip(d)
        pick(d, {
            (1, 0): [], (1, 1): [], (3, 2): [lambda: content(d), t], (3, 3): [p, t],
            (2, 4): [lambda: d.items(p)], (3, 5): [p, t], (2, 6): [t], (1, 7): [],
        })
    return run


def header(d):
    d.array(2)
    if d.uint(8) == 0:
        d.array(2)
        d.array(2)
        if d.uint() > 1:
            raise No("range")
        d.uint(32)
    d.wrapped()


def blockfetch(d):
    p = lambda: point(d)
    pick(d, {(3, 0): [p, p], (1, 1): [], (1, 2): [], (1, 3): [], (2, 4): [d.wrapped], (1, 5): []})


def keepalive(d):
    c = lambda: d.uint(16)
    pick(d, {(2, 0): [c], (2, 1): [c], (1, 2): []})


def peersharing(d):
    w, port = lambda: d.uint(32), lambda: d.uint(16)
    address = lambda: pick(d, {(3, 0): [w, port], (6, 1): [w, w, w, w, port]})
    pick(d, {(2, 0): [lambda: d.uint(8)], (2, 1): [lambda: d.items(address)], (1, 2): []})


def era_tx(bits):
    def run(d):
        d.array(2)
        if d.uint(bits):
            d.wrapped()
        else:
            d.any()
    return run


def tx_id(d):
    d.array(2)
    if d.uint(16) == 0:
        d.array(2)
        if d.uint() > 3:
            raise No("range")
    d.bytes()


def txsubmission(d):
    def sized():
        d.array(2)
        tx_id(d)
        d.uint(32)

    pick(d, {
        (4, 0): [d.bool, lambda: d.uint(16), lambda: d.uint(16)],
        (2, 1): [lambda: d.items(sized, True)], (2, 2): [lambda: d.items(lambda: tx_id(d), True)],
        (2, 3): [lambda: d.items(lambda: era_tx(16)(d), True)], (1, 4): [], (1, 6): [],
    })


def txmonitor(d):
    def sizes():
        d.array(3)
        for _ in range(3):
            d.uint(32)

    def integer():
        if d.peek() >> 5 == 1:
            d.expect(1, "integer")
        else:
            d.uint()

    def measures():
        for _ in range(d.expect(5, "definite-map")):
            d.string(3)
            d.array(2)
            integer()
            integer()

    pick(d, {
        (1, 0): [], (1, 1): [], (2, 2): [d.uint], (1, 3): [], (1, 5): [], (1, 6): [],
        (2, 6): [lambda: era_tx(8)(d)], (2, 7): [lambda: tx_id(d)], (2, 8): [d.bool], (1, 9): [],
        (2, 10): [sizes], (1, 11): [], (3, 12): [lambda: d.uint(32), measures],
    })


def localstate(d):
    p = lambda: point(d)

    def failure():
        if d.uint() > 1:
            raise No("range")

    pick(d, {
        (2, 0): [p], (1, 8): [], (1, 10): [], (1, 1): [], (2, 2): [failure], (2, 3): [d.any],
        (2, 4): [d.any], (1, 5): [], (2, 6): [p], (1, 9): [], (1, 11): [], (1, 7): [],
    })


def submission(tx, reject):
    return lambda d: pick(d, {(2, 0): [lambda: tx(d)], (1, 1): [], (2, 2): [lambda: reject(d)], (1, 3): []})


def dmq_msg(d):
    d.array(5)
    d.bytes(32)
    d.array(3)
    d.bytes()
    d.uint()
    d.uint(32)
    d.bytes(448)
    d.array(4)
    d.bytes(32)
    d.uint()
    d.uint()
    d.bytes(64)
    d.bytes(32)


def dmq_reason(d):
    text = lambda: d.string(3)
    pick(d, {(2, 0): [text], (1, 1): [], (1, 2): [], (2, 3): [text]})


def notification(d):
    # Whether a blocking reply is empty is a matter of state, not of the codec.
    msgs = lambda: d.items(lambda: dmq_msg(d))
    pick(d, {(2, 0): [d.bool], (3, 1): [msgs, d.bool], (2, 2): [msgs], (1, 3): []})


def n2n_data(version):
    """`nodeToNodeCodecCBORTerm`. Versions below 11, which the reference forgot, are Pallas's."""
    def run(d):
        d.array(2 if version < 11 else 4 if version < 17 else 5)
        d.uint(32)
        d.bool()
        if version >= 11:
            if d.uint() > (2 if version < 13 else 1):
                raise No("range")
            d.bool()
        if version >= 17:
            d.bool()
    return run


def n2c_data(version):
    def run(d):
        if version >= 15:
            d.array(2)
        d.uint(32)
        if version >= 15:
            d.bool()
    return run


MODELS = {
    **{f"data-n2n-{v}": n2n_data(v) for v in (7, 11, 14, 17)},
    **{f"data-n2c-{v}": n2c_data(v) for v in (14, 15)},
    "handshake-n2n": lambda d: handshake(range(7, 18), d),
    "handshake-n2c": lambda d: handshake([1, 4097, *range(32770, 32793)], d),
    "chainsync-n2n": chainsync(header),
    "chainsync-n2c": chainsync(lambda d: d.wrapped()),
    "blockfetch": blockfetch,
    "keepalive": keepalive,
    "peersharing": peersharing,
    "txsubmission": txsubmission,
    "txmonitor": txmonitor,
    "localstate": localstate,
    "localtxsubmission": submission(era_tx(16), lambda d: d.any()),
    "localmsgsubmission": submission(dmq_msg, dmq_reason),
    "localmsgnotification": notification,
}


def judge(model, b):
    d = D(b)
    try:
        model(d)
    except No as e:
        return str(e)
    return "ok" if d.i == len(b) else "trailing"


def mutate(sample, op):
    if op == "K":
        return sample
    if op[0] == "T":
        return sample[: int(op[1:])]
    if op[0] == "D":
        i = int(op[1:])
        return sample[:i] + sample[i + 1 :]
    i, c = map(int, op[1:].split(":"))
    if op[0] == "H":
        return sample[:i] + bytes([c << 5 | 27]) + b"\xff" * 8 + sample[i + 1 :]
    if op[0] == "N":
        return sample[:i] + b"\x81" * c + sample[i:]
    return sample[:i] + bytes([c]) + sample[i + (op[0] == "S") :]


def main():
    counts = {}
    for line in sys.stdin:
        line = line.rstrip("\n")
        if line.startswith("> "):
            _, name, h = line.split()
            sample = bytes.fromhex(h)
            print(line)
            continue
        op, verdict, _ = line.split()
        why = judge(MODELS[name], mutate(sample, op))
        print(line, why)
        key = (name, verdict, why)
        counts[key] = counts.get(key, 0) + 1
    # Where Rust Pallas and the reference disagree, for DEVIATIONS.md.
    for (name, verdict, why), n in sorted(counts.items()):
        if (verdict == "A") != (why == "ok"):
            print(f"{name:22} rust={verdict} reference={why}: {n}", file=sys.stderr)


main()
