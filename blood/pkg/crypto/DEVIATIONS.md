# Where this package differs from Pallas v1.5.2

Haskell paths are relative to the repository named, at the revisions in `/home/claude/refs` on
2026-12-22: cardano-ledger `03f4706`, cardano-base `f871ace`, plutus `ec30ff5`; cardano-crypto is
IntersectMBO/cardano-crypto at `ac2e12a`.

## Ed25519 verification

Pallas has `verify` (permissive) and `verify_strict`. Nodes have two rules as well, but the permissive
one is not Pallas' `verify`.

| Edge case | libsodium, since Shelley | ed25519-donna, Byron | Pallas `verify_strict` | Pallas `verify` | Here `verify` | Here `verify_byron` |
|---|---|---|---|---|---|---|
| S from L up to 2^253 | refuses | **accepts** | refuses | **refuses** | refuses | accepts |
| S from 2^253 up | refuses | refuses | refuses | refuses | refuses | refuses |
| Small-order key | refuses | accepts | refuses | accepts | refuses | accepts |
| The key of 32 zero bytes, which has order 4 | refuses | **accepts** | refuses | **refuses** | refuses | accepts |
| Small-order R | refuses | accepts | refuses | accepts | refuses | accepts |
| Key with y of p or more | refuses | accepts | refuses | accepts | refuses | accepts |
| R with y of p or more | refuses | refuses | refuses | refuses | refuses | refuses |
| Key or R with a small-order part, equation holds without the cofactor | accepts | accepts | accepts | accepts | accepts | accepts |
| Same, but it holds only after multiplying by the cofactor | refuses | refuses | refuses | refuses | refuses | refuses |
| Key off the curve | refuses | refuses | refuses | refuses | refuses | refuses |

"Accepts" means: when the verification equation holds. For a key with y of p or more that is only known to
happen with p and p + 1, which are of small order too: a signature for another would need its discrete logarithm.
So no vector can show the canonical-key check of `verify` on its own; "the strict key check refuses ..." tests it
directly. The table is what 3362 cases show, run through
the C code of libsodium and donna, through Pallas, and through this package: `vectors/ed25519_verdicts.txt`,
with one column per verifier. They contain all of C2SP CCTV (914), ed25519-speccheck (12) and Wycheproof (210).

- `verify` equals libsodium and `verify_strict` on all of them.
- `verify_byron` equals donna on all of them. Pallas' `verify` refuses 48 that donna accepts, every one with
  S of L or more or with the all-zero key. `pallas-validate/src/phase1/byron.rs:146` uses it for Byron witnesses.
- Speccheck cases 0 to 11: libsodium accepts only 3. Donna accepts 0, 1, 2, 3, 6 and 11. Pallas' `verify`
  accepts 0, 1, 2, 3 and 11.
- Wycheproof: libsodium accepts all 117 `valid` and none of the 64 `invalid`. Donna also accepts two
  `invalid` ones, 63 and 85, where S is out of range.

Tests: "verification agrees with the nodes' C libraries, part 0" to "part 7", and "the verdict file is whole, ...".

Sources:

- Since Shelley: `verifyDSIGN` in cardano-base `cardano-crypto-class/src/Cardano/Crypto/DSIGN/Ed25519.hs:198` calls
  `crypto_sign_ed25519_verify_detached` of input-output-hk/libsodium `dbb48cc` (`flake.lock`),
  `src/libsodium/crypto_sign/ed25519/ref10/open.c`. Callers in cardano-ledger: `verifyWitVKey`
  (`libs/cardano-ledger-core/src/Cardano/Ledger/State/UTxO.hs:181`), `verifyBootstrapWit` (`Keys/Bootstrap.hs:211`),
  `Rules/OCert.hs:98` in `cardano-protocol-tpraos`.
- Byron: `verifySignatureRaw` in cardano-ledger `eras/byron/crypto/src/Cardano/Crypto/Signing/Signature.hs:233` and
  `verifyRedeemSigRaw` in `Signing/Redeem/Signature.hs:104` end in crypton's `Ed25519.verify`, the first through
  cardano-crypto `src/Cardano/Crypto/Wallet.hs:197`. The C is `cbits/ed25519/ed25519.c`, `ed25519_sign_open`. Byron block
  signatures use the same function, `Ouroboros/Consensus/Byron/Crypto/DSIGN.hs:109` in ouroboros-consensus.

## Historical behaviour

**Ed25519 changed implementation twice without a hard fork.**

- Shelley, Allegra and Mary witnesses were first checked with donna: cardano-base moved its DSIGN from
  cryptonite to libsodium in `907416f` (2021-06-07), and the first node release with it is 1.29.0 (its
  `cabal.project` pins cardano-base `cb0f19c`; 1.28.0 pins `b6a215c`, without it). Since then every node
  that syncs from genesis checks those blocks with libsodium, so no block of the present chain can
  need the older rule. Hence `verify` for them too. This is an inference from the source: we have not
  replayed the chain.
- The Plutus builtin had both: `verifyEd25519Signature_V1` (donna) for semantics variant A and `_V2` (libsodium) for
  B and C, until plutus `7cc069b` (2025-02-18) removed the first. Today libsodium serves all of them.
- Donna in crypton refuses S of L or more since `ac7743c` (2026-09-06, released in 2.0.0), but cardano-crypto still
  depends on `crypton ^>= 1.1`, whose last release, 1.1.5, does not. So `verify_byron` keeps the old rule.

**Oversized hashes, November 2025.** Nodes 10.3.1, 10.4.1 and 10.5.1 read a hash of the wrong length as long as it was not
too short, and kept its first bytes: `hashFromBytesShort` used `packBytesMaybe`, which only checks a minimum, once
cardano-base `1588e3a` (2024-11-01) routed `FromCBOR (Hash h a)` through it. A delegation to a 56-byte pool ID
split Preview on 20 November and mainnet on 21 November 2025. cardano-crypto-class 2.2.3.2 (`7803478`), in nodes 10.5.2
and 10.5.3, checks the exact length again. On mainnet the chain without the transaction won; for Preview we found no
source that says which did. `HISTORY.md` H-90 has the details and sources.

That is what the `relaxed` feature of pallas-crypto is for. Its only test block, `test_data/conway8.block`, is
Preview block 3788477, slot 96972032, with that delegation. A node of today refuses it when it decodes the block, so
hashes are exact here by default. To read data of the forks, decode with `Decoder.with_long_hashes`, a mode instead of a build feature. It
refuses strings that are too short, as those nodes did; Pallas panics on them. Tests: "an oversized hash is refused, except as
the forked nodes read it" and "the oversized hash rule reaches into nested CBOR".

**The neutral nonce.** `initialChainDepState` starts with a neutral previous-hash nonce
(cardano-ledger `libs/cardano-protocol-tpraos/src/Cardano/Protocol/TPraos/API.hs:455`), and `x ⭒ NeutralNonce = x`
(`BaseTypes.hs:607`). So the first epoch nonce computed on a chain is the candidate nonce alone. Pallas' `generate_epoch_nonce`
cannot express that; here `nh` is an `Option`. Test: "a neutral nonce changes nothing".

## API differences

- Const generics become types: `Hash<28>` is `Hash28`, `Hasher<224>` is `Hasher224`.
- Secret keys are linear and end in `wipe`, where Pallas scrubs on drop. `leak_into_bytes` is `expose_bytes`, a borrow.
  Constructors take `mut` bytes and leave zeros behind.
- `SecretKey::new(rng)` is `SecretKey.generate()`, from the system's entropy only.
- `generate_rolling_nonce` and `memeq`/`memcmp` fail on a bad length, where Pallas panics.
- `generate_epoch_nonce` takes the extra entropy as a 32-byte hash, not a slice, as the ledger's `Nonce` is one.
- `PublicKey` and `Signature` print as hex, not `PublicKey<Ed25519>("..")`; secret keys print as `SecretKey(..)` even in tests.

## Beyond Pallas

`bip32.blood` (Pallas lists it as unfinished) and the public `curve25519.blood`. Derivation is the "V2" scheme of the
`ed25519-bip32` crate and of cardano-crypto's `cbits/encrypted_sign.c`. The older "V1" of Byron-era Daedalus wallets and
BIP-39 word lists are not here.
