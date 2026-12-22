# Deviations from Pallas v1.5.2

| What | Pallas | Ledger | Here | Test |
|---|---|---|---|---|
| Period past the end | Accepted. The leaf ignores what is left of the period (`single_kes.rs`, `Sum0KesSig::verify`), so the signature of period 63 passes for 64, 65 and on to 2^32 - 1 | `SingleKES` asserts `t == 0` (`KES/Single.hs:105` in cardano-base), which optimised builds drop, but no such period gets there: `kp < c0 + maxKESEvo` (`OCert.hs`, `PolyPraos.hs`) | Refused with `InvalidPeriod` | "verification agrees with Rust Pallas, but for periods past the end" |
| Period stored in a key | `from_bytes` takes any | Not stored | Refused with `InvalidPeriod` when the key has no such period | "a period past the end fails to sign, load and verify" |
| Leaf verification | dalek's `verify_strict` | libsodium's `crypto_sign_ed25519_verify_detached` | libsodium's rules, `pallas.crypto.ed25519.PublicKey.verify` | "the leaf follows libsodium on every Ed25519 edge case" |
| Compact leaf key off the curve | `from_bytes` fails | `from_bytes` checks the size only | Size only; `verify` fails with `Ed25519Signature`, as Pallas' `from_bytes` does | "verification agrees with Rust Pallas, ..." |
| Wrong signature size at depth 0 | `InvalidSecretKeySize` (`single_kes.rs`, `Sum0KesSig::from_bytes`), a slip | | `InvalidSignatureSize` | "wrong sizes and depths fail" |

## API differences forced by Blood

- No macros or const generics: `SecretKey`, `SumSig` and `CompactSig` carry their depth instead of being eight types each.
- The key owns its buffer instead of borrowing one from the caller, and is wiped by `wipe` instead of `Drop`.
- `sign` and `sign_compact` are two methods of one key, as both schemes grow the same key from a seed.
- `Error` has no texts from dalek, no `DataInZeroArea` and no `Ed25519InvalidCompressedFormat`: nothing raises the first in
  Pallas, and the second is a leaf that does not verify. `InvalidSignatureCount`, never raised in Pallas, is `InvalidPeriod`.

## Historical behaviour

- The scheme, depth and signed bytes have not changed since Shelley. Ed25519 in the libsodium of nodes before 8.0.0 (66f017f1)
  has the same checks as in the one since (dbb48cc): the two `crypto_sign/ed25519/ref10/open.c` differ only in how they write the
  test for S < L.
- The certificate counter rule did change, at Babbage: H-53 in `HISTORY.md`. That is header validation, not this package.
