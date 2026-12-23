"""Mutation run for pallas_secp256k1, pallas_digest and pallas_wallet.

Run from blood/ with blood on PATH: python3 oracle/secp256k1/mutate.py [package...]. Each mutant
replaces one string in one file, runs `blood test pkg/<package>`, and restores the file even on
error. KILLED: a test failed. SURVIVED: all passed. REFUSED: it did not compile. The survivors
as of b1e4020 are listed in each package README with the reason no input can kill them.
"""
import subprocess
import sys

MUTANTS = [
    ('secp256k1/secp256k1.blood', '(key[0] != 2 && key[0] != 3)', 'key[0] > 3'),
    ('secp256k1/secp256k1.blood', 'key[0] == 3)', 'false)'),
    ('secp256k1/secp256k1.blood', 'if sig.len() != 64 { fail .Signature }\n    let r = load(sig, 0)\n    let s = load(sig, 32)\n    if !less(r, N.m) ||', 'if sig.len() < 64 { fail .Signature }\n    let r = load(sig, 0)\n    let s = load(sig, 32)\n    if !less(r, N.m) ||'),
    ('secp256k1/secp256k1.blood', '!less(r, N.m) || !less(s, N.m)', '!less(s, N.m)'),
    ('secp256k1/secp256k1.blood', '!less(r, N.m) || !less(s, N.m)', '!less(r, N.m)'),
    ('secp256k1/secp256k1.blood', 'if hash.len() != 32 { fail .MessageHash }', 'if hash.len() != 32 { return false }'),
    ('secp256k1/secp256k1.blood', 'is_zero(r) || is_zero(s) || less', 'less'),
    ('secp256k1/secp256k1.blood', 'less(HALF_N, s)', '!less(s, HALF_N)'),
    ('secp256k1/secp256k1.blood', 'if !less(r, P.m) || !less(s, N.m) { return false }', 'if !less(r, P.m) || !less(s, N.m) { fail .Signature }'),
    ('secp256k1/secp256k1.blood', 'if !less(r, P.m) || !less(s, N.m) { return false }', 'if !less(r, P.m) { return false }'),
    ('secp256k1/secp256k1.blood', 'if !less(r, P.m) || !less(s, N.m) { return false }', 'if !less(s, N.m) { return false }'),
    ('secp256k1/secp256k1.blood', ' && !is_odd(fmul(sum.y, fmul(zi, zi2)))', ''),
    ('secp256k1/secp256k1.blood', 'if key.len() != 32 { fail .PublicKey }', 'if key.len() < 32 { fail .PublicKey }'),
    ('secp256k1/secp256k1.blood', 'let e = reduce_once(load(h.finish(), 0), false, N)', 'let e = load(h.finish(), 0)'),
    ('secp256k1/secp256k1.blood', '    if is_zero(sum.z) { return false }\n    // x', '    // x'),
    ('secp256k1/secp256k1.blood', '    if is_zero(sum.z) { return false }\n    let zi', '    let zi'),
    ('secp256k1/point.blood', 'if !less(x, P.m) { return .None }', 'if false { return .None }'),
    ('secp256k1/point.blood', 'if fmul(y, y) != rhs { return .None }', ''),
    ('secp256k1/point.blood', 'return if is_zero(r) { double(p) } else { INFINITY }', 'return INFINITY'),
    ('secp256k1/point.blood', 'return if is_zero(r) { double(p) } else { INFINITY }', 'return double(p)'),
    ('secp256k1/point.blood', 'if is_zero(q.z) { return p }', ''),
    ('secp256k1/modular.blood', 'if c { hi + 1 } else { hi }', 'hi'),
    ('secp256k1/modular.blood', 't4 != 0, f)', 'false, f)'),
    ('secp256k1/modular.blood', 'if borrow { raw_add(d, f.m).0 } else { d }', 'd'),
    ('digest/ripemd160.blood', 'rest.len() < 56', 'rest.len() < 57'),
    ('digest/ripemd160.blood', 'rest.len() < 56', 'rest.len() < 55'),
    ('digest/ripemd160.blood', 'data.len().wrapping_mul(8)', 'rest.len().wrapping_mul(8)'),
    ('digest/ripemd160.blood', '(x & z) | (y & ~z)', '(x & y) | (~x & z)'),
    ('wallet/mnemonic.blood', 'n < 16 || n > 32 || n % 4 != 0', 'n < 16 || n > 32'),
    ('wallet/mnemonic.blood', 'if words < 12 || words > 24 || words % 3 != 0', 'if words < 12 || words > 24'),
    ('wallet/mnemonic.blood', 'n < 12 || n > 24 || n % 3 != 0 { fail .WordCount { words: n } }\n    let bits', 'n < 12 || n > 24 { fail .WordCount { words: n } }\n    let bits'),
    ('wallet/mnemonic.blood', '>> (8 - n / 3) != 0', '>> (9 - n / 3) != 0'),
    ('wallet/mnemonic.blood', '>> (8 - n / 3) != 0', '>> (7 - n / 3) != 0'),
    ('wallet/mnemonic.blood', 'if std.text.is_whitespace(c) { return end_word(mut words) }', 'if c == 32 { return end_word(mut words) }'),
    ('wallet/mnemonic.blood', 'words.length < 8 && c < 0x80 && c != 0', 'words.length < 8 && c < 0x80'),
    ('wallet/mnemonic.blood', 'words.length < 8 && c < 0x80 && c != 0', 'c < 0x80 && c != 0 && words.length < 9'),
    ('wallet/mnemonic.blood', 'words.length < 8 && c < 0x80 && c != 0', 'words.length < 8 && c != 0'),
    ('wallet/mnemonic.blood', 'if words.count < 24 { words.packed', 'if words.count < 23 { words.packed'),
    ('wallet/mnemonic.blood', 'if words.bad { 0 } else { words.current }', 'words.current'),
    ('wallet/mnemonic.blood', '    words.bad = false\n}', '}'),
    ('wallet/mnemonic.blood', 'if words.length == 0 { return }', ''),
    ('wallet/mnemonic.blood', 'if c < 0x80 { return .None }', ''),
    ('wallet/mnemonic.blood', 'if NFKD_FROM[mid] < c { lo = mid + 1 } else { hi = mid }', 'if NFKD_FROM[mid] <= c { lo = mid + 1 } else { hi = mid }'),
    ('wallet/mnemonic.blood', '        for d in NFKD_TO[at].chars() { add_char(mut words, d) }', '        add_char(mut words, c)'),
    ('wallet/icarus.blood', 'std.crypto.Wipe.wipe_in_place(mut entropy)\n    key', 'key'),
    ('secp256k1/secp256k1.blood', 'is_zero(r) || is_zero(s) || less', 'is_zero(s) || less'),
    ('secp256k1/secp256k1.blood', 'is_zero(r) || is_zero(s) || less', 'is_zero(r) || less'),
]


def main():
    only = set(sys.argv[1:])
    for path, old, new in MUTANTS:
        pkg = path.split("/")[0]
        if only and pkg not in only:
            continue
        file = "pkg/" + path
        src = open(file).read()
        if old not in src:
            print("STALE   |", path, "|", old[:60])
            continue
        try:
            open(file, "w").write(src.replace(old, new, 1))
            r = subprocess.run(["blood", "test", "pkg/" + pkg], capture_output=True, text=True)
            out = r.stdout + r.stderr
        finally:
            open(file, "w").write(src)
        verdict = "KILLED  " if r.returncode and "refused=0" in out else ("REFUSED " if r.returncode else "SURVIVED")
        print(verdict, "|", path, "|", old.replace("\n", " ")[:60], "->", new.replace("\n", " ")[:50], flush=True)


main()
