# What this package covers

Pallas v1.5.2 has no BLS12-381 crate, so there is no Rust file or test to port. The reference is the
Plutus source and, under it, cardano-base's use of blst.

## Plutus builtins

`PlutusCore/Default/Builtins.hs` through `PlutusCore/Crypto/BLS12_381/{G1,G2,Pairing,Bounds,Error}.hs`.
All 19 are ported. "conf" is `vectors/plutus_conformance.txt`, by folder.

| Builtin | Here | Vectors and tests |
|---|---|---|
| `bls12_381_G1_add`, `bls12_381_G2_add` | `G1.add`, `G2.add` | conf `G?_add`; `ops_g?.txt` `add`; cardano `ec_operations` |
| `bls12_381_G1_neg`, `bls12_381_G2_neg` | `G1.neg`, `G2.neg` | conf `G?_neg`; `ops_g?.txt` `neg`; cardano `ec_operations` |
| `bls12_381_G1_scalarMul`, `bls12_381_G2_scalarMul` | `G1.scalar_mul`, `G2.scalar_mul` (point first) | conf `G?_scalarMul`; `ops_g?.txt` `mul`; "scalars: exactly the signed 512-byte integers" |
| `bls12_381_G1_equal`, `bls12_381_G2_equal` | `==` | conf `G?_equal` |
| `bls12_381_G1_compress`, `bls12_381_G2_compress` | `G1.compress`, `G2.compress` | conf `G?_compress`; every accepted line of `uncompress_g?.txt` |
| `bls12_381_G1_uncompress`, `bls12_381_G2_uncompress` | `G1.uncompress`, `G2.uncompress` | conf `G?_uncompress`; all of `uncompress_g?.txt`; cardano `serde`; truncation at every byte |
| `bls12_381_G1_hashToGroup`, `bls12_381_G2_hashToGroup` | `G1.hash_to_group`, `G2.hash_to_group` | conf `G?_hashToGroup`; `rfc9380_*.json`; `ops_g?.txt` `hash`; cardano `h2c_large_dst` |
| `bls12_381_G1_multiScalarMul`, `bls12_381_G2_multiScalarMul` | `G1.multi_scalar_mul`, `G2.multi_scalar_mul` | conf `G?_multiScalarMul`; `ops_g?.txt` `msm` |
| `bls12_381_millerLoop` | `miller_loop` | conf `millerLoop`, `cardano-crypto-tests/pairing`; `pairing.txt`, all 12 coefficients; cardano `pairing` |
| `bls12_381_mulMlResult` | `MlResult.mul` | `pairing.txt` `verify`, all 12 coefficients; conf `millerLoop/*-additive` |
| `bls12_381_finalVerify` | `final_verify` | conf `millerLoop`, `signature`; `pairing.txt` `verify`, 20 true and 20 false |

Also from those modules: `Bounds.msmScalarOutOfBounds` is `scalar_in_bounds` (negated);
`offchain_zero` is `G1.zero`/`G2.zero`; `compressed_generator` is `G1.generator().compress()`;
`identityMlResult` is `miller_loop(G1.zero(), G2.zero())`. Flat instances, which only refuse, and costing
(`memSizeBytes`: 144, 288 and 576 bytes) belong to the evaluator and are not here.

## Differential classes against blst

| File | Lines | What |
|---|---|---|
| `uncompress_g1.txt` | 2448 | members, all flag patterns, every single bit flipped in a member and in infinity, mutated bytes, every length up to twice the right one, uniform bytes, coordinates around `p`, `x + p`, points off the curve, points off the subgroup including those of small prime order |
| `uncompress_g2.txt` | 4836 | the same, with flag bits in the second coordinate too |
| `ops_g1.txt`, `ops_g2.txt` | 459 each | add, neg, scalars from -2^4095 to 2^4095 - 1, MSMs of 0 to 119 entries with infinity, repeats and unequal lengths, hashes with tags of 0 to 255 bytes |
| `pairing.txt` | 80 | Miller loops and final exponentiations by coefficient, verdicts of products |

There are no mismatches, and blst 0.3.16 gives the same files. The oracle repeats what cardano-base does around blst: the length check, the
subgroup check, scalar reduction, and the filtering before Pippenger.

## Plutus' property tests

`untyped-plutus-core/testlib/Evaluation/Builtins/BLS12_381.hs`, in `properties_tests.blood` unless noted.
They run on a few fixed pseudo-random cases rather than QuickCheck's 200.

| Property | Test |
|---|---|
| `add_assoc`, `add_zero`, `neg`, `add_commutative`, every `scalarMul_*` | "an abelian group the integers act on" |
| `multiScalarMul_correct` | `curve_tests.blood`, "a multi-scalar multiplication ... is the sum of its products" |
| `multiScalarMul_no_scalars`, `_no_points`, `_permutation` | "multi-scalar multiplication does not depend on the order" |
| `roundtrip_compression`, `compression_bit_set`, `clear_compression_bit`, `flip_sign_bit`, `set_infinity_bit` | "the flag bits of an encoding" |
| `uncompression_wrong_size` | `lib_tests.blood`, "every truncation and extension is refused" |
| `uncompress_out_of_group` | "points off the subgroup stay off it, and are refused" |
| `no_hash_collisions`, `no_hash_collisions_dst` | "hashes land in the subgroup and differ" |
| `pairing_*`, `random_pairing` | `pairing_tests.blood`, "bilinear" |
| `test_override_ids` | not ported: it checks the Haskell suite's own bookkeeping |

## cardano-base's tests

`cardano-crypto-class/testlib/Test/Crypto/EllipticCurve.hs`.

| Test | Here |
|---|---|
| Vectors: pairing, operations, serde, signature, large tag | `vectors_tests.blood`, "cardano-base: ..." |
| Curve 1 and 2: group laws, compression, scalars, MSM, tainted points | `properties_tests.blood`, `curve_tests.blood` |
| PT, Pairing | `properties_tests.blood` "Miller loop results", `pairing_tests.blood` "bilinear" |
| Utility (`integerToBS`, `padBS`, C strings), Scalar byte round trips | replaced by "scalars: reduction is the non-negative remainder": there is no scalar type or C buffer here |
| Uncompressed serialisation and the `UncheckedPoint` API | missing on purpose: no builtin reaches it. Its files' uncompressed points are checked to be refused as encodings |

## Deviations from the ledger

None known. `G1.uncompress` and `G2.uncompress` give the same error class as blst for each vector, though
Plutus shows scripts only the failure.
