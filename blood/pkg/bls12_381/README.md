# pallas_bls12_381

BLS12-381 in pure Blood, for the Plutus builtins of CIP-0381 and CIP-0133: the groups G1 and G2, their
48- and 96-byte compressed encodings, hashing to both, multi-scalar multiplication, and the pairing
split into Miller loop and final verification. Pallas has no crate for this; its Rust consumers use blst.

**Unaudited, and for verification only.** Nothing here is constant time. Exponentiation, inversion,
square roots, point addition, scalar multiplication and decoding all branch on, and index tables by,
their operands. Every input Plutus hands over is public, so that is safe there. Do not sign, derive
keys or do anything else with a secret scalar.

```blood
let p = pallas.bls12_381.G1.uncompress(bytes)?          // fails unless in the subgroup
let q = pallas.bls12_381.G2.hash_to_group(msg, dst)?    // dst: at most 255 bytes
let m = pallas.bls12_381.miller_loop(p.scalar_mul(k)?, q)
pallas.bls12_381.final_verify(m, pallas.bls12_381.miller_loop(p, q.scalar_mul(k)?))
```

- A `G1` or `G2` is always in the subgroup of prime order: the fields are private, and `uncompress` checks.
- Scalars are `std.bigint.BigInt`, reduced modulo the order. Outside `-2^4095 ..= 2^4095 - 1` they fail
  with `ScalarOutOfBounds`, as in Plutus, for `scalar_mul` and for every entry of `multi_scalar_mul`.
- `==` on `G1` and `G2` compares points. `MlResult` has no `==`: use `final_verify`.
- Every refusal is an `Error`. All of them are evaluation failures in Plutus.

## How it works

`fp.blood` is Montgomery arithmetic on six 64-bit limbs, always fully reduced. `fp2.blood` and
`fp12.blood` are the tower, `curve.blood` the Jacobian group law shared by both groups, `g1.blood` and
`g2.blood` the encodings and endomorphism subgroup checks, `hash.blood` RFC 9380 with the isogenies of
`iso.blood`, and `pairing.blood` the optimal ate pairing. Multiplications use plain 4-bit windows
(Straus for several points), without the GLV and Pippenger speedups blst has.

Median times from `blood bench -k pallas.bls12_381`, taken on a busy shared machine: Miller loop 0.35 ms,
final verification 0.39 ms, field multiplication 44 ns, `uncompress` 0.06 ms for G1. Unoptimized (`--dev`)
builds are many times slower.

## Tests

`PORTING.md` maps each Plutus builtin and upstream test to ours. In short: all 153 BLS programs of the
Plutus conformance suite, the RFC 9380 vectors, cardano-base's vectors, 8282 answers from blst 0.3.15, the version
the node links (accepts and refusals), and slow reference versions of the arithmetic, group law, subgroup check, cofactor clearing
and pairing.

`blood/oracle/bls12_381` holds the sources of the vectors: `cargo run -- ../../pkg/bls12_381/vectors`
asks blst, `collect.py` copies the published ones.
