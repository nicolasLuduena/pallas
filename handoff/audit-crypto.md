# Handoff: audit-crypto

Independent audit of `blood/pkg/crypto` (KES and VRF excluded). Stopped early: **no verdict yet**.

## State
- Based on `2572c18`. No Blood source changed. `blood check`: not run. Blood tests: not run. Mutations: **none tried**, so nothing to revert.
- Read in full: all package sources and tests, DEVIATIONS, PORTING, README, the oracle sources except `bip32.rs`, `curve25519.py` and `bip32_published.py`.
- Added: `blood/oracle/crypto/audit_cases.py` (own arithmetic and cases), `audit_verdicts.c`, and their output `blood/pkg/crypto/vectors/ed25519_audit_verdicts.txt`: 6000 lines, `label message key signature libsodium donna`. No test reads it yet.
- That output comes from freshly built libsodium `dbb48cc` and donna from tags `cryptonite-v0.27` and `crypton-v1.1.5`. The two donnas agreed on all 6000.

## Ready to land
None. The vector file is useful only with a test.

## Requirements a correct port must meet
1. `verify`: S < L; R and key not small order (sign bit ignored, p and p+1 included); key y < p; key decodes; cofactorless; h reduced mod L; R compared by encoding (`open.c`, read).
2. `verify_byron`: only `RS[63] & 224`, key decodes, S reduced mod L, same equation (`ed25519.c`, read).
3. Extended signing as RFC 8032 after the seed hash; bad clamping refused; every path wipes.
4. BIP32 V2: hard and soft tags 0/1 and 2/3, index little-endian, 8*z[..28] with carry, right half mod 2^256, public derivation equals private.
5. Long hashes: opt-in only, first bytes kept, short strings refused.
6. Nonces as the ledger's `⭒`, neutral as identity.

## Findings so far
- By reading, `verify` and `verify_byron` match the C. Not yet run on the new cases.
- Byron routine: key witnesses, redeem witnesses and block signatures all end in crypton's `Ed25519.verify` (read end to end). Delegation certificates (`Certificate.hs:169`), update proposals (`Registration.hs:343`) and votes (`Voting.hs:195`) call `verifySignatureDecoded`, which leads there; I saw only those call lines.
- Documentation gap: DEVIATIONS says Pallas refuses 48 cases donna accepts, but not whether such a signature is on chain or only theoretical.
- `with_long_hashes`: private field, false by default. Outside `core.blood` only `CborWrap` (`codec/utils.blood:247`) copies it. Other nested decoders start with `Decoder.new` and drop it (`network2/wire.blood:114`, `behavior/any_message.blood:19`).

## Next steps
1. Add a test in `ed25519_tests.blood` over the new file, modelled on `check_verdicts`; split it, or tag it slow with a quick sibling.
2. Rerun `verdicts.c` on the inputs of the committed `ed25519_verdicts.txt` and compare. My attempt did not run.
3. Settle whether syncing from genesis re-verifies Shelley to Mary witnesses: apply versus reapply in ouroboros-consensus, and validation modes in cardano-ledger (`Cardano.Chain.ValidationMode` for Byron).
4. Compare long hashes with cardano-base `1588e3a` and `7803478`: which types, positions and versions.
5. Run about 25 mutations. Good targets: `SMALL_ORDER_Y`, the `0b1110_0000` mask, `naf5` carry, `sub_if_ge`, `fe_fold`, `eight_times_28` carry, `add_256`, MAC tags, index byte order, nonce order, `takes_long_hashes`, wipes.
6. Recompute nonces and sample BIP32 and signing vectors independently.
7. Check PORTING item by item.

## Decisions and why
- The new generator shares no code with `edwards.py`, so one arithmetic mistake cannot hide in both.
- It adds cases where the equation holds only with h unreduced (`hfull`): both C libraries refuse all 750.

## Traps
- Rebuild vectors: `python3 -I audit_cases.py 6000 | ./audit_verdicts`. Link as `oracle/crypto/README.md` describes. The seed is fixed.
- cardano-base has a new `cardano-crypto-wallet`; the Byron wrapper's cabal file still uses `cardano-crypto`.
- `crypton-v1.1.5` is the last 1.1 tag; cardano-crypto pins `^>= 1.1`. Commit `ac7743c` makes donna refuse S >= L.

## Unverified
- Hash decoding accepts indefinite byte strings, as Pallas does. I suspect the ledger takes only definite ones; DEVIATIONS is silent.
- Byron hashes have their own Haskell type, so long-hash mode may be too lenient on Byron data.
- `Scalar.reduce` leaves its limb copy `w`, and `Point.mul` its accumulator, unwiped. The README admits points and field elements, not scalars.
- `nonce.blood`'s description of `nh` (last header of epoch e-2) and all history claims in DEVIATIONS.
- Whether any malleable or small-order Byron signature is on the real chain.
