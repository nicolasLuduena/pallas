# Porting table

Source: `pallas-crypto` of Pallas v1.5.2. Names without a namespace are in `pallas.crypto`.

## `src/hash/hash.rs`, `src/hash/serde.rs`

| Item | State |
|---|---|
| `Hash<BYTES>` | ported as `Hash20`, `Hash28`, `Hash32`, `hash.blood`: the sizes `Hasher` makes. No crate uses another one |
| `new`, `From<[u8; N]>` | ported, `new` |
| `From<&[u8]>`, which panics on a wrong size | replaced by `from_slice`, which fails |
| `AsRef`, `Deref`, `PartialEq<[u8]>` | replaced by the public field `bytes` |
| `Debug`, `Display` | ported as one `Show`, hex |
| `FromStr` | ported, `from_hex` |
| `Eq`, `Ord`, `Hash`, `Copy` | ported, derived |
| minicbor `Encode`, `Decode` | ported, `Cbor` |
| `Decode` under the feature `relaxed` | replaced by `Decoder.with_long_hashes`, see `DEVIATIONS.md` |
| serde `Serialize`, `Deserialize` | ported as `std.Json`, hex text |

| Rust test | Blood test, `hash_tests.blood` |
|---|---|
| `from_str`, `from_str_fail_1`, `from_str_fail_2` | "hash hex parses in either case and must have the exact length" |
| `text_is_not_a_hash` | "text and integers are not hashes" |
| `decodes_from_either_length_form` | "hash decodes from either length form" |
| `checks_the_size_of_the_joined_chunks` | "hash size check covers the joined chunks" |
| `output_tokens`, `invalid_str` | "hash is a hex string in JSON" |
| `conway8.block` in `pallas-primitives`, feature `relaxed` | "an oversized hash is refused, except as the forked nodes read it", for the hash only |

## `src/hash/hasher.rs`

| Item | State |
|---|---|
| `Hasher<160>`, `Hasher<224>`, `Hasher<256>` | ported, `hasher.blood` |
| `new`, `Default`, `input`, `finalize` | ported, `new` for both constructors |
| `hash`, `hash_tagged`, `hash_cbor`, `hash_tagged_cbor` | ported |
| `minicbor::encode::Write` for `&mut Hasher` | missing: the `cbor` encoder writes to its own buffer, so `hash_cbor` encodes, then hashes |

The doc examples are the test "hasher matches Pallas at every size".

## `src/key/ed25519.rs`, `tests/ed25519_strict.rs`

All in `pallas.crypto.ed25519`, `ed25519.blood`.

| Item | State |
|---|---|
| `SecretKey`: `new`, `public_key`, `sign`, `leak_into_bytes`, `From<[u8; 32]>` | ported: `generate`, `public_key`, `sign`, `expose_bytes`, `from_bytes`; signing is `std.crypto`'s |
| `SecretKeyExtended`: `new`, `from_bytes`, `TryFrom`, `from_bytes_unchecked`, `public_key`, `sign`, `leak_into_bytes` | ported: `generate`, `from_bytes`, `from_bytes_unchecked`, `public_key`, `sign`, `expose_bytes` |
| `Drop` of both | replaced: linear types that must end in `wipe` |
| `Clone` of both | missing: a second copy of a secret is made on purpose, from `expose_bytes` |
| `PublicKey::verify_strict` | ported as `verify` |
| `PublicKey::verify` | replaced by `verify_byron`, the rule of the Byron nodes, see `DEVIATIONS.md` |
| `PublicKey`, `Signature`: `From` arrays, `TryFrom<&[u8]>`, `FromStr`, `TryFrom<&str>`, `Display`, `AsRef` | ported: `new`, `from_slice`, `from_hex`, `Show` and `to_hex`, the field `bytes` |
| `TryFromPublicKeyError`, `TryFromSignatureError` | ported as `InvalidSize` |
| `TryFromSecretKeyExtendedError` | ported as `InvalidBitTweaks` |
| `SIZE` constants | missing: the array types carry the size |

| Rust test | Blood test, `ed25519_tests.blood` |
|---|---|
| `signing_verify_works`, `signing_verify_works_extended`, `signing_verify_strict_works`, `signing_verify_strict_works_extended` | "public keys and signatures equal Pallas' for both kinds of secret key", 60 keys of each, compared byte for byte; "generated keys sign, differ, and extended ones are clamped" |
| `rfc8032_signature_passes_both_checks`, `rfc8032_signature_with_altered_s_fails_both_checks` | "rfc8032 signature passes both checks and an altered S fails both" |
| `strict_check_rejects_identity_key_and_r_with_zero_s` | "only the Byron check takes an identity key and R with zero S" |
| `strict_check_rejects_identity_r` | "only the Byron check takes an identity R" |
| `strict_check_rejects_small_order_key_with_sign_bit_set` | "only the Byron check takes a small-order key with the sign bit set" |
| `strict_check_rejects_key_off_the_curve` | "a key off the curve fails both checks" |
| `verify_random_signature_does_not_work` | the 60 `random-` cases of `vectors/ed25519_verdicts.txt` |
| `public_key_try_from_correct_size`, `public_key_try_from_incorrect_size`, `signature_try_from_correct_size`, `signature_try_from_incorrect_size` | "keys and signatures convert from slices of the exact size only" |
| `public_key_from_str`, `signature_from_str` | "keys and signatures round-trip through hex of the exact length only" |
| `verify_strict_agrees_with_libsodium` | "verification agrees with the libsodium verdicts Pallas records", even and odd lines: same file, same counts |

## `src/nonce/mod.rs`

| Item | State |
|---|---|
| `generate_epoch_nonce`, `generate_rolling_nonce` | ported, `nonce.blood` |
| `test_epoch_nonce` | "epoch nonce, without and with extra entropy" |
| `test_rolling_nonce` | "rolling nonce over the first thirty Shelley blocks", all 30 |

## `src/memsec.rs`

| Item | State |
|---|---|
| `memeq`, `memcmp` | ported, `memsec.blood` |
| `memset`, `Scrubbed` and its impls | replaced by `std.mem.volatile_zero`, `std.crypto.Wipe` and `std.crypto.Secret` |
| `eq_empty`, `ord_empty` | "constant-time comparison refuses empty input and unequal lengths" |
| `eq`, `ord_eq`, `neq`, `ord` | "constant-time comparison agrees with plain comparison", "constant-time order looks at whole bytes" |

## `src/kes/`

Ported by another agent; not covered by this table yet.

## Not in the Rust crate

| Item | Checked against |
|---|---|
| `curve25519.blood` | 1349 results of textbook big-integer arithmetic |
| `bip32.blood` | the crate `ed25519-bip32` 0.4.3 (340 lines), CIP-3 Icarus, all of CIP-105's keys, the V2 goldens of cardano-crypto |

BIP-39 word lists and secp256k1, which the Rust README lists as unfinished, are not here; secp256k1 is `pkg/secp256k1`.

No test of this package is tagged slow.
