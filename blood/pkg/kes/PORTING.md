# Porting table

Source: `pallas-crypto/src/kes` of Pallas v1.5.2.

| Rust item | State |
|---|---|
| `common.rs`: `INDIVIDUAL_SECRET_SIZE`, `SIGMA_SIZE`, `PUBLIC_KEY_SIZE` | ported, `kes.blood` (the first is `SEED_SIZE`) |
| `PublicKey`, `as_bytes`, `from_bytes`, `AsRef` | ported; the bytes are a public field |
| `PublicKey::hash_pair` | ported |
| `PublicKey::from_ed25519_verifyingkey`, `as_ed25519` | replaced: keys are bytes on both sides |
| `Seed`, `Seed::SIZE`, `Seed::split_slice` | replaced by `[u8; 32]`, `SEED_SIZE` and the private `child_seed` |
| `Depth`: `total` | ported as `total_periods` |
| `Depth`: `half`, `decr`, `incr`, `Display`, `PartialEq` | replaced: a depth is a `u64` |
| `generate_crypto_secure_seed` | replaced by `std.crypto.ed25519_keygen`, 32 bytes from the system |
| `open_any`, `open_both`, `open_three` | missing: leftovers of a command-line tool that open stdin and files, used nowhere in Pallas |
| `errors.rs`: `Error` | ported, but see DEVIATIONS.md |
| `traits.rs`: `KesSk` (`SIZE`, `keygen`, `sign`, `update`, `get_period`, `from_bytes`, `as_bytes`) | ported as methods of `SecretKey`; `SIZE` is `secret_key_size`, `get_period` is `period` |
| `KesSig::verify`, `KesCompactSig::verify`, `KesCompactSig::recompute` | ported as methods of `SumSig` and `CompactSig` |
| `single_kes.rs`: `Sum0Kes`, `Sum0KesSig`, `Sum0CompactKes`, `Sum0CompactKesSig` | ported as depth 0. The Rust module is private |
| `summed_kes.rs`: `Sum1Kes` to `Sum7Kes`, `Sum1CompactKes` to `Sum7CompactKes` and their signatures (`SIZE`, `from_bytes`, `to_bytes`) | ported as depths 1 to 7; `to_bytes` is `as_bytes` |
| `to_pk` | ported |
| `clone_sk`, feature `sk_clone_enabled` | replaced: `from_bytes` over a copy of `as_bytes` |
| serde impls | ported to the same JSON text, `json.blood`. The array form serde also reads is not |
| `summed_kes_benches.rs` | missing: no benchmarks, by the brief |

| Rust test | Blood test |
|---|---|
| `buff_single`, `buff_4`, `buff_compact_single`, `buff_compact_4` | "depth N signs in every period", for both schemes, depths 0 to 4 |
| `test_to_pk` | same |
| `test_serde_1`, `test_serde_4`, `test_serde_6` | "json round trips at depths 1, 4 and 6" |
| `public_key_derivation_is_correct`, `period_is_initially_always_zero` | "public key derivation is correct and starts at period 0" |
| `keys_are_always_different_if_seeds_are_different`, `two_msgs_have_different_signature_with_one_skey`, `same_msg_have_different_signature_with_two_skey` | "different seeds give different keys and signatures" |
| `simple_verification_works`, `simple_verification_fails_for_other_msg`, `simple_verification_fails_for_other_pk` | "verification accepts its own message and key only" |
| `one_update_behaves_correctly`, `n_update_behaves_correctly` | "n updates behave correctly" |
| `haskel_depth_1`, `haskel_compact_depth_1` | "haskell depth 1" |
| `haskell_depth_6`, `haskell_compact_depth_6` | "haskell depth 6 and its updates" |
| `haskell_signature_6`, `haskell_compact_signature_6` and their `_update_5` | the four "haskell .. signature 6 .." tests |

The proptest suite draws random inputs; here they come from a fixed counter, fewer of them.
