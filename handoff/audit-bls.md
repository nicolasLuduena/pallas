# Handoff: independent audit of `blood/pkg/bls12_381` (branch `wip/audit-bls`)

## State
- Last code commit: `ec99d83`, on top of `f59d7df` (`blood-rewrite` has since moved).
- `blood check`: passes. `blood test -k pallas.bls12_381`: 72 picked, 72 passed (33 executed, 39 cached). Before my change: 70 of 70 executed, passed.
- Audit is **unfinished: the mutation round (AUDIT.md step 4) has not started, 0 mutants tried**. No code bug found so far. No verdict yet.

## Ready to land
`ec99d83` (tests, vectors, oracle, one README line; no production code). `land.sh` was not run.

## Broken or half done
Nothing broken. PORTING.md is not updated (next step 1).

## Requirements list, and what I read against it
From plutus `Crypto/BLS12_381/{G1,G2,Pairing,Bounds}.hs` and cardano-base `EllipticCurve/BLS12_381/Internal.hs`:
- Failures: uncompress (length, flags, x >= p, off curve, off subgroup); tag over 255 bytes; scalar outside -2^4095..2^4095-1. Agrees.
- Infinity is only `c0 00..00`. Flag bits in G2's second half are refused.
- Scalars reduce to the non-negative remainder.
- MSM: `any msmScalarOutOfBounds ss` runs over the whole scalar list before `zip`, so a bad scalar past the last point does fail. **The author's claim is right** (G1.hs/G2.hs `multiScalarMul`). Empty lists give zero; the longer list is cut.
- Miller loop with either point at infinity is one: `miller_loop_n` has the special case in every blst I read (0.3.6, .7, .10, .11, .13, .14, .15, .17).
- finalVerify: conj(a) * b, final exponentiation, equal to one in all coefficients. Agrees.
- Montgomery bounds, checked by hand: callers pass only the first operand of `fp_mul` unreduced, so rows stay under 2^448. An unreduced *second* operand could overflow `Row.t6`; no caller passes one.

## Checked by running
- Oracle rerun with blst 0.3.15 and 0.3.14: all five vector files byte-identical to the committed ones.
- `collect.py` rerun: all ten files identical.
- Same oracle with a different seed (8282 new answers): all 22 "blst:" tests passed. Not committed; change the seed in the oracle's `main`.
- New tests pass: "limbs at the edges, in Montgomery form" (field_tests) and "the map to the curve where its denominators vanish" (vectors_tests, `vectors/map.txt` from `blst_map_to_g1/g2`).

## Findings
1. Low, fixed: README said the node links blst 0.3.15. The flake.lock of cardano-base, plutus and cardano-ledger pins v0.3.14.
2. Low, open, documentation: `scalar_mul` always enforces the 512-byte limit. HISTORY.md H-39 says `scalarMul` had no limit below PV 11. PORTING.md says "Deviations: None known". `pkg/uplc/bls.blood` `scalar_of` (branch `wip/uplc`) already reduces such scalars first, so scripts are covered.

## Next steps
1. Add a "Historical behaviour" section to PORTING.md for finding 2, and list the two new tests.
2. Run at least 25 mutants, one at a time, with `blood test -k pallas.bls12_381 -x`, reverting each. Planned:
   - lib: 4095 to 4096; drop the negative-remainder fix; check scalars only up to the points; infinity check ignoring the low five bits, byte 1, or the last byte.
   - fp: accept x = p; `fp_is_larger_half` as `sgn0`; `fp_neg(0)` = p; drop the last carry in `fp_add`, `fp_sub`; drop c0 or c1 in `mac`; ignore the first borrow in `fp_reduce_once`.
   - fp2: compare c0 first; `sgn0` from c0 only; no root on the c1 = 0 axis for a non-square.
   - g1/g2: accept x = 0; compare only x in either subgroup check; mask flags in G2's second half.
   - curve: no doubling case in `point_add`; `point_eq` ignoring y, or false for two infinities.
   - pairing: infinity check on one side only; no final conjugation; no conjugation in `final_verify`; drop the m^3 factor; one FROBENIUS digit.
   - hash: tag limit 256; wrong x1 when tv = 0; swap u0's coefficients; drop a term of `g2_clear_cofactor`.
3. Add a test for each survivor, or prove it equivalent. Expected equivalent: `k.is_neg()` in `scalar_in_bounds`; the c6 carry into t6 in `row_reduce` (always 0 under the bounds); the `point_is_infinity(acc)` skip in `point_multi_mul`.
4. Rebase, land, give the verdict.

## Traps
- GitHub refused the plutus commit pages for 6ce5fe508 and b0393e61e.
- Test verdicts are cached: read `executed=`, or set `BLOOD_NO_VERDICT_CACHE=1`.

## Unverified
- H-39's history claim: the local plutus clone has one commit, so I saw only today's always-bounded code.
- Which blst older nodes shipped. `iso.blood` constants: covered by vectors, not read digit by digit.
- Release-mode tests; memory use of very long MSM lists.
