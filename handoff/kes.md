# Handoff: KES and VRF

Packages `blood/pkg/kes` (`pallas.kes`) and `blood/pkg/vrf` (`pallas.vrf`). Branch `wip/kes`.

## State

- Code is landed on `blood-rewrite` at `274df40`. After it, `wip/kes` has only this file and two scripts in `blood/oracle/vrf`.
- `blood check` passed at `274df40`, inside `land.sh`. The same run's tests: 531 passed (322 executed, 209 cached), none
  refused or skipped. 36 are in kes, 23 in vrf. Not rerun since; no `.blood` file has changed.
- No slow tests. Release mode: not run.
- Own mutation run: 25 mutants, 23 killed. Of the two survivors, "neutral nonce as zeros" now has a test, seen failing with
  the mutant in. "Elligator exceptional point" changes no result: clearing the cofactor removes the difference.

## Ready to land

This handoff commit, if wanted. `land.sh` refuses files outside `blood/`, so `handoff/` needs another way in.

## Broken or half done

Nothing known. Left out on purpose, listed in each `PORTING.md`: the KES file-opening helpers and benchmarks; the 80-byte
draft-13 proofs and batch verification, which cardano-base's Haskell never calls.

## Next steps

1. Independent audit of both packages; none has happened. Start with `vrf.blood` (`commitments`, `decode`, `PublicKey.point`)
   and `kes.blood` (`grow`, `SecretKey.update`).
2. Header validation (no package yet) should use, by era: `tpraos_input` or `praos_input`, `Proof03.verify_certified`,
   `Output.praos_leader_value`, and `SumSig.verify` over the header body's wire bytes. The era table is in `pkg/vrf/README.md`.
3. Verify an Allegra, an Alonzo and a Dijkstra header in full. Each needs its epoch nonce: `oracle/vrf/find_nonces.py` tests
   candidates. Add them to `pkg/vrf/chain_tests.blood`.

## Decisions and why

- KES depth is a value, not eight types. One linear `SecretKey` signs both ways (`sign`, `sign_compact`), since both schemes
  grow the same key.
- KES refuses a period past the end. Pallas accepts period 64 and up at depth 6, confirmed by running it.
- The KES leaf uses `pallas.crypto.ed25519.PublicKey.verify`. `std.crypto` also refuses keys with a small-order component,
  which libsodium, and so the node, accepts.
- VRF follows cardano-base's C code, not the IETF drafts. It multiplies by the integer L - c where the drafts subtract c times
  the point, which matters for points with small-order components. Do not "fix" this.
- `praos_nonce_value` is hashed once; `pallas.crypto.generate_rolling_nonce` does the second hash.

## Traps

- cardano-node docs name libsodium 66f017f1 at 1.35.7 and dbb48cc at 8.0.0. The two disagree on 75 of our 407 draft-03 cases,
  in both directions. `vectors/verify.txt` has both verdicts.
- `babbage1`, `2`, `3` and `6.block` come from an unrecorded network with 86400 slots per KES period (inferred), not 129600.
- Blood: `assert` in a non-test function that owns a linear value is refused (`linear_not_consumed`) even with `defer`. Assert
  through a helper.
- Blood: `lint` advice `needless_clone` on a slice held in a `let part: str` is wrong; removing the clone fails `check`.
- `generate.py` took 18 minutes on a loaded machine (4 of CPU). It is deterministic.
- Oracle libraries: `oracle/vrf/build.sh` needs cardano-base and two checkouts of IntersectMBO/libsodium (branches named in it).

## Unverified

- That no block on chain needs the old libsodium rules. Inferred from today's nodes validating the whole chain; no chain scan.
- Constant time: by construction only, never measured. Stack copies and register spills of secrets: not examined.
- Allegra, Alonzo and Dijkstra VRF inputs: from the Haskell source; on real blocks only the declared output was checked.
- That the mainnet nonces taken from gouroboros and Amaru are right rests on real proofs verifying with them, which they do.
- `haskell.json` and `prove.txt` contain signing keys. They are published or generated test keys, not real ones.
