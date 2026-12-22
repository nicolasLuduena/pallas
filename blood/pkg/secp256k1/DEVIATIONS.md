# Deviations from Pallas

## 65-byte ECDSA keys are an error

- Pallas: amaru-uplc 0.1.0 `src/machine/runtime.rs:908` parses the key with
  `secp256k1::PublicKey::from_slice`, which also takes 65-byte uncompressed (04) and hybrid
  (06, 07) keys, so such a key verifies to `true` or `false`.
- Ledger: cardano-base `Cardano/Crypto/DSIGN/EcdsaSecp256k1.hs:213` fixes the key size to
  `SECP256K1_ECDSA_PUBKEY_BYTES`, 33 (`SECP256K1/Constants.hsc:25`), and
  `rawDecodeFixedSized` fails on any other length (`psbFromByteStringM` through
  `guardFixedSized`, `Cardano/Binary/FixedSizeCodec.hs:35`); plutus-core
  `Crypto/Secp256k1.hs` turns that into "Invalid verification key.", an evaluation failure.
- Here: `Error.PublicKey`.
- Pinned by: the last two lines of `vectors/edges.txt` (the oracle asserts the crate parses both
  keys), and "every wrong length is an error, not false".
