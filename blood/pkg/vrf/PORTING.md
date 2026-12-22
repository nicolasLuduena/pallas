# Porting table

Source: `cardano-crypto-praos` of cardano-base f871acf. Pallas has no VRF code.

| Item | State |
|---|---|
| `crypto_vrf_seed_keypair` | `SecretKey.from_seed` |
| `crypto_vrf_sk_to_pk` | `SecretKey.public_key` |
| `crypto_vrf_sk_to_seed` | the first 32 of `SecretKey.expose_bytes` |
| `cardano_crypto_vrf_keypair` | missing: `from_seed` over `std.crypto.ed25519_keygen()` |
| `crypto_vrf_ietfdraft03_prove`, `_verify`, `_proof_to_hash` | `SecretKey.prove03`, `Proof03.verify`, `Proof03.to_output` |
| `crypto_vrf_ietfdraft13_prove_batchcompat`, `_verify_batchcompat`, `_proof_to_hash_batchcompat` | `SecretKey.prove13`, `Proof13.verify`, `Proof13.to_output` |
| `crypto_vrf_ietfdraft13_prove`, `_verify`, `_proof_to_hash` (80 bytes), `_batch_verify` | missing: the Haskell bindings do not use them |
| `cardano_ge25519_from_uniform`, `cardano_crypto_core_ed25519_from_string`, `core_h2c.c` (SHA-512) | `elligator.blood` |
| `verifyCertified` | `Proof03.verify_certified` |
| `vkToBatchCompat`, `skToBatchCompat`, `outputToBatchCompat` | not needed: both drafts share the types |
| `getOutputVRFNatural` | missing: outputs are bytes, big endian. `pkg/math` compares them |
| CBOR instances | missing: a header codec writes byte strings and calls `from_slice` |

| cardano-base test | Blood test |
|---|---|
| `checkVer03TestVector`, all 7 files | "all draft-03 vectors of cardano-base" |
| `checkVer13TestVector`, all 7 files | "all draft-13 vectors of cardano-base" |
| `prop_vrf_verify_pos`, `prop_vrf_verify_neg` | "a proof verifies under its own key only, and gives the prover's output" |
| `prop_raw_serialise_fixed_sized`, `prop_size_serialise_fixed_sized` | "a proof cut at any byte, or longer, is refused" |
| CBOR, `NoThunks` and Natural properties | not applicable |
